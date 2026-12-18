"use strict";
const {chromium}=require("playwright"),assert=require("node:assert/strict"),fs=require("node:fs");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
(async()=>{
 const b=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 try{
  const p=await b.newPage({offline:true,acceptDownloads:true,viewport:{width:1360,height:980}}),errors=[];
  await p.addInitScript(()=>{window.fakeNow=1797500000000;Date.now=()=>window.fakeNow});
  p.on("pageerror",e=>{errors.push(e.message);console.error(e.stack.slice(0,360))});
  p.on("request",v=>{if(/^https?:/.test(v.url()))errors.push(v.url())});
  p.setDefaultTimeout(16000);
  const click=s=>p.click("#"+s),close=()=>p.keyboard.press("Escape");
  const btn=s=>p.getByRole("button",{name:s,exact:true}).click();
  const get=(k,i=0)=>p.evaluate(([k,i])=>read(k,i),[k,i]);
  const state=()=>p.evaluate(()=>[...saveBytes()]);
  const sample=async name=>{await click("files");await btn(name);await btn("Continue");await p.waitForSelector("#ilBody")};
  const shot=async label=>{
    for(const width of [1360,390,320,860]){
      await p.setViewportSize({width,height:960});
      const over=await p.evaluate(()=>popup.scrollWidth-popup.clientWidth);
      assert(over<=1,label+" width "+width+" overflow "+over);
      if(width===1360||width===390)await p.screenshot({path:"build/il-"+label+"-"+width+".png",fullPage:false});
    }
    await p.setViewportSize({width:1360,height:960});
  };
  const isSample=async name=>assert.deepEqual(await state(),[...fs.readFileSync("build/"+name+".whs")]);
  await p.goto(url);await p.waitForSelector("#choices button");
  await sample("The Inner Life");await isSample("The-Inner-Life");
  const beginning=await get(5);
  assert.equal(await get(362),0);assert.equal(await p.locator("#ilCam53,#ilCam54").count(),0);await shot("start");
  for(let i=0;i<5;i++)await click("ilTime2");
  await isSample("A-Pipe-Could-Do-That");assert.equal(await get(366),1);await shot("echo");
  await click("ilReply"+await get(376));assert.equal(await get(368),1);
  await close();await sample("Three photographs");await isSample("Three-Photographs");await shot("photos");
  const q2=await state();await click("ilObjects");await shot("things");await click("ilAngle");await click("ilLocate");await shot("atlas");await click("imNow");
  await click("ilDays");await shot("days");await click("ilPlay");
  await p.waitForFunction(()=>document.querySelector("#ilPlay").textContent==="Pause");await click("ilPlay");
  assert.deepEqual(q2,await state());
  await p.reload();await p.waitForSelector("#ilDoor");await click("ilDoor");await p.waitForSelector("#ilPhoto2");
  assert.deepEqual(q2,await state());
  const answer=async()=>{const a=await get(400,await get(375));for(let j=0;j<3;j++)if(a===await get(374,j))return j+1;throw Error("No correct photograph")};
  await p.keyboard.press(String(await answer()));assert.equal(await get(368),2);
  await close();await sample("The white lie");assert.equal(await get(366),3);
  await click("ilReply"+await answer());assert.equal(await get(368),3);
  for(let i=0;i<3;i++)await click("ilTime2");
  await click("ilTime3");await isSample("The-Other-Chair");assert.equal(await get(372),1);
  await click("ilCam57");await shot("glass");await click("ilCam53");await shot("chair");
  await click("ilPost");await shot("letter");assert((await p.textContent("#ilLetter")).includes("one hinge"));
  const [note]=await Promise.all([p.waitForEvent("download"),click("ilSaveLetter")]);
  assert(fs.readFileSync(await note.path(),"utf8").includes("Kas"));await click("ilSeat");
  await click("ilSize");assert.equal(await p.locator("#ilPlate").evaluate(e=>e.width),416);
  const [file]=await Promise.all([p.waitForEvent("download"),click("ilPrint")]);
  const bytes=fs.readFileSync(await file.path());
  assert.equal(bytes.readUInt32BE(16),416);assert.equal(bytes.readUInt32BE(20),240);
  const end=await state();await close();await p.evaluate(t=>{tab="past";seek(t)},beginning);await click("ilDoor");
  assert.equal(await p.locator("#ilTime0,#ilCam53,#ilCam54").count(),0);
  await click("ilWire");assert.equal(await p.locator("#ilReply1").count(),0);
  await close();await p.evaluate(()=>{tab="scene";seek(read(5))});assert.deepEqual(end,await state());
  await sample("From this side");await isSample("From-This-Side");assert.equal(await get(372),2);await shot("door");await click("ilPost");assert((await p.textContent("#ilLetter")).includes("fastened the door"));
  await close();await sample("The Inner Life");await close();
  await p.evaluate(()=>{park();const entry=JSON.parse(localStorage.getItem(storageKey));entry.at-=12*86400000;localStorage.setItem(storageKey,JSON.stringify(entry))});await p.reload();await p.waitForSelector("#ilDoor");
  await isSample("From-This-Side");assert.equal(await get(370),3);
  assert.deepEqual(errors,[]);
  console.log("Inner Life passed. Three tests, two doors, 12 days away, phone, reload, both sizes, PNG, maps, ledger, film and recall.");
 }finally{await b.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
