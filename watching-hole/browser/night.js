/* The night post and the new fast routes use the same action tape as manual play. */
const NSTEP=46080;
const walking=r=>r<512?r:NSTEP+r-512;
const depot=d=>512+96*d;
const districtOf=r=>r>=512?Math.floor((r-512)/96):r>=16?Math.floor((r-16)/31):r;
const floorOf=r=>Math.floor((r-512)/32)%3;
const decks=["Dispatch","Pumpworks","Lodgings"];
const signs=["Knock first","Come in","No callers"];
let atLock=false;
const hasStamp=(d,k)=>read(41,3*d+k);
const orderFor=d=>String(read(43,d)).split("").map(i=>Number(i)-1);
function nextDrop(d){
  for(let k=0;k<3;k++)if(!hasStamp(d,k))return read(42,3*d+k);
  return depot(d);
}
function freshDistrict(d){
  for(let j=0;j<16;j++)if(!read(45,(d+j)%16))return (d+j)%16;
  return -1;
}
function nightMemory(cmd,r){
  if(cmd>=NSTEP)return "Entered "+rooms[r].name;
  if(cmd===544)return "Ticket · "+decks[floorOf(r)];
  if(cmd>=545&&cmd<=547)return "Sent "+(cmd-544)+" · "+districts[districtOf(r)];
  if(cmd>=548&&cmd<=550)return "Door · "+signs[cmd-548];
  if(cmd===551)return "The visitor";
  if(cmd===569)return "The seventeenth envelope";
  return cmd===552?"Mail lift · home":"Mail lift · "+districts[cmd-553];
}
function startPost(){
  confirmed("Start at the Night Post?",()=>{
    if(accept(unpack(openingPost))){
      resume();point=true;drawUI();
    }else problem("The night post sample could not be opened.");
  });
}
function setRoute(dest){
  waypoint=dest;point=true;
  select("scene");window.scrollTo(0,0);
}
function walkHere(target){
  if(!f(4096)||tab==="past"||f(2048))return;
  if(conflict){$("conflictNote")?.scrollIntoView({block:"nearest"});return}
  const path=route(read(0),target).slice(1);
  if(!path.length)return;
  if(path.length+read(5)>20000){problem("This route is longer than the space left in the journal.");return}
  // Each passage is legal, recorded and replayable. No items or decisions are taken.
  for(const next of path){
    const refused=read(19);
    if(api.play(walking(next))!==1){problem(read(19)>refused?"This journal is full. Export it from Saves.":"The passage is shut. The route stops here.");break}
  }
  clockInfo="";waypoint=-1;point=true;
  sounds(walking(target));store();select("scene");
  if(canvas.getBoundingClientRect().top<0)document.querySelector(".liner").scrollIntoView();
}
function walkButton(dest,caption){
  const length=route(read(0),dest).length-1;
  if(length<=0)return;
  const b=button(caption+" · "+length+" "+(length===1?"passage":"passages"),()=>walkHere(dest),"control wide walkall");
  b.dataset.walk=dest;b.disabled=conflict;side.append(b);
}
function postTab(lock=false){
  select("post");atLock=lock;drawUI();
}
function letterButton(d){
  const b=button("Read letter "+pad(d+1)+" · "+districts[d],()=>openBook("l"+pad(d+1)),"primary wide");
  b.dataset.letter=d;return b;
}
function postSlip(d,street){
  const r=read(0);
  const slip=make("div","slip");
  const order=orderFor(d),progress=read(44,d);
  for(let i=0;i<3;i++){
    const k=order[i],n=hasStamp(d,k),destination=street?streetSite(d,k):read(42,3*d+k);
    const b=button("",()=>setRoute(destination),"sliprow");
    b.disabled=!!n||r===destination;
    if(street&&r===destination)b.classList.add("chute");
    b.append(make("span","coder",i+1+"."),make("b","",decks[k]),make("span",n?"holes":"coder",
      n?"● ".repeat(n).trim():r===destination?"Here":rooms[destination].code+" →"));
    b.setAttribute("aria-label",decks[k]+(n?" ticket, "+n+(n===1?" hole":" holes"):r===destination?", here":", route to "+rooms[destination].code));
    if(progress>i)b.classList.add("sent");
    slip.append(b);
  }
  side.append(slip);
}
function postDial(d,first){
  const progress=read(44,d);
  side.append(make("p","muted","Read the slip from top to bottom. Send each hole count in turn. A wrong number resets the dial."));
  section("Dial the count",progress+" / 3");
  row(...[1,2,3].map(i=>btn(first+i-1,String(i),"control punch")));
}
function casePanel(d){
  const r=read(0),solved=read(45,d),atDesk=r===depot(d);
  section("Night post "+pad(d+1),districts[d]);
  if(solved){
    side.append(letterButton(d));
    if(yes(552))side.append(btn(552,"Ride the mail lift home","control wide"));
    else walkButton(depot(d),"Walk to the mail lift");
    side.append(button("See all rounds",()=>postTab(),"quiet wide"));return;
  }
  if(yes(544))side.append(btn(544,"Take the punched ticket","primary wide"));
  postSlip(d,false);
  if(yes(545))postDial(d,545);
  else if(!yes(544)){
    const dest=nextDrop(d);
    if(waypoint<0||waypoint===dest)
      walkButton(dest,dest===depot(d)?"Return to Dispatch":"Walk to "+rooms[dest].code);
    if(atDesk)side.append(make("p","muted","The stairs connect rooms 01, 33 and 65. Choose a row on the slip to mark a route."));
  }
}
function lockPane(){
  const r=read(0),done=read(40),plate=read(46);
  const last=read(20,read(4));
  describe("B5-02   /   The inside of the door",read(48)?"Six minutes":plate?signs[plate-1]:"Her own lock",
    (last>=548&&last<=551||last===569)?text(api.line()):
    done<4?"A brass corner comes away from each of the first four envelopes. Fit them together to make the case for a lock.":
    !plate?"Four corners round a keyhole. I hold it up to the door. There are three signs left in the box.":
    read(48)?"The time sheet is pinned to the door. She's put her own name in the box for tomorrow.":"The key hangs where I can reach it from the chair. I hear a shoe scrape on the mat.");
  section("Letters delivered",done+" / 16");
  if(done>=4){
    if(r===0){
      if(yes(569))side.append(btn(569,"Open the last envelope","primary wide"));
      section("Offer a door sign");
      row(...signs.map((s,i)=>btn(548+i,(plate===i+1?"✓ ":"")+s,"control sign")));
      if(yes(551))side.append(btn(551,"Listen for a visitor","primary wide"));
      side.append(make("p","muted","You can change the sign at home. Kas decides when to draw the bolt."));
    }else if(yes(679))side.append(btn(679,"Ride the mail lift home","primary wide"));
    else if(yes(552))side.append(btn(552,"Ride the mail lift home","primary wide"));
    else walkButton(0,"Walk back to the bench");
  }else side.append(make("p","muted",surfacePost()?
    "Take the three tickets beside the copper plates. At room 01, dial the hole counts in the order on the slip.":
    "Find a ticket on each floor of a district. Use its three tickets at Dispatch to release a letter."));
}
function postalPane(){
  const r=read(0),count=read(40);
  if(!f(4096)){
    describe("Beyond the shutter   /   Chapter two","The Night Post","The letters keep coming for Eight. Someone has to take them round. At every copper plate, a ticket sticks out of the wall.");
    side.append(make("p","goal","In the main story, return from the false exit and let Kas open the shutter. Or begin this chapter with a sample save."));
    side.append(button("Start the district post",surfaceStart,"primary wide"));
    section("Optional · Deep routes","1,536 rooms");
    side.append(button("Start at the Night Post",startPost,"control wide"),button("Back to the room",()=>select("scene"),"quiet wide"));
    return;
  }
  side.append(button(atLock?"All sixteen rounds":"See her door · "+Math.min(count,4)+" / 4 corners",()=>{atLock=!atLock;drawUI()},"control wide"));
  if(atLock){lockPane();return}
  const street=surfacePost(),desk=street?streetDesk:depot;
  describe("Night Post   /   "+count+" of 16 letters",street?"District rounds":"Deep routes",street?
    "The post runs up the walls. Collect a ticket beside each copper plate in rooms 06, 22 and 31. Dial the counts in room 01.":
    "Every district has three floors beneath it. The three dots track tickets. An envelope means the letter has come through.");
  if((count>=4&&!read(46))||(count===16&&!read(48)))
    side.append(button(count===16?"The seventeenth envelope":"The lock is ready",()=>{atLock=true;drawUI()},"primary wide"));
  const d=districtOf(r),next=freshDistrict(d);
  if(r>=512){
    side.append(button("Return to "+rooms[r].code,()=>select("scene"),"quiet wide"));
    if(yes(552))side.append(btn(552,"Ride the mail lift home","primary wide"));
  }
  if(street&&r>=16){
    side.append(button("Return to "+rooms[r].code,()=>select("scene"),"quiet wide"));
    if(yes(679))side.append(btn(679,"Ride the mail lift home","primary wide"));
  }
  if(next>=0){
    const dest=street?(r>=16&&d===next?streetTarget(next):desk(next)):
      r>=512&&d===next?nextDrop(next):desk(next);
    if(dest!==r)walkButton(dest,"Walk to "+districts[next]+" · "+rooms[dest].code);
  }
  streetSwitch();
  section("Mark a route",read(50)+" / 48 tickets");
  const list=make("div","list rounds");
  for(let i=0;i<16;i++){
    const n=[0,1,2].filter(k=>hasStamp(i,k)).length;
    const entry=make("div","mailrow");
    const destination=street&&r===desk(i)&&!read(45,i)?streetTarget(i):desk(i);
    const routeButton=button("",()=>setRoute(destination),"route");
    routeButton.append(make("span","coder",(street?"R":"N")+pad(i+1)),make("b","",districts[i]));
    routeButton.disabled=r===destination;entry.append(routeButton);
    if(read(45,i)){
      const letter=button("Letter",()=>openBook("l"+pad(i+1)),"textlink");
      letter.setAttribute("aria-label","Read "+districts[i]+" letter");entry.append(letter);
      const lift=(street?680:553)+i;
      if(yes(lift))entry.append(btn(lift,"Lift","textlink"));
    }else entry.append(make("span","coder",n+" / 3"));
    list.append(entry);
  }
  side.append(list);
  if(r!==0)side.append(button("Route to the Warm Wall",()=>setRoute(0),"quiet wide"));
}
function postalSound(cmd){
  if(cmd===544){tone(2270,.11,0,.04,709);tone(1560,.09,.1,.03,467)}
  else if(cmd>=545&&cmd<=547){
    const v=cmd-544;
    for(let i=0;i<v;i++)tone(380+v*90,.21,.16*i,.12,130);
    if(read(45,districtOf(read(0))))[392,493,587].forEach((h,i)=>tone(h,.75,.55+.21*i,.07,h));
    else if(!read(44,districtOf(read(0))))tone(310,.48,.56,.09,61);
  }else if(cmd===551){
    [0,.31,.63].forEach(t=>tone(144,.24,t,.09,57));tone(510,.32,1.3,.07,67);
  }else{tone(205,.25,0,.12,59);tone(740,.36,.2,.05,179)}
}
