// Real engine pixels and a real comparison, offline at desktop and phone widths.
"use strict";
const {chromium}=require("playwright"),assert=require("node:assert/strict");
const target=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
(async()=>{
  const b=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const p=await b.newPage({offline:true,viewport:{width:390,height:844}});
    const errors=[];
    p.on("pageerror",e=>errors.push(String(e)));
    p.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    p.setDefaultTimeout(15000);
    const click=id=>p.click("#"+id);
    const state=()=>p.evaluate(()=>[...saveBytes(),api.digest(),read(4),read(5),tab,activeMode]);
    await p.goto(target);await p.waitForSelector("#lpOpen");
    const initial=await state();
    await click("lpOpen");
    assert.equal(await p.locator("#lpRoom option").count(),1);
    assert(await p.isHidden("#lpSplit"));
    await click("lpPlate");
    assert.equal(await p.getAttribute("#lpZoom2","aria-pressed"),"true");
    const originalX=(await p.locator("#lpPlate").boundingBox()).x;
    await p.focus("#lpStage");await p.keyboard.press("ArrowRight");
    assert((await p.locator("#lpPlate").boundingBox()).x < originalX);
    await click("lpZoom4");await click("lpZoom1");
    await p.evaluate(()=>{
      const frames=new Set();
      for(const w of [800,416]){
        if(w===416)$("lpSize").click();
        for(let i=0;i<4;i++){
          $("lp"+["NE","SE","SW","NW"][i]).click();
          const plate=$("lpPlate"),g=plate.getContext("2d"),h=w===800?480:240;
          const bytes=g.createImageData(w,h),a=(w===800?api.section_frame:api.small_section_frame)(0,i);
          if(!a||plate.width!==w||plate.height!==h)throw Error("Wrong dimensions");
          paint(a,bytes);
          const shown=g.getImageData(0,0,w,h).data;
          if(!shown.every((b,k)=>bytes.data[k]===b))throw Error("Pixel mismatch");
          frames.add(plate.toDataURL());
        }
      }
      if(frames.size!==8)throw Error("Lost bearing");
    });
    await click("dismiss");assert.deepEqual(await state(),initial);
    await click("expand");await click("enlargeLoupe");await click("dismiss");
    await p.evaluate(()=>{if(!accept(unpack(yearTapes[1])))throw Error("First spring");drawUI()});
    const saved=await state();
    await p.keyboard.press("l");
    await p.evaluate(()=>{
      const picker=$("lpRoom");
      const use=book=>{
        const opt=picker.querySelector('[data-place="14"][data-book="'+book+'"]');
        if(!opt)throw Error(book);
        picker.value=opt.value;picker.onchange();
      };
      use("year");
      for(const w of [800,416]){
        if(w===416)$("lpSize").click();
        const plate=$("lpPlate"),g=plate.getContext("2d"),h=plate.height;
        const frame=i=>{
          const pix=g.createImageData(w,h);
          paint((w===800?api.year_frame:api.small_year_frame)(i,0,0),pix);
          return pix.data;
        };
        const a=frame(11),b=frame(330);
        if(a.every((v,i)=>v===b[i]))throw Error("Identical watches");
        for(const pct of [0,35,50,100]){
          $("lpSplit").value=pct;$("lpSplit").oninput();
          const data=g.getImageData(0,0,w,h).data;
          if(!data.every((v,i)=>v===(((i>>2)%w)<Math.round(pct*w/100)?a:b)[i]))throw Error("Incorrect wipe "+pct);
        }
      }
      use("round");
      if($("lpSave").disabled||$("lpSplit").parentElement.hidden)throw Error("Night Rounds unavailable");
      const plate=$("lpPlate");if(plate.width!==416)throw Error("Lost compact size");
      $("lpEarlier").click();
      const before=plate.toDataURL();
      $("lpLater").click();
      if(plate.toDataURL()===before)throw Error("Missing comparison");
    });
    for(const width of [320,390,620,1024,1340]){
      await p.setViewportSize({width,height:815});
      assert(await p.evaluate(()=>[popup,body,$("lpStage")].every(el=>el.scrollWidth<=el.clientWidth+1)),width+" overflow");
    }
    await click("dismiss");assert.deepEqual(await state(),saved);
    assert(await p.evaluate(()=>{
      let t=read(4);
      while(t>0&&read(20,t)!==532&&read(20,t)!==533)t--;
      if(!t||!api.recall(t)||!f(2048))throw Error("Shutter");
      openLoupe();
      if(popup.open)return false;
      if(!api.recall(0))return false;
      tab="past";drawUI();openLoupe();
      return $("lpRoom").options.length===1&&read(4)===0&&$("lpSplit").parentElement.hidden;
    }));
    await click("dismiss");
    assert(await p.evaluate(()=>{
      if(!accept(unpack(ferryTapes[1]))||![712,740,741,742,743,744].every(c=>api.play(c)===1))throw Error("Visit");
      tab="scene";drawUI();openLoupe();
      return read(154)===1&&!popup.open&&!$("lpOpen");
    }));
    assert.deepEqual(errors,[]);
    console.log("Loupe passed. Both native panels, four bearings, magnification, two journals, exact split, cursor, privacy and five widths.");
  }finally{await b.close()}
})().catch(err=>{console.error(err);process.exitCode=1});
