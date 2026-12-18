/* Offline browser regression. The shutter cuts the history, the history
 * cursor cuts the tape, and neither reader may rewrite the live state. */
const {chromium}=require("playwright");
const assert=require("node:assert/strict");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;

(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const page=await browser.newPage({offline:true,viewport:{width:1300,height:860}});
    const errors=[];
    page.setDefaultTimeout(5000);
    page.on("pageerror",e=>errors.push(e.message));
    page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    await page.goto(url);
    await page.waitForFunction(()=>document.querySelector("#choices button"));
    const click=id=>page.click("#strata"+id);
    const choose=(id,v)=>page.selectOption("#strata"+id,String(v));
    const readState=()=>page.evaluate(()=>[read(4),read(5),api.digest(),[...saveBytes()],$("screen").toDataURL()]);
    const grab=()=>page.evaluate(()=>$("strataFrame").toDataURL());
    const time=()=>page.evaluate(()=>+$("strataTime").value);
    const scrub=t=>page.evaluate(n=>{
      const e=$("strataTime");e.value=n;e.dispatchEvent(new Event("input"));
    },t);
    const open=async()=>{
      await page.evaluate(()=>openStrata());
      await page.waitForSelector("#popup.strata[open] #strataFrame");
      await page.waitForFunction(()=>!$("strataIndex").textContent.includes("Indexing"));
    };
    await open();
    assert.equal(await time(),0);
    assert(await page.isDisabled("#strataTime"));
    await page.click("#dismiss");
    const script=[535,531,8,3,522,8,1,526,8,0,531,2,4,10,529,9,531,15,531,11,
      5,531,12,531,13,531,6,531,14,7,537,542,14,6,5,11,15,0,532];
    await page.evaluate(cmds=>{
      for(const c of cmds)if(api.play(c)!==1)throw Error("Setup failed at "+c);
      drawUI();
    },script);
    assert(await page.evaluate(()=>f(2048)));
    await page.evaluate(()=>openStrata());
    assert(!await page.evaluate(()=>popup.open));
    await page.evaluate(()=>{
      for(let i=0;i<12&&f(2048);i++)if(api.play(534)!==1)throw Error("Wait failed");
      if(f(2048))throw Error("Shutter never reopened");
      drawUI();
    });
    const live=await readState();
    await open();
    assert.equal(await time(),0);
    const pictures=new Set();
    for(const lens of ["cut","window"]){
      await choose("Lens",lens);
      for(let i=0;i<4;i++){pictures.add(await grab());await click("R")}
    }
    assert.equal(pictures.size,8);
    await choose("Lens","cut");
    const first=await grab();
    await choose("Filter","remote");
    assert(await page.evaluate(()=>[...$("strataIndex").options].some(e=>e.value==="8")));
    await choose("Index",8);
    assert.equal(await time(),8);
    assert(await page.locator("#strataCaption .stLost").count());
    assert.notEqual(await grab(),first);
    await choose("Filter","all");
    await scrub(0);
    await choose("Mode","wipe");
    const box=await page.locator("#strataFrame").boundingBox();
    await page.mouse.move(box.x+box.width/2,box.y+22);
    await page.mouse.down();await page.mouse.move(box.x+box.width*.82,box.y+22);await page.mouse.up();
    assert.equal(await page.inputValue("#strataWipe"),"82");
    await page.locator("#strataWipe").press("End");
    assert.equal(await grab(),first);
    await page.locator("#strataWipe").press("Home");
    const last=await grab();
    await scrub(live[0]);assert.equal(await grab(),last);
    await scrub(script.length);
    assert(await page.isDisabled("#strataSeek"));
    assert.equal(await page.locator("#strataChanges").innerText(),"");
    assert.equal(await page.locator("#strataFrame").getAttribute("aria-label"),"The shutter is down");
    await scrub(8);
    await choose("Mode","difference");
    assert.match(await page.locator("#strataKey").innerText(),/Ink added/);
    await choose("Room",4);
    assert.equal(await time(),13);
    await choose("Lens","window");await click("R");
    await choose("Room",0);
    await choose("Mode","before");
    await click("Play");
    await page.waitForFunction(()=>+$("strataTime").value>0);
    await click("Play");
    await page.evaluate(()=>document.fonts.ready);
    for(const [width,height] of [[320,610],[390,844],[800,480],[1220,800]]){
      await page.setViewportSize({width,height});
      assert(await page.evaluate(()=>{
        const c=$("strataCaption").getBoundingClientRect();
        return popup.scrollWidth<=popup.clientWidth&&$("strataChanges").getBoundingClientRect().top>=c.bottom-1;
      }),"Layout at "+width);
    }
    await page.click("#dismiss");
    assert.deepEqual(await readState(),live);
    await page.evaluate(()=>{tab="past";seek(10)});
    const past=await readState();
    await open();
    assert.equal(await page.locator("#strataTime").getAttribute("max"),"10");
    assert.equal(await page.locator('#strataRoom option[value="4"]').count(),0);
    await scrub(8);
    await click("L");
    assert.deepEqual(await readState(),past);
    await click("Seek");
    assert.deepEqual(await page.evaluate(()=>[tab,read(4),read(0)]),["past",8,1]);
    await page.evaluate(()=>select("scene"));
    assert.deepEqual(await readState(),live);
    // Give Kas a job, then vent, cut power and heat the room from
    // its paired district. Every remote change must leave a separate mark.
    await page.evaluate(()=>{
      for(const c of [669,708,16,673,672,674,1084,0])if(api.play(c)!==1)throw Error("District test failed at "+c);
      drawUI();
    });
    const worked=await readState();
    await open();await choose("Filter","remote");
    for(const [offset,field] of [[4,"Circuit"],[5,"Water"],[6,"Heat"],[7,"Kas’s work"]]){
      await choose("Index",live[0]+offset);
      assert((await page.locator("#strataCaption").innerText()).includes(field));
    }
    await page.click("#dismiss");
    assert.deepEqual(await readState(),worked);
    assert.deepEqual(errors,[]);
    console.log("Room history OK · angles, windows, remote flood, shutter, compare, playback, layout, saved cursor");
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
