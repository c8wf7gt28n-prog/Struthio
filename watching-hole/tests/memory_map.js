/* The atlas should be harmless even during a replay. Mount it in a test
 * dialog so that navigation and turn changes stay independent. */
"use strict";
const {chromium}=require("playwright"),assert=require("node:assert/strict"),fs=require("node:fs");
const url=require("node:url").pathToFileURL(require("node:path").resolve("The-Watching-Hole.html")).href;
(async()=>{
 const b=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 try{
  const p=await b.newPage({offline:true,viewport:{width:1320,height:1020},acceptDownloads:true}),errors=[];
  p.on("pageerror",e=>errors.push(e.message));p.on("request",q=>{if(/^https?:/.test(q.url()))errors.push(q.url())});
  p.setDefaultTimeout(16000);await p.goto(url);await p.waitForSelector("#choices button");
  await p.evaluate(tape=>{
    if(!accept(unpack(tape))||api.play(880)!==1)throw Error("Cannot start the model");
    if(api.play(AWAY+1440)!==1)throw Error("Missing departure");
    if(api.play(AWAY+360)!==1)throw Error("Missing return");
    if(read(360)!==1)throw Error("Hidden atlas");
    modal("Memory");popup.style.width="min(1180px,96vw)";popup.style.padding="12px";
    ilMap(body,read(0));
  },fs.readFileSync("extras/panel-bank/Four-Nights.whs").toString("base64"));
  const state=()=>p.evaluate(()=>[read(4),read(5),api.digest(),read(389),[...saveBytes()]]),
    image=n=>p.locator("#im"+n).evaluate(el=>el.toDataURL()),
    click=n=>p.click("#im"+n),initial=await state();
  assert(initial[3]>0);
  for(const width of [320,390,540,768,900,1320]){
    await p.setViewportSize({width,height:1020});
    assert(await p.evaluate(()=>popup.scrollWidth<=popup.clientWidth+1&&$("imAtlas").scrollWidth<=$("imAtlas").clientWidth+1),"overflow "+width)
  }
  const measured=await image("Paper");await click("Now");assert.notEqual(measured,await image("Paper"));
  await click("Then");assert.equal(measured,await image("Paper"));
  const scenes=new Set();
  for(let i=0;i<4;i++){scenes.add(await image("Plate"));await click("Rotate")}
  assert(scenes.size>=2);
  const all=await p.evaluate(()=>{
    const selected=new Set(),links=new Set();
    function pick(key,index){const m=$("im"+key);m.value=index;m.onchange()}
    for(let d=0;d<16;d++){
      pick("District",d);
      for(let z=0;z<4;z++){
        pick("Deck",z);
        const site=+$("imSite").value;
        if(read(231,site)!==d||read(232,site)!==z||$("imSite").options.length!==32)throw Error("Wrong sheet");
        const actual=[...document.querySelectorAll(".imDoor")].map(b=>+b.dataset.to);
        if(actual.join()!==adj[site].join())throw Error("Wrong passage");
        for(const opt of $("imSite").options){
          const r=+opt.value;
          if(read(231,r)!==d||read(232,r)!==z)throw Error("Wrong address");
          selected.add(r);for(const t of adj[r])links.add(r*2048+t)
        }
      }
    }
    return [selected.size,links.size,adj.flat().length];
  });
  assert.equal(all[0],2048);assert.equal(all[1],all[2]);
  await click("Desk");assert(await p.evaluate(()=>+$("imSite").value===read(363)));
  if(await p.isEnabled("#imDelta")){
    await click("Delta");assert(await p.evaluate(()=>{
      const score=i=>read(380,i)<0?0:Math.abs(read(380,i)-read(387,i));
      return rooms.every(p=>score(p.id)<=score(+$("imSite").value))
    }))
  }
  await p.locator(".imTick").first().click();
  assert.match(await p.locator(".imByline").textContent(),/Stop/);
  await click("Later");if(await p.isEnabled("#imLive"))await click("Live");
  assert.deepEqual(await state(),initial);
  const [download]=await Promise.all([p.waitForEvent("download"),click("Print")]);
  const bytes=fs.readFileSync(await download.path());assert.equal(bytes.readUInt32BE(16),1536);assert.equal(bytes.readUInt32BE(20),1110);
  const history=await p.evaluate(turn=>{
    if(!api.recall(turn-1))throw Error("Rewind failed");
    ilMap(body,read(0));const before=[...document.querySelectorAll(".imTick")].every(n=>+n.dataset.step<read(281));
    if(!api.recall(read(361)-1))throw Error("Opening rewind failed");
    ilMap(body,read(0));const absent=!$("imAtlas");api.recall(turn);return [before,absent]
  },initial[0]);
  assert.deepEqual(history,[true,true]);assert.deepEqual(await state(),initial);
  assert.deepEqual(errors,[]);
  console.log("Memory map passed. 64 sheets, 2048 rooms,",all[1],"directed passages, stop history, no writes, both maps and PNG.");
 }finally{await b.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
