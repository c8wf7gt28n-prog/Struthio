"use strict";
// Run with node tests/backup.js after building the single-file player.
const {chromium}=require("playwright"),assert=require("node:assert/strict"),fs=require("node:fs");
const url=require("node:url").pathToFileURL(require("node:path").resolve(process.argv[2]||"The-Watching-Hole.html")).href;
function withCrc(body){
  const sum=Buffer.alloc(4);
  let crc=0xffffffff;
  for(const b of body){
    crc^=b;
    for(let i=0;i<8;i++)crc=(crc>>>1)^((crc&1)?0xedb88320:0);
  }
  sum.writeUInt32LE((~crc)>>>0);
  return Buffer.concat([body,sum]);
}
function wrap(tape,meta){
  const head=Buffer.from("WHB1....");head.writeUInt32LE(tape.length,4);
  return withCrc(Buffer.concat([head,tape,Buffer.from(JSON.stringify(meta))]));
}
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 try{
  const p=await browser.newPage({offline:true,acceptDownloads:true,viewport:{width:1360,height:900}}),errors=[];
  await p.addInitScript(()=>{window.fakeNow=1797500000000;Date.now=()=>window.fakeNow});
  p.on("pageerror",e=>errors.push(e.message));
  p.on("request",r=>{if(/^https?:/.test(r.url()))errors.push(r.url())});
  p.setDefaultTimeout(8000);
  const click=id=>p.click("#"+id),cancel=()=>p.keyboard.press("Escape");
  const btn=name=>p.getByRole("button",{name,exact:true}).click();
  const state=()=>p.evaluate(()=>({turn:read(4),tape:[...saveBytes()],realTime,carry,deepPost,notes:[...myLines]}));
  const disk=()=>p.evaluate(()=>localStorage.getItem(storageKey));
  const overflow=async width=>{
    await p.setViewportSize({width,height:860});
    assert(await p.evaluate(()=>popup.scrollWidth<=popup.clientWidth+1),"Overflow at "+width);
  };
  const put=async(buffer,ok=true)=>{
    await click("files");
    const [chooser]=await Promise.all([p.waitForEvent("filechooser"),click("archiveIn")]);
    await chooser.setFiles({name:"trip.whb",mimeType:"application/octet-stream",buffer});
    if(ok)await p.waitForSelector("#archivePreview");
    else await p.getByText("Run unchanged",{exact:true}).waitFor();
  };
  await p.goto(url);await p.waitForSelector("#choices button");
  await click("files");await btn("Three photographs");await btn("Continue");await p.waitForSelector("#ilBody");await cancel();
  await p.evaluate(()=>{
    realTime=false;carry=59876;deepPost=true;
    myLines.set(0,"<img src=x onerror=alert(1)>");myLines.set(read(5),"La porte · 雨");store();
  });
  const original=await state();
  assert.equal(original.tape[3],16);
  if(await p.evaluate(()=>storageKey==="wh.tape.v17.0")){
    // A returning player may still have the last edition's local record.
    const prior=await disk();
    await p.evaluate(record=>{
      localStorage.setItem("wh.tape.v16.0",record);
      localStorage.removeItem(storageKey);
      // Prevent this departing test page from repopulating the missing key.
      keep=false;
    },prior);
    await p.reload();await p.waitForSelector("#choices button");
    assert.deepEqual(await state(),original);
    assert.equal(await p.evaluate(()=>localStorage.getItem("wh.tape.v16.0")),prior);
    // The migrated record carries the same story and clock under a new name of its own.
    const story=v=>{const {id,trail,...rest}=JSON.parse(v);return rest};
    assert.deepEqual(story(await disk()),story(prior));
    assert.notEqual(JSON.parse(await disk()).id,JSON.parse(prior).id);
  }
  await p.evaluate(()=>{tab="past";seek(0)});
  const history=await state();
  assert.equal(history.turn,0);assert.deepEqual(history.tape,original.tape);
  await click("files");
  for(const w of [1360,320,390])await overflow(w);
  const [file]=await Promise.all([p.waitForEvent("download"),click("archiveOut")]);
  assert.match(file.suggestedFilename(),/^Watching-Hole-\d{4}-\d\d-\d\dT.*\.whb$/);
  const raw=fs.readFileSync(await file.path()),size=raw.readUInt32LE(4);
  const tape=raw.subarray(8,8+size),meta=JSON.parse(raw.subarray(8+size,-4).toString());
  assert.deepEqual([...tape],original.tape);assert.deepEqual(raw,wrap(tape,meta));
  const [whs]=await Promise.all([p.waitForEvent("download"),btn("Export save")]);
  assert.deepEqual(fs.readFileSync(await whs.path()),tape);
  await cancel();assert.deepEqual(await state(),history);
  await p.evaluate(()=>{
    api.new_game();resume();myLines.set(0,"A different night.");realTime=true;carry=12;deepPost=false;store();
    window.fakeNow+=86400000;
  });
  const fresh=await state(),onDisk=await disk();
  await put(raw);
  assert.match(await p.textContent("#archivePreview"),/2 margins/);
  assert(!await p.locator("#dialogbody img").count());
  for(const w of [390,320,1360])await overflow(w);
  await btn("Cancel");assert.deepEqual(await state(),fresh);assert.equal(await disk(),onDisk);
  const bad=Buffer.from(raw);bad[14]^=1;
  const damaged=Buffer.from(tape);damaged[8]^=1;
  const forged=Buffer.from(tape);forged.writeUInt16LE(0xffff,12);
  for(const bytes of [bad,Buffer.alloc(100001),raw.subarray(0,10),wrap(damaged,meta),
    wrap(withCrc(damaged.subarray(0,-4)),meta),wrap(withCrc(forged.subarray(0,-4)),meta),
    ...[{notes:Array.from({length:49},(_,i)=>[i,"many"])},{notes:[[original.turn+1,"future"]]},{notes:[[0,"a"],[0,"b"]]},{notes:[[0,"a ".repeat(15)]]},
      {notes:[[0,"a".repeat(141)]]},{notes:[[0,5]]},{deepPost:3},{carry:60000},{realTime:1},{extra:true}]
      .map(diff=>wrap(tape,{...meta,...diff}))]){
    await put(bytes,false);await cancel();assert.deepEqual(await state(),fresh);assert.equal(await disk(),onDisk);
  }
  await put(raw);
  await p.evaluate(()=>{window.write=Storage.prototype.setItem;Storage.prototype.setItem=()=>{throw Error("quota")}});
  await click("archiveConfirm");await p.getByText("Run unchanged",{exact:true}).waitFor();
  await p.evaluate(()=>{Storage.prototype.setItem=window.write});
  await cancel();assert.deepEqual(await state(),fresh);assert.equal(await disk(),onDisk);
  await put(raw);await click("archiveConfirm");
  assert.deepEqual(await state(),original);assert.equal(JSON.parse(await disk()).at,meta.saved+86400000);
  await p.evaluate(()=>{tab="past";seek(0)});
  assert.equal(await p.locator(".marginButton").innerText(),"Your line · <img src=x onerror=alert(1)>");
  assert.equal(await p.locator(".marginButton img").count(),0);
  await click("files");await click("archiveUndo");await click("archiveConfirm");assert.deepEqual(await state(),fresh);
  await click("files");await click("archiveUndo");await click("archiveConfirm");assert.deepEqual(await state(),original);
  await p.reload();await p.waitForSelector("#choices button");assert.deepEqual(await state(),original);
  await click("files");assert.equal(await p.locator("#archiveUndo").count(),0);await cancel();
  if(await p.evaluate(()=>typeof api.year_step==="function")){
    // Start The Long Years from The Other Chair and advance a week before archiving.
    assert(await p.evaluate(()=>accept(unpack(innerTapes[4]))&&api.play(890)===1&&api.play(894)===1));
    const years=await state();assert.equal(years.tape[3],17);
    await click("files");
    const [yearFile]=await Promise.all([p.waitForEvent("download"),click("archiveOut")]);
    await cancel();await p.evaluate(()=>{api.new_game();resume()});
    await put(fs.readFileSync(await yearFile.path()));await click("archiveConfirm");
    assert.deepEqual(await state(),years);assert.equal(await p.evaluate(()=>read(431)),28);
    // At the far end, restore the complete calendar and a full margin book.
    const full=await p.evaluate(()=>[...unpack(yearTapes[2])]);
    const notes=Array.from({length:48},(_,i)=>[i,"雨".repeat(140)]);
    await put(wrap(Buffer.from(full),{...meta,notes}));await click("archiveConfirm");
    const final=await state();assert.deepEqual(final.tape,full);assert.deepEqual(final.notes,notes);
    assert.deepEqual(await p.evaluate(()=>[read(431),read(432),read(433)]),[5844,1461,16]);
    await p.reload();await p.waitForSelector("#choices button");assert.deepEqual(await state(),final);
  }
  // A copied archive waits for restore. The sub-minute remainder counts on the next absence.
  const blank=Buffer.from(fresh.tape);
  await put(wrap(blank,{...meta,realTime:true,notes:[],carry:59999}));await click("archiveConfirm");
  assert.equal((await state()).turn,0);
  await p.evaluate(()=>{park();window.fakeNow++;wake()});
  const minute=await state();assert.equal(minute.turn,1);assert.equal(minute.carry,0);
  // Storage-disabled sessions show a warning and can still restore and export.
  const lastDisk=await disk();await p.evaluate(()=>{keep=false});
  await put(raw);assert.match(await p.textContent("#dialogbody"),/Session only/);
  await click("archiveConfirm");assert.equal(await disk(),lastDisk);
  assert.deepEqual(await state(),original);
  await p.evaluate(()=>{keep=true});
  await put(raw);
  await p.evaluate(()=>localStorage.setItem(storageKey,"other tab"));
  await click("archiveConfirm");await p.getByText("Run unchanged",{exact:true}).waitFor();
  assert.equal(await disk(),"other tab");assert.deepEqual(await state(),original);
  assert.deepEqual(errors,[]);
  console.log("WHB1 verified offline — present from history, margins, time, route, tape compatibility, damaged files, quota, recovery, reload, conflict, mobile and desktop");
 }finally{await browser.close()}
})().catch(e=>{console.error(e.stack.slice(0,1100));process.exitCode=1});
