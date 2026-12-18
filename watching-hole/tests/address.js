/* Navigate on screen. The pocket and map are read from the same selected
 * turn. Ensure both decisions, the clue, and the epilogue survive a reload. */
const {chromium}=require("playwright"),assert=require("node:assert/strict"),fs=require("node:fs");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 try{
  for(const copy of [true,false]){
   const width=copy?1340:390;
   const errors=[],page=await browser.newPage({offline:true,acceptDownloads:true,viewport:{width,height:860}});
   page.on("pageerror",e=>{errors.push(e.message);console.error(e)});
   page.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
   page.setDefaultTimeout(6500);
   await page.goto(url);
   const ready=async()=>page.waitForFunction(()=>document.querySelector("#choices button"));
   const hit=s=>page.locator(s).first().click();
   const act=id=>hit('[data-cmd="'+id+'"]');
   const click=name=>page.getByRole("button",{name,exact:true}).click();
   const tab=t=>hit('[data-tab="'+t+'"]');
   const read=k=>page.evaluate(k=>read(k),k);
   const shot=async name=>{
     await page.evaluate(()=>document.fonts.ready);
     await page.mouse.move(0,0);
     assert(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
     await page.screenshot({path:"build/address-"+width+"-"+name+".png",fullPage:true});
   };
   await ready();
   await hit("#files");await click("Start The Second Address");await click("Continue");
   assert.equal(await read(57),1);await shot("start");
   const entryCount=await page.evaluate(()=>wordAccess().count);
   assert.deepEqual(await page.evaluate(()=>[...wordAccess().ids].filter(x=>x[0]==="a")),["a00"]);
   for(const n of [584,585,586])await act(n);
   await shot("hub");
   await tab("map");assert.equal(await page.evaluate(()=>activeMode),8);
   await click("Map of Aethelgard");assert.equal(await page.evaluate(()=>activeMode),1);
   await click("See the four bridges");await shot("map");
   const route=copy?[3,1,4,2]:[1,2,4,3];
   for(const i of route){
     await act(586+i);assert.equal(await read(58),i);
     await act(591);await act(591+i);
     assert.equal(await read(60),0);
     await act(597);
   }
   assert.equal(await read(59),15);
   assert.equal(await page.evaluate(()=>wordAccess().count),entryCount+8);
   assert(!await page.evaluate(()=>wordAccess().ids.has("a05")));
   await tab("coat");await shot("coat");await tab("scene");
   await page.reload();await ready();assert.equal(await read(61),+route.join(""));
   for(const n of [1,2,3,4]){
     await act(586+n);await act([0,595,594,592,593][n]);
     await act(596);
     const before=await read(4);
     if(n===3){
       await shot("blossoms");await click("Compare with first crossing");
       await hit("#popup input");await shot("compare");await hit("#dismiss");
       assert.equal(await read(4),before);
     }
     await act(597);
   }
   assert.equal(await read(57),5);
   const marks=(await page.locator(".crossings b").allTextContents()).map(Number);
   assert.deepEqual(marks,route);
   await act(597+marks[0]);assert.equal(await read(62),0);
   let i=0;
   for(const n of marks.reverse()){
     if(copy)await page.keyboard.press(String(n));else await act(597+n);
     if(++i===2){
       await shot("clock");
       await page.reload();await ready();assert.equal(await read(62),2);
       await tab("past");await click("Earlier");assert.equal(await read(62),1);
       await click("See this map");assert.equal(await page.evaluate(()=>activeMode),8);
       await click("Live");assert.equal(await read(62),2);
     }
   }
   assert.equal(await read(57),6);await act(602);await shot("window");
   assert.equal(await page.evaluate(()=>wordAccess().count),entryCount+10);
   await hit("#words");
   const reader=page.frameLocator("#popup iframe");
   await reader.locator("#detail h2").waitFor();
   assert.equal(await reader.locator("#detail h2").innerText().then(t=>t.toLowerCase()),"twin");
   await hit("#dismiss");
   await act(copy?604:603);await act(605);
   assert.equal(await read(57),copy?11:10);
   const target=await read(65);await hit('[data-walk="'+target+'"]');
   assert.equal(await read(0),target);await act(606);assert.equal(await read(66),1);
   await hit('[data-walk="0"]');await act(607);
   assert.equal(await read(57),copy?13:12);await shot("last");
   await hit("#files");const d=page.waitForEvent("download");await click("Export save");
   const data=fs.readFileSync(await (await d).path());assert.equal(data[3],6);
   await hit("#dismiss");await page.reload();await ready();
   assert.equal(await read(57),copy?13:12);assert.equal(await read(66),1);
   await act(513);await act(512);assert.equal(await read(63),copy?184:183);
   assert.deepEqual(errors,[]);await page.close();
   console.log("The Second Address passed on screen",width,"· UI, map, fit, comparison, chimes, history, v6 and return letter");
  }
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
