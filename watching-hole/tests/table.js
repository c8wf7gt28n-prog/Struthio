/* Traverse both playable starts entirely offline. Keep a half-set table,
 * revisit an earlier turn and ensure the portable book ends there. */
"use strict";
const {chromium}=require("playwright"),fs=require("node:fs"),assert=require("node:assert/strict");
const {pathToFileURL}=require("node:url"),url=pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 try{
  for(const pilot of [false,true]){
   const width=pilot?390:1340,p=await browser.newPage({acceptDownloads:true,offline:true,viewport:{width,height:880}});
   const errors=[];
   p.on("pageerror",e=>{errors.push(e.message);console.error(e.message)});
   p.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
   p.setDefaultTimeout(6500);
   const click=name=>p.getByRole("button",{name,exact:true}).first().click();
   const ready=()=>p.waitForFunction(()=>document.querySelector("#choices button"));
   const act=n=>p.locator('[data-cmd="'+n+'"]:enabled').first().click();
   const read=(k,id=0)=>p.evaluate(([k,id])=>read(k,id),[k,id]);
   const shot=async label=>{
     await p.evaluate(()=>document.fonts.ready);
     assert(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth));
     await p.screenshot({path:'build/table-'+width+'-'+label+'.png',fullPage:true});
   };
   const markers=()=>p.evaluate(()=>[read(4),read(5),api.digest(),read(3)]);
   const close=()=>p.locator("#dismiss").click();
   const album=async label=>{
     const before=await markers();
     await click("Our story");
     await p.waitForSelector(".albumLeaf img");
     assert.equal(+await p.locator(".albumLeaf").getAttribute("data-turn"),before[0]);
     await shot(label);await close();assert.deepEqual(await markers(),before);
   };
   await p.goto(url);await ready();await album("prologue");
   if(pilot)await click("Enable sound");
   await click("Saves");
   await click("Fourth Place · "+(pilot?"At the window":"After supper"));
   await click("Continue");assert.equal(await read(81),1);
   assert.equal(await read(85),273+Number(pilot));await shot("first");
   for(const n of [646,647,648])await act(n);
   const before=await read(4);
   const seats=await p.evaluate(()=>[0,1,2,3].map(j=>read(84,j)));
   const tap=async k=>{
     const node=p.locator('#screen');await node.scrollIntoViewIfNeeded();const rect=await node.boundingBox();
     await p.mouse.click(rect.x+rect.width*(k%2?612:188)/800,rect.y+rect.height*(k>=2?354:126)/480);
   };
   for(const i of [2,0,3,1]){
     const seat=seats.indexOf(i);
     if(pilot)await act(649+i);else await p.keyboard.press(String(i+1));
     assert.equal(await read(82),i+1);
     if(i===2){
       await tap(seat^1);assert.equal(await read(83),0);
       await p.reload();await ready();assert.equal(await read(82),3);
     }
     if(i===3)await shot("table");
     if(pilot)await tap(seat);else await p.keyboard.press(String(seat+1));
     assert.equal(await read(85),277+i);assert.equal(await read(81),5);
     const b=await markers();await p.locator("#tableCompare").click();
     await p.waitForSelector("canvas.compare");
     assert.equal(await p.locator("p.tableQuote").count(),2);
     if(i===0)await shot("comparison");
     await close();assert.deepEqual(await markers(),b);await act(648);
   }
   assert.equal(await read(83),15);await act(657);assert.equal(await read(85),281);
   await act(657);assert.equal(await read(85),282);await shot("palm");
   const glass=p.locator("#screen");await glass.scrollIntoViewIfNeeded();
   const box=await glass.boundingBox();await p.mouse.move(box.x+.778*box.width,box.y+.61*box.height);
   await p.mouse.down();
   if(pilot)await p.waitForFunction(()=>document.querySelector("#palmPulse").textContent.includes("Release"));
   await p.mouse.up();
   assert.equal(await read(81),pilot?9:8);assert.equal(await p.locator("#popup").isVisible(),false);
   if(pilot){
     await act(1025);assert.equal(await read(86),1);
     await p.evaluate(()=>{const now=Date.now();catchUp(now-60000,now);store(now);drawUI()});
     assert.equal(await read(86),2);await act(1025);assert.equal(await read(86),3);
   }
   await act(660);await act(661);assert.equal(await read(81),pilot?13:12);
   const after=await markers();
   await click("Write on your side");
   const writing=p.frameLocator('iframe'),line="I left a light on. <For our fourth guest.>";
   await writing.getByText("Edit line",{exact:true}).click();
   await writing.locator("textarea.editor").fill(line);
   await writing.getByText("Add to Our story",{exact:true}).click();
   assert((await writing.locator(".myInk").innerText()).includes(line));
   await shot("margin");await close();await p.reload();await ready();
   assert.deepEqual(await markers(),after);
   await click("Our story");assert.equal(await p.locator(".myMargin span").innerText(),line);
   const exportNote=p.waitForEvent("download");await p.locator("#albumExport").click();
   const bound=fs.readFileSync(await (await exportNote).path(),"utf8");
   assert(bound.includes("&lt;For our fourth guest.&gt;")&&!bound.includes("<script"));
   await close();await album("story");
   await click("History");await p.evaluate(n=>seek(n),before);
   assert.equal(await read(83),0);
   await click("Our story");
   const d=p.waitForEvent("download");await p.locator("#albumExport").click();
   const file=await(await d).path();
   const offline=await browser.newPage({offline:true,viewport:{width:320,height:680}});
   await offline.setContent(fs.readFileSync(file,"utf8"));
   const leaves=await offline.locator(".albumLeaf").count();
   assert(leaves>20);
   assert(await offline.evaluate(()=>[...document.images].every(im=>im.complete&&im.naturalWidth===800)&&document.documentElement.scrollWidth<=innerWidth));
   assert(!fs.readFileSync(file,"utf8").includes("A hole in the blanket, a hole in the wall"));
   assert.equal(await offline.locator(".myMargin").count(),0);
   await offline.close();
   await p.locator("#albumPrev").click();await p.locator("#albumRecall").click();
   assert(await read(4)<before);await click("Live");assert.deepEqual(await markers(),after);
   for(let i=1;i<=7;i++){await act(521);assert.equal(await read(87),i)}
   await p.reload();await ready();assert.equal(await read(87),7);
   await click("Saves");const a=p.waitForEvent("download");await click("Export save");
   const data=fs.readFileSync(await (await a).path());assert.equal(data[3],8);
   await close();
   if(!pilot){await act(644);assert.equal(await read(67),13)}
   else{await p.locator("#choices [data-walk]").first().click();assert.equal(await read(0),await read(78));await act(644);assert.equal(await read(67),14)}
   await click("Saves");await p.locator("#upload").setInputFiles({name:"Table.whs",mimeType:"application/octet-stream",buffer:data});
   await click("Continue");assert.equal(await read(87),7);assert.equal(await read(0),0);
   assert.equal(await p.evaluate(()=>myLines.size),0);
   const old=fs.readFileSync("extras/panel-bank/"+(pilot?"Pilot":"Supper")+".whs").toString("base64");
   await p.evaluate(tape=>{
     localStorage.setItem("wh.tape.v7.0",JSON.stringify({tape,at:Date.now(),realTime:false}));
     localStorage.removeItem(storageKey);parked=Date.now();
   },old);
   await p.reload();await ready();assert.equal(await read(81),0);await act(645);assert.equal(await read(81),1);
   assert.equal(await p.evaluate(()=>JSON.parse(localStorage.getItem("wh.tape.v7.0")).tape),old);
   await p.setViewportSize({width:320,height:740});await shot("small");
   if(!pilot){
     await click("Saves");await click("Fourth Place · The long way");await click("Continue");
     assert.equal(await read(5),10724);assert.equal(await read(40),16);assert.equal(await read(11),48);
     assert.equal(await read(15),1);assert.equal(await read(46),1);
     for(const c of [646,647,648,652])await act(c);
     await act(653+seats.indexOf(3));assert.equal(await read(81),5);
     await click("Then and now · Her lock");await p.waitForSelector("canvas.compare");
     assert((await p.locator(".tableQuote").first().innerText()).includes("key on a nail"));await close();
     await click("Our story");
     const list=await p.locator("#albumIndex").innerText();
     for(const name of ["A lock of her own","The answer", "One passenger left","The other end"]){
       assert(list.includes(name),name);
     }
     await close();await act(648);
   }
   assert.deepEqual(errors,[]);await p.close();
   console.log("Fourth Place offline",width,"px. Table, history, split time, book through turn",before,"("+leaves+" leaves), calls, ferry, v7 migration and v8 import passed.");
  }
 }finally{await browser.close()}
})().catch(err=>{console.error(err);process.exitCode=1});
