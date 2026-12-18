/* Play the same round from both elevations. All writes use visible controls. */
"use strict";
const assert=require("node:assert/strict");
const {chromium}=require("playwright"),{pathToFileURL}=require("node:url");
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const page=await browser.newPage({offline:true,viewport:{width:390,height:844}});
    page.setDefaultTimeout(8000);
    const errors=[];
    page.on("pageerror",e=>errors.push(e.message));
    page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    const click=s=>page.locator(s).click();
    const btn=name=>page.getByRole("button",{name,exact:true}).click();
    const cmd=n=>click('[data-cmd="'+n+'"]'),tab=k=>click('[data-tab="'+k+'"]');
    const at=(k,i=0)=>page.evaluate(([k,i])=>read(k,i),[k,i]);
    const ready=()=>page.locator("#words:enabled").waitFor();
    const fit=async()=>{
      await page.evaluate(()=>document.fonts.ready);
      assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),"page overflow");
      assert.ok(await page.locator("#error").isHidden(),await page.locator("#error").innerText());
    };
    const walk=async dest=>{
      const t=await at(5);
      await click('[data-walk="'+dest+'"]');
      assert.equal(await at(0),dest);
      assert.ok(await page.evaluate(t=>{
        for(let i=t+1;i<=read(5);i++){
          const prev=read(21,i-1),r=read(21,i);
          if(!adj[prev].includes(r)||r>=512||read(20,i)!==r)return false;
        }
        return t<read(5);
      },t),"street routes use only connected street rooms");
    };
    await page.goto(pathToFileURL("The-Watching-Hole.html").href);await ready();
    await tab("post");await btn("Start the district post");await btn("Continue");
    assert.equal(await at(0),16);
    assert.ok(await page.evaluate(()=>surfacePost()&&route(16,512).length===0));
    assert.equal(await page.locator('[data-cmd="46080"]').count(),0);
    await fit();
    let n=0;
    for(const row of [1,0,2]){
      const slip=page.locator(".sliprow").nth(row);
      const code=(await slip.getAttribute("aria-label")).match(/R01-\d\d/)[0];
      await slip.click();
      await walk(15+Number(code.split("-")[1]));
      assert.equal(await at(50),n);
      assert.equal(await page.locator(".chute").count(),1);
      if(!n)await cmd(531);
      await cmd(675);n++;
      assert.equal(await at(50),n);
      assert.equal(await page.locator(".holes").count(),n);
      assert.equal(await page.locator('[data-cmd="675"]').count(),0);
      await fit();
    }
    await walk(16);
    const digits=await page.locator(".sliprow .holes").evaluateAll(ns=>ns.map(n=>n.textContent.split("●").length-1));
    assert.deepEqual(digits,[1,3,2]);
    const dial=i=>cmd(675+i);
    await dial(1);await dial(2);
    assert.equal(await at(44,0),0);
    await dial(1);await dial(3);await page.reload();await ready();
    assert.equal(await page.locator(".sent").count(),2);
    await dial(2);assert.equal(await at(40),1);
    const digest=await page.evaluate(()=>api.digest());
    await tab("past");await btn("Earlier");assert.equal(await at(40),0);
    await btn("Live");assert.equal(await page.evaluate(()=>api.digest()),digest);
    await cmd(679);await tab("post");await fit();
    assert.equal(await page.locator(".mailrow").count(),16);
    await cmd(680);assert.equal(await at(0),16);
    await cmd(679);await tab("post");
    const t=await at(5);
    await btn("Open the deep routes");
    assert.equal(await at(5),t);
    await page.reload();await ready();await tab("post");
    await cmd(553);assert.equal(await at(0),512);
    assert.equal(await at(40),1);
    await cmd(552);await tab("post");await btn("Return to district rounds");
    await cmd(680);assert.equal(await at(0),16);assert.equal(await at(50),3);
    assert.equal(await page.locator('[data-letter="0"]').count(),1);
    await fit();assert.deepEqual(errors,[]);
    console.log("District post passed offline. Street paths, pickup order, dial, recall, reload, deep crossover and lifts.");
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
