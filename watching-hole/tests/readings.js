"use strict";
const fs=require("node:fs"),assert=require("node:assert/strict"),{chromium}=require("playwright");
const url=name=>require("node:url").pathToFileURL(require("node:path").resolve(name+".html")).href;
(async()=>{
  const b=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const p=await b.newPage({offline:true,viewport:{width:1250,height:880}});
    const errors=[];p.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
    p.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    p.setDefaultTimeout(25000);
    await p.goto(url("Kasandras-Word-Book"));await p.waitForSelector("#detail h2");
    await p.click("[data-mode=read]");
    assert.equal(await p.locator("#jump option").count(),64);
    await p.click("#list [data-id=w47]");
    if(process.env.READING_SHOTS)await p.screenshot({path:"build/cup.png"});
    for(const width of [320,390,720,1100]){
      await p.setViewportSize({width,height:880});
      assert.deepEqual(await p.evaluate(async()=>{
        await document.fonts.ready;
        const bad=[];
        for(const r of rows){
          show(r.id);
          if(document.documentElement.scrollWidth>innerWidth||$("page").scrollWidth>$("page").clientWidth||
            !document.querySelector(".second").textContent.includes(typeset(r.note)))bad.push(r.id);
        }
        return bad;
      }),[]);
    }
    await p.locator("#search").fill("pear bag");
    assert.equal(await p.locator("#jump").inputValue(),"w48");
    await p.click(".pairLinks button");
    assert.equal(await p.locator("#jump").inputValue(),"g04b");
    await p.click(".crosslinks button");
    assert.equal(await p.locator("#jump").inputValue(),"w48");
    const suggest=()=>p.evaluate(()=>{
      go("build","r00");
      const lines=new Set();
      for(let i=0;i<54;i++){
        const s=document.querySelector(".preview").textContent;
        if(s.split(/\s+/).length>14||lines.has(s))throw Error(s);
        lines.add(s);$("memoryDraft").click();
      }
      return [...lines];
    });
    await p.reload();const a=await suggest();await p.reload();assert.deepEqual(await suggest(),a);
    await p.setViewportSize({width:390,height:840});await p.goto(url("The-Watching-Hole"));await p.waitForSelector("#words:enabled");
    const frame=p.frameLocator("iframe");
    const click=s=>p.click("#"+s);
    async function glance(){
      await click("words");await frame.locator("#detail h2").waitFor();
      await frame.locator("[data-mode=read]").click();
      const ids=await frame.locator("#jump option").evaluateAll(n=>n.map(v=>v.value));
      await frame.locator("[data-mode=build]").click();
      await frame.locator("#jump").selectOption("r00");
      await frame.locator("#memoryDraft").click();
      const line=await frame.locator(".preview").innerText();
      await click("dismiss");await p.waitForSelector("iframe",{state:"detached"});
      return [ids,line];
    }
    const initial=await glance();
    assert.deepEqual(initial[0],["w49"]);
    await p.evaluate(()=>{go(1024+480);go(522);myLines.set(read(4),"My chin deserves the soft bit.");drawUI()});
    const snapshot=()=>p.evaluate(()=>[api.digest(),read(5),read(3),[...saveBytes()]]);
    const saved=await snapshot(),live=await glance();
    assert.ok(live[0].includes("w50"));
    assert.match(live[1],/deserves the soft bit/);
    await p.evaluate(()=>{api.recall(0);tab="past";drawUI()});
    assert.deepEqual(await glance(),initial);
    await p.evaluate(()=>{api.recall(read(5));tab="scene";drawUI()});
    assert.deepEqual(await glance(),live);assert.deepEqual(await snapshot(),saved);
    assert.deepEqual(errors,[]);
    console.log("Second readings passed. 64 texts, phrase links, 54 non-repeating suggestions, private margins, stable recall and no writes.");
  }finally{await b.close()}
})().catch(e=>{console.error(String(e.stack).slice(0,1000));process.exit(1)});
