/* Replay through a real four-night absence. Compare the two displayed
 * images to each packed source before and after a journal recall. */
const {chromium}=require("playwright"),assert=require("node:assert/strict"),fs=require("node:fs");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const page=await browser.newPage({offline:true,acceptDownloads:true,viewport:{width:1300,height:900}});
    const errors=[];
    page.on("pageerror",e=>errors.push(e.message));page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    page.setDefaultTimeout(11000);
    await page.goto(url);await page.waitForSelector("#choices button");
    const state=()=>page.evaluate(()=>[read(4),read(5),read(281),api.digest(),[...saveBytes()]]);
    const leave=()=>page.keyboard.press("Escape");
    const open=i=>page.evaluate(i=>openRounds(i),i);
    const position=async()=>+await page.inputValue("#reelTime");
    const check=(j,cam=0)=>page.evaluate(([j,cam])=>{
      if(j!==+$("reelTime").value||!roundLine(j)||$("reelLine").textContent!==roundLine(j))throw Error("Diary and timeline differ");
      for(const [n,id] of ["reelKas","reelCat"].entries()){
        const el=$(id),r=api.round_step(j,n?4:2);
        if(r!==+el.dataset.room||+el.dataset.step!==j)throw Error("Wrong room for "+id);
        const a=el.getContext("2d").getImageData(0,0,800,480).data;
        const ptr=api.round_frame(j,n,cam);if(!ptr)throw Error("Missing "+id+" at "+j);
        let black=0;
        for(let p=0;p<800*480;p++){
          const ink=U[ptr+(p>>3)]&(128>>(p&7));
          if(a[4*p]!== (ink?4:244))throw Error("Frame mismatch for "+id+" at "+j);
          if(ink)black++;
        }
        if(black<500||black>800*480-500)throw Error("Blank print");
      }
      api.frame(activeMode);
    },[j,cam]);
    const {start,last,roomStep,marked}=await page.evaluate(()=>{
      const play=c=>{if(api.play(c)!==1)throw Error("Command "+c)};
      if(!accept(unpack(ferryTapes[1])))throw Error("Opening save");
      for(const c of [712,752,761,802])play(c);
      openRounds();if(popup.open)throw Error("Visible before survey duty");
      play(806);const start=read(4);
      openRounds();if(popup.open)throw Error("An empty roll should stay closed");
      play(1024+96*60);
      const last=read(281)-1,roomStep=[0,1].map(n=>{
        for(let i=last;i>=0;i--){
          const j=api.round_step(i,20+n);
          if(j>=0&&api.round_step(i,n?4:2)===api.round_step(j,n?4:2))return [i,j];
        }
        throw Error("Missing previous visit");
      });
      const marked=[];
      for(let i=0;i<=last;i++)if(api.round_step(i,16)&16)marked.push(i);
      return {start,last,roomStep,marked};
    });
    assert.equal(last,383);assert(marked.length>=2);
    const saved=await state();
    await open();await check(last);await page.evaluate(()=>document.fonts.ready);
    for(const width of [1300,925,801,780,390,320]){
      await page.setViewportSize({width,height:890});
      assert(await page.evaluate(()=>popup.scrollWidth<=popup.clientWidth&&
        $("reelTrack").clientWidth>180&&$("reelKas").offsetWidth>230&&$("reelCat").offsetWidth>230),"Overflow at "+width);
    }
    await page.click("#reelCam2");await check(last,2);
    await page.click("#reelFocus1");assert(await page.isHidden("#reelKas"));assert.equal(await page.inputValue("#reelWho"),"4");
    await page.click("#reelFocus1");assert(await page.isVisible("#reelKas"));
    await page.setViewportSize({width:1300,height:900});
    await page.click("#reelFirst");await check(0,2);assert(await page.isDisabled("#reelPrev"));
    await page.click("#reelNext");await check(1,2);
    await page.selectOption("#reelEvents","2");
    await page.click("#reelLast");await page.click("#reelEarlierEvent");
    const p=marked.findLastIndex(j=>j<last);
    await check(marked[p],2);
    if(p>0){
      await page.click("#reelEarlierEvent");await check(marked[p-1],2);
      await page.click("#reelLaterEvent");await check(marked[p],2);
    }
    const seek=i=>page.evaluate(i=>{const c=$("reelTime");c.value=i;c.dispatchEvent(new Event("input"))},i);
    for(const [n,[i,j]] of roomStep.entries()){
      await seek(i);await page.click("#reelBack"+n);await check(j,2);
    }
    await page.click("#reelLast");await page.selectOption("#reelSpeed","200");await page.click("#reelPlay");
    await page.waitForFunction(()=>+$("reelTime").value>=1&&+$("reelTime").value<383);
    await page.click("#reelPlay");assert.equal(await page.textContent("#reelPlay"),"Play");await check(await position(),2);
    const [file]=await Promise.all([page.waitForEvent("download"),page.click("#reelPrint")]);
    const image=fs.readFileSync(await file.path());assert.equal(image.subarray(1,4).toString(),"PNG");
    assert.equal(image.readUInt32BE(16),1680);assert.equal(image.readUInt32BE(20),980);
    await leave();assert.deepEqual(await state(),saved);
    await page.evaluate(()=>{if(api.play(815)!==1||!api.recall(read(5)-1))throw Error("History setup")});
    const historical=await state();assert.equal(historical[2],last+1);
    await open(last+4);await check(last);await page.click("#reelFirst");await check(0);await leave();
    assert.deepEqual(await state(),historical);
    assert(await page.evaluate(t=>{api.recall(t);openRounds();return !popup.open&&api.round_step(0,0)===-1},start));
    await page.evaluate(()=>api.recall(read(5)));
    const final=await state();await open(27);
    const cat=await page.evaluate(()=>api.round_step(27,4));await page.selectOption("#reelWho","4");
    await page.click("#reelPlace");await page.waitForSelector("#wellLayout");assert.equal(+await page.getAttribute("#wellLayout","data-room"),cat);
    await leave();await open(27);await page.selectOption("#reelWho","4");await page.click("#reelMap");
    await page.waitForSelector("#sectionRoom");assert.equal(+await page.inputValue("#sectionRoom"),cat);
    await leave();assert.deepEqual(await state(),final);assert.deepEqual(errors,[]);
    console.log("The Night Rounds passed. 384 steps, both packed views, six widths, diary, previous stops, events, playback, print, map, room and read-only history.");
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
