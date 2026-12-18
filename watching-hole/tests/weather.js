/* Run against the offline book. The register must never change the tape, the
 * cursor, or the screen behind it, even while replay crosses a private turn. */
const {chromium}=require("playwright");
const assert=require("node:assert/strict");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
const keys=require("node:fs").readFileSync("extras/panel-bank/Two-Keys.whs").toString("base64");

(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const page=await browser.newPage({offline:true,viewport:{width:1300,height:860}});
    const errors=[];
    page.setDefaultTimeout(6000);
    page.on("pageerror",e=>errors.push(e.message));
    page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    await page.goto(url);
    await page.waitForFunction(()=>document.querySelector("#choices button"));
    const state=()=>page.evaluate(()=>[read(4),read(5),api.digest(),[...saveBytes()],$("screen").toDataURL()]);
    const scrub=t=>page.evaluate(n=>{
      const e=$("wxTime");e.value=n;e.dispatchEvent(new Event("input"));
    },t);
    const open=async()=>{
      await page.evaluate(()=>openWeather());
      await page.waitForSelector("#popup.weather[open] #wxDial");
      await page.waitForFunction(()=>!$("wxPlay").disabled);
    };
    const picture=()=>page.evaluate(()=>$("wxView").toDataURL());
    const [first,closed]=await page.evaluate(b64=>{
      const act=c=>{if(api.play(c)!==1)throw Error("Setup failed at "+c)};
      if(!accept(unpack(b64)))throw Error("Tape unavailable");
      openWeather();if(popup.open)throw Error("Clock started early");
      act(712);
      const first=read(4);
      for(const c of [740,741,742,743,744])act(c);
      if(!read(154))throw Error("Shutter failed to close");
      openWeather();if(popup.open)throw Error("Opened in private");
      const closed=read(4);
      for(const c of [746,748,717,715,714,714,714,714,714,714])act(c);
      if(read(127,0)!==3)throw Error("Pan failed to fill");
      drawUI();
      return [first,closed];
    },keys);
    const live=await state();
    await open();
    assert.deepEqual(await state(),live);
    assert.equal(await page.getAttribute("#wxTime","min"),String(first));
    assert.equal(await page.getAttribute("#wxTime","max"),String(live[0]));
    assert.equal(await page.locator(".wxGauge").count(),16);
    assert.equal(await page.locator(".wxCell").count(),32);
    assert(await page.locator(".wxCell:disabled").count());
    assert(await page.locator("#wxDetails").innerText().then(s=>s.includes("Full")));
    const images=new Set();
    for(let j=0;j<4;j++){
      images.add(await picture());
      await page.click('[aria-label="Turn cutaway right"]');
    }
    assert.equal(images.size,4);
    await scrub(closed);
    assert(await page.isHidden("#wxView"));
    assert(await page.isDisabled("#wxRoute"));
    assert.equal(await page.locator(".wxCell:enabled").count(),0);
    assert.equal(await page.locator("#wxDetails").textContent(),"");
    assert.equal(await page.locator("#wxRoom").textContent(),"Private");
    assert(await page.evaluate(()=>{
      const data=$("wxView").getContext("2d").getImageData(0,0,800,480).data;
      return data.every((v,i)=>v===data[i%4]);
    }));
    assert.deepEqual(await state(),live);
    await page.click("#wxLast");
    await page.click("#wxPlay");
    assert.equal(await page.inputValue("#wxTime"),String(first));
    assert.deepEqual(await state(),live);
    await page.click("#wxPlay");
    await page.click("#wxLast");
    for(const width of [320,390,800,1200]){
      await page.setViewportSize({width,height:840});
      for(const tab of await page.locator(".wxSwitches button").all()){
        await tab.click();
        assert(await page.evaluate(()=>popup.scrollWidth<=popup.clientWidth));
      }
    }
    await page.click('.wxGauge[data-station="4"]');
    assert.equal(await page.inputValue("#wxPick"),"4");
    await page.getByRole("button",{name:"Pans",exact:true}).click();
    await page.click("#wxFind");
    assert.equal(await page.inputValue("#wxPick"),"0");
    assert.equal(await page.getAttribute('.wxCell[data-address="0"]',"aria-pressed"),"true");
    await page.selectOption("#wxPick","4");
    await page.click('.wxCell[data-address="4"]');
    assert(await page.isEnabled("#wxRoute"));
    assert.deepEqual(await state(),live);
    await page.click("#wxRoute");
    assert(await page.evaluate(()=>!popup.open&&point&&waypoint===4));
    assert.deepEqual((await state()).slice(0,4),live.slice(0,4));
    await page.evaluate(t=>{tab="past";seek(t)},closed+1);
    const past=await state();
    await open();
    assert.equal(await page.getAttribute("#wxTime","max"),String(closed+1));
    await page.selectOption("#wxPick","4");
    assert(await page.isDisabled("#wxRoute"));
    await scrub(first);
    await page.click("#dismiss");
    assert.deepEqual(await state(),past);
    assert.deepEqual(errors,[]);
    console.log("Rain register passed across 16 circuits, four bearings, private turns, historical cursors and mobile widths.");
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
