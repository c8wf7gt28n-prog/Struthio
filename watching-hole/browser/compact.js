/* Street rounds are the default presentation of the Night Post.
 * Deep routes are available from Post. Switching the map never edits a
 * ticket, opens a letter or spends a turn. Every passage remains playable. */
let deepPost=false;
const surfacePost=()=>!deepPost&&read(0)<512;
const streetDesk=d=>read(114,d);
const streetSite=(d,k)=>read(112,3*d+k);
function compactVerb(cmd,r){
  if(cmd===675)return "Ticket · "+rooms[r].code+" · "+decks[read(113,r)%3];
  if(cmd<=678)return "Sent "+(cmd-675)+" · "+districts[districtOf(r)];
  if(cmd===679)return "Mail lift · home";
  return "Mail lift · "+rooms[r].code;
}
function surfaceStart(){
  confirmed("Start the district post?",()=>{
    if(!accept(unpack(surfaceTape))){problem("The district post sample could not be opened.");return}
    if(api.play(streetDesk(0))!==1){problem("The first district could not be reached.");return}
    resume();
  });
}
function setPostDepth(deep){
  if(!deep&&read(0)>=512)return;
  deepPost=deep;
  point=false;waypoint=-1;
  store();postTab();
}
function streetTarget(d){
  const missing=orderFor(d).filter(k=>!hasStamp(d,k));
  return missing.length?streetSite(d,missing[0]):streetDesk(d);
}
/* At the desk and the three chutes Kas can read the complete slip.
 * Elsewhere leave room for the local actions and the passage list. */
function surfacePanel(r){
  const d=districtOf(r),desk=streetDesk(d),atDesk=r===desk;
  if(!atDesk&&read(113,r)<0)return;
  if(read(45,d)){
    if(!atDesk)return;
    section("Letter delivered",districts[d]);
    side.append(letterButton(d));
    if(yes(679))side.append(btn(679,"Ride the mail lift home","control wide"));
    side.append(button("See all rounds",()=>postTab(),"quiet wide"));
    return;
  }
  section(atDesk?"Dispatch":"Ticket chute",rooms[desk].code+" · "+districts[d]);
  if(yes(675))side.append(btn(675,"Take the punched ticket","primary wide"));
  postSlip(d,true);
  if(yes(676))postDial(d,676);
  else if(!yes(675)){
    const dest=streetTarget(d);
    if(waypoint<0||waypoint===dest)
      walkButton(dest,dest===desk?"Return to Dispatch":"Walk to "+rooms[dest].code);
    if(atDesk)side.append(make("p","muted","Take a ticket beside each copper plate. Tap a line to mark the route. Bring all three back here."));
  }
}
function streetSwitch(){
  const r=read(0);
  if(r>=512){
    const dest=streetDesk(districtOf(r));
    walkButton(dest,"Climb to "+rooms[dest].code);
    side.append(make("p","muted","At street level, open Post to switch to district rounds."));
    return;
  }
  if(surfacePost()){
    side.append(button("Open the deep routes",()=>setPostDepth(true),"quiet wide"),
      make("p","muted","Optional · 1,536 rooms below the streets. Both ends of a chute hold the same ticket."));
  }else{
    side.append(button("Return to district rounds",()=>setPostDepth(false),"quiet wide"),
      make("p","muted","Stay in the 512 rooms above. Your tickets and letters go with you."));
  }
}
