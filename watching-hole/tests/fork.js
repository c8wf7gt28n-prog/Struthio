// Alternate choices run in their own module. The real tape and the visible
// cursor must survive every preview, cancellation and download byte for byte.
"use strict";
const {chromium}=require("playwright"),assert=require("node:assert/strict"),fs=require("node:fs");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
const keys=fs.readFileSync("extras/panel-bank/Two-Keys.whs").toString("base64");
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const page=await browser.newPage({offline:true,acceptDownloads:true,viewport:{width:1160,height:890}});
    const errors=[];
    page.setDefaultTimeout(12000);
    page.on("pageerror",e=>errors.push(e.message));
    page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    await page.goto(url);
    await page.waitForSelector("#choices button");
    const state=()=>page.evaluate(()=>[read(4),read(5),api.digest(),[...saveBytes()],$("screen").toDataURL()]);
    const [first,last]=await page.evaluate(b64=>{
      const act=c=>{if(api.play(c)!==1)throw Error("Setup failed at "+c)};
      if(!accept(unpack(b64)))throw Error("Missing start");
      for(const c of [712,752,740,741,742,743,744])act(c);
      openFork();if(!read(154)||popup.open)throw Error("Shutter failure");
      if(!accept(unpack(b64)))throw Error("Bad start");
      act(712);act(752);act(2464);
      const t=read(4);act(2464);drawUI();
      return [t,read(4)];
    },keys);
    const ready=async()=>{
      await page.waitForSelector("#fkBusy",{state:"hidden"});
      await page.waitForSelector("#fkExport");
    };
    const exportOther=async()=>{
      const [item]=await Promise.all([page.waitForEvent("download"),page.click("#fkExport")]);
      return fs.readFileSync(await item.path());
    };
    const current=await state();
    await page.click("#lifeFork");await ready();
    assert.equal(await page.inputValue("#fkAway"),String(last));
    assert.match(await page.innerText("#fkNote"),/check-in/);
    await page.selectOption("#fkChoice","0");await ready();
    assert((await page.isDisabled("#fkSplit")));
    assert.deepEqual((await exportOther()),Buffer.from(current[3]));
    for(const preset of [0,1,2,3,4]){
      await page.click("#fkLens"+preset);
      assert(await page.evaluate(()=>$("fkReal").toDataURL()===$("fkOther").toDataURL()));
    }
    await page.selectOption("#fkAway",String(first));await ready();
    assert.equal(await page.inputValue("#fkChoice"),"2");
    assert.equal(await page.getAttribute("#fkTime","max"),"23");
    await page.click("#fkLens0");
    assert(!await page.isDisabled("#fkSplit"));
    await page.click("#fkSplit");
    const split=+await page.inputValue("#fkTime");
    await page.locator("#fkTime").press("Home");
    await page.click("#fkPlay");
    await page.waitForFunction(()=>+$("fkTime").value>0);
    await page.click("#fkPlay");
    await page.click("#fkSplit");
    assert.equal(+await page.inputValue("#fkTime"),split);
    for(const width of [320,390,800,1200]){
      await page.setViewportSize({width,height:900});
      await page.evaluate(()=>popup.scrollTop=0);
      assert(await page.evaluate(()=>popup.scrollWidth<=popup.clientWidth),"layout "+width);
      if(width===1200||width===390)await page.screenshot({path:"build/fork-"+width+".png"});
    }
    const alternate=await exportOther();
    assert.equal(alternate.readUInt32LE(4),first+1);
    assert.equal(alternate.readUInt16LE(12+2*(first-1)),756);
    assert.equal(alternate.readUInt16LE(12+2*first),2464);
    assert.deepEqual(await state(),current);
    await page.click("#dismiss");
    assert.deepEqual(await state(),current);
    await page.evaluate(t=>{tab="past";seek(t)},first);
    const past=await state();
    await page.click("#lifeFork");await ready();
    assert.equal(await page.locator("#fkAway option").count(),1);
    assert.equal(await page.inputValue("#fkAway"),String(first));
    assert.deepEqual(await exportOther(),alternate);
    await page.evaluate(()=>{for(const n of [0,3,1]){
      $("fkChoice").value=n;$("fkChoice").dispatchEvent(new Event("change"));
    }});
    await ready();
    const third=await exportOther();
    assert.equal(third.readUInt16LE(12+2*(first-1)),755);
    await page.click("#dismiss");
    assert.deepEqual(await state(),past);
    // Import a real downloaded alternate after the live and recalled state checks.
    await page.setInputFiles("#upload",{name:"Other.whs",mimeType:"application/octet-stream",buffer:alternate});
    await page.getByRole("button",{name:"Continue",exact:true}).click();
    assert.deepEqual(Buffer.from((await state())[3]),alternate);
    assert.equal(await page.evaluate(()=>read(185)),2);
    assert.deepEqual(errors,[]);
    console.log("Fork the day passed. Two modules, five camera matches, same tape, changed decisions, adjacent check-in, four widths, history, export and import.");
  }finally{await browser.close()}
})().catch(err=>{console.error(err);process.exitCode=1});
