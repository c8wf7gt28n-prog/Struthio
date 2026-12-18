"use strict";
const {chromium}=require("playwright"),assert=require("node:assert/strict"),fs=require("node:fs");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
(async()=>{
 const b=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 try{
  const p=await b.newPage({offline:true,acceptDownloads:true,viewport:{width:1360,height:980}}),errors=[];
  await p.addInitScript(()=>{window.fakeNow=1797500000000;Date.now=()=>window.fakeNow});
  p.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
  p.on("request",v=>{if(/^https?:/.test(v.url()))errors.push(v.url())});
  p.setDefaultTimeout(10000);
  const click=s=>p.click("#"+s),key=cmd=>p.click('#choices button[data-cmd="'+cmd+'"]'),close=()=>p.keyboard.press("Escape");
  const btn=s=>p.getByRole("button",{name:s,exact:true}).click();
  const get=k=>p.evaluate(k=>read(k),k);
  const state=()=>p.evaluate(()=>[...saveBytes()]);
  const sample=async name=>{await click("files");await btn(name);await btn("Continue");await p.waitForSelector("#roundBook")};
  await p.goto(url);await p.waitForSelector("#choices button");await sample("Four nights");
  assert.equal(await get(281),384);const initial=await state();
  assert.deepEqual(initial,[...fs.readFileSync("build/Four-Nights.whs")]);
  const first=await p.evaluate(()=>foundBeds(read(281)).find(b=>b.together));
  assert(first&&first.room===687);
  for(const w of [1360,881,740,390,320]){
    await p.setViewportSize({width:w,height:960});
    assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),w+" overflow");
    if(w===1360||w===390)await p.screenshot({path:"build/duty-"+w+".png",fullPage:true});
  }
  await click("nightBed");await p.waitForSelector("#reelTime");assert.equal(+await p.inputValue("#reelTime"),first.work-3);
  await p.selectOption("#reelEvents","9");await click("reelLaterEvent");assert.equal(+await p.inputValue("#reelTime"),first.arrival);
  await close();await click("roundMap");await p.waitForSelector("#sectionRoom");await close();
  await click("roundCat");await p.waitForSelector("#wellLayout");await p.click(".nightLog summary");
  assert(await p.evaluate(()=>popup.scrollWidth<=popup.clientWidth+1));
  assert.equal(+await p.getAttribute("#wellLayout","data-room"),await get(283));await close();
  const imgs=new Set();
  for(let j=0;j<4;j++){imgs.add(await p.evaluate(()=>$("screen").toDataURL()));await click("nextView")}
  assert.equal(imgs.size,4);
  await click("nightToggle");assert.equal(await p.evaluate(()=>nightView()),false);await click("nightToggle");
  assert.deepEqual(initial,await state());
  await p.setViewportSize({width:1360,height:980});
  await click("worldPlace");await click("wellReplay");await p.waitForSelector("#reelTime");await close();
  await p.click('[data-tab="past"]');await click("worldPlace");assert.equal(await p.locator("#wellPin").count(),0);await close();
  await p.click('[data-tab="scene"]');assert.deepEqual(initial,await state());
  await sample("The Night Rounds");assert.equal(await get(281),0);assert(await p.isDisabled("#roundBook"));
  await key(814);assert.equal(await get(281),1);await click("roundBook");await close();
  await p.selectOption("#nightPref","2");assert.equal(await get(293),2);
  await key(815);await key(816);await key(817);assert.equal(await get(281),125);
  await click("roundCat");const pinned=await get(283);await click("wellPin");await close();
  assert.equal(await get(294),pinned);await key(813);assert.equal(await get(294),-1);
  await key(807);assert.equal(await get(282),0);await key(807);assert.equal(await get(282),1);
  await p.evaluate(()=>{const data=JSON.parse(localStorage.getItem(storageKey));data.at=Date.now()-181*60000;localStorage.setItem(storageKey,JSON.stringify(data))});
  await p.reload();await p.waitForSelector("#roundBook");assert.equal(await get(281),137);
  const after=await state();await p.reload();await p.waitForSelector("#roundBook");assert.deepEqual(after,await state());
  assert.deepEqual(errors,[]);
  console.log("Night duty passed. Standalone sample, 4 cameras, five widths, both residents, bed return, site pin, history, pause, preferences, 4 time spans, 181-minute absence and reload.");
 }finally{await b.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
