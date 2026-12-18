/* The ceiling and the printed letter come from the same delivery. Inspect
 * lights up to a given hour without ever moving the game's own cursor. */
const {chromium}=require("playwright"),fs=require("node:fs"),assert=require("node:assert/strict");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const page=await browser.newPage({offline:true,acceptDownloads:true,viewport:{width:1340,height:920}});
    const errors=[];
    page.on("pageerror",e=>errors.push(e.message));
    page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    page.setDefaultTimeout(9000);await page.goto(url);await page.waitForSelector("#choices button");
    const leave=()=>page.keyboard.press("Escape"),state=()=>page.evaluate(()=>[read(4),read(5),api.digest(),[...saveBytes()]]);
    const open=i=>page.evaluate(i=>openSky(i),i);
    const rows=await page.evaluate(()=>{
      if(!accept(unpack(ferryTapes[1])))throw Error("Opening tape");
      const act=c=>{if(api.play(c)!==1)throw Error("Command "+c)};
      act(712);act(752);openSky();if(popup.open)throw Error("No lamp before the mouse");
      act(761);openSky();if(popup.open)throw Error("No entries yet");
      const before=read(4);act(45664);
      if(!api.recall(before))throw Error("Rewind");
      openSky();if(popup.open)throw Error("The future was visible");
      if(!api.recall(read(5)))throw Error("Restore");
      const rows=[];
      for(let i=0;i<read(181);i++)if(api.episode(i,78)&16){
        const d=api.episode(i,81),stars=api.episode(i,79).toString(2).split("1").length-1;
        rows.push({i,d,stars,...mouseLetter(i)});
      }
      return rows;
    });
    assert.equal(rows.at(-1).stars,16);assert(rows.length>16);
    const start=await state();
    const assertLetter=async row=>{
      const a=await page.evaluate(()=>[$("skyQuestion").textContent,$("skyAnswer").textContent,+$("skyDistrict").value]);
      assert.deepEqual(a,[row.question,row.answer,row.d]);assert(row.question&&row.answer);
    };
    await open(rows[0].i-1);
    assert.equal(await page.textContent("#skyTotal"),"0 / 16 stars");assert(await page.isHidden("#skyDistrict"));await leave();
    const single=rows.find(r=>r.stars===5);
    await open(single.i);await assertLetter(single);
    assert.equal(await page.locator("#skyDistrict option").count(),5);
    assert(await page.isDisabled("#skyLater"));await leave();
    await open();await assertLetter(rows.at(-1));assert.equal(await page.textContent("#skyTotal"),"16 / 16 stars");
    for(const width of [1340,900,768,390,320]){
      await page.setViewportSize({width,height:910});await page.evaluate(()=>document.fonts.ready);
      assert(await page.evaluate(()=>popup.scrollWidth<=popup.clientWidth&&$("skyGlass").offsetWidth<=popup.clientWidth),"Overflow at "+width);
    }
    await page.setViewportSize({width:1340,height:920});
    await page.locator("#skyGlass").scrollIntoViewIfNeeded();
    const box=await page.locator("#skyGlass").boundingBox();
    await page.mouse.click(box.x+box.width*96/1600,box.y+box.height*120/1050);
    await assertLetter(rows.filter(row=>row.d===0).at(-1));
    for(let n=0;n<16;n++){
      await page.selectOption("#skyDistrict",String(n));
      await assertLetter(rows.filter(row=>row.d===n).at(-1));
    }
    await page.selectOption("#skyDistrict",String(rows.at(-1).d));
    await page.click("#skyOlder");await assertLetter(rows.at(-2));
    await page.click("#skyLater");await assertLetter(rows.at(-1));
    await page.evaluate(()=>{while(!$("skyOlder").disabled)$("skyOlder").click()});
    await page.click("#skyThen");await assertLetter(rows[0]);
    assert.equal(await page.textContent("#skyTotal"),"1 / 16 stars");assert.equal(await page.locator("#skyDistrict option").count(),1);
    await page.click("#skyThen");assert.equal(await page.locator("#skyDistrict option").count(),16);
    const old=await page.inputValue("#skyTurn");
    await page.click("#skySpin");await page.waitForFunction(x=>$("skyTurn").value!==x,old);await page.click("#skySpin");
    await page.locator("#skyTurn").focus();await page.keyboard.press("Home");assert.equal(await page.inputValue("#skyTurn"),"0");
    const [file]=await Promise.all([page.waitForEvent("download"),page.click("#skySave")]);
    const png=fs.readFileSync(await file.path());
    assert.equal(png.subarray(1,4).toString(),"PNG");assert.equal(png.readUInt32BE(16),1600);assert(png.readUInt32BE(20)>1050);
    await page.click("#skyJourney");await page.waitForSelector("#tjTime");
    assert.equal(+await page.inputValue("#tjTime"),rows[0].i);
    await leave();assert.deepEqual(await state(),start);
    await page.emulateMedia({reducedMotion:"reduce"});await open();
    await page.click("#skySpin");assert.equal(await page.textContent("#skySpin"),"Turn");await leave();
    assert.deepEqual(await state(),start);assert.deepEqual(errors,[]);
    console.log("A sky indoors passed. 16 districts, "+rows.length+" letters, rewind, five widths, rotation, motion preference, projection history, trip link, PNG and unaltered tape.");
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
