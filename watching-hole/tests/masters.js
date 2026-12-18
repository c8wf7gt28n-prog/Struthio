
'use strict';
const fs=require('fs'),path=require('path'),assert=require('assert/strict');
const {chromium}=require('playwright'),{pathToFileURL}=require('url');
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 try{
  const errors=[];
  const page=await browser.newPage({offline:true,acceptDownloads:true,viewport:{width:390,height:844}});
  page.on('pageerror',e=>errors.push(String(e)));
  page.setDefaultTimeout(10000);
  await page.goto(pathToFileURL(path.resolve('build/Panel-Press.html')).href);
  await page.selectOption('#edition','art');
  assert.equal(await page.locator('#entry option').count(),345);
  assert.ok(await page.locator('#export').isHidden());
  assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
  const all=await page.evaluate(()=>{
    let mismatch=[];
    for(let i=0;i<records.length;i++){
      inspect(i);
      const buff=render(records[i],"full");
      const src=ram.subarray(game.plates_buf()+i*48000,game.plates_buf()+(i+1)*48000);
      if(!buff.every((b,j)=>b===src[j]))mismatch.push(i);
      const sm=render(records[i],"small");
      if(!sm.some(x=>x!==0&&x!==255))mismatch.push(i);
    }
    return mismatch;
  });
  assert.deepEqual(all,[]);
  await page.fill('#find','clapper');
  assert.equal(await page.inputValue('#pos'),'18');
  const download=async id=>{
    const [job]=await Promise.all([page.waitForEvent('download'),page.click('#'+id)]);
    return fs.readFileSync(await job.path());
  };
  const ink=fs.readFileSync('assets/ink.pak');
  assert.deepEqual((await download('pbm')).subarray(11),ink.subarray(18*48000,19*48000));
  await page.selectOption('#size','small');const png=await download('png');
  assert.deepEqual([png.readUInt32BE(16),png.readUInt32BE(20)],[416,240]);
  await page.selectOption('#edition','512');assert.ok(await page.locator('#export').isVisible());
  await page.selectOption('#edition','art');await page.fill('#find','P103');
  await page.selectOption('#size','full');
  await page.screenshot({path:'build/press-originals.png',fullPage:true});
  assert.deepEqual(errors,[]);
  console.log('345 original plates identical to source in Chromium. Both sizes, 390px, search, edition switch, PBM bytes and PNG dimensions passed.');
 }finally{await browser.close()}
})().catch(err=>{console.error(err);process.exitCode=1});
