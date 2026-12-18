/* Deterministic wall clock tests for the single-file edition. The clock stub
 * exists only in this test. Test different documents in the same profile. */
const {chromium}=require("playwright");
const fs=require("node:fs"),path=require("node:path"),assert=require("node:assert/strict");
const {pathToFileURL}=require("node:url");
const url=pathToFileURL(path.resolve("The-Watching-Hole.html")).href;
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 try {
  fs.mkdirSync("build",{recursive:true});
  const ctx=await browser.newContext({viewport:{width:1366,height:920},offline:true,acceptDownloads:true});
  const errors=[];
  let now=1797500000000,page;
  async function open(min=0){
    if(page)await page.close();
    now+=min*60000;
    page=await ctx.newPage();
    page.setDefaultTimeout(5000);
    page.on("pageerror",e=>errors.push(e.message));
    await page.addInitScript(t=>{window.fakeTime=t;Date.now=()=>window.fakeTime},now);
    await page.goto(url);await ready();
  }
  const ready=()=>page.waitForFunction(()=>typeof api!=="undefined"&&!!api&&document.querySelector("#choices button"));
  const check=(k,i)=>page.evaluate(([k,i])=>read(k,i),[k,i]);
  const hit=s=>page.locator(s).first().click();
  const btn=s=>page.getByRole("button",{name:s,exact:true}).click();
  const tab=name=>hit('[data-tab="'+name+'"]');
  async function photo(name){
    await page.evaluate(()=>document.fonts.ready);
    assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
    await page.screenshot({path:"build/"+name+".png",fullPage:true});
  }
  const restart=async()=>{await hit("#files");await btn("New playthrough");await btn("Continue")};
  await open();
  await tab("bell");
  await photo("bell-kit");
  await btn("Leave for 8 hours");assert.equal(await check(13),5);
  assert.equal(await check(5),1);
  assert.match(await page.locator(".itinerary").innerText(),/Listening Door/);
  await photo("bell");
  await page.locator("button.step").filter({hasText:"Cup inverted"}).click();
  assert.equal(await page.evaluate(()=>activeMode),13);
  await hit("#nextView");assert.equal(await page.evaluate(()=>activeMode),14);
  await page.keyboard.press("3");assert.equal(await check(5),1);
  await btn("Back to the present");assert.equal(await check(5),1);
  await page.setViewportSize({width:390,height:844});await photo("bell-mobile");
  await btn("Listen");await btn("Knock three times");
  assert.equal(await check(15),1);
  await btn("+ 2h");
  assert.equal(await check(30,2),1);
  await photo("outing");
  await btn("View history");
  await btn("Earlier");await btn("Earlier");
  assert.equal(await check(15),0);assert.equal(await check(4),1);
  await btn("Live");assert.equal(await check(15),1);
  await restart();
  // Close at 20:12 game time. Reopen with a host clock eight hours later.
  await open(480);
  assert.equal(await check(14),480);assert.equal(await check(5),1);assert.equal(await check(13),5);
  assert.equal(await page.locator("#title").innerText().then(s=>s.toUpperCase()),"THREE RINGS");
  await page.reload();await ready();
  assert.equal(await check(5),1);
  await tab("bell");await btn("Knock three times");
  await open(119);assert.equal(await check(30,2),0);
  await open(1);assert.equal(await check(30,2),1);
  await page.getByLabel("Count real time away").uncheck();
  await open(1440);assert.equal(await check(14),600);
  await tab("bell");await page.getByLabel("Count real time away").check();
  await open(-120);assert.equal(await check(14),600);
  await open(60*24*61);assert.equal(await check(14),600+44640);
  assert.match(await page.locator("#choices").innerText(),/31 days recorded/);
  // The clock is paused for the player's decision, even over a long absence.
  await restart();await btn("Rest to 02:14");await open(480);
  assert.equal(await check(14),0);assert.equal(await check(5),1);
  await btn("Cover the glass");
  await tab("past");await btn("Earlier");
  // A hidden tab and pageshow can both fire on the same return.
  await page.evaluate(()=>{
    window.dispatchEvent(new Event("pagehide"));
    window.fakeTime+=60*60000;
    window.dispatchEvent(new Event("pageshow"));
    window.dispatchEvent(new Event("pageshow"));
  });now+=3600000;
  assert.equal(await check(4),1);assert.equal(await check(5),3);
  await btn("Live");assert.equal(await check(13),2);assert.equal(await check(14),60);
  await open(0.5);assert.equal(await check(14),60);
  await open(0.5);assert.equal(await check(14),61);
  await hit("#files");
  const dl=page.waitForEvent("download");await btn("Export save");
  const file=fs.readFileSync(await (await dl).path());assert.equal(file[3],4);
  await hit("#dismiss");
  // Upgrade a v2 slot at the same origin. Retain the archived v2 data.
  const old=fs.readFileSync("extras/panel-bank/After-the-shutter.whs").toString("base64");
  await page.evaluate(s=>{localStorage.setItem("wh.tape.v2.0",s);localStorage.removeItem(storageKey)},old);
  await open();assert.equal(await check(5),134);assert.equal(await check(14),0);
  assert.equal(await page.evaluate(()=>localStorage.getItem("wh.tape.v2.0")),old);
  await open(15);assert.equal(await check(13),1);
  assert.deepEqual(errors,[]);
  console.log("Clock passed. Bell, map, recall, offline return, duplicate wake, pause, rollback, 31-day cap, protected choice, export and v2 upgrade.");
 } finally {await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
