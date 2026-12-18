"use strict";
const {chromium}=require("playwright"),assert=require("node:assert/strict"),fs=require("node:fs");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
(async()=>{
 const b=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 try{
  const p=await b.newPage({offline:true,acceptDownloads:true,viewport:{width:1360,height:960}}),errors=[];
  await p.addInitScript(()=>{window.fakeNow=1797500000000;Date.now=()=>window.fakeNow});
  p.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
  p.on("request",v=>{if(/^https?:/.test(v.url()))errors.push(v.url())});
  p.setDefaultTimeout(8500);
  const click=s=>p.click("#"+s),close=()=>p.keyboard.press("Escape");
  const btn=s=>p.getByRole("button",{name:s,exact:true}).click();
  const get=(k,i=0)=>p.evaluate(([k,i])=>read(k,i),[k,i]);
  const state=()=>p.evaluate(()=>[...saveBytes()]);
  const sample=async name=>{await click("files");await btn(name);await btn("Continue");await p.waitForSelector("#hkPlate")};
  const widths=async()=>{for(const width of [320,390,740,900,1360]){
    await p.setViewportSize({width,height:960});
    assert(await p.evaluate(()=>popup.scrollWidth<=popup.clientWidth+1&&document.documentElement.scrollWidth<=innerWidth+1),width+" overflow");
  }};
  await p.goto(url);await p.waitForSelector("#choices button");await sample("The House Key");
  const start=await get(5),initial=await state();
  assert.equal(await get(341),0);
  assert.deepEqual(initial,[...fs.readFileSync("build/The-House-Key.whs")]);
  const plates=new Set();
  for(let i=0;i<4;i++){await click("hkSite"+i);plates.add(await p.locator("#hkPlate").evaluate(e=>e.toDataURL()))}
  assert.equal(plates.size,4);
  await click("hkSize");assert.equal(await p.locator("#hkPlate").evaluate(e=>e.width),416);
  const [file]=await Promise.all([p.waitForEvent("download"),click("hkPrint")]);
  const bytes=fs.readFileSync(await file.path());
  assert.equal(bytes.readUInt32BE(16),416);assert.equal(bytes.readUInt32BE(20),240);
  await click("hkSize");await click("hkSite0");await click("hkHint");await widths();
  assert.deepEqual(initial,await state());
  // Another tab saves a different story while the desk is open. A walk closes the desk, shows the choice
  // behind it and records nothing.
  let site=0;
  for(;site<4;site++){await click("hkSite"+site);if(await p.locator("#hkWalk").count())break}
  assert(site<4,"A bench to walk to");
  await p.evaluate(()=>stale());
  await click("hkWalk");
  assert.equal(await p.evaluate(()=>popup.open),false,"The desk closes during a conflict");
  await p.locator("#conflictNote").waitFor();
  assert.deepEqual(initial,await state());
  await btn("Open the saved story");
  assert.equal(await p.evaluate(()=>conflict),false);
  await click("keyDoor");await p.waitForSelector("#hkPlate");await click("hkSite0");await click("hkHint");
  assert.deepEqual(initial,await state());
  await p.screenshot({path:"build/house-wide.png",fullPage:true});
  async function follow(limit,restore){
    let resumed=false;
    for(let n=0;await get(341)<8;n++){
      assert(n<limit+1);
      if(n===7&&restore){
        const old=await state();
        await p.reload();await p.waitForSelector("#keyDoor");await click("keyDoor");await click("hkHint");
        assert.deepEqual(old,await state());resumed=true;
      }
      const c=+await p.getAttribute("#hkClue","data-cmd"),left=+await p.getAttribute("#hkClue","data-left");
      assert.equal(left,limit+start-await get(5));
      if(c>=872){await click("hkSite"+(c-872));await click("hkWalk")}
      else if(c>=849)await click("hkJob"+(c-849));
      else await click("hkItem"+((c-841)%4));
      assert(await get(354)<=2);
    }
    assert.equal(resumed,restore);
  }
  await follow(30,true);
  assert.equal(await get(341),8);assert.equal(await get(342,1),0);
  assert.equal(await get(5),start+30);assert.equal(await get(0),0);
  assert.deepEqual(await state(),[...fs.readFileSync("build/The-Parcel-Lift.whs")]);
  await widths();
  assert(await p.isEnabled("#hkRide0"));assert(await p.isDisabled("#hkRide1"));
  await click("hkRide0");assert.equal(await get(0),576);await click("hkHome");assert.equal(await get(0),0);
  const end=await state();
  await close();await p.evaluate(t=>{tab="past";seek(t)},start);await click("keyDoor");await click("hkSite1");
  assert.equal(await get(341),0);assert.equal(await p.locator('#hkWalk,#hkRide0,.hkSlot:enabled:not(:has-text("Locate")),.hkJobs button:enabled').count(),0);
  await close();await p.evaluate(()=>{tab="scene";seek(read(5))});assert.deepEqual(await state(),end);
  await sample("Before the cut");assert.equal(await get(341),6);await close();
  await sample("The parcel lift");assert.equal(await get(341),8);await close();
  // Leave the file at the wrong bench, reload and follow a new route on a phone.
  await p.setViewportSize({width:390,height:880});
  await sample("The House Key");await click("hkHint");await click("hkItem3");
  assert.equal(await p.textContent("#hkClue strong"),"Walk to Service Hatch.");
  for(const id of ["Site2","Walk","Item3","Item2","Site0","Walk","Item2"])await click("hk"+id);
  assert.equal(await get(342,2),0);assert.equal(await get(5)-start,12);
  assert.equal(+await p.getAttribute("#hkClue","data-left"),26);
  await p.reload();await p.waitForSelector("#keyDoor");await click("keyDoor");await click("hkHint");
  assert.equal(await get(342,2),0);await follow(38,false);
  assert.equal(await get(5)-start,38);assert.equal(await get(341),8);
  assert.deepEqual(errors,[]);
  console.log("House Key passed. Four previews, PNG, 30 moves, 38 with detour, reload, round trip, history, all samples, phone layout.");
 }finally{await b.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
