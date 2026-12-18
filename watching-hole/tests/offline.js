/* Optional desktop and phone viewport checks for the self-contained file.
 * Run with Playwright and Chromium installed. Everything after launch is offline. */
const { chromium } = require("playwright");
const path = require("node:path");
const { pathToFileURL } = require("node:url");
const fs = require("node:fs");
const assert = require("node:assert/strict");

(async function test() {
  fs.mkdirSync("build", {recursive:true});
  const browser = await chromium.launch({executablePath: process.env.CHROMIUM || undefined});
  const warnings = [];
  try {
    const page = await browser.newPage({viewport:{width:1376,height:864},acceptDownloads:true});
    page.setDefaultTimeout(4200);
    page.on("pageerror", e => warnings.push(e.message));
    page.on("request", req => { if (/^https?:/.test(req.url())) warnings.push(req.url()); });
    await page.context().setOffline(true);
    const hit = sel => page.locator(sel).first().click();
    const btn = name => page.getByRole("button",{name,exact:true}).click();
    const section = s => hit('[data-tab="'+s+'"]');
    const get = k => page.evaluate(k=>read(k),k);
    const ready = ()=>page.waitForFunction(()=>typeof api!=="undefined"&&api&&document.querySelector("#choices button"));
    const snap = async name => {
      await page.evaluate(()=>document.fonts.ready);
      assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true,name+" overflows");
      await page.screenshot({path:"build/"+name+".png",fullPage:true});
    };
    const cmd = async n => {
      const turn = await get(5);
      await hit('[data-cmd="'+n+'"]');
      assert.equal(await get(5),turn+1,"command "+n);
    };
    await page.goto(pathToFileURL(path.resolve("The-Watching-Hole.html")).href);
    await ready();
    assert.equal(await get(5),0);
    assert.ok(await page.evaluate(()=>{const ids=[...document.querySelectorAll("[id]")].map(el=>el.id);return ids.length===new Set(ids).size}));
    assert.match(await page.locator("#clock").textContent(),/20:12/);
    await snap("desktop");
    await page.setViewportSize({width:390,height:844});
    await snap("mobile");
    await hit("#help");await hit("#dismiss");
    await hit("#expand");await hit("#dialogbody img");await btn("Show 416 × 240");
    await page.waitForFunction(()=>document.querySelector("#dialogbody img").naturalWidth===416);
    const picture=page.waitForEvent("download");await btn("Save PNG");
    const png=fs.readFileSync(await (await picture).path());
    assert.equal(png.readUInt32BE(16),416);assert.equal(png.readUInt32BE(20),240);
    await hit("#dismiss");
    await hit("#audio"); await hit("#audio");
    await cmd(535);await snap("night");
    for(const n of [531,8,3,522,8,1])await cmd(n);
    await snap("puzzle");
    await cmd(526);await cmd(8);await cmd(0);
    assert.equal(await page.evaluate(()=>read(32,0)),80);
    await snap("flood");
    await page.setViewportSize({width:1200,height:820});
    for(const n of [531,2,4,10,529,9,531,15,531,11,5,531,12,531,13,531,6,531,14,7])await cmd(n);
    await snap("exit");
    await section("map");await snap("map");
    await section("coat");await snap("coat");
    await btn("Read transcript 09");await snap("record");
    await section("scene");
    for(const n of [537,542,14,6,5,11,15,0,532])await cmd(n);
    assert.ok((await get(2))&2048);
    await cmd(534);await snap("home");await cmd(16);
    await cmd(543);await hit("#nextView");await hit("#prev");
    await snap("district");
    const n=await get(5),digest=()=>page.evaluate(()=>api.digest()),live=await digest();
    assert.equal(await get(0),16);
    await section("past");
    await page.getByLabel("Jump to a memory").selectOption("0");assert.equal(await get(4),0);
    await btn("Live");await section("past");
    await btn("Earlier");assert.equal(await get(4),n-1);
    await btn("Later");assert.equal(await get(4),n);
    await page.locator("input.scrub").evaluate(el=>{
      el.value=10;el.dispatchEvent(new Event("input"));el.dispatchEvent(new Event("change"));
    });
    assert.equal(await get(4),10);
    await btn("See this map");await snap("history");await btn("Live");
    assert.equal(await digest(),live);
    await page.reload();await ready();
    assert.equal(await digest(),live);
    await hit("#files");
    const downloading=page.waitForEvent("download");
    await btn("Export save");
    const save=await downloading;
    const buffer=fs.readFileSync(await save.path());
    assert.equal(buffer.length,n*2+16);
    await btn("New playthrough");await btn("Continue");
    assert.equal(await get(5),0);
    const load=async buf=>{
      await hit("#files");
      await page.locator("#upload").setInputFiles({name:"test.whs",mimeType:"application/octet-stream",buffer:buf});
      await btn("Continue");
    };
    await load(buffer);assert.equal(await digest(),live);
    buffer[12]^=1;
    // A damaged file is turned away before it asks to replace the run.
    await hit("#files");
    await page.locator("#upload").setInputFiles({name:"test.whs",mimeType:"application/octet-stream",buffer});
    await page.getByText("Save rejected",{exact:true}).waitFor();
    assert.equal(await page.getByRole("button",{name:"Continue",exact:true}).count(),0);
    assert.equal(await digest(),live);
    await hit("#dismiss");
    // A well-formed tape with an impossible history still replays and is refused.
    let v=-1;for(const b of buffer.subarray(0,-4)){v^=b;for(let k=0;k<8;k++)v=(v>>>1)^((v&1)?0xedb88320:0)}
    buffer.writeUInt32LE((~v)>>>0,buffer.length-4);
    await load(buffer);await page.getByText("Save rejected",{exact:true}).waitFor();
    assert.equal(await digest(),live);
    await hit("#dismiss");
    await section("map");await btn("All districts");await snap("survey");
    await page.getByRole("button",{name:/R02 Steam Court/}).click();
    assert.ok(await page.getByText("Route",{exact:true}).count());
    await btn("Cancel district route");
    // Follow whole calculated paths. Apply accepted commands in the page
    // instead of clicking hundreds of times. The UI must then load the tape.
    const steps = await page.evaluate(()=>{
      let steps=0;
      function apply(n) {
        if(++steps>3000 || !yes(n)||api.play(n)!==1)throw Error("Broken route at "+read(0)+" -> "+n);
      }
      while(read(11)<48 || read(0)!==0){
        const r=read(0),target=aim(),path=route(r,target);
        if(!path.length)throw Error("No route to "+target);
        for(const n of path.slice(1))apply(n);
        if(target!==0)apply(531);
      }
      store();select("scene");return steps;
    });
    await hit("#audio");await cmd(541);await snap("rain");
    await section("map");await btn("All districts");await snap("survey-end");
    await section("scene");await page.reload();await ready();
    assert.equal(await get(11),48);
    assert.equal(await get(5),n+steps+1);
    assert.ok((await get(2))&262144);
    console.log(steps+" additional route and collection actions. Roof scene saved and restored.");
    assert.equal(await page.locator("#error").isVisible(),false);
    assert.deepEqual(warnings,[]);
    console.log("Offline Chromium passed, "+n+" turns, phone and desktop, history, reload, export, reset, import and damaged save.");
  } finally {await browser.close();}
})().catch(err=>{console.error(err);process.exitCode=1});
