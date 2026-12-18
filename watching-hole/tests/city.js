/* Exercise the bundled, offline atlas. Every room must be selectable even
 * before a visit. Remote inspection, forecasting and prints cost no turns. */
const {chromium}=require("playwright"),fs=require("node:fs"),assert=require("node:assert/strict");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const page=await browser.newPage({offline:true,hasTouch:true,acceptDownloads:true,viewport:{width:1340,height:940}});
    const errors=[];
    page.on("pageerror",e=>errors.push(e.message));
    page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    page.setDefaultTimeout(15000);await page.goto(url);await page.waitForSelector("#choices button");
    const state=()=>page.evaluate(()=>[read(4),read(5),api.digest(),[...saveBytes()]]);
    const open=i=>page.evaluate(i=>openCity(i),i),leave=async()=>{await page.click("#dismiss");await page.waitForFunction(()=>!popup.open);await frame()};
    const selected=()=>page.evaluate(()=>+$("cityCanvas").dataset.room);
    const frame=()=>page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(()=>resolve()))));
    const pixels=async()=>{
      await frame();return page.evaluate(()=>{
        const c=$("cityCanvas"),g=c.getContext("2d"),a=g.getImageData(0,0,c.width,c.height).data;
        let h=71;for(let i=0;i<a.length;i+=97)h=(Math.imul(h,31)+a[i])>>>0;
        return h;
      });
    };
    await page.evaluate(()=>{
      if(!accept(unpack(ferryTapes[1])))throw Error("Missing starting tape");
      if(api.play(712)!==1)throw Error("Hours");
      openCity();if(popup.open)throw Error("Visible before opt-in");
      const before=read(4);
      if(api.play(802)!==1)throw Error("The Watershed");
      if(!api.recall(before))throw Error("Recall failed");
      openCity(2047);if(popup.open)throw Error("Visible from before opt-in");
      if(!api.recall(read(5)))throw Error("Return failed");
    });
    const start=await state();await open(2047);await page.waitForSelector("#cityCanvas");
    assert.equal(await selected(),2047);
    assert.equal(await page.inputValue("#cityTier"),"3");
    assert.equal(await page.inputValue("#cityDistrict"),"15");
    const roomsSeen=await page.evaluate(()=>{
      const seen=new Set(),choose=(id,value)=>{$(id).value=value;$(id).onchange()};
      for(let t=0;t<4;t++){
        choose("cityTier",t);
        for(let d=0;d<16;d++){
          choose("cityDistrict",d);
          const list=$("cityRoom").options;
          if(list.length!==32)throw Error("Wrong cluster size");
          for(const row of list){
            const i=+row.value;
            if(read(231,i)!==d||read(232,i)!==t||!row.textContent.includes(rooms[i].code))throw Error("Misfiled room "+i);
            seen.add(i);
          }
          const i=+$("cityRoom").value;
          if(document.querySelectorAll(".ctExitBox button").length!==adj[i].length)throw Error("Lost passage "+i);
          const file=document.querySelector(".ctFile").textContent;
          for(const s of [placeName(i),read(241,i)+" mm",read(250,i)+" mm",read(260,i)+" mm"])
            if(!file.includes(s))throw Error("Wrong reading "+s);
        }
      }
      let walks=0,ladders=0;
      for(const i of seen)for(const j of adj[i])if(i<j){
        if(!seen.has(j)||api.street(i,j,0)<=0)throw Error("Missing street "+i+" to "+j);
        walks++;
        if(read(232,i)!==read(232,j)){
          if(read(233,i)!==read(233,j)||read(234,i)!==read(234,j))throw Error("Misaligned shaft");
          ladders++;
        }
      }
      return [seen.size,walks,ladders];
    });
    assert.deepEqual(roomsSeen,[2048,2385,48]);
    await page.selectOption("#cityTier","0");await page.selectOption("#cityDistrict","0");
    await page.selectOption("#cityRoom","16");
    for(const i of [512,544,576]){
      await page.locator(".ctExitBox button").filter({hasText:"Down"}).click();
      assert.equal(await selected(),i);
    }
    await page.locator(".ctExitBox button").filter({hasText:"Up"}).click();assert.equal(await selected(),544);
    await page.click("#cityFit");await frame();
    for(const width of [1340,900,768,390,320]){
      await page.setViewportSize({width,height:940});await page.evaluate(()=>document.fonts.ready);await frame();
      assert(await page.evaluate(()=>popup.scrollWidth<=popup.clientWidth&&$("cityCanvas").offsetWidth<=popup.clientWidth),"Overflow at "+width);
    }
    await page.setViewportSize({width:1340,height:940});await frame();
    const box=await page.locator("#cityCanvas").boundingBox();
    const x=box.x+box.width*40/420,y=box.y+box.height*40/420;
    await page.touchscreen.tap(x,y);assert.equal(await selected(),545);
    await page.mouse.click(x+box.width*10/420,y);assert.equal(await selected(),546);
    await page.keyboard.press("ArrowRight");assert.equal(await selected(),547);
    await page.mouse.move(x,y);await page.mouse.wheel(0,-360);
    await page.waitForFunction(()=>+$("cityCanvas").dataset.zoom>1);
    const before=await pixels();await page.mouse.down();await page.mouse.move(x-39,y-20,{steps:4});await page.mouse.up();
    assert.notEqual(await pixels(),before);assert.equal(await selected(),547);
    await page.click("#cityNear");await page.click("#cityIn");await page.click("#cityOut");
    assert(await page.evaluate(()=>+$("cityCanvas").dataset.zoom>3));
    await page.click("#cityFit");const ink=await pixels();
    await page.click("#cityContour");assert.notEqual(await pixels(),ink);
    await page.click("#cityContour");assert.equal(await pixels(),ink);
    const views=new Set([ink]);
    for(const i of [1,2,3,4,5]){
      await page.selectOption("#cityField",String(i));views.add(await pixels());
    }
    assert(views.size>=4);
    assert(await page.evaluate(()=>{
      const i=+$("cityRoom").value;
      return document.querySelectorAll(".ctInflow").length===adj[i].filter(j=>read(236,j)===i).length
        &&document.querySelectorAll(".ctOutflow").length===1
        &&document.querySelector(".ctFile").textContent.includes((read(238,i)-1)+" upstream");
    }),"Drainage highlighted the wrong tributaries");
    await page.selectOption("#cityField","0");await page.selectOption("#cityTier","0");
    await page.selectOption("#cityDistrict","0");await page.click("#cityFit");
    const [download]=await Promise.all([page.waitForEvent("download"),page.click("#citySave")]);
    const png=fs.readFileSync(await download.path());
    assert.equal(png.subarray(1,4).toString(),"PNG");
    assert.equal(png.readUInt32BE(16),2520);assert.equal(png.readUInt32BE(20),3400);
    if(process.env.CITY_PRINT)await download.saveAs(process.env.CITY_PRINT);
    await page.selectOption("#cityTier","3");await page.selectOption("#cityDistrict","15");await page.selectOption("#cityRoom","2047");
    await page.click("#cityRoute");await page.waitForSelector("#pathTo");
    assert(await page.evaluate(()=>$("pathTo").value.startsWith(rooms[2047].code)));await leave();
    await open(2047);await page.click("#cityPlace");
    await page.waitForSelector("#wellLayout");assert.equal(await page.getAttribute("#wellLayout","data-room"),"2047");
    await leave();assert.deepEqual(await state(),start);assert.deepEqual(errors,[]);
    console.log("Physical atlas passed. All 2,048 addresses, 48 ladders in the atlas, pan, zoom, touch, fields, five widths, place and route links, four-floor print and unchanged save.");
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
