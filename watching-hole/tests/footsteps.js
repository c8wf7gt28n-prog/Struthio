// Compare pixels at individual decisions with the corresponding WASM
// exposures, including two that share a turn. Never advance a game turn.
"use strict";
const {chromium}=require("playwright");
const assert=require("node:assert/strict"),fs=require("node:fs");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
const tape=fs.readFileSync("extras/panel-bank/Two-Keys.whs").toString("base64");
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const page=await browser.newPage({offline:true,viewport:{width:1280,height:860}});
    const errors=[];
    page.setDefaultTimeout(7000);
    page.on("pageerror",e=>errors.push(e.message));
    page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    await page.goto(url);
    await page.waitForSelector("#choices button");
    const state=()=>page.evaluate(()=>{
      let sum=0;
      for(const b of $("screen").getContext("2d").getImageData(0,0,800,480).data)sum=Math.imul(16777619,sum^b);
      return [read(4),read(5),api.digest(),sum,[...saveBytes()]];
    });
    const open=i=>page.evaluate(i=>openFootsteps(i),i);
    const drag=(id,n)=>page.evaluate(([id,n])=>{
      const e=$(id);e.value=n;e.dispatchEvent(new Event("input"));
    },[id,n]);
    const picture=async(i,k,earlier=-1,percent=0)=>{
      const ok=await page.evaluate(([i,k,earlier,percent])=>{
        const rgba=$("fpView").getContext("2d").getImageData(0,0,800,480).data;
        const copy=index=>{
          const p=api.life_frame(index,k);
          if(!p)throw Error("No exposure at "+index);
          return U.slice(p,p+48000);
        };
        try{
          const here=copy(i),there=earlier>=0?copy(earlier):null;
          for(let p=0;p<384000;p++){
            const b=p%800<8*percent?there:here;
            if((rgba[p*4]<128)!==!!(b[p>>3]&(128>>(p&7))))return p;
          }
          return -1;
        }finally{api.frame(activeMode)}
      },[i,k,earlier,percent]);
      assert.equal(ok,-1,"First wrong pixel at "+ok);
    };
    const [first,available,anchor,old,earliest,room,here]=await page.evaluate(b64=>{
      const doIt=c=>{if(api.play(c)!==1)throw Error("Step failed "+c)};
      if(!accept(unpack(b64)))throw Error("Unable to load fixture");
      doIt(712);doIt(752);openFootsteps();if(popup.open)throw Error("No decisions yet");
      doIt(1024+1440);
      const first=read(4);
      doIt(713);doIt(1024+2880);drawUI();
      let n=read(181),i=n-1;
      while(i>=0&&(api.episode(i,16)<0||api.episode(i,16)===api.episode(i,20)))i--;
      const r=api.episode(i,3);
      return [first,n,i,api.episode(i,16),api.episode(i,20),rooms[r].code,
        Array.from({length:n},(_,j)=>api.episode(j,3)).filter(a=>a===r).length];
    },tape);
    assert.equal(available,72);assert(anchor>old&&old>earliest&&earliest>=0);
    const live=await state();
    await open(anchor);
    await page.waitForSelector("#fpView");
    assert.equal(await page.inputValue("#fpTime"),String(anchor));
    assert.equal(await page.getAttribute("#fpTime","max"),String(available-1));
    await picture(anchor,4);
    for(const [i,v] of ["NE","SE","SW","NW"].entries()){
      await page.click("#fp"+v);await picture(anchor,i);
    }
    await page.click("#fpCompare");
    assert(await page.isVisible("#fpWipe"));
    for(const n of [0,38,100]){
      await drag("fpWipe",n);await picture(anchor,3,old,n);
    }
    await page.click("#fpPrior");await picture(anchor,3,earliest,100);
    await page.click("#fpPortrait");
    await picture(anchor,4);
    assert.deepEqual(await state(),live);
    await page.selectOption("#fpFilter","here");
    assert.equal(await page.getAttribute("#fpTime","max"),String(here-1));
    await page.click("#fpClear");
    await page.fill("#fpFind",room);
    assert.equal(await page.getAttribute("#fpTime","max"),String(here-1));
    await page.fill("#fpFind","no-such-room");
    assert(await page.isVisible("#fpEmpty"));
    await page.click("#fpReset");
    await drag("fpTime",0);await page.click("#fpLast");await picture(available-1,4);
    await page.selectOption("#fpFilter","trip");
    assert.equal(await page.getAttribute("#fpTime","max"),"47");
    await page.click("#fpClear");await drag("fpTime",0);
    assert(await page.isDisabled("#fpCompare"));
    await page.selectOption("#fpSpeed","280");
    await page.click("#fpPlay");
    await page.waitForFunction(()=>+$("fpTime").value>=1);
    await page.click("#fpPlay");
    assert.equal(await page.innerText("#fpPlay"),"Replay");
    await drag("fpTime",anchor);
    await page.click("#fpMind");
    await page.waitForSelector("#mdBack");
    assert.equal(await page.inputValue("#mdTime"),String(anchor));
    await page.click("#mdBack");
    await page.waitForSelector("#fpTime");
    assert.equal(await page.inputValue("#fpTime"),String(anchor));
    await page.focus("#fpPrev");
    await page.keyboard.press("ArrowLeft");
    assert.equal(await page.inputValue("#fpTime"),String(anchor-1));
    await page.keyboard.press("ArrowRight");
    assert.equal(await page.inputValue("#fpTime"),String(anchor));
    await page.click("#fpCompare");
    for(const width of [320,390,800,1200]){
      await page.setViewportSize({width,height:810});
      assert(await page.evaluate(()=>popup.scrollWidth<=popup.clientWidth),"Overflow at "+width);
      await page.click("#fpSE");await page.click("#fpSW");
      await drag("fpTime",anchor);await page.click("#fpPrev");await page.click("#fpNext");
    }
    assert.deepEqual(await state(),live);
    await page.click("#dismiss");
    await page.evaluate(t=>{tab="past";seek(t)},first);
    const history=await state();
    assert.equal(await page.evaluate(()=>api.episode(24,0)),-1);
    await open(available-1);
    assert.equal(await page.getAttribute("#fpTime","max"),"23");
    await drag("fpTime",1);await picture(1,4);
    await page.click("#dismiss");
    await page.waitForSelector("#fpView",{state:"detached"});
    assert.deepEqual(await state(),history);
    await page.evaluate(()=>{
      const act=c=>{if(api.play(c)!==1)throw Error("Failed to reach shutter at "+c)};
      select("scene");
      for(const r of route(read(0),0).slice(1))act(r);
      if(read(0)!==0)throw Error("No way back to the Warm Wall");
      if(read(150)===7)act(751);
      if(read(150)===6){act(748);act(751)}
      if(read(150)===0)act(740);
      if(read(150)===1)act(741);
      if(read(150)===2)act(742);
      if(read(150)===3)act(743);
      if(read(150)===4)act(744);
      drawUI();
      if(!read(154)||!read(181))throw Error("Shutter did not close");
      if(api.episode(0,0)!==-1||api.life_frame(0,0)||api.life_frame(0,4))throw Error("Shutter exposed a decision");
    });
    await open(0);
    assert.equal(await page.evaluate(()=>popup.open),false);
    // Long journals use a density plot. Seeking must still address one
    // specific hour, and scrolling must never need a button per record.
    const long=await page.evaluate(b64=>{
      if(!accept(unpack(b64)))throw Error("Unable to reload fixture");
      for(const c of [712,752,1024+31*1440])if(api.play(c)!==1)throw Error("Long absence failed");
      drawUI();return read(181);
    },tape);
    assert(long>144);
    const month=await state();
    await open();
    assert.equal(await page.inputValue("#fpTime"),String(long-1));
    const mid=Math.floor(long/2);
    await drag("fpTime",mid);
    await picture(mid,4);
    assert(await page.locator(".fpStop").count()<40);
    assert.equal(await page.getAttribute(".fpStop[aria-current=true]","data-episode"),String(mid));
    await page.click("#dismiss");
    assert.deepEqual(await state(),month);
    assert.deepEqual(errors,[]);
    console.log("Footsteps passed. 72 decisions and a "+long+"-hour replay, four bearings, story, two exact split views, journal filters, playback, privacy and historical limits.");
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
