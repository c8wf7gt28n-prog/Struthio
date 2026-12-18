/* Two tabs of one profile can save within the same few milliseconds, each before it hears of
 * the other. Whatever order the writes land in, no turn is lost, and the player is asked only
 * when both stories moved on. A tab can hold its view of storage and its storage events, as if
 * the other tab's writes had not reached it yet, which plays each crossing out the same way on
 * every run. A last section races real writes between the two pages. */
const {chromium}=require("playwright");
const path=require("node:path"),assert=require("node:assert/strict");
const url=require("node:url").pathToFileURL(path.resolve("The-Watching-Hole.html")).href;
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 try{
  const errors=[];
  const ctx=await browser.newContext({viewport:{width:1340,height:900},offline:true});
  await ctx.addInitScript(()=>{
    // One fixed host clock, and no 30-second heartbeat: every write here is one the test asked for.
    window.fakeTime=1797500000000;Date.now=()=>window.fakeTime;
    const every=window.setInterval;window.setInterval=(fn,ms,...a)=>ms===30000?-1:every(fn,ms,...a);
    const key="wh.tape.v17.0",get=Storage.prototype.getItem,set=Storage.prototype.setItem;
    let holding=false,view=null,held=0;
    window.rawSave=()=>get.call(localStorage,key);
    window.hold=()=>{holding=true;view=get.call(localStorage,key);held=0};
    // Let the held writes arrive, or drop the events as a page asleep in the back-forward cache would.
    window.release=(missed=false)=>{
      const n=held;holding=false;view=null;held=0;
      if(n&&!missed)window.dispatchEvent(new StorageEvent("storage",{key}));
    };
    Storage.prototype.getItem=function(k){return holding&&k===key?view:get.call(this,k)};
    Storage.prototype.setItem=function(k,v){if(holding&&k===key)view=v;return set.call(this,k,v)};
    window.addEventListener("storage",e=>{if(holding){e.stopImmediatePropagation();held++}},true);
  });
  async function open(){
    const p=await ctx.newPage();p.setDefaultTimeout(15000);
    p.on("pageerror",e=>errors.push(e.message));
    await p.goto(url);
    await p.waitForFunction(()=>typeof api!=="undefined"&&!!api&&document.querySelector("#choices button"));
    return p;
  }
  const a=await open(),b=await open(),both=[a,b];
  const settle=async()=>{for(let i=0;i<3;i++)for(const x of both)await x.evaluate(()=>new Promise(f=>setTimeout(f,40)))};
  // A turn: the nth command the scene offers, so two tabs can take different turns from one place.
  const move=(x,nth=0)=>x.evaluate(n=>{
    const c=[...document.querySelectorAll("#choices [data-cmd]")].map(b=>+b.dataset.cmd).filter(c=>yes(c))[n];
    go(c);return c;
  },nth);
  const beat=x=>x.evaluate(()=>store());
  const state=x=>x.evaluate(()=>({turns:read(5),conflict,digest:api.digest(),
    saved:(t=>t.charCodeAt(4)|t.charCodeAt(5)<<8)(atob(JSON.parse(rawSave()).tape)),synced:rawSave()===model}));
  // Both tabs on one story, saved, nobody in conflict.
  async function agreed(label,turns){
    await settle();
    const [s,t]=[await state(a),await state(b)];
    assert.equal(s.conflict,false,label+": A asks");assert.equal(t.conflict,false,label+": B asks");
    if(turns!==undefined)assert.equal(s.turns,turns,label+": A's turns");
    assert.equal(s.turns,t.turns,label+": the tabs' turns");assert.equal(s.digest,t.digest,label+": the tabs' stories");
    assert.equal(s.saved,s.turns,label+": the saved turns");
    assert.ok(s.synced&&t.synced,label+": both tabs hold the saved record");
    return s.turns;
  }
  await a.bringToFront();
  let n=await agreed("Opening");

  // A takes a turn. B, not yet told, saves its clock over it. A writes its story back and B follows.
  await b.evaluate(()=>hold());
  await move(a);
  await beat(b);
  await settle();
  await b.evaluate(()=>release());
  n=await agreed("A's turn under B's clock",n+1);

  // B saves its clock. A, not yet told, takes a turn over it. B follows.
  await a.evaluate(()=>hold());
  await beat(b);
  await move(a);
  await settle();
  await a.evaluate(()=>release());
  n=await agreed("B's clock under A's turn",n+1);

  // Both take different turns at once: only the tab that was written over asks, and opening the
  // saved story there really opens it, though the tab's own turn never reached storage.
  await a.evaluate(()=>hold());
  await move(b,1);
  await move(a,0);
  await settle();
  await a.evaluate(()=>release());await settle();
  assert.equal(await a.evaluate(()=>conflict),false,"The tab whose turn was saved goes on");
  assert.equal(await b.evaluate(()=>conflict),true,"The tab written over asks");
  await b.locator("#conflictNote").waitFor();
  await b.getByRole("button",{name:"Open the saved story",exact:true}).click();
  n=await agreed("Open the saved story",n+1);
  // The same crossing, and this time the tab written over keeps its own story. The other follows.
  await a.evaluate(()=>hold());
  await move(b,1);
  await move(a,0);
  await settle();
  await a.evaluate(()=>release());await settle();
  const mine=await b.evaluate(()=>api.digest());
  await b.getByRole("button",{name:"Keep this tab’s story",exact:true}).click();
  await b.getByRole("button",{name:"Replace the saved story",exact:true}).click();
  n=await agreed("Keep this tab’s story",n+1);
  assert.equal(await a.evaluate(()=>api.digest()),mine,"A follows the kept story");

  // Both tabs take the same turn at once. The stories match, so there is nothing to choose.
  await a.evaluate(()=>hold());
  await move(b,0);await move(a,0);
  await settle();await a.evaluate(()=>release());
  n=await agreed("The same turn twice",n+1);

  // A starts a new playthrough while B, not yet told, saves its clock over it. The new playthrough stands.
  await b.evaluate(()=>hold());
  await a.click("#files");
  await a.getByRole("button",{name:"New playthrough",exact:true}).click();
  await a.getByRole("button",{name:"Continue",exact:true}).click();
  await beat(b);
  await settle();await b.evaluate(()=>release());
  n=await agreed("A new playthrough under B's clock",0);
  // B saves its clock while A, not yet told, starts again. That stands too.
  await move(a);n=await agreed("One turn in",1);
  await a.evaluate(()=>hold());
  await beat(b);
  await a.click("#files");
  await a.getByRole("button",{name:"New playthrough",exact:true}).click();
  await a.getByRole("button",{name:"Continue",exact:true}).click();
  await settle();await a.evaluate(()=>release());
  n=await agreed("B's clock under a new playthrough",0);

  // B sleeps through twenty of A's turns and misses every event, so the two share no recent save.
  // A story that carries on everything B holds is followed.
  await b.evaluate(()=>hold());
  for(let i=0;i<20;i++)await move(a,i%2);
  await b.evaluate(()=>release(true));
  assert.equal(await b.evaluate(()=>read(5)),n,"B missed the turns");
  await beat(b);
  n=await agreed("Twenty turns missed",n+20);
  // When the sleeper then takes a turn of its own over them, the tab with twenty turns asks.
  await b.evaluate(()=>hold());
  const ahead=await a.evaluate(()=>{for(let i=0;i<20;i++){const c=[...document.querySelectorAll("#choices [data-cmd]")].map(b=>+b.dataset.cmd).filter(c=>yes(c))[i%2];go(c)}return read(5)});
  await move(b,1);
  await settle();
  assert.equal(await a.evaluate(()=>conflict),true,"Twenty turns are not given up quietly");
  assert.equal(await a.evaluate(()=>read(5)),ahead);
  await a.getByRole("button",{name:"Keep this tab’s story",exact:true}).click();
  await a.getByRole("button",{name:"Replace the saved story",exact:true}).click();
  await b.evaluate(()=>release());
  n=await agreed("Twenty turns kept",ahead);

  // A save written by 0.21.0 has no name. The same story is taken as it is, and the next save grows from it.
  await a.evaluate(()=>{
    const r=JSON.parse(rawSave());delete r.id;delete r.trail;r.at=Date.now()-1000;
    localStorage.setItem(storageKey,JSON.stringify(r));
    window.dispatchEvent(new StorageEvent("storage",{key:storageKey}));
  });
  await settle();
  assert.equal(await a.evaluate(()=>conflict),false);
  await move(a);
  n=await agreed("A save from 0.21.0",n+1);
  assert.match(await a.evaluate(()=>JSON.parse(rawSave()).trail[0][0]),/^0\./,"The unnamed save stands in the trail");

  // Real races: B's clock and A's turn reach storage within a few milliseconds of each other, in
  // either order. However they land, the turn survives and nobody is asked.
  for(const x of both)await x.evaluate(()=>{
    window.at=(t,fn)=>new Promise(done=>{
      const now=()=>performance.timeOrigin+performance.now();
      setTimeout(()=>{while(now()<t);fn();done()},Math.max(0,t-now()-15));
    });
  });
  for(let i=0;i<26;i++){
    const t=await a.evaluate(()=>performance.timeOrigin+performance.now())+120,d=(i%13)-6;
    await Promise.all([
      b.evaluate(t=>at(t,()=>store()),t),
      a.evaluate(([t,nth])=>at(t,()=>{const c=[...document.querySelectorAll("#choices [data-cmd]")].map(b=>+b.dataset.cmd).filter(c=>yes(c))[nth];go(c)}),[t+d,i%2]),
    ]);
    n=await agreed("Race "+i+" at "+d+" ms",n+1);
  }

  // A tab whose storage has failed asks at the other tab's next save. Opening the saved story shows it,
  // and the label still says this tab cannot save.
  await b.evaluate(()=>{keep=false});
  await move(a);await settle();
  assert.equal(await b.evaluate(()=>conflict),true,"A tab that cannot save asks");
  await b.getByRole("button",{name:"Open the saved story",exact:true}).click();
  assert.equal(await b.evaluate(()=>$("saveState").textContent),"Session only · Export to keep");
  assert.equal(await b.evaluate(()=>api.digest()),await a.evaluate(()=>api.digest()),"The saved story opens");
  assert.equal(await b.evaluate(()=>conflict),false);
  assert.deepEqual(errors,[]);
  console.log("Tabs passed. Crossing saves in either order, both turns at once, the same turn twice, new playthroughs, missed events, a 0.21.0 save, 26 real races and a tab that cannot save.");
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
