/* The shell's safeguards: dialogs and the keyboard, the word book's drafts,
 * away time held while the book is open, two tabs on one save, the save
 * loader, read-only History in the seventeenth light and the Night Rounds
 * plan list. Every page shares one profile, so one localStorage. */
const {chromium}=require("playwright");
const path=require("node:path"),assert=require("node:assert/strict");
const url=require("node:url").pathToFileURL(path.resolve("The-Watching-Hole.html")).href;
(async()=>{
 const browser=await chromium.launch({executablePath:process.env.CHROMIUM||undefined});
 try{
  const errors=[];
  const ctx=await browser.newContext({viewport:{width:1340,height:900},offline:true,acceptDownloads:true});
  // A host clock the test can move. Pages opened later share the same time.
  // No 30-second heartbeat either: each save here is one the test makes, so a slow runner can't
  // save an unsaved turn in the middle of a simulated race.
  await ctx.addInitScript(()=>{
    window.fakeTime=1797500000000;Date.now=()=>window.fakeTime;
    const every=window.setInterval;window.setInterval=(fn,ms,...a)=>ms===30000?-1:every(fn,ms,...a);
  });
  async function open(init){
    const p=await ctx.newPage();p.setDefaultTimeout(15000);
    p.on("pageerror",e=>errors.push(e.message));
    if(init)await p.addInitScript(init);
    await p.goto(url);
    await p.waitForFunction(()=>typeof api!=="undefined"&&!!api&&document.querySelector("#choices button"));
    return p;
  }
  const r=(p,k,i=0)=>p.evaluate(([k,i])=>read(k,i),[k,i]);
  const btn=(p,name)=>p.getByRole("button",{name,exact:true}).click();
  const sample=async(p,name)=>{await p.click("#files");await btn(p,name);await btn(p,"Continue");};
  const ink=p=>p.evaluate(()=>{
    const b=U.subarray(api.plates_buf(),api.plates_buf()+345*48000);let h=2166136261;
    for(let i=0;i<b.length;i+=7)h=Math.imul(h^b[i],16777619);
    return h>>>0;
  });

  // The art pack decodes the same with or without Uint8Array.fromBase64.
  const loop=await open(()=>{delete Uint8Array.fromBase64});
  assert.equal(await loop.evaluate(()=>typeof Uint8Array.fromBase64),"undefined");
  const inkLoop=await ink(loop);await loop.close();
  // The normal page counts its native decodes, so the comparison is known to cover both paths.
  const p=await open(()=>{
    const real=Uint8Array.fromBase64;
    if(real)Uint8Array.fromBase64=function(...a){window.nativeDecodes=(window.nativeDecodes||0)+1;return real.apply(this,a)};
  });
  if(await p.evaluate(()=>typeof Uint8Array.fromBase64)==="function"){
    assert.ok(await p.evaluate(()=>window.nativeDecodes>0),"The normal page decodes natively");
    assert.equal(await ink(p),inkLoop);
  }else console.log("This browser has no Uint8Array.fromBase64. Both pages decoded with the loop.");

  // A dialog opens on itself: Space scrolls a long reader and Escape closes it.
  await p.click("#help");
  assert.equal(await p.evaluate(()=>document.activeElement.id),"popup");
  assert.equal(await p.getByRole("dialog",{name:"At the glass"}).count(),1);
  await p.keyboard.press("Space");
  await p.waitForFunction(()=>popup.scrollTop>0);
  assert.equal(await p.evaluate(()=>popup.open),true,"Space must scroll the Guide, not close it");
  await p.keyboard.press("Escape");
  assert.equal(await p.evaluate(()=>popup.open),false);

  // The guide starts with the basics. Chapters wait, folded, in the order Kas meets them.
  await p.click("#help");
  const guide=await p.evaluate(()=>({
    heads:[...document.querySelectorAll("#dialogbody h3")].map(h=>h.textContent),
    first:document.querySelector("#dialogbody b").textContent,
    folded:[...document.querySelectorAll("#dialogbody details")].filter(d=>!d.open).length,
    chapters:[...document.querySelectorAll("#dialogbody details summary")].map(s=>s.textContent)}));
  assert.deepEqual(guide.heads,["Start here","Chapters","Reading her story","Keeping your story"]);
  assert.equal(guide.first,"Your first move");
  assert.equal(guide.folded,23);
  assert.deepEqual(guide.chapters.slice(0,3),["The Night Bell","Night Post","Six Minutes"]);
  assert.equal(guide.chapters[16],"The Long Years");
  await p.keyboard.press("Escape");

  // Saves puts this playthrough first, then each chapter's starts in story order, each described.
  await p.click("#files");
  const saves=await p.evaluate(()=>{
    const groups=[...document.querySelectorAll("#dialogbody .savegroup")],starts=[...document.querySelectorAll("#dialogbody .savegroup button")];
    return {groups:groups.length,starts:starts.length,first:starts[0].textContent,last:groups.at(-1).querySelector("button").textContent,
      described:starts.every(b=>(document.getElementById(b.getAttribute("aria-describedby"))?.textContent||"").length>8),
      exportFirst:document.querySelector("#dialogbody button").textContent};
  });
  assert.deepEqual(saves,{groups:14,starts:32,first:"Start at the Night Post",last:"The Long Years",described:true,exportFirst:"Export save"});
  await p.keyboard.press("Escape");

  // After an action the keyboard stays on the control that took it.
  await p.locator('[data-cmd="520"]').focus();await p.keyboard.press("Enter");
  assert.equal(await r(p,5),1);
  assert.equal(await p.evaluate(()=>document.activeElement.dataset.cmd),"520");
  // Holding the key down presses it once, not once per repeat.
  await p.keyboard.down("Enter");for(let i=0;i<6;i++)await p.keyboard.down("Enter");await p.keyboard.up("Enter");
  assert.equal(await r(p,5),2,"A held Enter must record one turn");
  // A passage leads elsewhere, so the keyboard lands on the new room's title.
  const exit=p.locator("#choices button.route:not([disabled])").first();
  await exit.focus();await p.keyboard.press("Enter");
  assert.equal(await r(p,5),3);
  assert.equal(await p.evaluate(()=>document.activeElement.id),"title");

  // A knock from the Bell page shows her answer there.
  await p.click('[data-tab="bell"]');
  await p.keyboard.press("2");
  assert.equal(await r(p,5),4);
  assert.ok(await p.evaluate(()=>$("copy").textContent===text(api.line()).replace(/(^|[\s(])'/g,"$1‘").replaceAll("'","’")));
  // A knock made in the Room leaves the Bell page its own note.
  await p.click('[data-tab="scene"]');await p.keyboard.press("1");
  assert.equal(await r(p,5),5);
  await p.click('[data-tab="bell"]');
  assert.ok(await p.evaluate(()=>$("copy").textContent!==text(api.line()).replace(/(^|[\s(])'/g,"$1‘").replaceAll("'","’")),
    "The Bell page answers only the knocks made on it");

  // Past 02:14 the rest button says it runs to the next night.
  await p.click('[data-tab="scene"]');
  await p.click('#choices button:has-text("Brass Landing"), #choices button:has-text("Warm Wall")');
  if(await r(p,0)!==0)await p.click('#choices [data-cmd="0"]');
  assert.equal(await r(p,0),0);
  await btn(p,"Rest to 02:14");await btn(p,"Cover the glass");
  assert.match(await p.locator('[data-cmd="535"]').innerText(),/^Rest to 02:14 · 23h/);

  // The word book keeps kept lines and drafts when it closes, by Escape or a return.
  await sample(p,"The Night Rounds");
  const turns=await r(p,5);
  await p.keyboard.press("w");
  const book=p.frameLocator("#dialogbody iframe");
  await book.locator('[data-mode="build"]').click();
  await book.getByRole("button",{name:"Keep line",exact:true}).click();
  await book.getByText("This session · 1").waitFor();
  await book.getByRole("button",{name:"Edit line",exact:true}).click();
  const editor=book.locator("textarea.editor");
  await editor.press("End");await editor.type(" by lamplight");
  await editor.press("Escape");
  assert.equal(await p.evaluate(()=>popup.open),true,"Escape in a draft must not close the book");
  assert.equal(await editor.evaluate(el=>document.activeElement===el),false);
  await book.locator("body").press("Escape");
  assert.equal(await p.evaluate(()=>popup.open),false);
  await p.keyboard.press("w");
  await book.locator('[data-mode="build"]').click();
  await book.getByText("This session · 1").waitFor();
  assert.match(await editor.inputValue(),/by lamplight$/);
  // Three hours hidden with the book open: the book stays, the time waits.
  const away=await p.evaluate(()=>yes(1024+180));
  await p.evaluate(()=>{window.dispatchEvent(new Event("pagehide"));window.fakeTime+=3*3600000;window.dispatchEvent(new Event("pageshow"))});
  assert.equal(await p.evaluate(()=>popup.open&&popup.classList.contains("reading")),true);
  assert.equal(await r(p,5),turns);
  assert.equal(await p.evaluate(()=>JSON.parse(localStorage.getItem(storageKey)).at),await p.evaluate(()=>Date.now()-3*3600000));
  await p.click("#dismiss");
  await p.waitForFunction(()=>!popup.open&&heldAway===0);
  assert.ok(away,"The sample must accept three hours away");
  assert.equal(await r(p,5),turns+1);
  assert.equal(await r(p,20,turns+1),1024+180);
  assert.equal(await p.evaluate(()=>heldAway),0);

  // History is read-only in the seventeenth light, even at the latest turn.
  await sample(p,"A sky indoors");
  assert.equal(await r(p,205),65535);
  await p.click('[data-tab="past"]');
  await p.evaluate(()=>openCuts());
  await p.locator("#dialogbody .dieOption").first().waitFor();
  assert.equal(await p.locator("#dialogbody .dieOption:not([disabled])").count(),0);
  await p.getByText("Return to Live to turn the key.").waitFor();
  const cut=await r(p,5);
  await p.evaluate(()=>{for(const b of document.querySelectorAll("#dialogbody .dieOption"))b.click()});
  assert.equal(await r(p,5),cut);
  await p.keyboard.press("Escape");

  // Arrow keys browse the Night Rounds plans. Only Enter records a turn.
  await sample(p,"The Night Rounds");
  await p.click('[data-tab="scene"]');
  const plan0=await p.inputValue("#nightPref"),t0=await r(p,5);
  await p.focus("#nightPref");
  await p.keyboard.press("ArrowDown");await p.keyboard.press("ArrowDown");
  assert.equal(await r(p,5),t0,"Arrow keys must not record turns");
  const plan1=await p.inputValue("#nightPref");
  await p.keyboard.press("Enter");
  assert.notEqual(plan1,plan0,"The arrows must move the list");
  assert.equal(await r(p,5),t0+1);assert.equal(String(await r(p,293)),plan1);
  assert.equal(await p.evaluate(()=>document.activeElement.id),"nightPref");
  await p.selectOption("#nightPref",plan0);
  assert.equal(String(await r(p,293)),plan0);
  // Arrowing past the end of the list still lets Enter set the plan, once.
  const t2=await r(p,5);await p.focus("#nightPref");
  for(let i=0;i<8;i++)await p.keyboard.press("ArrowDown");
  const end=await p.inputValue("#nightPref");
  await p.keyboard.press("Enter");
  assert.notEqual(end,plan0);
  assert.equal(await r(p,5),t2+1);
  assert.equal(String(await r(p,293)),end);
  // Leaving by Tab sets the plan after the focus moves, and the keyboard stays where Tab sent it.
  await p.focus("#nightPref");await p.keyboard.press("ArrowUp");
  const up=await p.inputValue("#nightPref"),t3=await r(p,5);
  await p.keyboard.press("Tab");
  await p.waitForFunction(t=>read(5)===t+1,t3);
  assert.equal(String(await r(p,293)),up);
  assert.notEqual(await p.evaluate(()=>document.activeElement.tagName),"BODY");
  // A real mouse press on another control after browsing: the plan is set, then that control acts.
  await p.focus("#nightPref");await p.keyboard.press("ArrowDown");
  const down=await p.inputValue("#nightPref"),t4=await r(p,5);
  const plus=await p.locator('#choices [data-cmd="814"], [data-cmd="814"]').first().boundingBox();
  await p.mouse.move(plus.x+plus.width/2,plus.y+plus.height/2);
  await p.mouse.down();await p.waitForTimeout(80);await p.mouse.up();
  await p.waitForFunction(t=>read(5)===t+2,t4);
  assert.deepEqual([await r(p,20,t4+1),await r(p,20,t4+2)],[808+Number(down),814],"The plan, then the press");

  // Stop watching stops a shift from the keyboard as well as by click.
  await sample(p,"Hours · Salt Orchard");
  await p.click('[data-tab="scene"]');
  await p.locator("#watchShift").focus();await p.keyboard.press("Enter");
  await p.waitForFunction(()=>watchLeft>0&&watchLeft<24);
  assert.equal(await p.evaluate(()=>document.activeElement.id),"watchShift");
  await p.keyboard.press("Enter");
  assert.equal(await p.evaluate(()=>watchLeft),0);
  const tw=await r(p,5);await p.waitForTimeout(2500);
  assert.equal(await r(p,5),tw,"A stopped shift must not record more turns");
  // A held Enter that starts a shift doesn't stop it. Space held across a tick stops it on the press.
  await p.locator("#watchShift").focus();
  await p.keyboard.down("Enter");await p.keyboard.down("Enter");await p.keyboard.up("Enter");
  await p.waitForFunction(()=>watchLeft>0&&watchLeft<24);
  await p.locator("#watchShift").focus();
  await p.keyboard.down(" ");
  assert.equal(await p.evaluate(()=>watchLeft),0);
  await p.waitForTimeout(1900);await p.keyboard.up(" ");
  const ts=await r(p,5);await p.waitForTimeout(2000);
  assert.equal(await p.evaluate(()=>watchLeft),0);assert.equal(await r(p,5),ts,"Space must not start another shift");

  // A desk opened by the player stays open after an action inside it.
  await sample(p,"The Tin Mouse");
  await p.click("#tinDesk summary");await p.selectOption("#tinRoute","778");await p.click("#tinAddress");
  assert.equal(await r(p,208),8);
  assert.equal(await p.evaluate(()=>$("tinDesk").open),true);

  // Load save file sends a full backup to the backup check and turns away junk.
  await p.click("#files");
  const download=p.waitForEvent("download");await p.click("#archiveOut");
  const whb=require("node:fs").readFileSync(await (await download).path());
  await p.locator("#upload").setInputFiles({name:"run.whb",mimeType:"application/octet-stream",buffer:whb});
  await p.getByText("Restore backup?",{exact:true}).waitFor();
  await btn(p,"Cancel");
  await p.click("#files");
  await p.locator("#upload").setInputFiles({name:"notes.whs",mimeType:"application/octet-stream",buffer:Buffer.from("A letter, not a save.")});
  await p.getByText("Save rejected",{exact:true}).waitFor();
  assert.equal(await p.getByRole("button",{name:"Continue",exact:true}).count(),0);
  await p.keyboard.press("Escape");

  // Two tabs: a second tab no longer locks the first, and each follows the other.
  // Tabs share one clock: a page opened now starts at the first page's time.
  await ctx.addInitScript(t=>{window.fakeTime=t},await p.evaluate(()=>fakeTime));
  const q=await open();
  assert.equal(await p.evaluate(()=>conflict),false);
  assert.equal(await q.evaluate(()=>conflict),false);
  const n=await r(p,5);assert.equal(await r(q,5),n);
  await q.click('[data-tab="scene"]');
  const walk=q.locator("#choices button.route:not([disabled])").first();await walk.click();
  await p.waitForFunction(n=>read(5)===n+1,n);
  await p.click('[data-tab="scene"]');
  await p.locator("#choices button.route:not([disabled])").first().click();
  await q.waitForFunction(n=>read(5)===n+2,n);
  assert.equal(await p.evaluate(()=>api.digest()),await q.evaluate(()=>api.digest()));
  // A real race: the first tab holds a turn it hasn't saved when the second saves a different one.
  // Had both tabs taken the same turn, their stories would match and nothing would need choosing.
  const unsaved=async()=>{
    const theirs=await q.evaluate(()=>+document.querySelector("#choices button.route:not([disabled])").dataset.cmd);
    await p.evaluate(t=>{const c=[...document.querySelectorAll("#choices [data-cmd]")].map(b=>+b.dataset.cmd).find(c=>c!==t&&yes(c));api.play(c)},theirs);
  };
  await unsaved();
  await q.locator("#choices button.route:not([disabled])").first().click();
  await p.waitForFunction(()=>conflict);
  await p.locator("#conflictNote").waitFor();
  assert.equal(await p.locator("#choices [data-cmd]:not([disabled])").count(),0);
  await btn(p,"Open the saved story");
  assert.equal(await p.evaluate(()=>conflict),false);
  assert.equal(await p.evaluate(()=>api.digest()),await q.evaluate(()=>api.digest()));
  // Keeping this tab's story replaces the saved one, and the other tab follows.
  await unsaved();
  await q.locator("#choices button.route:not([disabled])").first().click();
  await p.waitForFunction(()=>conflict);
  await btn(p,"Keep this tab’s story");await btn(p,"Replace the saved story");
  assert.equal(await p.evaluate(()=>conflict),false);
  await q.waitForFunction(d=>api.digest()===d,await p.evaluate(()=>api.digest()));

  // Time away with two tabs open counts once, whichever tab shows it.
  const both=[p,q],tick=ms=>Promise.all(both.map(x=>x.evaluate(ms=>{fakeTime+=ms},ms)));
  const settle=async()=>{for(let i=0;i<3;i++)for(const x of both)await x.evaluate(()=>new Promise(f=>setTimeout(f,40)))};
  const hide=x=>x.evaluate(()=>window.dispatchEvent(new Event("pagehide")));
  const show=x=>x.evaluate(()=>window.dispatchEvent(new Event("pageshow")));
  const awayMinutes=x=>x.evaluate(()=>{const c=read(20,read(5));return c>1024&&c<=1024+44640?c-1024:0});
  await p.click("#files");await btn(p,"New playthrough");await btn(p,"Continue");
  await q.waitForFunction(()=>read(5)===0);await settle();
  // Both reading the book when the machine sleeps for three hours.
  for(const x of both){await x.evaluate(()=>$("words").click());await x.waitForFunction(()=>bookOpen())}
  for(const x of both){await hide(x);await settle()}
  await tick(3*3600000);
  for(const x of both){await show(x);await settle()}
  for(const x of both){await x.evaluate(()=>store());await settle()}
  await tick(15000);
  for(const x of both){await x.evaluate(()=>store());await settle()}
  for(const x of both){await x.evaluate(()=>{if(popup.open)popup.close()});await settle()}
  for(const x of both)await x.waitForFunction(()=>read(5)===1);
  assert.equal(await awayMinutes(p),180,"Three hours away count once");
  assert.equal(await p.evaluate(()=>api.digest()),await q.evaluate(()=>api.digest()));
  // A tab left in conflict while nobody watched keeps that time for the story the player keeps.
  for(const keepOwn of [false,true]){
    await p.click('[data-tab="scene"]');await q.click('[data-tab="scene"]');
    await p.evaluate(()=>api.play(534));
    await q.locator("#choices button.route:not([disabled])").first().click();
    await p.waitForFunction(()=>conflict);
    const saved=await r(q,5),mine=await r(p,5);
    await hide(q);await hide(p);await settle();
    await tick(8*3600000);
    await show(p);await settle();
    if(keepOwn){await btn(p,"Keep this tab’s story");await btn(p,"Replace the saved story")}
    else await btn(p,"Open the saved story");
    assert.equal(await p.evaluate(()=>conflict),false);
    assert.equal(await r(p,5),(keepOwn?mine:saved)+1);
    assert.equal(await awayMinutes(p),480,(keepOwn?"Keep":"Open")+": eight hours away must count");
    // The other tab follows the kept story and must not count the eight hours a second time.
    const want=await p.evaluate(()=>api.digest()),kept=await r(p,5);
    await show(q);await settle();
    await q.waitForFunction(d=>api.digest()===d,want);
    assert.equal(await r(q,5),kept);assert.equal(await p.evaluate(()=>api.digest()),want);
  }
  await q.close();

  // A full journal says so. A long absence keeps what still fits, and a refused turn names the cause.
  await p.click("#files");await btn(p,"New playthrough");await btn(p,"Continue");
  await p.evaluate(()=>{
    window.realApi=api;window.refused=0;window.room=500000;
    api={...realApi,readout:(k,i)=>k===19?refused:k===18?room:realApi.readout(k,i),
      play:c=>{
        if(window.fail)return -1;
        if(window.jam||(c>1024+60&&c<=1024+44640)){refused++;return -1}
        return realApi.play(c);
      }};
  });
  const t1=await r(p,5);
  assert.equal(await p.evaluate(()=>{catchUp(Date.now()-3*3600000,Date.now());return clockInfo}),
    "The journal is nearly full. 45m recorded. The rest passed quietly. Export it from Saves.");
  assert.equal(await r(p,5),t1+1);
  assert.equal(await p.evaluate(()=>{jam=true;catchUp(Date.now()-3*3600000,Date.now());return clockInfo}),"The journal is full. Export it from Saves.");
  assert.equal(await r(p,5),t1+1);
  await p.click('[data-tab="scene"]');
  await p.locator("#choices [data-cmd]:not([disabled])").first().click();
  assert.equal(await p.textContent("#error"),"This journal is full. Export it from Saves.");
  await p.evaluate(()=>{jam=false;fail=true});
  await p.locator("#choices [data-cmd]:not([disabled])").first().click();
  assert.equal(await p.textContent("#error"),"That couldn’t be recorded. Her story is unchanged.");
  assert.equal(await r(p,5),t1+1);
  // Saves warns about the event journal on its own, with no refusal behind it.
  await p.evaluate(()=>{fail=false;refused=0;room=1000});
  assert.equal(await r(p,19),0);
  await p.click("#files");
  await p.getByText("The journal is nearly full. Export it to keep this playthrough.",{exact:true}).waitFor();
  await p.keyboard.press("Escape");
  // And about the turn limit, counting what is left.
  await p.evaluate(()=>{room=500000;const play=api.readout;api={...api,readout:(k,i)=>k===5?19400:play(k,i)}});
  await p.click("#files");
  await p.getByText("The journal has room for 600 more turns. Export it to keep this playthrough.",{exact:true}).waitFor();
  await p.keyboard.press("Escape");
  // And about a refused event alone, with the real journal room and turn count.
  await p.evaluate(()=>{api={...realApi,readout:(k,i)=>k===19?1:realApi.readout(k,i)}});
  assert.ok(await r(p,18)>=65536&&await r(p,5)<19000);
  await p.click("#files");
  await p.getByText("The journal is nearly full. Export it to keep this playthrough.",{exact:true}).waitFor();
  await p.keyboard.press("Escape");
  await p.evaluate(()=>{api=realApi});
  assert.deepEqual(errors,[]);
  console.log("Shell passed. Fast decode, dialog focus, guide and saves order, keyboard after actions and held keys, bell replies, rest label, word book drafts and held time, read-only History, plan list, keyboard shift stop, open desks, loader, two tabs and their time away, full journal.");
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
