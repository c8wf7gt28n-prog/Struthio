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
  const button=name=>page.getByRole('button',{name,exact:true}).click();
  const load=async name=>{await page.click('#files');await button(name);await button('Continue');await page.waitForSelector('#lifeThread')};
  const scrub=async n=>page.locator('#thTime').evaluate((el,n)=>{el.value=n;el.dispatchEvent(new Event('input'))},n);
  const hash=()=>page.evaluate(()=>api.digest());
  const leave=()=>page.keyboard.press('Escape');
  await open();await load('A month apart');assert.equal(await check(181),744);
  const h=await hash();
  await page.click('#lifeThread');
  for(const width of [1366,768,390,320]){
    await page.setViewportSize({width,height:930});await page.evaluate(()=>document.fonts.ready);
    assert(await page.evaluate(()=>popup.scrollWidth<=popup.clientWidth),'Overflow at '+width);
    if(width===1366)await page.screenshot({path:'build/Her-Map.png'});
    await scrub(0);assert.equal(await page.locator('#thPlace option').count(),1);
    await scrub(743);assert.equal(await page.locator('#thPlace option').count(),110);
  }
  await page.setViewportSize({width:1280,height:910});await scrub(27);
  await button('See step 28 in Footsteps');
  assert.equal(await page.inputValue('#fpTime'),'27');await leave();assert.equal(await hash(),h);
  await page.click('#album');const downloading=page.waitForEvent('download',{timeout:30000});
  await page.click('#albumExport');const book=fs.readFileSync(await (await downloading).path(),'utf8');
  assert(book.includes('A Life of Her Own'));await leave();assert.equal(await hash(),h);
  await load('A Life of Her Own');assert.equal(await check(181),24);
  assert.equal(await page.locator('#lifeMusic').count(),0);
  await open(480);assert.equal(await check(181),32);await page.waitForSelector('#lifeMusic');const after=await hash();
  await open();assert.equal(await hash(),after);assert.equal(await check(181),32);
  await button('Leave for 8 hours');assert.equal(await check(181),40);assert.deepEqual(errors,[]);
  console.log('Life: both starts, offline 8h return once, 744-step map at four widths, episode 28, album export and progress preserved.');
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
