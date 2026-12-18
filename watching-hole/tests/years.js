"use strict";
const {chromium}=require("playwright"),assert=require("node:assert/strict"),fs=require("node:fs");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 try{
 const p=await browser.newPage({offline:true,acceptDownloads:true,viewport:{width:1330,height:924}});
 const errors=[];
 p.on("pageerror",e=>{errors.push(e.message);console.error(e.stack.slice(0,400))});
 p.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
 p.setDefaultTimeout(35000);
 await p.addInitScript(()=>{window.fakeNow=1797500000000;Date.now=()=>window.fakeNow});
 const click=id=>p.click("#"+id),btn=s=>p.getByRole("button",{name:s,exact:true}).click();
 const close=()=>p.keyboard.press("Escape"),read=(k,i=0)=>p.evaluate(([k,i])=>read(k,i),[k,i]);
 const state=()=>p.evaluate(()=>[...saveBytes()]);
 const sample=async s=>{await click("files");await btn(s);await btn("Continue");await p.waitForSelector("#yrBody")};
 const sizes=async function(l){
   for(const width of [1330,390,320,890]){
     await p.setViewportSize({width,height:850});
     const [a,b]=await p.evaluate(()=>[popup.scrollWidth,popup.clientWidth]);
     assert.ok(a<=b+1,l+" overflow "+width+" px · "+a+" > "+b);
     if(process.env.YR_SHOTS&&[1330,320].includes(width))await p.screenshot({path:"build/yr-"+l+"-"+width+".png"});
   }
   await p.setViewportSize({width:1330,height:924});
 };
 await p.goto(url);await p.waitForFunction(()=>api&&typeof api.year_frame==="function");
 await click("files");await btn("The other chair");await btn("Continue");await p.waitForSelector("#ilBody");await close();
 const original=await state(),before=await read(4);await click("yrDoor");await btn("Stay here");assert.deepEqual(await state(),original);
 await click("yrDoor");await btn("Open the new book");await p.waitForSelector("#yrWindow");
 assert.equal(await read(431),0);
 await sizes("desk");
 const frames=new Set();
 for(let i=0;i<4;i++){await click("yrView"+i);frames.add(await p.evaluate(()=>$("yrWindow").toDataURL()))}
 assert.equal(frames.size,4);
 await click("yrSize");assert.equal(await p.evaluate(()=>$("yrWindow").width),416);
 await click("yrPause");assert.equal(await read(282),0);await click("yrResume");await click("yrTime0");
 assert.equal(await read(431),1);await click("yrTime1");await click("yrTime2");await click("yrTime3");
 assert.equal(await read(431),153);
 await click("yrTab1");await sizes("walks");
 await click("yrPrev");await click("yrRotate");await click("yrPlay");await click("yrPlay");await click("yrLast");
 await click("yrTab2");assert.equal(await p.locator("#ycSlot0").isDisabled(),true);
 await close();await sample("First spring");await p.waitForSelector("#ycMark");await sizes("letter");
 const t=await read(4);assert.equal(await read(433),1);
 const first=await read(435);
 await click("ycTurn");
 const [f]=await Promise.all([p.waitForEvent("download"),click("ycPNG")]);
 const png=fs.readFileSync(await f.path());assert.equal(png.readUInt32BE(16),1600);assert.equal(png.readUInt32BE(20),800);
 await click("ycMark");await click("ycConfirm");assert.equal(await read(434),1);
 await click("yrTab0");await click("yrTime2");assert.equal(await read(442),1);
 await click("yrTab3");await p.waitForSelector("#yrNow");await sizes("returns");await click("yrChanges");assert.equal(await p.locator("#yrChanges").getAttribute("aria-pressed"),"true");
 await click("yrChanges");
 await click("yrVisit");
 const visit=await p.evaluate(()=>+$("yrSeek").value);
 assert.equal(await p.evaluate(([a,b])=>api.year_step(a,2)===api.year_step(b,2),[visit,first]),true);
 await click("yrTab2");await click("ycReplay");assert.equal(await p.evaluate(()=>+$("yrSeek").value),first);
 const end=await state();await close();
 await p.evaluate(v=>{tab="past";seek(v)},t);
 await click("yrDoor");await click("yrTab2");assert.equal(await read(434),0);assert.equal(await p.locator("#ycMark").count(),0);
 await close();await p.evaluate(v=>seek(v),before);assert.equal(await read(430),0);
 await p.evaluate(()=>{tab="scene";seek(read(5))});assert.deepEqual(await state(),end);
 await sample("Four years");await p.waitForSelector("#yrAll");assert.equal(await read(431),5844);assert.equal(await read(433),16);
 await sizes("last");const tape=await state();await click("yrAll");
 let letters=new Set();
 for(let j=0;j<16;j++){await click("ycSlot"+j);letters.add(await p.evaluate(()=>$("ycPlate").toDataURL()))}
 assert.ok(letters.size>=14);
 await click("yrTab1");await p.locator("#yrSeek").fill("0");await click("yrNext");
 assert.deepEqual(await state(),tape);
 await close();await sample("The Long Years");await close();
 await p.evaluate(()=>{window.fakeNow+=86400000*7;catchUp(JSON.parse(model).at,Date.now())});
 assert.equal(await read(431),28);
 assert.deepEqual(errors,[]);console.log("Years UI passed. Opt-in, 4 views, 2 sizes, 16 photographs, replays, return comparison, export, history, mobile and away clocks.");
 }finally{await browser.close()}
})().catch(e=>{console.error(String(e.stack).slice(0,1300));process.exit(1)});
