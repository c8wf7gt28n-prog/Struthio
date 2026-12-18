/* The Second Address. The route, inventory and endings come from the
 * selected native turn. A map or comparison is just a view of that turn. */
let bridgeMap=false;
const wings=["Concourse","Laundry","Cinema","Glasshouse","Terminus"];
const implements8=["Clothesline","Round lens","Film reel","Iron crank"];
const wingTargets=[3,4,2,1];
const runLabels=["Turn the handle","Start the projector","Lift the branch","Light the lamp"];
const addressTitles=["The Second Address","The saucer","Paper flowers","Under the bed","Four bridges",
  "Counterclockwise","Behind the dial","The other side","The only key","An impression","A room of her own",
  "Under my bed","Rim to rim","Eleven minutes"];
const addressVerb=["Lift the cup","Peel back the paper","Open the narrow door","Cross the bridge",
  ...wings.slice(1).map(x=>"Enter the "+x),"Pick up the loose part",...implements8.map(t=>"Try the "+t.toLowerCase()),
  "Run the machine","Return to the clock",...wings.slice(1).map(t=>"Ring · "+t),
  "Approach the ticket window","Give her the only key","Press the key into wax","Go home","Take the envelope","Open it at the Warm Wall"];
const onBridge=()=>!read(0)&&!read(1)&&read(57)>=4&&read(57)<=5;
const bridgeTitle=()=>read(58)?wings[read(58)]:addressTitles[read(57)];
function addressStart(){
  confirmed("Start The Second Address?",()=>{
    if(accept(unpack(addressTape)))resume();
    else problem("The Second Address could not be opened.");
  });
}
function addressInventory(){
  const s=read(57);
  if(!s)return;
  section("The Second Address",bridgeTitle());
  fact("Brass key",s<8?"Inside pocket":s%2?(read(67)>=3?"Cast spare":"Wax impression"):(read(67)>=3?"Returned by water":"Given to Eight"));
  for(let i=0;i<4;i++){
    const target=wingTargets[i];
    if(read(59)&1<<i)fact(implements8[i],read(60)&1<<(target-1)?"Fitted · "+wings[target]:"In her coat");
  }
  if(read(66))fact("Envelope",s>=12?"Opened":"Sealed");
  if(read(61))fact("First crossings",String(read(61)).split("").join("  ·  "));
  if(s>=4)side.append(button("See the four bridges",openBridges,"control wide"));
}
function openBridges(){
  select("map");waterMap=0;bridgeMap=true;drawUI();
}
function crossings(){
  const seq=read(61)?String(read(61)):"";
  const strip=make("div","crossings");
  for(let i=0;i<4;i++){
    const field=make("div",seq[i]?"crossed":"");
    const item=Number(seq[i]);
    if(item && (read(57)>5 || read(57)===5 && i>=4-read(62)))field.classList.add("struck");
    field.append(make("b","",seq[i]||"·"),make("span","",item?wings[item]:""));
    strip.append(field);
  }
  side.append(strip);
}
function addressMap(){
  describe("The Second Address  /  B5-02","Four bridges","The clock marks each bridge once. Kas keeps the ticket in her coat.");
  section("First crossings","In order");crossings();
  for(let i=0;i<4;i++){
    const mask=1<<i;
    const state=read(64)&mask?"Running":read(60)&mask?"Fitted":read(59)&mask?"Part taken":
      String(read(61)).includes(String(i+1))?"Visited":"Unseen";
    const label=(i+1)+"  ·  "+wings[i+1];
    if(yes(587+i)){
      const b=btn(587+i,"","route");
      b.append(make("b","",label),make("small","",state),icon("next"));side.append(b);
    }else fact(label,(read(58)===i+1?"Here · ":"")+state);
  }
  side.append(button("Back to the room",()=>select("scene"),"primary wide"),
    button("Map of Aethelgard",()=>{bridgeMap=false;drawUI()},"control wide"));
}
function addressDestination(){
  const s=read(57),r=read(0);
  if(s!==10&&s!==11)return;
  const dest=read(66)?0:read(65);
  if(dest===r){
    if(r)side.append(btn(606,"Pick up the envelope","primary wide"));
    else side.append(btn(607,"Open the envelope","primary wide"));
  }else{
    const room=rooms[dest];
    const hint=read(66)?"Read the letter at home":wings[Number(String(read(61))[0])]+"  /  "+room.code;
    section("The envelope",hint);
    walkButton(dest,"Walk to the "+room.name);
  }
}
function bridgeDoors(){
  section("Choose a bridge",Array.from({length:4},(_,i)=>(read(64)>>i)&1).reduce((a,b)=>a+b)+" / 4 running");
  const list=make("div","bridgedoors");
  for(let i=0;i<4;i++){
    const m=1<<i,b=btn(587+i,"","control");
    const done=read(64)&m;
    const note=done?"Running":read(60)&m?"Fitted":read(59)&m?"Needs a part":String(read(61)).includes(String(i+1))?"Visited":"Unseen";
    b.append(make("span","coder",pad(i+1)),make("b","",wings[i+1]),make("small",done?"done":"",note));list.append(b);
  }
  side.append(list,button("See the four bridges",openBridges,"quiet wide"));
}
function addressPane(){
  const s=read(57),p=read(58),last=read(20,read(4));
  const recent=last>=583&&last<=607&&last!==606;
  describe("The Second Address   /   "+(p?"Bridge "+pad(p):"B5-02"),bridgeTitle(),
    recent?text(api.line()):text(api.address_note()));
  if(s<4)side.append(btn(583+s,addressVerb[s],"primary wide"));
  else if(s===4&&!p)bridgeDoors();
  else if(s===4){
    const mask=1<<(p-1);
    if(yes(591))side.append(btn(591,"Take the "+implements8[p-1].toLowerCase(),"primary wide"));
    else if(yes(596))side.append(btn(596,runLabels[p-1],"primary wide"));
    else if(!(read(64)&mask)){
      section("Try an object","From her coat");
      const tools=make("div","toolrack");
      for(let i=0;i<4;i++)if(yes(592+i))tools.append(btn(592+i,implements8[i]));
      side.append(tools,make("p","muted","Each room holds a part for another. A wrong fit stays in her pocket."));
    }else{
      const first=firstCrossing(p,read(4));
      if(first>=0)side.append(button("Compare with first crossing",()=>compareRoom(first,read(4),wings[p]),"control wide"));
    }
    side.append(btn(597,"Return to the clock",read(64)&mask?"primary wide":"control wide"));
  }else if(s===5){
    section("First crossings","Ticket");crossings();
    section("Ring the bells",read(62)+" / 4");
    row(...[1,2,3,4].map(i=>btn(597+i,String(i),"control punch")));
    side.append(make("p","muted","Tap a number or press 1–4. A wrong note restarts only the bells."));
  }else if(s===6)side.append(btn(602,addressVerb[19],"primary wide"));
  else if(s===7){
    side.append(btn(603,addressVerb[20],"control wide"),btn(604,addressVerb[21],"control wide"),
      make("p","muted","Kas will remember this choice."));
  }else if(s<10)side.append(btn(605,addressVerb[22],"primary wide"));
  else if(s<12)addressDestination();
  else{
    if(yes(608))side.append(btn(608,"The Night Ferry · Listen at the wall","primary wide"));
    side.append(button("Read her crossings",openBridges,"control wide"),btn(513,"See what Kas is doing","control wide"));
  }
  if(s>=4&&s<10&&p)side.append(button("See the four bridges",openBridges,"quiet wide"));
  section("Warm Wall","Other paths");
}
function firstCrossing(p,pos){
  for(let i=1;i<pos;i++)if(read(20,i)===586+p)return i;
  return -1;
}
function bridgeSound(cmd){
  if(cmd>=598&&cmd<602){
    const f=[294,370,440,587][cmd-598];
    tone(f,1.1,0,.095,f*.997);tone(f*2.01,.64,0,.032,f*2);tone(f*3.02,.28,0,.018,f*3);
    if(read(57)===6)[294,370,440,587].forEach((h,i)=>tone(h,.9,.35+.12*i,.045,h));
  }else if(cmd===596){
    for(let i=0;i<6;i++)tone(96+i*7,.106,i*.1,.07,48);
  }else if(cmd===604||cmd===603||cmd===607){
    tone(336,.6,0,.07,331);tone(cmd===604?504:335,.8,.16,.045,331);
  }else{tone(307,.15,0,.04,65);tone(138,.19,.14,.06,87)}
}
