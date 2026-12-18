"use strict";
const $=id=>document.getElementById(id);
const make=(tag,cls="",s="")=>{const el=document.createElement(tag);el.className=cls;el.textContent=s;return el};
function button(s,fn,cls="control"){
  const b=make("button",cls,s); b.onclick=fn; return b;
}
function icon(id){
  const ns="http://www.w3.org/2000/svg", svg=document.createElementNS(ns,"svg"),use=document.createElementNS(ns,"use");
  svg.setAttribute("aria-hidden","true");use.setAttribute("href","#"+id);svg.append(use);return svg;
}
// The art pack alone is 22 MB of base64. A callback per byte took seconds on
// slower machines, so decode natively where we can and in a plain loop otherwise.
function unpack(s){
  if(typeof Uint8Array.fromBase64==="function")return Uint8Array.fromBase64(s);
  const bin=atob(s),out=new Uint8Array(bin.length);
  for(let i=0;i<bin.length;i++)out[i]=bin.charCodeAt(i);
  return out;
}
const {rooms,edges,districts}=atlas, adj=rooms.map(()=>[]);
for(const e of edges)if(["DOOR","LIFT","LADDER","CRAWL"].includes(e.kind)&&e.open) adj[e.from].push(e.to);
let api,U,tab="scene",mapPast=false,transcript=false,point=false,survey=false,waypoint=-1;
const read=(k,i=0)=>api.readout(k,i);
const yes=cmd=>api.allowed(cmd)===1;
const f=mask=>(read(2)&mask)!==0;
const decoder=new TextDecoder();
const text=ptr=>decoder.decode(U.subarray(ptr,U.indexOf(0,ptr)));
const pad=n=>String(n).padStart(2,"0");
const plural=(n,one,many=one+"s")=>n+" "+(n===1?one:many);
const time=m=>pad(Math.floor(m/60)%24)+":"+pad(m%60);
const stamp=m=>"Day "+pad(1+Math.floor(m/1440))+"  /  "+time(m);
const side=$("choices"), body=$("dialogbody"), popup=$("popup");
function problem(s){
  $("error").hidden=!s;$("error").textContent=s;
  if(s)$("saveState").textContent=s;
}
// Panels and readers are rebuilt from scratch. Note which control had the
// keyboard so the rebuilt one can take it back.
function focusKey(el){
  if(!el||el===document.body||!el.tagName)return null;
  return {id:el.id,cmd:el.dataset&&el.dataset.cmd,tag:el.tagName,name:el.getAttribute("aria-label")||el.textContent.trim()};
}
function refocus(root,key){
  if(!key)return false;
  let el=key.id?root.querySelector("#"+CSS.escape(key.id)):null;
  if(!el&&key.cmd)el=root.querySelector('[data-cmd="'+key.cmd+'"]');
  if(!el)el=[...root.querySelectorAll(key.tag)].find(x=>(x.getAttribute("aria-label")||x.textContent.trim())===key.name);
  if(!el)return false;
  el.focus({preventScroll:true});
  if(document.activeElement!==el)return false;
  restored.add(el);return true;
}
// Focus returns to the control that acted, so a held key must not press it again and again.
// Controls that were never rebuilt keep the browser's own key repeat.
const restored=new WeakSet();
document.addEventListener("keydown",e=>{
  if(e.repeat&&(e.key==="Enter"||e.key===" ")&&restored.has(e.target))e.preventDefault();
},true);
function modal(title,large=false){
  const again=popup.open,prior=again&&body.contains(document.activeElement)?focusKey(document.activeElement):null;
  $("dtitle").textContent=title;body.replaceChildren();popup.className=large?"large":"";
  if(!again){
    // Start on the dialog itself, not its Close button, so Space and the
    // arrow keys scroll a long reader instead of dismissing it.
    popup.showModal();popup.focus({preventScroll:true});
  }else if(prior)queueMicrotask(()=>{
    if(popup.open&&!popup.contains(document.activeElement)&&!refocus(body,prior))popup.focus({preventScroll:true});
  });
}
$("dismiss").onclick=()=>popup.close();
popup.onclick=e=>{if(e.target===popup){
  const r=popup.getBoundingClientRect();if(e.clientX<r.x||e.clientX>r.right||e.clientY<r.y||e.clientY>r.bottom)popup.close();
}};
const storageKey="wh.tape.v17.0",oldKey="wh.tape.v2.0",AWAY=1024,MAX_MIN=31*1440;
let keep=true,conflict=false,model=null,realTime=true,carry=0,parked=null,clockInfo="",pastBell=false,bellLook=-1;
// Away time that arrived while the word book was open. It is applied when the
// book closes, so a return never throws away a page or a draft.
let heldAway=0;
// The turn of the last knock made on the Bell page, whose answer that page shows instead of its note.
let bellReply=-1;
const bookOpen=()=>popup.open&&popup.classList.contains("reading");
const isAway=cmd=>cmd>AWAY && cmd<=AWAY+MAX_MIN;
const duration=n=>[Math.floor(n/1440)?Math.floor(n/1440)+"d":"",Math.floor(n%1440/60)?Math.floor(n%1440/60)+"h":"",n%60?n%60+"m":""].filter(Boolean).join(" ")||"0m";
// Notes live next to the clock, outside the portable deterministic tape.
const myLines=new Map();
const shortLine=s=>typeof s==="string"&&s.trim().length>0&&s.length<=140&&s.trim().split(/\s+/).length<=14;
function handAt(t){
  return {
    text:myLines.get(t)||"",
    // Only expose lines visible at this turn. Never cross the history cursor.
    get notes(){return [...myLines].filter(([turn])=>turn<=t).sort((a,b)=>b[0]-a[0]).slice(0,8).map(row=>row[1])},
    turn:t,
    save:s=>{
      if(conflict||t!==read(4)||!popup.open||(f(2048)||read(154)>0))return "Reopen the book to try again.";
      if(s&&!shortLine(s))return "Up to 14 words and 140 characters.";
      if(s&&!myLines.has(t)&&myLines.size>=48)return "Your 48 margins are full. Remove a line in History to make room.";
      if(s)myLines.set(t,s);else myLines.delete(t);
      store();
      return "";
    }
  };
}
function saveBytes(){const n=api.encode();return U.slice(api.savebuf(),api.savebuf()+n);}
let lastDecode=0;
function accept(buf){
  if(buf.length>40016||buf.length<16)return false;
  U.set(buf,api.savebuf());lastDecode=api.decode(buf.length);
  // A load that failed and also lost the run in memory must never overwrite the local save.
  if(lastDecode<0)keep=false;
  return lastDecode===1;
}
// CRC-32 as the engine computes it at the end of every tape.
function crc32(bytes){
  let v=-1;
  for(const b of bytes){v^=b;for(let k=0;k<8;k++)v=(v>>>1)^((v&1)?0xedb88320:0)}
  return (~v)>>>0;
}
// The cheap checks the engine makes before replaying a tape: name, length and checksum.
function tapeShape(b){
  if(b.length<16||b.length>40016||b[0]!==0x57||b[1]!==0x48||b[2]!==0x39||b[3]<2||b[3]>17)return false;
  const v=new DataView(b.buffer,b.byteOffset,b.length);
  return (v.getUint16(4,true)*2+16===b.length)&&v.getUint32(b.length-4,true)===crc32(b.subarray(0,-4));
}
function stale(){
  conflict=true;problem("Another tab saved a different story. Choose which one to keep.");
  if(api)drawUI();
}
function readNotes(rows){
  myLines.clear();
  if(Array.isArray(rows))for(const row of rows.slice(0,48)){
    if(Array.isArray(row)&&Number.isInteger(row[0])&&row[0]>=0&&row[0]<=read(5)&&shortLine(row[1]))myLines.set(row[0],row[1]);
  }
}
// A save's story is its tape, its margins and the two settings that change play. The clock is not part of it.
const storyOf=r=>JSON.stringify([r.tape,r.realTime,r.deepPost,r.notes]);
function liveStory(){return storyOf({tape:btoa(String.fromCharCode(...saveBytes())),realTime,deepPost,notes:Array.from(myLines)})}
// A 53-bit string hash (cyrb53), enough to tell two stories apart.
function storyHash(s){
  let h1=0xdeadbeef,h2=0x41c6ce57;
  for(let i=0;i<s.length;i++){const c=s.charCodeAt(i);h1=Math.imul(h1^c,2654435761);h2=Math.imul(h2^c,1597334677)}
  h1=Math.imul(h1^(h1>>>16),2246822507)^Math.imul(h2^(h2>>>13),3266489909);
  h2=Math.imul(h2^(h2>>>16),2246822507)^Math.imul(h1^(h1>>>13),3266489909);
  return (4294967296*(2097151&h2)+(h1>>>0)).toString(36);
}
// Every save names itself and the 15 saves it grew from, newest first, each with a hash of its story.
// Saves from before 0.21.1 have no name, so their clock and story stand in for one.
function lineage(r){
  if(!r||typeof r.tape!=="string")return [];
  const hash=storyHash(storyOf(r)),trail=Array.isArray(r.trail)?r.trail.filter(e=>
    Array.isArray(e)&&e.length===2&&typeof e[0]==="string"&&typeof e[1]==="string"):[];
  return [[typeof r.id==="string"?r.id:"0."+hash+"."+r.at,hash],...trail].slice(0,16);
}
// The record of a save that grows from the save this tab holds.
function sealed(fields){
  let last=null;try{last=JSON.parse(model)}catch(e){}
  const name=crypto.getRandomValues(new Uint32Array(2));
  return JSON.stringify({...fields,id:name[0].toString(36)+name[1].toString(36),trail:lineage(last).slice(0,15)});
}
// True when record b carries on everything in record a: the same opening, every turn of a, and its margins.
function carriesOn(a,b){
  let x,y;try{x=unpack(a.tape);y=unpack(b.tape)}catch(e){return false}
  if(x.length<16||y.length<x.length||a.realTime!==b.realTime||a.deepPost!==b.deepPost)return false;
  for(let i=0;i<x.length-4;i++)if((i<4||i>5&&i<8||i>=12)&&x[i]!==y[i])return false;
  const kept=new Map(Array.isArray(b.notes)?b.notes.filter(Array.isArray):[]);
  return !Array.isArray(a.notes)||a.notes.every(row=>Array.isArray(row)&&kept.get(row[0])===row[1]);
}
// Storage holds a save that this tab didn't write last. Two tabs can save within the same few
// milliseconds, each before it hears of the other, so the save both grew from decides. A tab whose
// story hasn't moved since then takes the other story. A tab whose story moved on while the other
// only kept time writes its own story back. When both moved on, the player chooses.
// Returns true when this tab should now save its own story over the stored one.
function reconcile(stored){
  let theirs=null,mine=null;
  try{theirs=JSON.parse(stored)}catch(e){}
  try{mine=JSON.parse(model)}catch(e){}
  if(!theirs||typeof theirs.tape!=="string"||theirs.tape.length>54000){stale();return false}
  const live=liveStory(),told=storyOf(theirs);
  // The same story with a newer clock.
  if(told===live){takeOver(stored);return false}
  const known=new Set(lineage(theirs).map(e=>e[0])),root=lineage(mine).find(e=>known.has(e[0]));
  if(!root){
    // Too far apart to share a save, after a long sleep or with an older edition. Follow only a story
    // that carries on everything this tab holds.
    if(mine&&live===storyOf(mine)&&carriesOn(mine,theirs))takeOver(stored);else stale();
    return false;
  }
  const theyMoved=storyHash(told)!==root[1],weMoved=storyHash(live)!==root[1];
  if(theyMoved&&weMoved){stale();return false}
  if(theyMoved){takeOver(stored);return false}
  model=stored;return true;
}
// Take another tab's save. Returns null when it can't be used.
function adoptSave(value){
  let record;
  try{record=JSON.parse(value)}catch(e){return null}
  if(!record||typeof record.tape!=="string"||record.tape.length>54000)return null;
  // Compare with the story in memory, which may hold a turn that never reached storage.
  const same=storyOf(record)===liveStory();
  if(!same){
    let tape;try{tape=unpack(record.tape)}catch(e){return null}
    if(!accept(tape))return null;
    readNotes(record.notes);
    deepPost=typeof record.deepPost==="boolean"?record.deepPost:read(0)>=512;realTime=record.realTime!==false;
  }
  carry=Number.isInteger(record.carry)&&record.carry>=0&&record.carry<60000?record.carry:0;
  model=value;heldAway=0;
  // The saved story has lived up to the moment it was saved. The gap since then is time away for
  // whichever tab shows it next: a hidden tab counts it on its return, a tab reading the book holds
  // it, and a visible tab lets it pass at once (settle). Time a tab spent in view was never away.
  const now=Date.now(),at=Number.isSafeInteger(record.at)&&record.at>0&&record.at<=now?record.at:now;
  if(parked!==null)parked=at;
  else if(bookOpen())heldAway=now-at;
  return {same,at:parked===null&&!bookOpen()&&now-at>=60000?at:0};
}
// Let pass the time the adopted story hasn't lived yet.
function settle(at){
  if(!at)return;
  catchUp(at,Date.now());store();drawUI();
}
function resetView(){
  bellReply=-1;nightLens=true;nightCamera=0;hourBearing=-1;stopWatch();seaTarget=0;housePlanner=null;point=false;waypoint=-1;clockInfo="";
  if(popup.open)popup.close();
  select("scene");
}
function takeOver(value){
  const got=adoptSave(value);
  if(!got){stale();return}
  if(!got.same){
    // Another tab moved the story on. Show the present it saved.
    $("saveState").textContent=keep?"Saved locally  /  "+read(5)+" turns":"Session only · Export to keep";
    resetView();
  }
  settle(got.at);
}
function conflictNote(){
  const box=make("div","goal conflict");box.id="conflictNote";
  box.append(make("strong","","Another tab saved a different story"),
    make("p","","Nothing you do here is saved until you choose which story to keep."),
    button("Open the saved story",useSaved,"primary wide"),
    button("Keep this tab’s story",keepMine,"control wide"),
    button("Export this run",exportTape,"quiet wide"));
  return box;
}
function useSaved(){
  let value=null;try{value=localStorage.getItem(storageKey)}catch(e){}
  conflict=false;
  const got=value===null?null:adoptSave(value);
  if(!got){
    conflict=true;problem("The saved story couldn’t be opened. Export this run to keep it.");drawUI();return;
  }
  // A tab whose storage failed opens the saved story, but still cannot write.
  problem("");$("saveState").textContent=keep?"Saved locally  /  "+read(5)+" turns":"Session only · Export to keep";
  resetView();settle(got.at);
}
function keepMine(){
  modal("Keep this tab’s story?");
  body.append(make("p","","The story saved by the other tab will be replaced. Export it from that tab first if you want to keep both."),
    button("Replace the saved story",()=>{
      popup.close();
      try{model=localStorage.getItem(storageKey)}catch(e){}
      conflict=false;problem("");store();
      // Time away that came while the choice was open passes now.
      if(heldAway&&!bookOpen()){const now=Date.now(),then=now-heldAway;heldAway=0;catchUp(then,now);store(now)}
      drawUI();
    },"primary wide"),
    button("Cancel",()=>popup.close(),"quiet wide"));
}
function store(now=Date.now()){
  if(conflict){problem("Another tab saved a different story. Choose which one to keep.");return}
  if(!keep){$("saveState").textContent="Session only · Export to keep";return}
  try{
    const stored=localStorage.getItem(storageKey);
    // Another tab saved since this one did: follow it, save over it, or ask.
    if(stored!==model){
      if(stored===null){stale();return}
      if(!reconcile(stored))return;
    }
    const tape=btoa(String.fromCharCode(...saveBytes()));
    // Persist the tape and its wall clock together. An import starts a fresh
    // clock, so passing a file between computers never creates a false absence.
    // Time held back while the word book is open still counts on the next visit.
    const next=sealed({tape,at:now-heldAway,carry,realTime,deepPost,notes:Array.from(myLines)});
    localStorage.setItem(storageKey,next);model=next;
    $("saveState").textContent="Saved locally  /  "+read(5)+" turns";
  }catch(e){keep=false;$("saveState").textContent="Session only · Export to keep"}
}
function catchUp(then,now){
  if(!realTime||conflict||!Number.isSafeInteger(then)||then<=0)return;
  if(now<then){clockInfo="Clock moved back. Her story stayed where it was.";return}
  const ms=now-then+carry,whole=Math.floor(ms/60000);
  carry=ms%60000;
  if(!whole)return;
  const pos=read(4),wasPast=tab==="past";
  if(wasPast)api.recall(read(5));
  const span=Math.min(MAX_MIN,whole),refused=read(19);
  let kept=yes(AWAY+span)&&api.play(AWAY+span)===1?span:0;
  // A journal too full for the whole absence keeps as much of it as still fits.
  for(let m=span>>1;!kept&&m&&read(19)>refused;m>>=1)if(yes(AWAY+m)&&api.play(AWAY+m)===1)kept=m;
  if(kept){
    clockInfo=kept<span?"The journal is nearly full. "+duration(kept)+" recorded. The rest passed quietly. Export it from Saves.":
      whole>MAX_MIN?"31 days recorded. The remaining time passed quietly.":"";
    if(popup.open)popup.close();
    if(!wasPast){tab=read(120)||(f(2048)||read(154)>0)||read(67)||(read(0)===0&&read(51))?"scene":"bell";bellLook=-1;}
    if(waypoint===read(0))waypoint=-1;
    if(!wasPast && !(f(2048)||read(154)>0) && !atFerry() && read(13)===5 && !read(15))bellSound();
  }else{
    clockInfo=read(5)>=20000||read(19)>refused?"The journal is full. Export it from Saves.":"She waited for your answer. No time was added.";
  }
  if(wasPast)api.recall(pos);
}
function restore(){
  let now=Date.now();
  try{
    model=localStorage.getItem(storageKey);
    const previous=model===null?(localStorage.getItem("wh.tape.v16.0")??localStorage.getItem("wh.tape.v15.0")??localStorage.getItem("wh.tape.v14.0")??localStorage.getItem("wh.tape.v13.0")??localStorage.getItem("wh.tape.v12.0")??localStorage.getItem("wh.tape.v11.0")??localStorage.getItem("wh.tape.v10.0")??localStorage.getItem("wh.tape.v9.0")??localStorage.getItem("wh.tape.v8.0")??localStorage.getItem("wh.tape.v7.0")??localStorage.getItem("wh.tape.v6.0")??localStorage.getItem("wh.tape.v5.0")??localStorage.getItem("wh.tape.v3.0")):null;
    const record=model!==null?JSON.parse(model):previous!==null?JSON.parse(previous):{tape:localStorage.getItem(oldKey)};
    if((model!==null||record.tape!==null)&&
       (typeof record.tape!=="string"||record.tape.length>54000||!accept(unpack(record.tape))))throw Error("Bad tape");
    readNotes(record.notes);
    deepPost=typeof record.deepPost==="boolean"?record.deepPost:read(0)>=512;realTime=record.realTime!==false;
    carry=Number.isInteger(record.carry)&&record.carry>=0&&record.carry<60000?record.carry:0;
    catchUp(record.at,now);
  }catch(e){
    keep=false;store();
    if(e.name!=="SecurityError")problem("Unreadable save. Original retained. Export this run manually.");
    return;
  }
  store(now);
}
function park(){
  if(!api||parked!==null)return;
  parked=Date.now();if(!conflict)store(parked);
}
function wake(){
  if(!api||parked===null||document.hidden)return;
  const now=Date.now();
  // A page asleep in the back-forward cache can miss storage events.
  if(keep&&!conflict)try{
    const stored=localStorage.getItem(storageKey);
    if(stored!==model){if(stored===null)stale();else reconcile(stored)}
  }catch(e){keep=false}
  const then=parked;parked=null;
  // With the book open, or a choice of story pending, the time waits until it can pass. A story
  // that can't follow the save keeps the time away for whichever story the player keeps.
  if(bookOpen()||conflict){heldAway+=Math.max(0,now-then);if(conflict)drawUI();else store(now);return}
  catchUp(then,now);store(now);drawUI();
}
window.addEventListener("storage",e=>{
  if(e.key!==storageKey&&e.key!==null||!api||conflict)return;
  // The event only says the save changed. What storage holds now decides, which also covers a
  // write of this tab's own that landed after the one the event reports.
  let stored=null;try{stored=localStorage.getItem(storageKey)}catch(err){}
  if(stored===model)return;
  if(!keep||stored===null)stale();
  else if(reconcile(stored))store();
});
window.addEventListener("pagehide",park);
window.addEventListener("pageshow",wake);
document.addEventListener("visibilitychange",()=>document.hidden?park():wake());
// Limit lost time on a mobile process kill without a pagehide notification.
setInterval(()=>{if(api&&keep&&realTime&&!conflict&&!document.hidden&&parked===null)store()},30000);
function exportTape(){
  const a=make("a"),blob=new Blob([saveBytes()],{type:"application/octet-stream"});
  a.download="Aethelgard-turn-"+read(5)+".whs";a.href=URL.createObjectURL(blob);a.click();
  setTimeout(()=>URL.revokeObjectURL(a.href),2000);
}
function confirmed(title,run){
  modal(title);
  body.append(make("p","","This replaces your current playthrough. Export a copy first if you want to keep both."),
    ...(myLines.size?[make("p","caution","A story export leaves out your written lines. Use Back up everything to keep them too.")]:[]),
    ...(myLines.size?backupButtons():[]),button("Export current save",exportTape,"control wide"),button("Continue",()=>{popup.close();run()},"primary wide"),
    button("Cancel",()=>popup.close(),"quiet wide"));
}
// Sample starts in the order Kas meets them. The labels are the ones players already know.
function chapterStarts(){
  return [
    [["Start at the Night Post",startPost,"The first N01 dispatch office"],
     ["Start the district post",surfaceStart,"The same letters by street-level routes, after the shutter"]],
    [["Start Six Minutes",sixStart,"The chair at the Warm Wall, ready to mark the floor"]],
    [["Start The Second Address",addressStart,"Kas has lifted the cup after tea"]],
    [["Night Ferry · Sail alone",()=>ferryStart(0),"The letter is open. Kas gave away her key"],
     ["Night Ferry · With Eight",()=>ferryStart(1),"The letter is open. Kas took a wax impression"]],
    [["Fourth Place · After supper",()=>tableStart(0),"The first ferry ending, ready for the invitation"],
     ["Fourth Place · At the window",()=>tableStart(1),"The second ferry ending, ready for the invitation"],
     ["Fourth Place · The long way",()=>tableStart(2),"After 10,723 turns, the invitation is waiting at home"]],
    [["Start The Deep End",deepStart,"A first look at the flooded bath, before touching the shoes"]],
    [["Hours · The Second Cup",()=>startHours(false),"Waiting for Eight at the Warm Wall"],
     ["Hours · Salt Orchard",()=>startHours(true),"The garden before the first pip"]],
    [["A Life of Her Own",()=>beginLife(false),"One day alone and a chime almost finished"],
     ["A month apart",()=>beginLife(true),"31 days, 744 decisions and 110 rooms where she stopped"]],
    [["The Tin Mouse",()=>tinSample(72),"72 hours, two journeys and nine new stars"],
     ["A sky indoors",()=>tinSample(744),"31 days and 31 deliveries using sheltered routes"]],
    [["The Watershed",()=>waterStart(false),"All four survey floors at 10:50, before the test"],
     ["Water in the post",()=>waterStart(true),"The test water reaches Quay Valve Stair at 11:30"]],
    [["The Night Rounds",()=>beginRounds(false),"Ready for the first quarter hour of rounds"],
     ["Four nights",()=>beginRounds(true),"Two travelers, 384 stops and a new bed"]],
    [["The House Key",()=>houseSample(0),"The first glimpse of the lock"],
     ["Before the cut",()=>houseSample(1),"A traced blank and a file"],
     ["The parcel lift",()=>houseSample(2),"A fitted key and the first landing"]],
    ilStarts.map((n,i)=>[n,()=>ilSample(i),["Workroom selected, table clear","The first rhythm","The second test","The third test","After three replies","A twelve-day absence"][i]]),
    yrStarts.map((n,i)=>[n,()=>yrSample(i),["Day zero of the four-year calendar","The first card through the glass","The finished example, with eight marked cards"][i]])
  ];
}
$("files").onclick=()=>{
  modal("Saves");
  // The journal ends a run at 20,000 turns or 1,048,576 events. Say so before it closes.
  const room=20000-read(5),near=room<=1000||read(18)<65536||read(19)>0;
  body.append(make("p","",stamp(read(3))+" · "+rooms[read(0)].name+" · "+read(5)+" turns."),
    ...(near?[make("p","caution",room<=0?"The journal is full. Export it to keep this playthrough.":
      room<=1000?"The journal has room for "+plural(room,"more turn")+". Export it to keep this playthrough.":
      "The journal is nearly full. Export it to keep this playthrough.")]:[]),
    make("p","","This browser keeps one local save when storage is available. Back up everything to keep your story, notes and clock settings. A .whs file carries only the story. Both save the present."),
    button("Export save",exportTape,"primary wide"),button("Load save file",()=>$("upload").click(),"control wide"),
    ...backupButtons(),
    make("h3","","Start a chapter"),
    make("p","muted","In the order Kas meets them. Each start replaces this playthrough, so export it first."));
  let n=0;
  for(const group of chapterStarts()){
    const set=make("div","savegroup");
    for(const [label,start,about] of group){
      const b=button(label,start,"control wide"),note=make("small","",about);
      note.id="startNote"+(++n);b.setAttribute("aria-describedby",note.id);
      set.append(b,note);
    }
    body.append(set);
  }
  body.append(button("New playthrough",()=>confirmed("Start again?",()=>{api.new_game();resume();}),"quiet wide"));
};
function resume(){bellReply=-1;nightLens=true;nightCamera=0;hourBearing=-1;stopWatch();deepPost=read(0)>=512;myLines.clear();seaTarget=0;problem("");keep=true;point=false;waypoint=-1;carry=0;clockInfo="";store();select("scene")}
$("upload").onchange=async e=>{
  const file=e.target.files[0];e.target.value="";
  if(!file)return;
  try{
    const head=new Uint8Array(await file.slice(0,4).arrayBuffer());
    // A full backup chosen here goes to the backup check, which previews it first.
    if(head.length===4&&head[0]===0x57&&head[1]===0x48&&head[2]===0x42&&head[3]===0x31){backupButtons.preview(file);return}
    if(file.size>40016)throw Error();
    const incoming=new Uint8Array(await file.arrayBuffer());
    if(!tapeShape(incoming)){
      modal("Save rejected");body.append(make("p","","This file isn’t a complete save from this edition, or it was damaged. Your current run is intact."));return;
    }
    confirmed("Load this playthrough?",()=>{
      if(accept(incoming))resume();
      else if(lastDecode<0){
        $("saveState").textContent="Not saved · Reload to reopen your last save";
        modal("Save rejected");body.append(make("p","","The save was rejected and the current run couldn’t be rebuilt. Your last local save is untouched. Reload the page to reopen it."),
          button("Reload",()=>location.reload(),"primary wide"));
      }
      else{modal("Save rejected");body.append(make("p","","Wrong version, damaged data or an impossible action. Your current run is intact."))}
    });
  }catch(err){modal("Cannot read file");body.append(make("p","","Choose a .whs save from this edition."))}
};
$("help").onclick=()=>{
  modal("At the glass");
  const say=(name,s)=>body.append(make("b","",name),make("p","",s));
  // Chapters stay folded so the guide doesn’t spoil the first evening.
  const fold=(name,s)=>{const d=make("details","guideEntry");d.append(make("summary","",name),make("p","",s));body.append(d)};
  body.append(make("p","","Kasandra lives behind the glass in Aethelgard, a flooded city under the ground. She knows you are watching. What you do here, and how long you stay away, becomes part of her story."));
  body.append(make("h3","","Start here"));
  for(const [name,s] of [
    ["Your first move","From the Warm Wall, follow the Brass Landing to the Manifold. Match the bands on the pipes. Tap the picture for a larger view."],
    ["Kasandra","Use the numbered knocks and watch how she answers. Each knock adds to a ritual between you and earns a little trust. She notices when you turn to look at the glass itself. Rest at her bench to reach 02:14. Wait advances an hour. She can move on her own when the water rises."],
    ["Wayfinding","Choose a passage to move. The arrows beneath the picture change your viewpoint. Show route suggests the next passage. Map shows rooms she remembers and the next doors."],
    ["Away time","When you close or hide the game, the local save keeps the time. On your next visit Kas lives through up to 31 days in a single turn. Important choices wait. You can switch this off under Bell. Imported saves start their clock when loaded."],
    ["Evidence","Coat keeps her finds and, in Notes on the glass, what she has noticed about you. History lets you review recorded turns, including earlier maps, without changing the present. Select Live to return."],
    ["Controls","Left and right change views. Press 1, 2 or 3 to knock. M opens the map, C the coat, B the bell, P the post, H history and Escape the room. W opens the word book and L the Loupe. Sound is optional."]
  ])say(name,s);
  body.append(make("h3","","Chapters"),make("p","muted","In the order Kas meets them. Saves can start any of them directly."));
  for(const [name,s] of [
    ["The Night Bell","Open Bell or press B. Try Leave for 8 hours to see what Kas builds. If the bell rings three times, you can knock three times in answer."],
    ["Night Post","Press P for the second chapter. Find three punched tickets beside each district’s copper plates. Take them to room 01. Post also opens the old underground route. At Dispatch dial the hole counts in the order on your slip. Four letters make the case for a lock."],
    ["Six Minutes","After Kas fits the shutter, inspect the chair at the Warm Wall. Saves also contains a direct start. Leave Kas at home and come back after six minutes, or use the time button. Tap each group of holes in turn. What you do at the door becomes part of History."],
    ["The Second Address","After tea, lift the cup. Each bridge leads to a machine and a loose part. Try carrying parts between rooms. The map remembers the order of your first crossings. At the clock, ring the four bells with the buttons or keys 1 through 4. You can also start this chapter from Saves."],
    ["The Night Ferry","Open Eight’s letter at the Warm Wall, or choose a Night Ferry start in Saves. Tap a landing on the tide chart to plot a course. Change views at the three marked landings and listen. Back at Terminal Nine, choose a cabin by tapping its door or pressing 1 through 8. Every clue is also written down."],
    ["The Fourth Place","After either ferry ending, take the invitation home. Pick an object and tap its place on the picture or use the four numbered buttons. A wrong guess earns a clue. After supper, try two knocks at the Warm Wall."],
    ["The Deep End","After the shutter, walk through the Drain Gallery to the Lower Reservoir. Look through its four windows. Saves includes a direct start."],
    ["The Hours Between","Start at either Hours chapter in Saves, or use Hours in your room after the shutter story. Time, weather and visitors keep moving as you play. Export before replacing a run."],
    ["Tending the orchard","From the Warm Wall take Drain Gallery, Lower Reservoir and Salt Orchard 01. Plant the pips. Set a pan out, wait for water and fit a wick. Light attracts moths. A lamp or the spare bulb helps at night. Check the weather dial for a growing tree in each circuit."],
    ["What changes while you’re away","On the Hours page mark a repair, then leave for an hour. Choose independent rounds for Kas to visit an adjoining room she knows. Weather follows the same game clock as visits, naps and travel."],
    ["A Life of Her Own","After the shutter, choose Hours and unfold A Life of Her Own. Or start with her first day in Saves. Choose Footsteps to follow a walk, The balance to study a decision. When she finishes her wind chime you can play the tune her route made."],
    ["The Tin Mouse","From Saves, choose The Tin Mouse. For your own story start Hours and give Kas her own time. Unfold The Tin Mouse and wind the key. Leave her a day. Two journeys shows both sides of the maze. A sky indoors lets you read the letters by starlight. Each new district lights a star when the mouse gets home."],
    ["The Watershed","Open Saves to start here, or unfold the survey in Hours. City atlas shows every address, including places Kas has yet to visit. Trace a route, inspect a room from four sides, or send a measured flood through the drains. In History the same tools show the city as it was."],
    ["The Night Rounds","Export your game before starting a sample. In Saves choose Four nights to read a complete journey or The Night Rounds to set out. Advance a quarter hour to watch Kas choose. Replay shows the cat’s simultaneous journey. Open Four floors to see their tracks or inspect a room to leave her a pin. Pause rounds to use her earlier routine."],
    ["The House Key","After the shutter reopens, look behind the blanket at the Warm Wall or use Saves → The House Key. Select one of four benches. Walk there to pack tools or set them down. Two loops will hold two pieces. Work with anything on that bench or in your roll. Ask for a clue to see one step along a shortest ordinary route."],
    ["The Inner Life","Choose Saves → The Inner Life, or join active Night Rounds and open The Inner Life. Time on rounds moves Kas along real streets. Open Her map to see what she remembers. On The wire answer her with one, two or three taps. A question stays open for 16 hours of rounds. Her days records the places and the objects. Visit an earlier turn in History to see her work in progress."],
    ["The Long Years","After Kas makes her decision in The Inner Life, or when the first book fills, choose Begin The Long Years. Each season she sends one photograph. Mark it and look in Returns."]
  ])fold(name,s);
  body.append(make("h3","","Reading her story"),make("p","muted","Ways to look back without changing the present."));
  for(const [name,s] of [
    ["Words","Open the little book or press W. Every room or district adds two words. What she does can add others. Read found papers, try writing lines, or open History to see her book at an earlier turn."],
    ["Second readings","Open Words to read what Kas wrote when two words met. Both have to belong to her at this turn. Under Build a line, Try a memory favours the vocabulary in your recent margins."],
    ["Our story","The picture icon opens your illustrated journey. In Words, choose Build a line and add your own sentence to a turn. Save book includes your lines. The .whs save contains only play. In History the book stops at the turn you selected."],
    ["Living Engravings","Choose Enlarge picture and open the Loupe, or press L. Turn the room without spending time. Tap to magnify. Where Kas has been twice, slide the earlier picture over the later one. The room list also holds pairs from her walks."],
    ["Windows and cutaways","Under the picture, turn the room to any of four corners. Try changing the water, steam and relay. Compare holds one place still while you move through its history."],
    ["Ways forward","Open Ways forward for a progress check. Coat → Object history follows individual pieces. In History, the same readers show only what she knew then."]
  ])fold(name,s);
  body.append(make("h3","","Keeping your story"));
  for(const [name,s] of [
    ["Full backups","In Saves, Back up everything keeps the current story, your notes and clock preferences in a portable .whb. To check a file before committing, use Restore backup."],
    ["Offline edition","The 16 story rooms lead into 16 generated districts. Your run holds up to 20,000 turns and 1,048,576 recorded events. Saves warns when the journal is nearly full. Export a .whs from Saves to keep your history."]
  ])say(name,s);
};
let ctx;
function tone(hz,length,offset=0,gain=.10,end=60,pan=0){
  if(!ctx)return;
  const osc=ctx.createOscillator(),g=ctx.createGain(),t=ctx.currentTime+offset;
  osc.frequency.setValueAtTime(hz,t);osc.frequency.exponentialRampToValueAtTime(end,t+length);
  g.gain.setValueAtTime(.0001,t);g.gain.exponentialRampToValueAtTime(gain,t+.005);
  g.gain.exponentialRampToValueAtTime(.0001,t+length);osc.connect(g);
  if(pan&&ctx.createStereoPanner){
    const stereo=ctx.createStereoPanner();stereo.pan.value=pan;
    g.connect(stereo);stereo.connect(ctx.destination);
  }else g.connect(ctx.destination);
  osc.start(t);osc.stop(t+length);
}
function bellSound(){
  if(!ctx)return;
  for(let k=0;k<3;k++){
    tone(797,1.1,.42*k,.08,786);tone(1351,.78,.42*k,.051,1349);tone(2433,.28,.42*k,.024,2405);
  }
}
function sounds(cmd){
  if(!ctx)return;
  if(cmd>=786&&cmd<802){
    if(read(224)===cmd-786)tone(166,.19,0,.055,68);
    else tinNote(cmd-786);
    return;
  }
  if(cmd===761||cmd===765){
    for(let j=0;j<6;j++)tone(900+125*j,.05,j*.065,.034,138+j*27);
    return;
  }
  if(cmd>=752&&cmd<802){hourSound(720);return}
  if(cmd>=712&&cmd<752){hourSound(cmd);return}
  if(cmd>=675&&cmd<=695){postalSound(cmd-131);return}
  if(cmd>=662&&cmd<712){
    if(cmd===701||cmd===704){tone(148,1.7,0,.16,51);tone(322,1,.24,.03,137)}
    else if(cmd>=666&&cmd<=674){tone(483,.11,0,.09,264);tone(217,.09,.12,.06,134)}
    else tone(1200,.06,0,.04,610);
    return;
  }
  if(isAway(cmd)){if(!(f(2048)||read(154)>0)&&!atFerry()&&read(13)===5&&!read(15))bellSound();return}
  if(cmd>=544&&cmd<=569){postalSound(cmd);return}
  if(cmd>=645&&cmd<=661){tableChime(cmd);return}
  if(cmd>=608&&cmd<=644){waterSound(cmd);return}
  if(cmd>=583&&cmd<=607){bridgeSound(cmd);return}
  if(cmd>=570&&cmd<583){sixSound(cmd);return}
  if(cmd===541){
    // A small shower of dry peas on a sheet of copper, played in one buffer.
    const rate=ctx.sampleRate,buf=ctx.createBuffer(1,rate*6,rate),a=buf.getChannelData(0);
    let seed=read(3);
    const rand=()=>((seed=Math.imul(seed,1664525)+1013904223)>>>0)/4294967296;
    for(let i=0;i<560;i++){
      const hit=Math.floor(rate*5*rand()),pitch=550+rand()*2500,gain=.009+.024*rand();
      for(let j=0;j<rate*.09;j++){
        const t=j/rate;
        a[hit+j]+=gain*Math.exp(-t*58)*(Math.sin(6.283*pitch*t)+.55*Math.sin(9.2*pitch*t)+rand()-.5);
      }
    }
    const sound=ctx.createBufferSource();sound.buffer=buf;sound.connect(ctx.destination);sound.start();return;
  }
  if(cmd>=520&&cmd<523){
    const count=cmd-519;
    for(let i=0;i<count;i++){tone(464,.18,i*.21,.26,103);tone(106,.31,i*.21,.2,42)}
    if(read(0)===3||count===2)for(let i=0;i<(read(0)===3&&count===3?4:2);i++)tone(287,.26,.36+count*.21+i*.24,.12,78);
  }else if(cmd===534&&f(4096)){tone(230,.7,0,.05,220);tone(349,.84,.1,.04,330)}
  else if(cmd>=48000&&cmd<52096){tone(70,.7,0,.14);tone(98,.5,.22,.11)}
  else if(cmd<512||cmd>=NSTEP){tone(117,.36,0,.12);tone(136,.25,.19,.09)}
  else tone(570,.1,0,.06,126);
}
$("audio").onclick=()=>{
  try{
    if(ctx){ctx.close();ctx=null}
    else{ctx=new (window.AudioContext||window.webkitAudioContext)();ctx.resume();tone(430,.18)}
    $("audio").replaceChildren(icon(ctx?"sound":"mute"));
    $("audio").setAttribute("aria-label",ctx?"Mute sound":"Enable sound");
  }catch(err){problem("Sound unavailable in this browser.")}
};
const canvas=$("screen"), pen=canvas.getContext("2d",{alpha:false}),pixels=pen.createImageData(800,480);
let activeMode=0;
function paint(addr,rgba){
  const data=rgba.data;
  for(let i=0;i<rgba.width*rgba.height;i++){
    const b=U[addr+(i>>3)]&(128>>(i&7)),j=i*4;
    data[j]=b?4:244;data[j+1]=b?5:240;data[j+2]=b?4:226;data[j+3]=255;
  }
}
function draw(mode){
  activeMode=mode;
  paint(api.frame(mode),pixels);pen.putImageData(pixels,0,0);
}
function zoom(){
  modal(rooms[read(0)].name,true);
  const image=new Image(),mini=make("canvas");
  mini.width=416;mini.height=240;
  const c=mini.getContext("2d"),rgba=c.createImageData(416,240);
  paint(api.small_frame(activeMode),rgba);c.putImageData(rgba,0,0);
  image.alt=canvas.getAttribute("aria-label");
  let compact=false;
  const swap=()=>{compact=!compact;show()};
  const switcher=button("",swap);
  function show(){
    const source=compact?mini:canvas;
    image.src=source.toDataURL("image/png");
    image.style.setProperty("--actual",source.width+"px");
    switcher.textContent=compact?"Show 800 × 480":"Show 416 × 240";
    $("dtitle").textContent=rooms[read(0)].name+" · "+source.width+" × "+source.height;
  }
  show();
  image.onclick=()=>image.classList.toggle("full");
  const controls=make("div","row");
  controls.append(switcher,button("Save PNG",()=>{
    const a=make("a");a.href=image.src;
    a.download=rooms[read(0)].code+"-turn-"+read(4)+"-"+image.naturalWidth+".png";a.click();
  }));
  if(canLoupe()){
    const tool=button("Loupe",()=>openLoupe(compact),"primary");
    tool.id="enlargeLoupe";tool.title="Four views of this room";
    controls.append(tool);
  }
  const viewport=make("div");viewport.style.overflow="auto";viewport.append(image);
  body.append(viewport,make("p","muted","Tap the image to switch between actual pixels and fit."),controls);
}
$("expand").onclick=zoom;canvas.onclick=touchChart;
/* POST */
/* SIX */
/* ADDRESS */
/* FERRY */
/* TABLE */
/* ALBUM */
$("album").onclick=openAlbum;
function farGate(a,b,flags){
  return (b>=512&&surfacePost())||((a>=16||b>=16)&&!(flags&4096))||
    (((a===15&&b===11)||(a===11&&b===15))&&!(flags&16))||
    (((a===6&&b===14)||(a===14&&b===6))&&!(flags&256));
}
function route(from,to){
  const q=[[from]],seen=new Set([from]),flags=read(2);
  for(let path of q){
    const here=path[path.length-1];
    if(here===to)return path;
    for(let d of adj[here])if(!seen.has(d)&&!farGate(here,d,flags)){
      seen.add(d);q.push([...path,d]);
    }
  }
  return [];
}
function aim(){
  if(!f(4096))return read(7);
  if(waypoint>=0)return waypoint;
  if(read(0)>=512)return nextDrop(districtOf(read(0)));
  if(read(11)===48)return 0;
  const r=read(0);
  let district=r<16?r:Math.floor((r-16)/31);
  for(let d=0;d<16;d++){
    const a=16+((district+d)%16)*31;
    let dest=[a+5,a+21,a+30].filter(i=>!(read(31,i)&1));
    if(dest.length)return dest.sort((x,y)=>route(r,x).length-route(r,y).length)[0];
  }
  return -1;
}
function go(cmd){
  // Turns taken while another tab's save is in the way would be lost.
  if(conflict){$("conflictNote")?.scrollIntoView({block:"nearest"});return}
  if(!yes(cmd))return;
  const fromBell=tab==="bell",fromLock=tab==="post"&&atLock,refused=read(19);
  if(api.play(cmd)!==1){problem(read(19)>refused?"This journal is full. Export it from Saves.":"That couldn’t be recorded. Her story is unchanged.");return}
  clockInfo="";bellReply=fromBell&&cmd>=520&&cmd<=522?read(5):-1;
  if(cmd===806||cmd===807||(cmd>=814&&cmd<=817))nightLens=true;
  if(waypoint===read(0))waypoint=-1;
  sounds(cmd);store();
  if(fromLock||(tab==="map"&&(cmd<512||cmd>=NSTEP)))drawUI();else select(fromBell&&!(f(2048)||read(154)>0)?"bell":"scene");
  if(canvas.getBoundingClientRect().top < -20) document.querySelector(".liner").scrollIntoView();
}
function btn(cmd,label,style="control"){
  const b=button(label,()=>go(cmd),style);b.dataset.cmd=cmd;b.disabled=conflict||!yes(cmd);return b;
}
function section(left,right=""){
  let el=make("div","section");el.append(make("span","",left),make("span","",right));side.append(el);
}
function row(...els){const el=make("div","row");el.append(...els);side.append(el);return el}
function fact(a,b){
  const el=make("div","fact");el.append(make("span","",a),make("span","",b));side.append(el);
}
const buttons=["Stop","Export","Reset","Archive","Delete"];
function verb(cmd,r,turn){
  if(cmd>=890&&cmd<912)return cmd>=896?"Thumbprint · "+yrCardTitle(cmd-896):["The Long Years","","Six hours","A day","A week","Thirty days"][cmd-890];
  if(cmd>=880&&cmd<885)return ilCommands[cmd-880];
  if(cmd>=840&&cmd<872)return houseVerb(cmd);
  if(cmd>=806&&cmd<=817)return ["The Night Rounds","Change shift",...nightChoices,"Remove pin","Rounds · 15 minutes","Rounds · 1 hour","Rounds · 6 hours","Rounds · 1 day"][cmd-806];
  if(cmd>=52096&&cmd<54144)return "Pin · "+rooms[cmd-52096].code;
  if(cmd>=802&&cmd<=805)return ["The Watershed","Watch 15 minutes","Watch one hour","Watch six hours"][cmd-802];
  if(cmd>=48000&&cmd<52096)return (cmd<50048?"Open tank · ":"Narrow valve · ")+rooms[(cmd-48000)%2048].code;
  if(cmd>=761&&cmd<802)return tinVerb(cmd);
  if(cmd>=752&&cmd<=760)return lifeCommands[cmd-752];
  if(cmd>=712&&cmd<=751)return hourVerb(cmd);
  if(cmd>=675&&cmd<=695)return compactVerb(cmd,r);
  if(cmd>=662&&cmd<712)return layerVerb(cmd);
  if(cmd===65535)return "First sight";
  if(isAway(cmd))return "Away · "+duration(cmd-AWAY);
  if(cmd>=645&&cmd<=661)return tableVerbs[cmd-645];
  if(cmd>=608&&cmd<=644)return ferryVerb(cmd);
  if(cmd>=583&&cmd<=607)return addressVerb[cmd-583];
  if(cmd>=570&&cmd<583)return sixActions[cmd-570];
  if(cmd>=544)return nightMemory(cmd,r);
  if(cmd<512)return "Entered "+rooms[cmd].name;
  if(cmd<520)return rooms[r].views[cmd-512].key.replaceAll("_"," ");
  if(cmd<523)return (cmd-519)+(cmd===520?" knock":" knocks");
  if(cmd<527)return "Wheel "+(cmd-522);
  if(cmd<531)return "Drain H"+(cmd-526);
  if(cmd>=536&&cmd<541)return "Read "+buttons[cmd-536];
  if(cmd===541)return "Made rain";
  if(cmd===531)return ({0:read(24,turn)&2?"Read the pipe tag":"Covered the glass",5:"Read drawer 09",6:"Fitted the lens",9:"Took fuse 09",12:"Answered the phone",13:"Took the lens",15:"Restored lift power"})[r]||"Took a copper plate";
  return ({532:"Shutter released",533:"One last look",534:"An hour passed",535:"Night at the wall",542:"Turned back",543:"Chalk mark"})[cmd];
}
function useLabel(r){
  return ({0:read(32,0)?"Read the pipe tag":"Cover the glass",5:"Read drawer 09",6:"Fit the lens",9:"Take fuse 09",
    12:"Lift the receiver",13:"Take the lens",15:"Install fuse 09"})[r]||"Take the copper plate";
}
function choose(r){
  if(r===0&&yes(712))side.append(btn(712,"Start The Hours Between","primary wide"));
  if(yes(707))side.append(btn(707,"Passage to "+rooms[read(109,r)].name,"primary wide"));
  if(r===4&&f(4096)&&yes(696))side.append(btn(696,"The Deep End · Look into the bath","primary wide"));
  if(yes(532)){
    side.append(btn(532,"Give her the shutter","primary wide"),btn(533,"Ask for one last look","quiet wide"));
    return;
  }
  if((f(2048)||read(154)>0)){side.append(btn(534,"Let an hour pass","primary wide"));return}
  if(yes(645)&&(!r||atFerry()))side.append(btn(645,"The Fourth Place · Go home",freeToSail()?"quiet wide":"primary wide"));
  if(tableHere()){
    tablePane();
    if(read(81)<12)return;
  }else if(read(81)&&!r)side.append(btn(512,"Back to the table","primary wide"));
  else if(read(81)&&r&&read(81)<12)walkButton(0,"Return to the supper table");
  if(!atFerry()&&read(13)===5&&!read(15))side.append(button("The bell is ringing",()=>select("bell"),"primary wide"));
  if(r&&(read(57)===10||read(57)===11))addressDestination();
  if(read(67)&&!(read(81)&&!r))ferryPane();
  if(r>=512)casePanel(districtOf(r));
  else if(surfacePost()&&r>=16)surfacePanel(r);
  if(f(4096)&&r===0){
    if(!atFerry()&&!read(81)){if(read(57)&&!read(1))addressPane();else sixPane()}
    if(read(40)>=4)side.append(button(read(48)?"Visit her door":read(46)?"Check her lock":"Build her lock",()=>postTab(true),"primary wide"));
    side.append(button("Open the Night Post · "+read(40)+" / 16",()=>postTab(),"control wide"));
  }
  if(yes(523)||yes(527)){
    const valve=r===1;
    section(valve?"Shut a wheel":"Select a drain");
    row(...[0,1,2,3].map(i=>btn((valve?523:527)+i,(valve?"":"H")+(1+i))));
  }
  if(yes(531))side.append(btn(531,useLabel(r),"primary wide"));
  if(yes(541))side.append(btn(541,"Turn the rain crank","primary wide"));
  if(yes(536)){
    section("Read the switch plates");
    row(...buttons.map((v,i)=>btn(536+i,(read(12)&(1<<i)?"✓ ":"")+v)));
  }
  if(yes(542))side.append(btn(542,"Turn back with Kasandra","primary wide"));
  if(yes(543))side.append(btn(543,(read(31,r)&2)?"Wipe the chalk":"Mark this doorway","quiet wide"));
  if(r===0&&yes(531)&&!read(32,0))side.append(btn(516,"Look through the aperture","quiet wide"));
  if(r===6&&!f(256)&&!yes(531))side.append(make("p","muted","The projector needs "+[!f(32)&&"a signal from the Listening Door",!f(128)&&"her record",!f(64)&&"a lens"].filter(Boolean).join(", ")+"."));
  if(r===15&&!f(16)&&!yes(531))side.append(make("p","muted","The lift needs "+[!f(4)&&"dry drains",!f(8)&&"fuse 09"].filter(Boolean).join(" and ")+"."));
  if(yes(520)&&r===3)knocks();
  passages(r);
  if(yes(520)&&r!==3&&!(r===0&&read(51)===4&&read(1)===0)&&!(onBridge()&&read(57)===5))knocks();
  // Past 02:14 the rest runs to the next night. Say how long.
  const rest=(1440+134-read(3)%1440)%1440;
  row(...[yes(535)&&btn(535,rest>720?"Rest to 02:14 · "+duration(rest):"Rest to 02:14","quiet"),yes(534)&&btn(534,"Wait 1 hour","quiet")].filter(Boolean)).style.marginTop="10px";
  if(r<512||waypoint>=0)objective(r);
}
function passages(r){
  const exits=adj[r].filter(j=>(j<512||!surfacePost())&&(j<16||f(4096)));
  if(!exits.length)return;
  section("Passages",pad(exits.length));
  const list=make("div"),toward=point?route(r,aim())[1]:-1;
  for(const d of exits){
    const b=btn(walking(d),"","route");
    b.append(make("span","coder",rooms[d].code),make("b","",rooms[d].name));
    if(b.disabled){b.classList.add("locked");b.append(make("small","","Locked"))}
    else if(d===toward)b.append(make("small","","Route"));
    else if(read(30,d)>0)b.append(make("small","","•"));
    b.append(icon("next"));list.append(b);
  }
  side.append(list);
}
function knocks(){
  section("Knock on the glass");
  const keys=[1,2,3].map(k=>{
    const b=btn(519+k,"","signal control");b.setAttribute("aria-label",k===1?"Knock once":"Knock "+k+" times");
    for(let j=0;j<k;j++)b.append(make("i"));return b;
  });row(...keys);
}
function objective(r){
  let d=aim(),s=make("div","goal"),here=d===r;
  s.append(make("strong","",d<0?"Field notes":rooms[d].code+"  /  "+rooms[d].name));
  s.append(document.createTextNode(waypoint>=0?"Follow the marked passages to this address.":text(api.goal())));
  if(point&&d>=0){
    const path=route(r,d);
    const tip=({1:"The line with one painted band crosses back to the fourth wheel.",10:"The cuff reads H3.",3:"Send three knocks.",0:f(4096)?"The crank is beside the bed.":read(32,0)?"Read the tag under the bench.":"Check the shutter.",7:"Read a plate, then turn back with her."})[r];
    s.append(make("p","muted",here?(tip||"Use the highlighted action here."):path.length?
      "Next passage  →  "+rooms[path[1]].name:"The lift is locked. Return to the Service Hatch."));
  }
  if(point&&d>=0&&d!==r&&f(4096)&&!side.querySelector('[data-walk="'+d+'"]'))walkButton(d,"Walk the marked route");
  side.append(s,button(waypoint>=0?"Cancel district route":point?"Hide route":"Show route",()=>{point=!point;waypoint=-1;drawUI()},"help"));
}

function describe(eyebrow,name,story){
  $("chapter").textContent=eyebrow;$("title").textContent=name;
  // The portable manuscript uses plain ASCII. Typeset speech and
  // contractions in the reader without changing the underlying save text.
  const copy=story.replace(/(^|[\s(])'/g,"$1‘").replaceAll("'","’");
  $("copy").replaceChildren(make("p","",copy));
}
function coat(){
  describe("K-09  /  belongings","In her coat","She keeps the things that matter where she can feel them through the lining.");
  const ledger=button("Object history",()=>openKeeps(),"primary wide");ledger.id="keeps";side.append(ledger);
  if(read(340)===1){
    const k=button(read(341)===8?"Parcel lift":"Key bench",()=>openHouse(),"control wide");k.id="keyCoat";side.append(k);
    fact("Tool roll",read(354)+" / 2");
  }
  glassNotesSection();
  if(read(81)){
    section("The Fourth Place",placeCount());
    for(const [i,name] of tableThings.entries())if(read(83)&(1<<i))fact(name,tablePeople[i]);
    if(read(81)>=10)fact("At the glass",read(81)%2?"Three taps":"One knock");
    if(read(0))walkButton(0,"Walk home for supper");
  }
  if(read(67))ferryInventory();
  addressInventory();
  section("Field inventory");
  fact("Thread",read(16)?"In the Night Bell":"3 m");
  if(f(8))fact("Fuse 09",f(16)?"Fitted in the lift":"Inside pocket");
  if(f(64))fact("Cracked lens",f(256)?"Used at the theater":"Wrapped in velvet");
  if(f(32768))fact("Half photograph","Kitchen chair");
  if(f(2))fact("Pipe stamp","H3");
  if(f(32))fact("Three knocks","Wait");
  if(f(128)){
    fact("Archive file","Kasandra 09");
    side.append(button(transcript?"Close transcript":"Read transcript 09",()=>{transcript=!transcript;drawUI()},"control wide"));
  }
  if(f(4096)){
    section("Night post");
    fact("Punched tickets",read(50)+" / 48");
    fact("Letters",read(40)+" / 16");
    if(read(46))fact("Door sign",signs[read(46)-1]);
    if(read(51))fact("Six Minutes",sixTitles[read(51)]);
    side.append(button("Open the Night Post",()=>postTab(),"control wide"));
    section("Copper plates",read(11)+" / 48");
    const items=make("div","list");
    for(let i=16;i<512;i++)if(read(31,i)&1){
      const el=make("div","record");
      el.append(make("span","coder",rooms[i].code+" / "+rooms[i].name),document.createTextNode(text(api.record_text(i))));items.append(el);
    }
    side.append(items);
  }
}
const milestones=["The sewing kit","Thread unpicked","Brass spool fitted","Cup inverted","Line through the wall","Bell ready"];
function itinerary(turn){
  const list=make("div","itinerary");
  for(let i=0;i<48;i++){
    const kind=api.away_event(turn,i,0);if(kind<0)break;
    const date=api.away_event(turn,i,1),room=rooms[api.away_event(turn,i,2)];
    const label=kind===6?room.name:kind===7?"She opened the shutter":kind===8?"The strip of paper":kind===9?"The door opened":milestones[kind];
    const canSee=tab==="bell"&&kind<=5;
    const entry=make(canSee?"button":"div",kind===6?"move":"step");
    entry.append(make("time","",time(date)),make("i"),make("span","",label));
    if(canSee){
      entry.append(icon("next"));
      entry.onclick=()=>{bellLook=kind;drawUI();if(canvas.getBoundingClientRect().top<0)canvas.scrollIntoView()};
    }
    entry.title=stamp(date)+" · "+room.code;
    list.append(entry);
  }
  return list;
}
function bell(){
  const stage=read(13),answered=read(15),pos=read(4),pending=stage===5&&!answered;
  if(bellLook>=0){
    describe("The Night Bell  /  In detail",milestones[bellLook],text(api.bell_note(bellLook)));
    side.append(button("Back to the present",()=>{bellLook=-1;drawUI()},"primary wide"));
    section("Her work","View only");
    for(let i=0;i<=stage;i++){
      const b=button("","route"+(i===bellLook?" selected":""));
      b.append(make("span","coder",pad(i)),make("b","",milestones[i]),icon("next"));
      b.onclick=()=>{bellLook=i;drawUI()};side.append(b);
    }
    return;
  }
  let last=pos;while(last>0&&!isAway(read(20,last)))last--;
  const away=last?read(20,last)-AWAY:0;
  // A knock from this page gets her answer here, not the bell's progress note.
  const knocked=bellReply===pos&&pos===read(5)&&read(20,pos)>=520&&read(20,pos)<=522&&!(answered&&read(20,pos)===522);
  let line=last&&last===pos||knocked||answered&&read(20,pos)===522?text(api.line()):text(api.bell_note(answered?6:stage));
  describe(last&&!knocked?"While you were away  /  "+duration(away):"Kasandra  /  B5-02",
    pending?"Three rings":answered?"A line between us":"The Night Bell",line);
  if(pending){
    const answer=btn(522,"Knock three times","primary");
    row(answer,button("Listen",()=>{
      if(!ctx)$("audio").click();
      if(ctx){ctx.resume();bellSound()}
    },"quiet"));
    if(!yes(522))side.append(make("p","muted","Return to the room to resolve the pending choice."));
  }
  if(last){
    const list=itinerary(last);
    if(list.children.length){
      section("Her last journey","Turn "+last);side.append(list);
    }
    row(button("See her map",()=>select("map"),"quiet"),button("View history",()=>{
      tab="past";mapPast=false;pastBell=true;seek(last);
    },"quiet"));
  }
  section(answered?"Exploring":milestones[stage],answered?duration(read(17))+" / 2h":stage+" / 5");
  if(stage)side.append(button("See how she built it",()=>{bellLook=0;drawUI();if(canvas.getBoundingClientRect().top<0)canvas.scrollIntoView()},"help"));
  if(!answered){
    const progress=make("div","bellprogress");
    for(let n=1;n<=5;n++)progress.append(make("i",n<=stage?"done":""));
    side.append(progress);
  }
  side.append(make("p","muted",answered?"Give Kas two hours alone. If there's a safe door nearby she hasn't tried, she'll mark the room on her map and come back.":
    pending?"She's asking if you can hear her. You can answer, or leave the thread alone.":
    "Kas works when you leave. Close the game and come back later, or skip ahead here. She needs "+duration(480-read(16))+" more to finish."));
  if(yes(AWAY+1)){
    if(!answered&&!pending)side.append(btn(AWAY+480,"Leave for 8 hours","primary wide"));
    row(...(answered?[120,480,1440]:[15,60,180]).map(n=>btn(AWAY+n,"+ "+duration(n),"control")));
  }else side.append(make("p","goal",read(5)>=20000?"The journal is full. Export it from Saves.":"Kas is waiting for your answer in Room. Her clock will wait too."));
  const toggle=make("label","wallclock"),input=make("input");
  input.type="checkbox";input.checked=realTime;
  input.onchange=()=>{realTime=input.checked;carry=0;store();drawUI()};
  toggle.append(input,document.createTextNode("Count real time away"));
  side.append(toggle,make("p","muted",realTime?
    "Up to 31 days per return · "+duration(read(14))+" away in this story":
    "The clock pauses when you leave. You can still skip ahead."));
}
function plan(r){
  if(bridgeMap){addressMap();return}
  if(waterMap){waterPlan();return}
  if(read(67)>=3)side.append(button("Tide chart",()=>chart(9),"control wide"));
  if(read(57)>=4)side.append(button("See the four bridges",openBridges,"control wide"));
  const night=r>=512,outer=r>=16,base=night?r-r%32:outer?16+31*Math.floor((r-16)/31):0,cap=night?32:outer?31:16;
  const count=rooms.filter(o=>(o.id<512||!surfacePost())&&read(30,o.id)).length;
  if(f(4096)){
    side.append(button(survey?"Local map":"All districts",()=>{survey=!survey;drawUI()},"control wide"));
    if(survey){
      describe("Aethelgard  /  "+count+" rooms","Districts","Choose a destination to mark the walking route. Each filled circle records one copper plate.");
      section("Set a route",read(11)+" / 48");
      const list=make("div","list");
      function entry(d,name){
        const dest=d<0?0:16+d*31;
        const b=button("",()=>{waypoint=dest;point=true;select("scene")},"route");
        b.append(make("span","coder",d<0?"B5-02":"R"+pad(1+d)),make("b","",name));
        if(d>=0)b.append(make("small","",[5,21,30].filter(n=>read(31,dest+n)&1).length+" / 3"));
        b.append(icon("next"));b.disabled=dest===r;list.append(b);
      }
      entry(-1,"Warm Wall");districts.forEach((name,d)=>entry(d,name));side.append(list);return;
    }
  }
  const local=rooms.slice(base,base+cap).filter(o=>read(30,o.id)).length;
  if(night){
    describe(districts[districtOf(r)]+" / "+decks[floorOf(r)],"Her map","A ring marks a ticket. A filled circle means it's in her pocket. The stairs are at 01, 33 and 65.");
    side.append(button("Night Post map",()=>postTab(),"control wide"));
  }else describe("Aethelgard  /  "+(outer?"District "+pad(1+(r-16-(r-16)%31)/31):"Interior"),
    outer?districts[(r-16-(r-16)%31)/31]:"Her map",outer?
    "The dots mark copper plates. An X remembers a door she marked in chalk.":
    "She inks the corridors she knows. A dashed line leads to a door she hasn't tried.");
  section("Survey");
  fact("Local rooms",local+" / "+cap);
  fact("All rooms",count+" / "+(surfacePost()?512:rooms.length));
  fact("Warm Wall",read(32,0)?"80 mm water":(read(33,0)/10)+" °C");
  if(f(4096))fact("Copper plates",read(11)+" / 48");
  if(yes(707))side.append(btn(707,"Passage to "+rooms[read(109,r)].name,"primary wide"));
  if(!(f(2048)||read(154)>0)&&!yes(532)){passages(r);objective(r)}
  else side.append(button("Back to the glass",()=>select("scene"),"primary wide"));
}
function seek(n){
  if(api.recall(+n)!==1){problem("That turn cannot be replayed.");return}
  drawUI();
}
function historyPane(r){
  const pos=read(4),max=read(5);
  lifeReaders();
  if(!(f(2048)||read(154)>0))side.append(button("Compare a room over time",openStrata,"control wide"));
  describe("Turn "+String(pos).padStart(3,"0")+" / "+max,tableHere()?tableTitle():atFerry()?ferryTitle():read(57)&&!r&&!read(1)?bridgeTitle():rooms[r].name,
    text(api.line())||rooms[r].views[read(1)].purpose);
  if(!(f(2048)||read(154)>0)&&myLines.has(pos))side.append(button("Your line · "+myLines.get(pos),()=>openBook(null,true),"quiet wide marginButton"));
  const head=make("div","turnbar");
  head.append(make("span","",stamp(read(3))),make("span","",read(6)+" events"));
  side.append(head);
  const range=make("input","scrub");range.type="range";range.min=0;range.max=max;
  range.value=pos;range.disabled=!max;range.setAttribute("aria-label","Select turn");
  range.oninput=()=>{head.firstChild.textContent=stamp(read(22,+range.value));head.lastChild.textContent="Turn "+range.value};
  range.onchange=()=>seek(range.value);
  side.append(range);
  const back=button("Earlier",()=>seek(pos-1)),next=button("Later",()=>seek(pos+1));
  back.disabled=!pos;next.disabled=pos===max;
  row(back,next,button("Live",()=>select("scene"),"primary"));
  if(!(f(2048)||read(154)>0))side.append(button("Our story · Through turn "+pos,openAlbum,"control wide"));
  side.append(button(mapPast?"See this room":"See this map",()=>{mapPast=!mapPast;drawUI()},"quiet wide"));
  if(!(f(2048)||read(154)>0)&&read(14)){
    side.append(button(pastBell&&!mapPast?"See her room":"See the bell",()=>{
      pastBell=mapPast||!pastBell;mapPast=false;drawUI()
    },"quiet wide"));
  }
  if(!(f(2048)||read(154)>0)&&pos){
    if(onBridge()&&read(58)){
      const entry=firstCrossing(read(58),pos);
      if(entry>=0)side.append(button("Compare with first crossing",()=>compareRoom(entry,pos,bridgeTitle()),"control wide"));
    }
    let first=0;
    while(first<pos&&read(21,first)!==r)first++;
    if(first<pos)side.append(button("Compare with first visit",()=>compareRoom(first,pos),"control wide"));
  }
  if(max>10){
    const stops=make("select","control wide");
    stops.setAttribute("aria-label","Jump to a memory");
    stops.append(new Option("Jump to a memory…","",true,true),new Option("000  ·  The folded blanket","0"));
    const used=new Set();
    for(let i=1;i<=max;i++){
      const cmd=read(20,i),where=read(21,i);
      let caption=verb(cmd,where,i);
      if(isAway(cmd))caption="Away · "+duration(cmd-AWAY);
      else if(cmd===534&&where===0)caption="An hour at the bench";
      else if(cmd===522&&where===3)caption="Three dots on her cuff";
      else if(cmd<16&&where===0)caption="Return to the Warm Wall";
      else if(cmd>=16&&cmd<512&&((cmd-16)%31===0))caption=districts[Math.floor((cmd-16)/31)];
      else if((cmd>=890&&cmd<912)||(cmd>=880&&cmd<885)||(cmd>=840&&cmd<872)||(cmd>=802&&cmd<=817)||(cmd>=48000&&cmd<54144))caption=verb(cmd,where,i);
      else if(cmd>=761&&cmd<802)caption=tinVerb(cmd);
      else if(cmd>=752&&cmd<=760)caption=lifeCommands[cmd-752];
      else if(cmd>=712&&cmd<752)caption=hourVerb(cmd);
      else if(cmd>=700&&cmd<=709||cmd===670||cmd===671||cmd>=676&&cmd<=678&&(read(24,i)&8))caption=verb(cmd,where,i);
      else if(cmd>=645&&cmd<=661){if(cmd>=653&&cmd<=656)continue;}
      else if(cmd>=608&&cmd<=644){if(cmd===629)continue;}
      else if(cmd>=583&&cmd<=607){if(cmd>=598&&cmd<=601)continue;}
      else if(cmd>=570&&cmd<583){if(cmd>=573&&cmd<=575)continue;}
      else if(cmd>=544&&cmd<570){if(cmd>=545&&cmd<=547&&!(read(24,i)&8))continue;}
      else if(cmd!==535&&cmd!==526&&cmd!==529&&cmd!==531&&cmd!==532&&cmd!==533&&cmd!==541&&cmd!==542&&cmd!==516&&!(cmd>=536&&cmd<541))continue;
      const key=where+"/"+caption;
      if(used.has(key))continue;
      used.add(key);
      stops.append(new Option(String(i).padStart(3,"0")+"  ·  "+(cmd===531&&where>=16?rooms[where].code+" plate":caption),String(i)));
    }
    stops.onchange=()=>{if(stops.value!=="")seek(+stops.value)};
    side.append(stops);
  }
  section("Maze history","Read only");
  const trail=make("div","trail");
  const from=Math.max(0,Math.min(pos-4,max-10)),to=Math.min(max,from+10);
  for(let i=to;i>=from;i--){
    const room=read(21,i);
    const b=button("",()=>seek(i),"route"+(i===pos?" picked":""));
    b.append(make("span","coder",String(i).padStart(3,"0")),make("b","",verb(read(20,i),room,i)),make("small","",rooms[room].code));trail.append(b);
  }
  side.append(trail);
  if(isAway(read(20,pos))&&!(f(2048)||read(154)>0)){
    const detail=itinerary(pos);
    if(detail.children.length){section("While you were away");side.append(detail)}
  }
  glassNotesSection();
  const on=trail.querySelector(".picked");if(on)trail.scrollTop=Math.max(0,on.offsetTop-trail.firstChild.offsetTop-80);
  if(!max)side.append(make("p","muted","Take an action in Room to add the next turn."));
}
function select(next){
  if(next!=="past")api.recall(read(5));
  waterMap=next==="map"&&read(67)>=3&&atFerry()?9:0;
  bridgeMap=next==="map"&&onBridge();atLock=false;tab=next;transcript=mapPast=survey=pastBell=false;bellLook=-1;drawUI();
}
function spin(dir){
  if(nightView()){nightCamera=(nightCamera+dir+4)%4;drawUI();return}
  if(tab==="bell"&&read(13)>0&&!(f(2048)||read(154)>0)){
    const n=read(13)+2;
    bellLook=(bellLook+1+dir+n)%n-1;drawUI();return;
  }
  if(tab==="past"){seek(Math.max(0,Math.min(read(5),read(4)+dir)));return}
  if(tab!=="scene")return;
  const lens=read(99);
  if(lens===13){turnHours(dir);return}
  if(lens){go((lens<=4?662:696)+(lens>8?(dir>0?0:3):(lens-1+dir+4)%4));return}
  const n=rooms[read(0)].views.length;
  go(512+(read(1)+dir+n)%n);
}
$("prev").onclick=()=>spin(-1);$("nextView").onclick=()=>spin(1);
document.querySelectorAll("[data-tab]").forEach(b=>b.onclick=()=>select(b.dataset.tab));
// Derive the book from the selected turn, including visits Kas made on her own.
function wordAccess(){
  const ids=new Set();
  for(let i=0;i<48;i++)if(read(41,i))ids.add('n'+pad(1+i));
  for(let i=0;i<rooms.length;i++){
    if(read(30,i)>0)ids.add(i>=512?"n"+pad(1+Math.floor((i-512)/32)):i<16?"r"+pad(i):"d"+pad(1+Math.floor((i-16)/31)));
  }
  if(read(57)){
    ids.add("a00");
    for(const c of String(read(61)))if(c!=="0")ids.add("a0"+c);
    if(read(57)>=7)ids.add("a05");
  }
  if(read(67)>=2)ids.add("f00");
  for(let i=0;i<3;i++)if(read(71)&(1<<i))ids.add("f0"+(i+1));
  if(read(67)>=7)ids.add("f04");
  if(read(67)>=11)ids.add("f05");
  if(read(81)>=2)ids.add("t00");
  for(let i=0;i<4;i++)if(read(83)&(1<<i))ids.add("t0"+(i+1));
  let count=ids.size*2;
  for(let d=0;d<16;d++)if(read(45,d))ids.add("l"+pad(d+1));
  for(const [key,what,index,test,value,grant=1] of wordGates){
    let sample=read(what,index);
    if(key==="b06"&&sample===5){
      // A story can be reopened. Keep the words from the first swim, but
      // never unlock them in a history turn before Kas filled the bath.
      for(let t=read(4);t>0;t--)if(read(20,t)===704){sample=6;break}
    }
    if(test==="mask"?sample&value:sample>=value){ids.add(key);count+=grant}
  }
  return {ids,count};
}
$("words").onclick=()=>openBook();
// The book's kept lines and drafts belong to this visit, not to one opening
// of the book. Closing it by accident, or a return from away, keeps them.
const bookDesk={lines:new Set(),drafts:new Map(),last:null};
let bookDoc=null;
function openBook(wanted,writing=false){
  if(!api||(f(2048)||read(154)>0)||popup.open)return;
  const {ids}=wordAccess();
  const room=read(0),region=room>=512?"n"+pad(1+Math.floor((room-512)/32)):room<16?"r"+pad(room):"d"+pad(1+Math.floor((room-16)/31));
  const addressWord=room===0&&read(1)===0&&read(57)&&["past","scene","map"].includes(tab)?
    "a0"+(read(57)>=7?5:read(58))+"a":null;
  const chapterWord=read(120)&&!read(0)?["v04","v03","v02","v01"].find(k=>ids.has(k)):read(0)===140?["g04","g03","g02","g01"].find(k=>ids.has(k)):null;
  const word=chapterWord?chapterWord:read(0)===4&&read(104)?"b0"+read(104):tableHere()&&read(81)>=2?"t0"+(read(81)===5?read(82):0):atFerry()?ferryWord():null;
  const start=wanted?wanted:word&&ids.has(word)?word+"a":addressWord?addressWord:tab==="bell"&&read(13)?(read(15)?"e03":read(13)>=5?"e02":"e01"):region+"b";
  modal((tab==="past"?"History":"Live")+"  /  Turn "+read(4)+"  /  "+stamp(read(3)));
  popup.className="reading";
  const frame=make("iframe");
  frame.title="Kasandra’s word book";
  frame.hand=handAt(read(4));
  frame.desk=bookDesk;
  frame.wordPlate=n=>U.subarray(api.plates_buf()+48000*n,api.plates_buf()+48000*(n+1));
  frame.onload=()=>{
    if(writing&&frame.contentDocument)frame.contentDocument.querySelector('[data-mode="build"]')?.click();
    if(frame.contentDocument)frame.contentDocument.addEventListener("keydown",e=>{
      if(e.key!=="Escape")return;
      // A filled search box clears itself first. A draft keeps its text: the
      // first Escape leaves the field and the next one closes the book.
      if(e.target.matches('input[type="search"]:not(:placeholder-shown)'))return;
      if(e.target.matches("textarea,input[type=text]")&&e.target.value){e.target.blur();return}
      popup.close();
    });
  };
  // Decode the 3 MB book once per visit, not on every opening.
  bookDoc??=decoder.decode(unpack(bookHTML));
  frame.srcdoc=bookDoc.replace('data-access="" data-start=""',
    'data-access="'+Array.from(ids).join(",")+'" data-start="'+start+'"');
  body.append(frame);
};
popup.addEventListener("close",()=>{
  if(!popup.classList.contains("reading"))return;
  body.replaceChildren();
  if(heldAway&&!conflict){
    const now=Date.now(),then=now-heldAway;heldAway=0;
    catchUp(then,now);store(now);drawUI();
  }
});
// Desks are rebuilt after every action. Keep the ones the player opened open,
// and give the keyboard back to the control it was on, or to the room title.
const detailsKey=d=>d.id||d.className+"|"+(d.querySelector("summary")?.textContent||"").replace(/\d+/g,"#");
function drawUI(){
  const active=document.activeElement,zone=[side,$("lenses"),$("hoursBar")].find(z=>z.contains(active));
  const was=zone?focusKey(active):null,open=new Set(Array.from(side.querySelectorAll("details[open]"),detailsKey));
  drawPanel();
  if(conflict)side.prepend(conflictNote());
  if(open.size)for(const d of side.querySelectorAll("details:not([open])"))if(open.has(detailsKey(d)))d.open=true;
  if(zone&&!zone.contains(document.activeElement)&&!refocus(zone,was)&&
     (document.activeElement===document.body||!document.activeElement))$("title").focus({preventScroll:true});
}
function drawPanel(){
  const r=read(0),room=rooms[r],v=read(1),count=room.views.length;
  const closed=(f(2048)||read(154)>0);
  $("words").disabled=closed;$("album").disabled=closed;
  $("wordCount").textContent=closed?"":wordAccess().count;
  const mode=tab==="map"&&waterMap?waterMap:tab==="past"&&mapPast&&read(67)>=3&&atFerry()?9:tab==="map"&&bridgeMap||tab==="past"&&mapPast&&onBridge()?8:tab==="post"?(atLock||!f(4096)?6:7):tab==="bell"&&bellLook>=0?10+bellLook:tab==="map"&&survey?4:tab==="map"||tab==="past"&&mapPast?1:tab==="bell"||tab==="past"&&pastBell?5:tab==="coat"?transcript?3:2:0;
  if(nightView()&&!closed)draw(43+nightCamera);
  else if(tab==="scene"&&read(99)===13&&!closed&&hourBearing>=0)draw(30+hourBearing);
  else draw(mode);
  // Keep every printed clue clear, even at 320 px.
  if(palm)clearPalm();
  canvas.classList.toggle("palm",atPalm());
  const settingTable=mode===0&&!read(99)&&tableHere()&&read(81)===4;
  canvas.classList.toggle("seating",settingTable&&!!read(82)&&tab==="scene");
  const diagram=atPalm()||settingTable||mode===9||mode===16||mode===0&&read(67)===6&&!read(1)&&atFerry();
  const parent=document.querySelector(diagram?".liner":".frame");
  if($("expand").parentElement!==parent)parent.append($("expand"));
  side.replaceChildren();
  $("clock").textContent=stamp(read(3));
  $("status").textContent=tab==="past"?"Strata  /  Recall":closed?"Shutter closed":"Glass 09-K  /  "+room.code;
  document.querySelectorAll("[data-tab]").forEach(b=>b.setAttribute("aria-pressed",b.dataset.tab===tab?"true":"false"));
  document.querySelector('[data-tab="bell"]').classList.toggle("ringing",!closed&&read(13)===5&&!read(15));
  document.querySelector('[data-tab="post"]').classList.toggle("ringing",f(4096)&&((read(40)>=4&&!read(46))||(read(40)===16&&!read(48))));
  const current=room.views[v];
  let title=closed?"Shutter closed":yes(532)?"Her request":r===0&&f(4096)&&v===0?"Claimed":current.key.replaceAll("_"," ");
  if(f(262144)&&r===0&&v===2)title="Copper roof";
  if(r===0 && v===0 && read(51))title=sixTitles[read(51)];
  if(r===0 && v===0 && read(57))title=bridgeTitle();
  if(r===0 && v===1 && read(56)>=105)title=dayTitles[read(56)-105];
  if(atFerry()&&!closed)title=ferryTitle();
  if(tableHere())title=tableTitle();
  const bar=$("viewText");
  bar.replaceChildren();
  const cycle=tab==="scene"&&!closed&&!yes(532)&&read(5)<20000;
  if(cycle){
    const dots=make("span","dots");
    for(let i=0;i<count;i++) dots.append(make("i",v===i?"now":""));
    bar.append(make("b","",pad(v+1)+" / "+pad(count)),make("span","",title),dots);
  }else bar.append(make("span","",closed?"Shutter closed":({post:mode===6?"Inside the door":"Night Post · "+read(40)+" / 16 letters",past:"Turn "+read(4)+" / "+read(5),map:"Remembered routes",bell:read(15)?"Three knocks returned":milestones[read(13)],coat:transcript?"Transcript 09":"Inside her coat",scene:title})[tab]));
  if(tab==="bell"&&bellLook>=0)bar.replaceChildren(make("span","",pad(bellLook)+" / "+milestones[bellLook]));
  const flip=cycle||tab==="bell"&&read(13)>0&&!closed;
  $("prev").disabled=tab==="past"?!read(4):!flip;$("nextView").disabled=tab==="past"?read(4)===read(5):!flip;
  canvas.setAttribute("aria-label",closed?"Kasandra has closed the shutter":mode===4?"The sixteen districts":mode===1?"Map at "+room.code:mode===2?"Items in her coat":mode===3?"A transcript about the tapping":room.name+". "+current.purpose);
  if(!closed&&(mode===6||mode===7))canvas.setAttribute("aria-label",mode===6?"Kasandra's door and lock":"Night districts, tickets and delivered letters");
  if(mode===8){canvas.setAttribute("aria-label","Clock map, four bridges. First crossings "+(read(61)||"none"));
    if(tab==="map")bar.replaceChildren(make("span","","The Second Address · Four bridges"))}
  if(mode===5&&!closed)canvas.setAttribute("aria-label","The Night Bell. "+milestones[read(13)]);
  if(mode>=10&&mode<16&&!closed)canvas.setAttribute("aria-label","The Night Bell. "+milestones[bellLook]);
  if(mode===0 && !closed && r===0 && read(51))canvas.setAttribute("aria-label","Warm Wall · "+title);
  if(mode===0&&tableHere())canvas.setAttribute("aria-label","The Fourth Place · "+title);
  if(mode===0&&atFerry())canvas.setAttribute("aria-label","The Night Ferry · "+title);
  if(mode===9||mode===16){
    const label=mode===9?"Tide chart · "+tideLabel():"Cabins · Passenger Ten";
    canvas.setAttribute("aria-label",label);
    if(tab==="map")bar.replaceChildren(make("span","",label));
  }
  lensBar(r,closed);hoursBar(r,closed);
  if(!closed&&["scene","map","past"].includes(tab)){ilDoor();yrDoor();bookDoors();worldBar(r)}
  if(nightView()&&!closed){
    if(clockInfo)side.prepend(make("p","goal",clockInfo));
    return;
  }
  if(tab==="past")historyPane(r);
  else if(read(154)>0){hoursScene(r);}
  else if(closed){
    describe("B5-02  /  Private","Behind the glass",text(api.line()));choose(r);
  }else if(tab==="post")postalPane();
  else if(tab==="map")plan(r);
  else if(tab==="coat")coat();
  else if(tab==="bell")bell();
  else if(read(99)===13)hoursScene(r);
  else if(read(99))layerScene(r);
  else{
    const stage=r>=512?districts[districtOf(r)]+" · "+decks[floorOf(r)]:r>=16?districts[Math.floor((r-16)/31)]:f(4096)?"After the shutter":f(1024)?"The way back":f(128)?"The archive":f(16)?"Paper lift":f(1)?"Below the line":"The shelter";
    if(tableHere())describeTable();
    else if(atFerry())describeFerry();
    else describe(stage+"  /  "+room.code,room.name,text(api.line())||(r===0&&v===2&&f(262144)?"The whole roof is small enough to fit above her bed.":current.purpose));
    if(read(5)>=20000)side.append(make("p","goal","This journal holds 20,000 turns. Export your save to keep this playthrough."));
    else choose(r);
  }
  if(clockInfo)side.prepend(make("p","goal",clockInfo));
}
document.addEventListener("keydown",e=>{
  if(e.ctrlKey||e.altKey||e.metaKey||e.repeat||popup.open||e.target.type==="range"||e.target.tagName==="SELECT")return;
  if(e.key.toLowerCase()==="l"){openLoupe();return}
  if(e.key.toLowerCase()==="w"){$("words").click();return}
  if(e.key==="ArrowLeft"||e.key==="ArrowRight"){e.preventDefault();spin(e.key==="ArrowRight"?1:-1);return}
  const page=({m:"map",h:"past",p:"post",c:"coat",b:"bell",escape:"scene"})[e.key.toLowerCase()];
  if(page)select(page);
  else if(nightView())return;
  else if(tab==="scene"&&read(99)===13&&/^[123]$/.test(e.key)&&read(150)===6)go(746+Number(e.key));
  else if(tab==="scene"&&tableHere()&&/^[1-4]$/.test(e.key)){
    if(read(81)===4)go((read(82)?652:648)+Number(e.key));
    else if(read(81)===7){if(e.key==="1")go(658);if(e.key==="3")go(659)}
    else if(read(81)>=12&&e.key!=="4")go(519+Number(e.key));
  }
  else if((tab==="scene"||tab==="map"&&waterMap===16)&&read(67)===6&&/^[1-8]$/.test(e.key))go(631+Number(e.key));
  else if(tab==="scene"&&onBridge()&&read(57)===5&&/^[1234]$/.test(e.key))go(597+Number(e.key));
  else if((tab==="scene"||tab==="bell"&&bellLook<0)&&/^[123]$/.test(e.key))go((tab==="scene"&&read(0)===0&&read(1)===0&&read(51)===4?572:519)+Number(e.key));
});
(async()=>{
  api=(await WebAssembly.instantiate(unpack(binary),{})).instance.exports;
  U=new Uint8Array(api.memory.buffer);
  U.set(unpack(plates),api.plates_buf());
  if(!api.new_game())throw Error("The room archive is invalid.");
  restore();drawUI();
  if(document.hidden)park();
})().catch(e=>{problem("Could not open the game. Open the extracted HTML in a browser with WebAssembly enabled.");console.error(e)});
