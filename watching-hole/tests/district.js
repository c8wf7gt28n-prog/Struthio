/* Physical sections must be read-only at any cursor, even after a long
 * absence. Exercise both the district plates and the city-wide projection. */
const {chromium}=require("playwright"),assert=require("node:assert/strict"),fs=require("node:fs");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const page=await browser.newPage({offline:true,hasTouch:true,acceptDownloads:true,viewport:{width:1320,height:960}});
    const errors=[];
    page.on("pageerror",e=>errors.push(e.message));page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    page.setDefaultTimeout(16000);await page.goto(url);await page.waitForSelector("#choices button");
    const state=()=>page.evaluate(()=>[read(4),read(5),read(281),api.digest(),[...saveBytes()]]);
    const frame=()=>page.evaluate(()=>new Promise(done=>requestAnimationFrame(()=>requestAnimationFrame(()=>done()))));
    const close=async()=>{await page.click("#dismiss");await frame()};
    const open=async r=>{await page.evaluate(r=>openDistrict(r),r);await page.waitForSelector("#sectionPlate");await frame()};
    const current=()=>page.evaluate(()=>+$("sectionPlate").dataset.room);
    const image=async()=>{
      await frame();return page.evaluate(()=>{
        const c=$("sectionPlate"),a=c.getContext("2d").getImageData(0,0,c.width,c.height).data;
        let v=31;for(let i=0;i<a.length;i+=53)v=(Math.imul(v,137)+a[i])>>>0;return v;
      });
    };
    const print=async kind=>{
      const [d]=await Promise.all([page.waitForEvent("download"),page.click("#sectionSave")]);
      const png=fs.readFileSync(await d.path());
      assert.equal(png.subarray(1,4).toString(),"PNG");assert.equal(png.readUInt32BE(16),2520);assert.equal(png.readUInt32BE(20),3470);
      if(process.env.SECTION_PRINT)await d.saveAs(process.env.SECTION_PRINT+"-"+kind+".png");
    };
    const origin=await page.evaluate(()=>{
      if(!accept(unpack(ferryTapes[1])))throw Error("Two keys");
      const play=c=>{if(api.play(c)!==1)throw Error("Command "+c)};
      for(const c of [712,752,761,802])play(c);
      openDistrict();if(popup.open)throw Error("Visible before duty");
      const before=read(4);play(806);return before;
    });
    await open(0);assert.equal(await current(),0);await close();
    const [kas,cat]=await page.evaluate(()=>{
      if(api.play(1024+96*60)!==1||read(281)!==384)throw Error("Four nights");
      return [read(0),read(283)];
    });
    const saved=await state();await open();
    assert.equal(await current(),kas);await page.click("#sectionCat");assert.equal(await current(),cat);
    await page.click("#sectionKas");assert.equal(await current(),kas);
    const counts=await page.evaluate(()=>{
      const seen=new Set(),d=$("sectionDistrict");
      for(let n=0;n<16;n++){
        d.value=n;d.onchange();
        for(const opt of $("sectionRoom").options){
          const r=+opt.value;
          if(read(231,r)!==n||!opt.textContent.includes(rooms[r].code))throw Error("Misfiled room "+r);
          seen.add(r);
        }
        const i=+$("sectionRoom").value;
        const ticket=document.querySelector(".axTicket").textContent;
        if(!ticket.includes(placeName(i))||!ticket.includes(read(318,i)+"/100"))throw Error("Mismatch "+i);
        if(document.querySelectorAll(".axPassages button").length!==adj[i].length)throw Error("Lost exits");
      }
      return seen.size;
    });assert.equal(counts,2048);
    for(const width of [1320,900,820,390,320]){
      await page.setViewportSize({width,height:930});await frame();
      assert(await page.evaluate(()=>popup.scrollWidth<=popup.clientWidth&&$("sectionPlate").offsetWidth<=popup.clientWidth),"Overflow "+width);
    }
    await page.setViewportSize({width:1320,height:960});await frame();
    await page.selectOption("#sectionDistrict","0");await page.selectOption("#sectionRoom","16");
    for(const room of [512,544,576]){
      await page.locator(".axPassages button").filter({hasText:"Down"}).click();assert.equal(await current(),room);
    }
    await page.locator(".axPassages button").filter({hasText:"Up"}).click();assert.equal(await current(),544);
    await page.selectOption("#sectionRoom","548");
    const stair=await page.evaluate(()=>read(320,548));
    await page.click("#sectionStair");assert.equal(await current(),stair);
    const target=await page.evaluate(()=>Array.from($("sectionRoom").options,o=>+o.value).find(i=>read(319,i)!==i));
    await page.selectOption("#sectionRoom",String(target));
    const landmark=await page.evaluate(i=>read(319,i),target);
    await page.click("#sectionLandmark");assert.equal(await current(),landmark);
    await page.selectOption("#sectionDistrict","0");await page.selectOption("#sectionRoom","544");
    const maps=new Set();
    for(const i of [1,2,3,4,5,6,7,8,9,10,11,12,13,14,15,16,17,0]){
      await page.selectOption("#sectionLens",String(i));maps.add(await image());
    }
    assert(maps.size>=8);
    const original=await image();
    for(let i=0;i<4;i++)await page.click("#sectionRotate");
    assert.equal(await image(),original);
    const box=await page.locator("#sectionPlate").boundingBox();
    // Project the shaft on the first deep floor from surveyed coordinates.
    const [x,y]=await page.evaluate(()=>{
      const ids=rooms.map(a=>a.id).filter(i=>read(231,i)===0);
      const xs=ids.map(i=>read(233,i)+read(234,i)),lo=Math.min(...xs),hi=Math.max(...xs),s=845/(hi-lo+22);
      const v=i=>(read(234,i)-read(233,i))*.226-read(235,i)*.0096;
      const ys=ids.filter(i=>read(232,i)===1).map(v);
      return [500+(20-(lo+hi)/2)*s,381+(v(512)-(Math.min(...ys)+Math.max(...ys))/2)*s];
    });
    await page.touchscreen.tap(box.x+x*box.width/1000,box.y+y*box.height/1000);assert.equal(await current(),512);
    await page.click("#sectionPlus");const zoomed=await image();
    await page.mouse.move(box.x+180,box.y+240);await page.mouse.down();await page.mouse.move(box.x+236,box.y+317,{steps:4});await page.mouse.up();
    assert.notEqual(await image(),zoomed);await page.click("#sectionFit");
    await page.click("#sectionKas");await page.selectOption("#sectionTrail","3");
    const wet=await image();await page.selectOption("#sectionTrail","0");assert.notEqual(await image(),wet);
    await page.selectOption("#sectionTrail","3");await print("district");
    await page.click("#sectionView");assert.equal(await page.getAttribute("#sectionPlate","data-size"),"2048");
    await print("city");await page.click("#sectionView");await page.click("#sectionPlace");
    await page.waitForSelector("#wellLayout");assert.equal(+await page.getAttribute("#wellLayout","data-room"),kas);await close();
    await open(2047);await page.click("#sectionPlan");await page.waitForSelector("#cityCanvas");
    assert.equal(await page.getAttribute("#cityCanvas","data-room"),"2047");await close();
    await open(2047);await page.click("#sectionRoute");await page.waitForSelector("#pathTo");
    assert(await page.evaluate(()=>$("pathTo").value.startsWith(rooms[2047].code)));await close();
    assert.deepEqual(await state(),saved);
    await page.evaluate(n=>{
      if(!api.recall(n))throw Error("Recall");
      openDistrict();if(popup.open)throw Error("Visible before the chapter");
      if(!api.recall(read(5)))throw Error("Restore");
    },origin);
    assert.deepEqual(await state(),saved);assert.deepEqual(errors,[]);
    console.log("The Night Rounds section plates passed. 2,048 rooms, four decks, both residents, field lenses, camera rotation, pan, touch, two prints, three reader links, five widths and unchanged history.");
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
