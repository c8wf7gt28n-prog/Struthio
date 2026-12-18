/* Only the chart selection is transient. The engine owns the ferry, the tide,
 * the list of failed doors and everything Kas can remember about Ten. */
let waterMap=0,seaTarget=0;
const land=p=>pad(p)+" · "+districts[p-1];
const tideLabel=()=>(read(70)?"High":"Low")+" tide · "+read(76)+" min";
const atFerry=()=>{
  const s=read(67);
  return !(read(81)&&!read(0))&&s>0&&read(0)===(s<=2||s===11?0:read(78));
};
const freeToSail=()=>atFerry()&&(read(67)===5||read(67)>=13);
const logNames=["The Night Ferry","The cup","Passenger Ten","The landing","The wheelhouse","The Night Ferry",
  "The cabin register","The woman on the platform","Ten minutes","The punch","At the rail","Three cups","The number on the door","The supper run","Ten at the wheel"];
const ferryVerb=cmd=>["The Night Ferry","A fare","Down to the water","The wheel","Cast off",
  ...districts.map(x=>"Sail · "+x),"Turn of the tide","Listen","Open the register",
  ...Array.from({length:8},(_,i)=>"Try cabin "+(i+1)),"Welcome Ten","Punch the fare","Leave her the wheel","Landfall","Sail again"][cmd-608];
function ferryStart(pair){
  confirmed(pair?"Start with Eight at the window?":"Start with Kas alone?",()=>{
    if(accept(unpack(ferryTapes[pair]))&&api.play(608)===1)resume();
    else problem("Could not open this crossing.");
  });
}
function ferryTitle(){
  if(read(1))return read(79)?"Inspection · "+districts[read(79)-1]:rooms[0].views[read(1)].key.replaceAll("_"," ");
  if(freeToSail())return districts[read(68)-1];
  return read(67)===1&&read(57)===13?"At the window":logNames[read(67)];
}
function ferryWord(){
  const s=read(67),voice=read(80);
  if(read(1)&&(voice&read(71)))return voice===1?"f01":voice===2?"f02":"f03";
  return s>=11?"f05":s>=7?"f04":"f00";
}
function describeFerry(){
  const last=read(20,read(4)),v=read(1),s=read(67);
  const recent=last>=608&&last<=644||s===10&&isAway(last);
  const note=recent&&text(api.line())||((!v||freeToSail())&&text(api.ferry_note()));
  const tag=read(79)?"Landing "+pad(read(79)):read(57)===13?"With Eight":"Warm Wall";
  describe("The Night Ferry  /  "+tag,ferryTitle(),note||rooms[read(0)].views[v].purpose);
}
function chart(which){
  if(tab!=="map")select("map");
  bridgeMap=false;waterMap=which;survey=false;drawUI();
  if(canvas.getBoundingClientRect().top<0)document.querySelector(".liner").scrollIntoView();
}
function choosePort(p){
  seaTarget=p===read(68)?0:p;drawUI();
}
function touchChart(e){
  const rect=canvas.getBoundingClientRect(),x=(e.clientX-rect.left)*800/rect.width,y=(e.clientY-rect.top)*480/rect.height;
  if(seatTap(x,y))return;
  if(tab==="map"&&waterMap===9&&freeToSail()){
    for(let i=0;i<16;i++)if(Math.abs(x-68-i%4*122)<=52&&Math.abs(y-64-116*Math.floor(i/4))<=50){
      choosePort(i+1);return;
    }
  }
  if((tab==="map"&&waterMap===16||tab==="scene"&&!read(1))&&read(67)===6&&atFerry()){
    for(let i=0;i<8;i++)if(Math.abs(x-182-104*(i%2))<=50&&Math.abs(y-(i<4?360:213)-(i&2)*29)<=26){
      go(632+i);return;
    }
  }
  zoom();
}
// Each edge is navigable now or after one tide turn. Find a shortest route
// through the grid, breaking equal lengths in favour of an open first leg.
function firstLeg(to){
  const start=read(68),queue=[start],seen=new Set(queue),leg=[];
  for(const a of queue){
    for(const status of [1,0])for(let b=1;b<=16;b++){
      if(seen.has(b)||read(77,100*a+b)!==status)continue;
      seen.add(b);queue.push(b);leg[b]=leg[a]||b;
      if(b===to)return leg[b];
    }
  }
  return 0;
}
function clues(){
  const seen=read(71),code=read(72);
  section("Traces of Ten",String(seen.toString(2).split("1").length-1)+" / 3");
  for(const [i,p,one,two] of [[1,4,"Lower","Upper"],[2,11,"Port","Starboard"],[4,15,"Bow","Stern"]]){
    const name=land(p);
    if(seen&i)fact(name,code&(4/i)?two:one);
    else if(freeToSail()&&p!==read(68)){
      const b=button("",()=>{seaTarget=p;chart(9)},"route");
      b.append(make("b","",name),make("small","","Plot"),icon("next"));side.append(b);
    }else fact(name,p===read(68)?"Inspect":"Unheard");
  }
}
function ferryInventory(){
  section("The Night Ferry",read(57)===13?"With Eight":"Alone");
  if(read(67)>=2)fact("Fare",read(67)===9||read(67)===11||read(67)===13?"Punched":read(67)===12||read(67)===14||read(75)===10?"Burnt":"Passenger Ten");
  if(read(68)){
    fact("Tied at",land(read(68)));
    fact("Landings reached",read(69).toString(2).split("1").length-1+" / 16");
    clues();
    side.append(button("Tide chart",()=>chart(9),"control wide"));
    if(read(67)>=5)side.append(button("Cabin register",()=>chart(16),"control wide"));
  }
}
function cabins(){
  section("Choose a cabin","1 — 8");
  for(const start of [5,1]){
    const buttons=[];
    for(let i=start;i<start+4;i++){
      const out=read(73)&(1<<(i-1));
      const b=btn(631+i,out?"× "+i:String(i),"control punch");
      b.setAttribute("aria-label","Cabin "+i+(out?", ruled out":""));
      buttons.push(b);
    }
    row(...buttons);
  }
  side.append(make("p","muted","Upper deck above, lower deck below. Port is the top row on each deck. The bow points left."));
}
function sailPanel(){
  const p=read(68),s=read(67);
  if(seaTarget===p)seaTarget=0;
  if(s===5&&(read(80)&~read(71)))side.append(read(1)?btn(630,"Listen for Ten","primary wide"):btn(513,"Inspect this landing","primary wide"));
  if(yes(631))side.append(btn(631,"Open the cabin register","primary wide"));
  if(s===5&&read(71)===7&&p!==8&&!seaTarget)
    side.append(button("Plot a course to 08 · Terminal Nine",()=>{seaTarget=8;chart(9)},"primary wide"));
  if(seaTarget){
    const leg=firstLeg(seaTarget);
    section("Course",land(seaTarget));
    side.append(yes(612+leg)?btn(612+leg,"Sail to "+land(leg),"primary wide"):btn(629,"Wait "+read(76)+" min for "+land(leg),"primary wide"),
      button("Clear course",()=>choosePort(0),"help"));
  }
  section("Channels",tideLabel());
  const list=make("div","bridgedoors");
  for(let i=1;i<=16;i++){
    const state=read(77,p*100+i);
    if(state<0)continue;
    const b=btn(612+i,"");
    b.append(make("span","coder",pad(i)),make("b","",districts[i-1]),
      make("small",state?"done":"",state?"Open · 15 min":"Closed"));
    list.append(b);
  }
  side.append(list,btn(629,"Wait for the tide · "+read(76)+" min","control wide"));
}
function backToFerry(){
  const s=read(67);
  if(s<3||s===11)walkButton(0,"Return to the Warm Wall");
  else walkButton(read(78),"Walk back to the ferry · "+pad(read(68)));
}
function waterPlan(){
  const s=read(67),p=read(68);
  if(waterMap===9){
    describe("The Night Ferry  /  Tide chart",land(p),(freeToSail()?"Tap a landing to plot a course. ":"The ferry is tied here. ")+"Solid lines are open. Dotted lines open when the tide turns.");
    if(freeToSail())sailPanel();
    else if(!atFerry())backToFerry();
    else side.append(button("Back to the ferry",()=>select("scene"),"primary wide"));
    if(s>=5){
      clues();
      side.append(button("Cabin register",()=>chart(16),"control wide"));
    }
    if(freeToSail()){
      const sel=make("select","control wide");
      sel.setAttribute("aria-label","Plot a course");
      sel.append(new Option("Plot a course…","0"));
      for(let i=1;i<=16;i++)sel.append(new Option(land(i),String(i)));
      sel.value=String(seaTarget);sel.onchange=()=>choosePort(Number(sel.value));side.append(sel);
    }
  }else{
    describe("The Night Ferry  /  Terminal Nine","Cabin register",s>=7?"Passenger Ten · Cabin "+(1+read(72)):"The horn tells you which deck. The weir gives the side, the bell the end.");
    if(s===6&&atFerry())cabins();
    else if(yes(631))side.append(btn(631,"Open the cabin register","primary wide"));
    clues();side.append(button("Tide chart",()=>chart(9),"control wide"));
  }
  side.append(button("Map of Aethelgard",()=>chart(0),"control wide"),button("Back to the room",()=>select("scene"),"quiet wide"));
}
function ferryPane(){
  const s=read(67);
  if(!atFerry()){backToFerry();return}
  if(!freeToSail()&&read(1)){side.append(btn(512,"Back to The Night Ferry","primary wide"));return}
  if(s<=4)side.append(btn(608+s,["","Look in her boot",read(57)===13?"Walk to Copper Roofs":"Walk to Chalk Quay","Take the wheel","Cast off"][s],"primary wide"));
  else if(freeToSail()){
    sailPanel();
    row(button("Tide chart",()=>chart(9)),btn(read(1)?512:513,read(1)?"Wide view":"Look closer"));
    if(s===5)clues();
  }else if(s===6){cabins();clues()}
  else if(s===7)side.append(btn(640,"Help Ten aboard","primary wide"));
  else if(s===8)side.append(btn(641,"Punch her ticket","control wide"),btn(642,"Give her ten minutes alone","control wide"));
  else if(s===10&&read(75)<10){
    const left=10-read(75);
    section("Leave her the wheel",read(75)+" / 10 min");
    side.append(btn(AWAY+left,"Let "+left+(left===1?" minute":" minutes")+" pass","primary wide"),
      make("p","muted","Or leave the game here and come back later with time away enabled."));
  }else if(s===9||s===10)side.append(btn(643,s===9?"Take her home":"Read the number on the door","primary wide"));
  else side.append(btn(644,"Sail again","primary wide"));
  section("Ashore",rooms[read(0)].name);
}
function waterSound(cmd){
  if(cmd===630){
    const n=read(80),freq=n===1?(read(72)&4?440:220):n===2?311:587;
    // The direction of the gate is audible in headphones. All clues are
    // still legible on the register, including on a mono or silent device.
    const pan=n===2?((read(72)&2) ? .84 : -.84):0;
    tone(freq,.86,0,.08,freq*.99,pan);tone(freq*2.01,.53,.012,.035,freq*2,pan);
    if(n===4&&read(72)&1)tone(freq,.75,.29,.08,freq*.99);
  }else if(cmd===641||cmd===609||cmd>=632&&cmd<640){
    tone(640,.039,0,.1,145);tone(230,.07,.068,.075,105);
  }else if(cmd>=612&&cmd<=629){
    tone(146,.87,0,.063,144);tone(219,.72,.09,.042,216);
  }else{
    tone(330,.44,0,.058,328);tone(247,.71,.22,.058,246);
  }
}
