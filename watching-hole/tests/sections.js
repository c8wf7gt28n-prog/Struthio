/* Check Panel Press's generated room list and two independent PBM paths.
 * The compact frame must come from the selected room, even miles from Kas. */
"use strict";
const fs=require("node:fs"),assert=require("node:assert/strict"),{chromium}=require("playwright");
const url=require("node:url").pathToFileURL(require("node:path").resolve("build/Panel-Press.html")).href;

// Use a second engine and the unpacked source journals. The press has
// its own embedded copies. A section is screened directly at both sizes.
const api=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("build/watch.wasm"))).exports;
const memory=new Uint8Array(api.memory.buffer);
memory.set(fs.readFileSync("assets/ink.pak"),api.plates_buf());
function load(file){
  const tape=fs.readFileSync(file);
  memory.set(tape,api.savebuf());
  assert.equal(api.decode(tape.length),1);
}
function raster(addr,bytes){
  assert(addr,"Missing independent reference frame");
  return Buffer.from(memory.subarray(addr,addr+bytes));
}

(async()=>{
  const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
  try{
    const errors=[];
    const page=await browser.newPage({offline:true,acceptDownloads:true,viewport:{width:390,height:844}});
    page.setDefaultTimeout(15000);
    page.on("pageerror",e=>errors.push(e.message));
    page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
    await page.goto(url);
    await page.selectOption("#edition","cutaways");
    await page.evaluate(()=>document.fonts.ready);
    assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
    assert(await page.isHidden("#exportPanel"));
    assert(await page.isDisabled("#export")&&await page.isDisabled("#index"));
    assert.equal(await page.locator("#entry option").count(),2048);
    assert(await page.evaluate(()=>{
      const n=tapes["tour.whs"].getUint32(4,true);
      return records.length===2048&&game.readout(4,0)===n&&records.every((r,i)=>
        r.id*4+r.view===i&&r.turn===n&&r.view>=0&&r.view<4&&game.readout(30,r.id)>0);
    }));
    await page.fill("#find","R16-31 SW");
    assert.equal(await page.inputValue("#pos"),"2046");
    assert.equal(await page.locator("#entry option").count(),1);
    const screens=new Set();
    for(let a=0;a<4;a++){
      await page.click('#cutPanel [data-angle="'+a+'"]');
      assert.equal(await page.inputValue("#pos"),String(2044+a));
      screens.add(await page.evaluate(()=>canvas.toDataURL()));
    }
    assert.equal(screens.size,4);
    const download=async (id,filename=/^R16-31-NW-/)=>{
      const [job]=await Promise.all([page.waitForEvent("download"),page.click("#"+id)]);
      assert.match(job.suggestedFilename(),filename);
      return fs.readFileSync(await job.path());
    };
    // The original v2 and the regenerated panel tape carry the same turns.
    // Both must reach the same state before we compare their rendered bytes.
    load("extras/panel-bank/tour.whs");
    assert.equal(await page.evaluate(()=>game.digest()),api.digest());
    const large=await download("pbm");
    assert.equal(large.subarray(0,11).toString(),"P4\n800 480\n");
    assert.equal(large.length,48011);
    assert.deepEqual(large.subarray(11),raster(api.section_frame(511,3),48000));
    await page.selectOption("#size","small");
    const small=await download("pbm");
    assert.equal(small.subarray(0,11).toString(),"P4\n416 240\n");
    assert.deepEqual(small.subarray(11),raster(api.small_section_frame(511,3),12480));
    const png=await download("png");
    assert.deepEqual([png.readUInt32BE(16),png.readUInt32BE(20)],[416,240]);
    await page.fill("#find","Warm Wall");
    assert.equal(await page.locator("#entry option").count(),4);
    await page.click("#prev");
    assert.equal(await page.inputValue("#pos"),"3");
    await page.fill("#find","no-such-room");
    assert(await page.isHidden("#cutPanel")&&await page.isDisabled("#pbm"));
    for(const key of ["256","512","art"]){
      await page.selectOption("#edition",key);
      assert(await page.isHidden("#cutPanel"));
      assert.equal(await page.isHidden("#export"),key==="art");
      assert.equal(await page.isDisabled("#export"),key==="art");
    }
    await page.selectOption("#edition","cutaways");
    assert.equal(await page.inputValue("#pos"),"0");
    // Replay the real survey independently of the copy inside the Press.
    load("build/The-Watershed.whs");
    assert.equal(api.readout(230,0),1);
    const signature=api.digest();
    await page.selectOption("#edition","watershed");
    assert.equal(await page.locator("#entry option").count(),8192);
    assert.equal(await page.getAttribute("#pos","max"),"8191");
    assert(await page.isHidden("#exportPanel")&&await page.isDisabled("#export")&&await page.isDisabled("#index"));
    assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
    assert(await page.evaluate(()=>{
      const n=tapes["The-Watershed.whs"].getUint32(4,true);
      return game.readout(230,0)===1&&game.readout(4,0)===n&&records.length===8192&&
             new Set(records.map(r=>r.code)).size===2048&&
             records.every((r,i)=>r.id===Math.floor(i/4)&&r.view===i%4&&r.turn===n);
    }));
    await page.fill("#find","Chalk Line");
    assert.equal(await page.inputValue("#pos"),"64");
    await page.fill("#find","Copper Night Bath NW");
    assert.equal(await page.inputValue("#pos"),"8191");
    assert.equal(await page.locator("#entry option").count(),1);
    assert.equal(api.readout(30,2047),0);
    assert.match(await page.textContent("#reading"),/Level −3/);
    assert.match(await page.textContent("#position"),/8,192 \/ 8,192/);
    // Cover every tier, including a location the journal never visited.
    for(const [id,code,view] of [[0,"B5-02",0],[512,"N01-01",1],[544,"N01-33",2],[2047,"N16-96",3]]){
      await page.fill("#find",code);
      assert.equal(await page.locator("#entry option").count(),4);
      await page.click('#cutPanel [data-angle="'+view+'"]');
      assert.equal(await page.inputValue("#pos"),String(4*id+view));
      assert((await page.textContent("#reading")).includes("Water "+api.readout(241,id)+" mm"));
      const bearing=["NE","SE","SW","NW"][view],stem="^"+code+"-"+bearing+"-";
      await page.selectOption("#size","full");
      const big=await download("pbm",new RegExp(stem+"800x480-watershed[.]pbm$"));
      const addr=api.view_place(id,view);assert(addr);
      assert.equal(big.subarray(0,11).toString(),"P4\n800 480\n");
      assert.deepEqual(big.subarray(11),Buffer.from(memory.subarray(addr,addr+48000)));
      await page.selectOption("#size","small");
      const mini=await download("pbm",new RegExp(stem+"416x240-watershed[.]pbm$"));
      assert.equal(mini.subarray(0,11).toString(),"P4\n416 240\n");
      assert.deepEqual(mini.subarray(11),raster(api.small_place(id,view),12480));
    }
    const night=await download("png",/^N16-96-NW-416x240-watershed[.]png$/);
    assert.deepEqual([night.readUInt32BE(16),night.readUInt32BE(20)],[416,240]);
    assert.equal(await page.evaluate(()=>game.digest()),signature);
    await page.fill("#find","no-such-survey");
    assert(await page.isHidden("#reading")&&await page.isHidden("#cutPanel")&&await page.isDisabled("#png"));
    await page.selectOption("#edition","cutaways");
    assert.equal(await page.locator("#entry option").count(),2048);
    assert(await page.isHidden("#reading"));
    assert.equal(await page.evaluate(()=>game.readout(230,0)),0);
    assert.deepEqual(errors,[]);
    console.log("Watershed OK · 2,048 addresses × 4 bearings, all tiers, full reference bytes, independent compact replay and journal isolation");
    console.log("Cutaways OK · 512 surveyed rooms × 4 bearings, search, mobile, PNG, PBM, independent compact replay and edition switching");
  }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
