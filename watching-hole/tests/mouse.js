// Replay Two journeys with the offline player. Compare both exposed rooms
// byte for byte and keep the history cursor, live tape and screen intact.
"use strict";
const fs=require("node:fs"),assert=require("node:assert/strict"),{chromium}=require("playwright");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
const tape=fs.readFileSync("extras/panel-bank/Two-Keys.whs").toString("base64");
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const page=await browser.newPage({offline:true,viewport:{width:1270,height:850}});
    const errors=[];
    page.setDefaultTimeout(10000);
    page.on("pageerror",e=>errors.push(e.message));
    page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    await page.goto(url);await page.waitForSelector("#choices button");
    const state=()=>page.evaluate(()=>[read(4),read(5),api.digest(),[...saveBytes()],$("screen").toDataURL()]);
    const show=i=>page.evaluate(i=>openMouse(i),i);
    const scrub=n=>page.locator("#tjTime").evaluate((el,k)=>{el.value=k;el.dispatchEvent(new Event("input"))},n);
    const at=async()=>Number(await page.inputValue("#tjTime"));
    const compare=async(i,k)=>{
      assert(await page.evaluate(([i,k])=>{
        try{
          for(const [id,ptr] of [["tjKas","life_frame"],["tjMouse","mouse_frame"]]){
            const g=$(id).getContext("2d"),bytes=g.getImageData(0,0,800,480).data;
            const address=api[ptr](i,k);
            if(!address)throw Error("Missing frame "+ptr+" at "+i);
            const ref=g.createImageData(800,480);paint(address,ref);
            if(ref.data.some((v,j)=>v!==bytes[j]))return false;
          }
          return true;
        }finally{api.frame(activeMode)}
      },[i,k]),"Wrong pair at "+i+" camera "+k);
    };
    const [base,one,reply,home,cross,sky,rest]=await page.evaluate(s=>{
      const go=c=>{if(api.play(c)!==1)throw Error("Rejected command "+c)};
      if(!accept(unpack(s)))throw Error("Bad start");
      go(712);go(752);go(2464);
      openMouse();if(popup.open)throw Error("Visible before winding");
      go(761);openMouse();if(popup.open)throw Error("Visible before departure");
      const base=read(181);
      go(1084);const one=read(4);go(45664);
      const rows=Array.from({length:read(181)-base},(_,j)=>j+base);
      const hit=b=>rows.find(i=>api.episode(i,78)&b);
      const full=hit(64);
      if(!full)throw Error("Sky unfinished in the replay");
      const rest=rows.find(i=>i>full&&api.episode(i,76)===3&&!(api.episode(i,78)&2));
      return [base,one,hit(8),hit(16),hit(512),full,rest];
    },tape);
    assert(rest>sky);const live=await state();
    await show(reply);
    assert.equal(await at(),reply-base);
    for(const [k,s] of ["NE","SE","SW","NW"].entries()){
      await page.click("#tj"+s);await compare(reply,k);
      await scrub(home-base);await compare(home,k);await scrub(reply-base);
    }
    await page.click("#tjTurn");assert((await page.innerText("#tjLine")).includes("Kas"));
    await page.click("#tjFirst");assert.equal(await page.locator("#tjLine b").count(),0);
    await page.click("#tjToreply");assert.equal(await at(),reply-base);
    await page.click("#tjTohome");assert.equal(await at(),home-base);
    await page.click("#tjNextTrip");assert.equal(await page.inputValue("#tjTrip"),"1");
    await page.click("#tjBackTrip");assert.equal(await at(),0);
    await page.click("#tjTurn");
    if(cross!=null){
      await page.selectOption("#tjFind","cross");await page.click("#tjJump");assert.equal(await at(),cross-base);
      await compare(cross,3);
    }
    await scrub(rest-base);assert.match(await page.innerText(".tjJourney"),/Resting/);
    await scrub(sky-base);assert.equal(await page.innerText("#tjStars"),"16 / 16");
    await page.click("#tjSky");await page.waitForSelector("#skyGlass");await page.click("#dismiss");
    assert.deepEqual(await state(),live);
    await show(reply);await page.click("#tjZoom1");
    assert(!await page.isVisible("#tjKas"));await page.click("#tjZoom1");
    await page.selectOption("#tjSpeed","225");await page.click("#tjPlay");
    await page.waitForFunction(k=>+$("tjTime").value>k,reply-base);
    await page.click("#tjPlay");assert.equal(await page.innerText("#tjPlay"),"Replay");
    await page.focus("#tjPrev");const k=await at();
    await page.keyboard.press("ArrowLeft");assert.equal(await at(),k-1);
    for(const width of [320,390,830,1230]){
      await page.setViewportSize({width,height:850});
      await scrub(reply-base);await page.click("#tjSE");await page.click("#tjNext");
      assert(await page.evaluate(()=>popup.scrollWidth<=popup.clientWidth),"Overflow at "+width);
    }
    await page.click("#dismiss");assert.deepEqual(await state(),live);
    await page.evaluate(turn=>{tab="past";seek(turn)},one);
    const past=await state();await show(sky);
    assert.equal(await at(),0);assert(await page.isDisabled("#tjPlay"));assert(await page.isDisabled("#tjTohome"));
    assert.equal(await page.locator("#tjTrip option").count(),1);await compare(base,0);
    await page.click("#dismiss");assert.deepEqual(await state(),past);
    assert.deepEqual(errors,[]);
    console.log("Two journeys passed. Four bearings, both views, full sky, rest hours, trip jumps, four widths, playback and history.");
  }finally{await browser.close()}
})().catch(err=>{console.error(err);process.exitCode=1});
