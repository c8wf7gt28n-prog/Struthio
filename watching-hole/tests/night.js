/* Exercise the second chapter as a player. The game state is only read for
 * assertions. Movement, dialing, recall, importing saves and decisions all
 * use the actual offline controls. */
"use strict";
const fs=require("node:fs"),assert=require("node:assert/strict");
const {chromium}=require("playwright"),{pathToFileURL}=require("node:url");

(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    fs.mkdirSync("build",{recursive:true});
    const page=await browser.newPage({offline:true,viewport:{width:390,height:844}});
    page.setDefaultTimeout(8000);
    const errors=[];
    page.on("pageerror",e=>errors.push(e.message));
    page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    const click=s=>page.locator(s).click();
    const btn=name=>page.getByRole("button",{name,exact:true}).click();
    const cmd=n=>click('[data-cmd="'+n+'"]');
    const tab=k=>click('[data-tab="'+k+'"]');
    const readAt=(k,i=0)=>page.evaluate(([k,i])=>read(k,i),[k,i]);
    const snapshot=()=>page.evaluate(()=>[read(0),read(4),read(5),read(3),api.digest()]);
    const fit=async()=>{
      await page.evaluate(()=>document.fonts.ready);
      assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),"page overflow");
      assert.ok(await page.locator("#error").isHidden(),await page.locator("#error").innerText());
    };
    const shot=async name=>{
      await fit();await page.mouse.move(0,0);await page.evaluate(()=>scrollTo(0,0));
      await page.screenshot({path:"build/"+name+".png",fullPage:true});
    };
    const load=async name=>{
      const file=["build","extras"].map(p=>p+"/panel-bank/"+name+".whs").find(p=>fs.existsSync(p));
      assert.ok(file,"Missing example save "+name);
      await click("#files");
      const dialog=page.waitForEvent("filechooser");
      await btn("Load save file");
      await (await dialog).setFiles(file);
      await btn("Continue");
      await page.locator("#popup").waitFor({state:"hidden"});
      assert.equal(await readAt(0),0,"sample opens at the Warm Wall");
      await fit();
    };
    const walk=async dest=>{
      const b=page.locator('[data-walk="'+dest+'"]');
      const count=Number((await b.innerText()).match(/(\d+) passages?$/)[1]);
      const [,start,,minute]=await snapshot();
      await b.click();
      assert.equal(await readAt(0),dest);
      assert.equal(await readAt(4),start+count,"one turn per passage");
      assert.equal(await readAt(3),minute+7*count);
      assert.ok(await page.evaluate(first=>{
        for(let i=first+1;i<=read(4);i++){
          const prev=read(21,i-1),room=read(21,i);
          if(!adj[prev].includes(room)||read(20,i)!==walking(room)||read(30,room)<1)return false;
        }
        return true;
      },start),"auto walk records connected legal steps");
      await fit();
    };
    const desk=page.frameLocator("#popup iframe");
    const closeBook=async()=>{
      await click("#dismiss");
      await page.locator("#popup iframe").waitFor({state:"detached"});
    };
    await page.goto(pathToFileURL("The-Watching-Hole.html").href);
    await page.locator("#words:enabled").waitFor();
    await tab("post");await fit();
    await btn("Start at the Night Post");await btn("Continue");
    assert.equal(await readAt(0),512);
    assert.equal(await readAt(40),0);
    assert.equal(await readAt(50),0);
    assert.equal(await page.locator(".sliprow").count(),3);
    // Select the middle deck first to distinguish the order on the slip
    // from the order in which the player picked up the tickets.
    const earned=[];
    for(const k of [1,0,2]){
      const row=page.locator(".sliprow").nth(k);
      const code=(await row.getAttribute("aria-label")).match(/N01-\d\d/)[0];
      const dest=512+Number(code.split("-")[1])-1;
      await row.click();
      assert.ok((await page.locator(".goal").innerText()).includes(code));
      assert.equal(await page.locator(".route small").filter({hasText:"Route"}).count(),1);
      await walk(dest);
      assert.equal(await readAt(50),earned.length,"no automatic pickups");
      await btn("Take the punched ticket");earned.push(k);
      assert.equal(await readAt(50),earned.length);
      assert.equal(await page.locator('[data-cmd="544"]').count(),0);
      assert.equal(await page.locator(".sliprow .holes").count(),earned.length);
      assert.equal(await page.locator(".punch").count(),0);
      if(k===1){
        await tab("map");await fit();
        assert.match(await page.locator("#copy").innerText(),/ticket/);
        await btn("Night Post map");await fit();
        assert.equal(await page.locator(".mailrow").count(),16);
        await btn("Return to "+code);
      }
    }
    await walk(512);
    const digits=await page.locator(".sliprow .holes").evaluateAll(ns=>ns.map(n=>n.textContent.split("●").length-1));
    assert.deepEqual(digits,[1,3,2]);
    const dial=n=>page.locator(".punch").filter({hasText:String(n)}).click();
    await dial(digits[0]);assert.equal(await readAt(44,0),1);
    await dial(digits[1]%3+1);
    assert.equal(await readAt(44,0),0);
    assert.equal(await page.locator(".sent").count(),0);
    assert.match(await page.locator("#copy").innerText(),/backwards/);
    assert.equal(await readAt(50),3);
    assert.equal(await readAt(40),0);
    await page.setViewportSize({width:1280,height:900});
    await dial(digits[0]);await dial(digits[1]);
    assert.equal(await page.locator(".sent").count(),2);
    await shot("dispatch");
    await dial(digits[2]);assert.equal(await readAt(40),1);
    assert.equal(await page.locator(".punch").count(),0);
    const posted=await snapshot();
    await click('[data-letter="0"]');
    await desk.locator(".reply").waitFor();
    assert.equal(await desk.locator("#jump").inputValue(),"l01");
    assert.equal(await desk.locator(".decklinks button").count(),6);
    assert.match(await desk.locator(".document").innerText(),/Dear Eight/);
    await closeBook();assert.deepEqual(await snapshot(),posted);
    await tab("past");await btn("Earlier");
    assert.equal(await readAt(40),0);assert.equal(await readAt(44,0),2);
    await click("#words");await desk.locator('[data-mode="paper"]').click();
    assert.equal(await desk.locator('#jump option[value="l01"]').count(),0);
    assert.ok(await desk.locator("#nightTab").isHidden());
    await closeBook();await btn("Live");assert.deepEqual(await snapshot(),posted);
    await btn("Ride the mail lift home");assert.equal(await readAt(0),0);
    await tab("post");await cmd(553);assert.equal(await readAt(0),512);
    await load("Four-Letters");
    assert.equal(await readAt(40),4);assert.equal(await readAt(46),0);
    await tab("post");await btn("The lock is ready");
    assert.equal(await page.locator(".sign").count(),3);
    await btn("Knock first");assert.equal(await readAt(46),1);
    await shot("lock");
    await btn("Listen for a visitor");assert.equal(await readAt(47),2);
    await btn("Listen for a visitor");assert.equal(await readAt(47),1);
    await btn("Come in");assert.equal(await readAt(46),2);
    await btn("Listen for a visitor");assert.equal(await readAt(47),1);
    await btn("Listen for a visitor");assert.equal(await readAt(47),2);
    await btn("No callers");assert.equal(await readAt(46),3);
    await btn("Listen for a visitor");assert.equal(await readAt(47),2);
    assert.match(await page.locator("#copy").innerText(),/newspaper/);
    await page.setViewportSize({width:390,height:844});await fit();
    await load("Last-Round");
    assert.equal(await readAt(40),16);assert.equal(await readAt(50),48);
    assert.equal(await readAt(48),0);
    await tab("post");await btn("The seventeenth envelope");
    await btn("Open the last envelope");await fit();
    assert.equal(await readAt(48),1);
    assert.match(await page.locator("#copy").innerText(),/how I like my tea/);
    assert.equal(await page.locator('[data-cmd="569"]').count(),0);
    const last=await snapshot();
    await tab("past");await btn("Earlier");assert.equal(await readAt(48),0);
    await btn("Live");assert.deepEqual(await snapshot(),last);
    await page.reload();await page.locator("#words:enabled").waitFor();
    assert.deepEqual(await snapshot(),last);
    assert.deepEqual(errors,[]);
    console.log("Night Post passed offline. Three routes, slip order, wrong dial reset, letter, recall, mail lift, both saves, three lock signs, visitor decisions, last envelope, reload, 390 and 1280 px.");
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
