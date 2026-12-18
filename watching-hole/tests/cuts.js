// A different key for each history. All three responses must be durable.
const {chromium}=require('playwright'),fs=require('node:fs'),assert=require('node:assert/strict');
const url=require('node:url').pathToFileURL(require('node:path').resolve('The-Watching-Hole.html')).href;
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 try{
 const p=await browser.newPage({offline:true,viewport:{width:1270,height:880}}),errors=[];
 p.setDefaultTimeout(11000);p.on('pageerror',e=>errors.push(e.message));
 const click=s=>p.click(s),button=s=>p.locator('#dialogbody').getByRole('button',{name:s,exact:true}).click(),r=k=>p.evaluate(k=>read(k),k);
 const start=async name=>{await click('#files');await button(name);await button('Continue')};
 const hide=()=>p.keyboard.press('Escape');
 const order=()=>p.evaluate(()=>{
   const letters=[];
   for(let j=0;j<read(181);j++)if(api.episode(j,78)&32)
     letters.push({d:api.episode(j,81),step:j,duration:j-api.episode(j,85)+1,wait:api.episode(j,101)});
   const first=letters.shift().d;
   const long=letters.sort((a,b)=>b.duration-a.duration||a.step-b.step).shift().d;
   const waits=letters.sort((a,b)=>b.wait-a.wait||a.step-b.step).shift().d;
   return [first,long,waits];
 });
 const tooth=i=>click('.dieOption[data-district="'+i+'"]');
 await p.goto(url);await p.waitForSelector('#choices button');
 await click('#audio');await start('The Tin Mouse');assert.equal(await r(181),72);assert.equal(await p.locator('#tinKey').count(),0);
 await click('#tinDesk summary');await p.selectOption('#tinRoute','778');await click('#tinAddress');assert.equal(await r(208),8);
 await start('A sky indoors');assert.equal(await r(181),744);
 const a=await order();assert.deepEqual(a,[8,14,5]);await click('#tinKey');
 for(const width of [1270,766,390,320]){
   await p.setViewportSize({width,height:880});await p.evaluate(()=>document.fonts.ready);
   assert(await p.evaluate(()=>popup.scrollWidth<=popup.clientWidth+1),'Overflow at '+width);
   if(width===1270)await p.screenshot({path:'build/lock-test.png'});
 }
 await tooth(2);assert.equal(await r(221),1);assert.equal(await r(220),0);
 await tooth(a[0]);await hide();await p.reload();await p.waitForSelector('#tinKey');assert.equal(await r(220),1);await click('#tinKey');
 await click('#dieSort2');await tooth(a[1]);await click('#dieSort3');await tooth(a[2]);assert.equal(await r(220),3);
 await button('Ask for a window');assert.equal(await r(222),2);await hide();
 await click('.lifeAway [data-cmd="11104"]');assert(await r(226)>0);
 await p.setViewportSize({width:1180,height:880});
 await click('#tinKey');await button('See her last visit');await p.waitForSelector('#fpTime');await hide();
 const results=await p.evaluate(()=>{
   const run=c=>{if(api.play(c)!==1)throw Error("Invalid "+c)},saved=()=>{const snap=saveBytes();if(!accept(snap))throw Error("Reload")};
   const out=[];
   for(const c of [1,2,3]){
     if(!accept(unpack(ferryTapes[1])))throw Error('load');
     [712,752,761].forEach(run);
     if(c===3){
       [758,1084].forEach(run);for(let j=740;j<=742;j++)if(yes(j))run(j);
       [743,745,746,747,751].forEach(run);
     }else if(c===1)run(764);
     run(45664);if(read(205)!==65535)throw Error("Sky incomplete");
     const tray=Array.from({length:16},(_,d)=>{let i=read(227,d);return {i,d,h:i-api.episode(i,85),w:api.episode(i,101)}});
     const order=[],pos=read(4);
     for(let k of ['i','h','w']){
       tray.sort((a,b)=>k==='i'?a.i-b.i:b[k]-a[k]||a.i-b.i);
       const d=tray.shift().d;order.push(d);run(786+d);
     }
     run(c===1?766:767);saved();if(read(222)!==c||yes(766)||yes(767))throw Error('wrong reply');
     run(11104);if(!read(226))throw Error('no visits');
     const digest=api.digest();
     api.recall(pos);if(read(222)||read(220)||read(223)!==-1)throw Error('future leaked');
     api.recall(pos+5);if(api.digest()!==digest)throw Error('changed history');
     out.push([order,c,read(226)]);
   }return out;
 });
 assert.notDeepEqual(results[0][0],results[1][0]);assert.deepEqual(errors,[]);
 console.log('Seventeenth light OK. Keys and outcomes',JSON.stringify(results));
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
