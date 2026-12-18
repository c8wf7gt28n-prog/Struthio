/* Actual bundled UI. Open a real save, follow a valve release, split the
   past and present, leave the glass and reload the local record. */
const {chromium}=require("playwright"),assert=require("node:assert/strict"),fs=require("node:fs");
const game=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
(async()=>{
 const b=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 try{
  const p=await b.newPage({offline:true,acceptDownloads:true,viewport:{width:1360,height:980}}),diagnostics=[];
  p.on("pageerror",e=>{console.error(e.message);diagnostics.push(e.message)});
  p.on("request",q=>{if(q.url().startsWith("http"))diagnostics.push(q.url())});
  p.setDefaultTimeout(8500);
  const click=s=>p.click("#"+s),arg=s=>p.getByRole("button",{name:s,exact:true}).click();
  await p.goto(game);await p.waitForSelector("#choices button");await click("files");
  await arg("Water in the post");await arg("Continue");await p.waitForSelector("#wellInk");
  const which=()=>p.evaluate(()=>+document.querySelector("#wellLayout").dataset.room);
  const state=()=>p.evaluate(()=>[read(0),read(3),read(4),read(5),api.digest(),[...saveBytes()]]);
  assert.equal(await which(),544);const initial=await state();
  const image=()=>p.evaluate(()=>$("wellInk").toDataURL());
  const all=new Set();
  for(let i=0;i<4;i++){await click("wellCam"+i);all.add(await image())}assert.equal(all.size,4);
  await click("wellCam0");await click("wellThen");assert(!all.has(await image()));await click("wellNow");
  assert.equal(await image(),[...all][0]);assert.deepEqual(initial,await state());
  await click("wellListen");const [item]=await Promise.all([p.waitForEvent("download"),click("wellSave")]);
  assert.equal(fs.readFileSync(await item.path()).readUInt32BE(16),800);
  for(const w of [1360,890,740,390,320]){
    await p.setViewportSize({width:w,height:980});
    await p.evaluate(()=>popup.scrollTop=0);
    assert(await p.evaluate(()=>popup.scrollWidth<=popup.clientWidth+1),w+" overflow");
    if(w===1360||w===390)await p.screenshot({path:"build/land-"+w+".png"});
  }
  await p.setViewportSize({width:1360,height:980});
  await click("wellFollow");assert.equal(await which(),576);
  assert.equal((await state())[1],initial[1]+15);await click("wellTick804");assert.equal(await which(),576);
  assert(await p.evaluate(()=>read(242,576)>read(241,576)&&!!read(258,576)));
  await click("wellSlow");assert.equal(await p.evaluate(()=>read(265,576)),8);
  await click("wellUp");await click("wellRoute");await p.waitForSelector("#pathTo");
  await click("pathPlace");await p.waitForSelector("#wellInk");
  await click("wellAtlas");await p.waitForSelector("#cityCanvas");await click("cityPlace");await p.waitForSelector("#wellInk");
  await p.keyboard.press("Escape");await click("worldPlace");assert.equal(await which(),0);await p.keyboard.press("Escape");
  const target=await state();await p.reload();await p.waitForSelector("#worldPlace");assert.deepEqual(await state(),target);
  await p.evaluate(()=>{api.recall(read(269));tab="past";drawUI()});await click("worldPlace");
  assert.equal(await p.locator("#wellFast,#wellTick803").count(),0);
  await p.keyboard.press("Escape");await p.evaluate(()=>{api.recall(read(5));tab="scene";drawUI()});
  await click("files");await arg("The Watershed");await arg("Continue");await click("worldPlace");
  assert.equal(await which(),0);await click("wellFast");assert.equal(await p.evaluate(()=>read(265,0)),4);
  await click("wellFollow");assert.equal(await which(),16);assert.deepEqual(diagnostics,[]);
  console.log("Room viewer passed. All four bearings, memory divider, audio, PNG, both valves, trace to outfall, route and city links, history and reload on five widths.");
 }finally{await b.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
