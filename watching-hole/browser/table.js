/* The Fourth Place. Keep the object in the actual tape so a half-laid
 * table survives closing the lid and can be revisited in History. */
const tableThings=["Burnt blanket","Teaspoon","Paper ferry","Cup on a string"];
const tablePeople=["Kas","Eight","Ten","Glass"];
const tableVerbs=["The Fourth Place","Across the beds","Steam on the glass","Lay the table",
  ...tableThings, "Upper left","Upper right","Lower left","Lower right",
  "The last chair","A knock of your own","Draw the wool","Your place","The burnt corner"];
const tableHere=()=>read(81)>0&&!read(0)&&!read(1);
const tableFull=()=>read(83)===15;
const tableTitle=()=>{
  const s=read(81);
  if(s===1)return read(67)&1?"A fourth ring":"The chair on the roof";
  if(s===4)return tableFull()?"The last chair":"Lay the table";
  if(s===5)return tableThings[read(82)-1];
  if(s>=12)return ["The burnt corner","Roof weather","After supper",read(55)===1?"The missing button":"Six minutes","At your end",read(67)&1?"Blue paint":"A hot breakfast","Shh","Two holes"][read(87)];
  return ["","","Across the beds","The watching hole","","","The empty chair","Your side","One knock","Three minutes","A wet ring","Daybreak"][s];
};
function tableStart(pilot){
  confirmed(pilot===2?"Start with 10,723 turns behind you?":pilot?"Start at Ten’s window?":"Start after supper?",()=>{
    if(accept(unpack(tableTapes[pilot]))&&api.play(645)===1)resume();
    else problem("Could not open The Fourth Place.");
  });
}
function describeTable(){
  const s=read(81),last=read(20,read(4));
  const fresh=last>=645&&last<=661||last===521&&s>=12||s===9&&isAway(last);
  describe("The Fourth Place  /  "+(s>=12?"Home":"B5-02"),tableTitle(),fresh&&text(api.line())||text(api.table_note()));
}
function seatTap(x,y){
  if(tab!=="scene"||!tableHere()||read(81)!==4||!read(82))return false;
  if((x<=350||x>=449)&&(y<=222||y>=257))go(653+Number(x>=449)+2*Number(y>=257));
  return true;
}
function placeCount(){
  return [0,1,2,3].filter(i=>read(83)&(1<<i)).length+" / 4";
}
function laidTable(){
  const held=read(82);
  if(tableFull()){
    side.append(btn(657,"Pull up the last chair","primary wide"));
    return;
  }
  section(held?"In your hand":"Choose an object",placeCount());
  const items=make("div","tableGrid");
  for(let i=0;i<4;i++){
    const done=read(83)&(1<<i),b=btn(649+i,(done?"✓ ":"")+tableThings[i]);
    b.setAttribute("aria-pressed",String(held===i+1));
    items.append(b);
  }
  side.append(items);
  if(!held)return;
  section("Tap a place on the picture","Or choose below");
  const seats=make("div","tableGrid seats");
  for(let i=0;i<4;i++){
    const who=tablePeople[read(84,i)];
    const b=btn(653+i,who);
    b.prepend(make("small","",String(i+1)));
    b.setAttribute("aria-label",who+" · "+tableVerbs[8+i]);
    seats.append(b);
  }
  side.append(seats);
}
function tableCompare(i){
  // Only recall events that occurred in this run. The two halves need
  // not be the same room. The cup may predate the Night Bell.
  const wanted=[[],[576,581],[641,642],[522,608]][i];
  let prior=0;
  for(let n=1;n<read(4);n++){
    const c=read(20,n);
    if(!wanted.includes(c))continue;
    if(c===522&&text(api.turn_text(n))!==text(api.bell_note(6))&&!text(api.turn_text(n)).includes("all three"))continue;
    prior=n;break;
  }
  const title=tableThings[i],bell=i===3&&read(20,prior)===522;
  const b=button("Then and now · "+title,()=>compareRoom(prior,read(4),title,{mode:bell?5:0}),"quiet wide");
  b.id="tableCompare";side.append(b);
}
function tablePane(){
  const s=read(81);
  if(s===1)side.append(btn(646,"Take the other end","primary wide"));
  if(s===2)side.append(btn(647,"Lean towards the glass","primary wide"));
  if(s===3)side.append(btn(648,"Lay a place for four","primary wide"));
  if(s===4)laidTable();
  if(s===5){
    side.append(btn(648,"Back to the table · "+placeCount(),"primary wide"));
    tableCompare(read(82)-1);
    if(read(82)===4&&read(46)){
      const turn=read(4);
      for(let t=turn-1;t>0;t--)if(read(20,t)===547+read(46)){
        side.append(button("Then and now · Her lock",()=>compareRoom(t,turn,"Her lock",{mode:6}),"quiet wide"));
        break;
      }
    }
    side.append(button("Read Kas’s note",()=>openBook("t0"+read(82)+"a"),"quiet wide"));
  }
  if(s===6)side.append(btn(657,"Move closer","primary wide"));
  if(s===7){
    side.append(btn(658,"Knock once","primary wide"),btn(659,"Three taps · Draw the cloth","control wide"),
      make("p","muted","Or touch her palm. Tap for one knock, hold for three."));
  }
  if(s===9&&read(86)<3){
    const n=3-read(86);
    section("Stay with her",read(86)+" / 3 min");
    side.append(btn(AWAY+1,"Let one minute pass","primary wide"));
    if(n>1)side.append(btn(AWAY+n,"Wait all "+n+" minutes","control wide"));
    side.append(make("p","muted",realTime?"Or leave the game here and come back in "+n+(n===1?" minute.":" minutes."):"Time away is paused in Bell."));
  }
  if(yes(660))side.append(btn(660,s===8?"Lift the cup":"Wait for morning","primary wide"));
  if(yes(661))side.append(btn(661,"Leave the blanket open","primary wide"));
  if(s>=10)side.append(button("Read our story",openAlbum,"control wide"),
    button(myLines.has(read(4))?"Read your line":"Write on your side",()=>openBook("t04b",true),"quiet wide"));
  if(s>=12){
    side.prepend(btn(521,"Knock twice for Kas","primary wide"));
    if(yes(644))side.append(btn(644,"Sail again","quiet wide"));
    else walkButton(read(78),"Walk to Ten’s ferry");
    side.append(button("First night · The blanket",()=>compareRoom(0,read(4),"Her blanket",{mode:0}),"quiet wide"));
  }
  if(s<12){
    const exit=make("details","tableOther");
    const summary=make("summary","","Leave the table");
    const paths=make("div");
    for(const n of adj[0])if(yes(walking(n)))paths.append(btn(walking(n),rooms[n].name,"quiet wide"));
    exit.append(summary,paths);side.append(exit);
  }
}
function tableChime(cmd){
  const notes=[196,247,294,392];
  const sing=(i,t)=>{
    tone(notes[i],.91,t,.061,notes[i]*.985,(i-1.5)*.35);
    tone(notes[i]*2.019,.46,t+.009,.026,notes[i]*2,(i-1.5)*.35);
  };
  if(cmd>=653&&cmd<=656){
    if(read(81)===5)sing(read(82)-1,0);
    else tone(155,.13,0,.067,103);
  }else if(cmd===659||cmd===658){
    for(let i=0;i<(cmd===659?3:1);i++)tone(348,.21,.25*i,.15,89);
  }else if(cmd===660||cmd===645||cmd===657){
    for(let i=0;i<4;i++)sing(read(84,i)>=0?read(84,i):i,i===3?1.22:i*.29);
  }else tone(250,.11,0,.057,118);
}
// On the invitation, treat the glass as the other end of the bell.
// Touch starts on her raised hand. Releasing outside the glass cancels.
// The gesture is transient. Only its completed answer enters the journal.
let palm=null,palmClick=false;
function atPalm(){return !read(99)&&tab==="scene"&&tableHere()&&read(81)===7&&!popup.open}
function clearPalm(){
  if(!palm)return;
  for(const timer of palm.timers)clearTimeout(timer);
  palm=null;
  $("palmPulse").hidden=true;
}
canvas.addEventListener("pointerdown",e=>{
  palmClick=false;
  if(!e.isPrimary||e.button!==0||!atPalm())return;
  const rect=canvas.getBoundingClientRect();
  if((e.clientX-rect.left)/rect.width<.55)return;
  e.preventDefault();
  palmClick=true;
  clearPalm();
  palm={id:e.pointerId,at:performance.now(),timers:[],turn:read(4)};
  canvas.setPointerCapture(e.pointerId);
  const pulse=$("palmPulse");
  const beat=n=>{
    if(!palm)return;
    pulse.textContent=["","•  ·  ·    One knock","•  •  ·    Hold…","•  •  •    Release to cover"][n];
    pulse.hidden=false;
    if(ctx)tone(397,.135,0,.054,143);
  };
  beat(1);
  palm.timers.push(setTimeout(()=>beat(2),420),setTimeout(()=>beat(3),940));
});
canvas.addEventListener("pointerup",e=>{
  if(!palm||palm.id!==e.pointerId)return;
  const rect=canvas.getBoundingClientRect(),ms=performance.now()-palm.at;
  const answer=atPalm()&&read(4)===palm.turn&&e.clientX>=rect.left&&e.clientX<=rect.right&&e.clientY>=rect.top&&e.clientY<=rect.bottom;
  clearPalm();
  if(answer&&(ms<420||ms>=940))go(ms<420?658:659);
});
for(const type of ["pointercancel","lostpointercapture"])canvas.addEventListener(type,clearPalm);
window.addEventListener("blur",clearPalm);
canvas.addEventListener("contextmenu",e=>{if(atPalm())e.preventDefault()});
canvas.addEventListener("click",e=>{
  // A pointer up can redraw the canvas before its click arrives.
  if(e.detail&&palmClick){palmClick=false;e.stopImmediatePropagation()}
},true);
