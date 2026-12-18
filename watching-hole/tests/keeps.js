/* The coat lining has to be a read-only projection of the selected turn.
 * These checks use the same action tapes as the game. */
"use strict";
const fs=require("node:fs"),assert=require("node:assert/strict"),{chromium}=require("playwright");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const p=await browser.newPage({offline:true,viewport:{width:1360,height:920}}),errors=[];
    p.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
    p.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    p.setDefaultTimeout(10000);
    await p.goto(url);await p.waitForSelector("#choices button");
    const show=async name=>{
      const tape=fs.readFileSync("extras/panel-bank/"+name+".whs").toString("base64");
      return p.evaluate(t=>{
        if(!accept(unpack(t)))throw Error("Failed to load sample");
        select("coat");
        return read(4);
      },tape);
    };
    const find=id=>p.evaluate(id=>keepsLedger().find(a=>a.id===id)||null,id);
    const choose=id=>p.click('.keItem[data-item="'+id+'"]');
    const open=()=>p.click("#keeps"),close=()=>p.click("#dismiss");
    const run=(...actions)=>p.evaluate(actions=>{
      for(const c of actions)if(api.play(c)!==1)throw Error("Refused "+c);
      drawUI();
    },actions);
    const state=()=>p.evaluate(()=>[read(4),read(5),api.digest(),[...saveBytes()]]);
    await p.click('[data-tab="coat"]');
    await open();assert.equal(await find("fuse"),null);await close();
    const end=await show("The-Long-Way"),baseline=await state();
    const data=await p.evaluate(()=>keepsLedger());
    assert.equal(data.length,new Set(data.map(a=>a.id)).size);
    for(const k of ["plate","ticket"])assert.equal(data.filter(a=>a.id.startsWith(k)).length,48);
    assert.equal(data.filter(a=>a.id.startsWith("letter")).length,16);
    const pick=id=>data.find(a=>a.id===id);
    assert.equal(pick("lens").name,"Cracked lens");assert.equal(pick("part1").name,"Round lens");
    assert.equal(pick("part1").state,"Working");assert.equal(pick("fuse").kind,"In place");
    assert.equal(pick("ticket0").history.length,2);
    assert.equal(pick("fare").state,"Punched");
    for(const a of data){
      assert(!/undefined|NaN/.test(JSON.stringify(a)));
      assert(a.history.every(h=>h.t>0&&h.t<=end));
    }
    await open();
    await p.selectOption("#keepChapter","Four bridges");
    await p.fill("#keepSearch","round lens");assert.equal(await p.locator(".keItem").count(),1);
    await p.fill("#keepSearch","nowhere here");
    await p.click("#keepDetail button");await choose("fuse");
    for(const w of [1360,880,691,570,390,320]){
      await p.setViewportSize({width:w,height:835});
      assert(await p.evaluate(()=>[popup,$("keepList"),$("keepDetail")].every(x=>x.scrollWidth<=x.clientWidth+1)),w+" overflow");
    }
    assert.deepEqual(await state(),baseline);
    const acquired=pick("fuse").history[0].t;
    await p.click('.keMemory[data-turn="'+acquired+'"]');
    await p.waitForSelector("#pastKeeps");await p.click("#pastKeeps");
    assert.equal((await find("fuse")).kind,"With Kas");
    assert.equal(await find("part1"),null);assert.equal(await find("fare"),null);
    assert(await p.evaluate(()=>keepsLedger().every(a=>a.history.every(h=>h.t<=read(4)))));
    await close();await p.evaluate(()=>select("scene"));assert.deepEqual(await state(),baseline);
    await p.evaluate(()=>{
      let at=0;
      for(let t=1;t<=read(5);t++)if([532,533].includes(read(20,t)))at=t;
      if(!at||!api.recall(at)||!f(2048))throw Error("No private turn");
      openKeeps();
      if(popup.open||keepsLedger().length)throw Error("Leaked through shutter");
    });
    // Carry two tools at most. Leave the glass and file near their jobs,
    // then move wax and brass together. Smoke first to exercise stages 3–5.
    await show("After-the-shutter");
    const move=async r=>run(...await p.evaluate(r=>route(read(0),r).slice(1).map(walking),r));
    assert.equal(await find("house0"),null);
    await run(840,844);assert.equal((await find("house3")).state,"In the roll");
    await move(6);await run(848,843);await move(15);await run(847,842);
    await move(12);await run(851);assert.equal((await find("house1")).name,"Smoked brass");
    assert.equal((await find("house0")).name,"Hard wax");
    await run(849,841);assert.equal((await find("house0")).name,"Soft wax");
    await move(0);await run(850);assert.equal((await find("house0")).name,"Wax impression");
    await move(6);await run(852);assert.equal((await find("house1")).name,"Traced brass");
    await move(15);await run(853);assert.equal((await find("house1")).name,"Cut key");
    await move(0);await run(854);
    const key=await find("house1");assert.equal(key.state,"Fitted");
    for(let i=0;i<4;i++){
      const obj=await find("house"+i);assert.equal(obj.last,await p.evaluate(i=>read(348,i),i));
      assert.equal(obj.history[0].t,await p.evaluate(()=>read(347)));
    }
    const afterKey=await state();await open();await choose("house1");
    await p.click('.keMemory[data-turn="'+key.history.find(a=>a.label==="Traced").t+'"]');
    await p.click("#pastKeeps");
    const trace=await find("house1");assert.equal(trace.name,"Traced brass");
    assert.deepEqual(trace.history.map(h=>h.label),["Listed","Packed","Smoked","Traced"]);
    await close();await p.evaluate(()=>select("scene"));assert.deepEqual(await state(),afterKey);
    await show("Supper");await run(645,646,647,648,651);
    const seat=await p.evaluate(()=>[0,1,2,3].find(i=>read(84,i)===2));
    await run(653+(seat^1));assert.equal((await find("boat")).state,"In hand");
    await run(653+seat);assert.equal((await find("boat")).state,"Laid");
    await run(648);assert.equal((await find("boat")).state,"Laid");
    await show("Pilot");assert.equal((await find("fare")).state,"Burnt");
    await show("Two-Keys");await run(712,740,741,742);
    assert.equal((await find("trace0")).state,"Left behind");
    await run(743,744);
    assert(await p.evaluate(()=>{openKeeps();return read(154)===1&&!popup.open&&!keepsLedger().length}));
    await run(746,748);assert.equal((await find("trace0")).state,"Remembered");
    await show("Sixteen-Trees");assert.equal(await p.evaluate(()=>keepsLedger().filter(a=>a.id.startsWith("tree")).length),16);
    const orchard=await p.evaluate(()=>keepsLedger());
    assert.equal(orchard.filter(a=>a.id.startsWith("pan")).length,16);
    assert(orchard.find(a=>a.id==="pan140").history.some(h=>h.label==="Placed"));
    await show("Four-Nights");const saved=await state();await open();
    const bed=await find("job687-2");assert.equal(bed.history[0].step,276);
    await choose(bed.id);await p.click('.keMemory[data-step="276"]');
    await p.waitForSelector("#reelTime");assert.equal(await p.inputValue("#reelTime"),"276");
    await close();assert.deepEqual(await state(),saved);
    assert.deepEqual(errors,[]);
    console.log("Coat lining passed. Distinct lenses, post identity, held versus laid, both fares, House Key, trees, bed replay, privacy, history, search and six widths.");
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
