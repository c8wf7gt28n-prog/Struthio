/* Play in Chromium using only the visible commands. The virtual clock lets
 * the same chair remain empty across two short offline returns. */
const {chromium}=require('playwright'),assert=require('node:assert/strict'),fs=require('node:fs');
const url=require('node:url').pathToFileURL(require('node:path').resolve('The-Watching-Hole.html')).href;
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 try{
 const errors=[];
 for(const silent of [false,true]){
 const page=await browser.newPage({offline:true,viewport:silent?{width:390,height:844}:{width:1340,height:900}});
 page.setDefaultTimeout(11000);page.on('pageerror',e=>errors.push(e.message));
 await page.addInitScript(()=>{window.fakeTime=1797500000000;Date.now=()=>window.fakeTime});
 await page.goto(url);await page.waitForFunction(()=>document.querySelector('#choices button'));
 const read=k=>page.evaluate(n=>read(n),k);
 const hit=s=>page.locator(s).first().click();
 const act=n=>hit('[data-cmd="'+n+'"]');
 const click=name=>page.getByRole('button',{name,exact:true}).click();
 const picture=async n=>{
   await page.evaluate(()=>document.fonts.ready);
   assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
   await page.screenshot({path:'build/six-'+(silent?'small':'large')+'-'+n+'.png',fullPage:true});
 };
 await hit('#files');await click('Start Six Minutes');await click('Continue');
 assert.equal(await read(51),1);await picture('chair');await act(571);
 if(silent){
    for(const n of [2,4])await page.evaluate(n=>{window.dispatchEvent(new Event("pagehide"));window.fakeTime+=n*60000;window.dispatchEvent(new Event("pageshow"))},n);
 }else await act(1030);
 assert.equal(await read(51),3);
 await act(572);assert.equal(await read(51),4);
 const holes=await page.locator('.rhythm div').allTextContents();
 const counts=holes.map(t=>t.length);
 assert.deepEqual([...counts].sort(),[1,2,3]);
 await act(573+counts[0]%3);assert.equal(await read(52),0);
 await picture('puzzle');
 for(const n of counts){if(silent)await act(572+n);else await page.keyboard.press(String(n))}
 assert.equal(await read(51),5);
 for(const cmd of [576,577,578,579])await act(cmd);
 await picture('choice');assert.equal(await read(51),9);
 if(silent)await act(1030);else await act(580);
 assert.equal(await read(55),silent?2:1);
 await act(581);await act(582);
 assert.equal(await read(51),12);await picture('tea');
 const before=await page.evaluate(()=>[read(4),api.digest(),document.querySelector('#screen').toDataURL()]);
 await click('See how the room changed');
 assert.equal(await page.locator('canvas.compare').count(),1);
 await page.locator('#popup input').press('Home');
 await page.locator('#popup input').press('End');
 await hit('#dismiss');assert.deepEqual(await page.evaluate(()=>[read(4),api.digest(),document.querySelector('#screen').toDataURL()]),before);
 await hit('[data-tab=past]');await click('Earlier');assert.equal(await read(51),11);
 await click('Compare with first visit');await hit('#dismiss');assert.equal(await read(51),11);
 await click('Live');assert.equal(await read(51),12);
 await hit('#files');const d=page.waitForEvent('download');await click('Export save');
 const data=fs.readFileSync(await (await d).path());assert.equal(data[3],5);
 await page.reload();await page.waitForFunction(()=>document.querySelector('#choices button'));
 assert.equal(await read(51),12);assert.equal(await read(55),silent?2:1);
 await act(513);if(await read(56)<105)await act(1039);
 const idle=new Set();
 for(let i=0;i<4;i++){idle.add(await read(56));await act(1384)}
 assert.equal(idle.size,4);
 await page.close();
 }
 assert.deepEqual(errors,[]);
 console.log('Six Minutes offline browser passed. Two outcomes, virtual clock, 390/1340, rhythm, history comparison, v5 save, four bench scenes.');
 }finally{await browser.close()}
})().catch(err=>{console.error(err);process.exitCode=1});
