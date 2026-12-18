/* The Hours Between. Only the engine can change a room. A timed watch
   performs ordinary, saved quarter-hour commands while this page is open. */
const skyNames=["Clear","Drizzle","Rain","Squall"], lightNames=["Night","Dawn","Day","Dusk"],
  machineNames=["Idle","Starting","Working","Slowing"],dampNames=["Dry","Damp","Wet","Soaked"],
  stemNames=["Empty trough","In the soil","First green","A sapling","In flower"],
  fieldNames=["Water","Moths","Mineral","Machinery","Quiet","Garden"],
  actNames=["The Hours Between","A quarter hour","One hour","Six hours","First light","Set a pan","Collect water","Open the joint","Mend the drain","Field note","Three pips","Plant a pip","Fit the wick","A paper wing","Pick the pear","Two halves","Prune","Hours","Mark a repair","Cancel the repair","Kas’s rounds","Listen to the pipes","Spare bulb","Cool the line"];
const hourVerb=c=>c>=740?visitsVerb(c):actNames[c-712]||"The Hours Between";
// This is a camera preference only. Looking around costs no simulated time.
let hourBearing=-1;
function turnHours(dir){
  if(read(154))return;
  const art=read(141)>=0;
  hourBearing=art?((hourBearing+1+dir+5)%5)-1:(Math.max(hourBearing,0)+dir+4)%4;
  drawUI();
}
function hoursWalk(dest,label){
  const n=route(read(0),dest).length-1;if(n<1)return;
  const b=button(label+" · "+n+(n===1?" passage":" passages"),()=>{
    walkHere(dest);
    if(read(0)===dest&&yes(729))go(729);
  },"control wide walkall");
  b.dataset.walk=dest;side.append(b);
}
let watchClock=null,watchLeft=0,watchTarget=0,watchBegan=0;
function startHours(orchard){
  confirmed(orchard?"Start in the Salt Orchard?":"Start The Second Cup?",()=>{
    if(accept(unpack(ferryTapes[1]))&&(orchard?[712,2,4,140,729]:[712]).every(c=>api.play(c)===1))resume();
    else problem("The clock at the Warm Wall could not be started.");
  });
}
function hourSound(c){
  if(!ctx)return;
  if(c>=747&&c<=749){for(let i=0;i<c-746;i++)tone(180,.12,i*.25,.14,80);return}
  if(c===744||c===745){tone(127,.34,0,.12,73);tone(102,.16,.18,.1,86);return}
  if(c===724||c===718){for(let i=0;i<3;i++)tone(650+i*120,.16,.2*i,.048,1120);return}
  if(c===726||c===727||c===750){[296,444,512].forEach((n,i)=>tone(n,1.6,.3*i,.045,n-8));return}
  tone(185,.09,0,.065,70);tone(254,.07,.1,.035,165);
}
function stopWatch(){
  clearTimeout(watchClock);watchClock=null;watchLeft=0;
  const b=$("watchShift");if(b)b.textContent="Watch a shift";
}
function runShift(){
  if(watchLeft){stopWatch();return}
  if(hourBearing<0)hourBearing=0;
  watchLeft=24;watchTarget=read(0);watchBegan=read(4);
  function tick(){
    if(!watchLeft||popup.open||document.hidden||tab!=="scene"||read(4)!==watchBegan||read(0)!==watchTarget||
       !yes(713)||!read(0)&&read(150)>=4){stopWatch();return}
    const old=read(150),fruit=read(133,watchTarget);
    watchLeft--;go(713);watchBegan=read(4);
    if((!watchTarget&&read(150)!==old)||read(133,watchTarget)!==fruit){
      stopWatch();hourBearing=-1;drawUI();return;
    }
    if(!watchLeft){stopWatch();return}
    watchClock=setTimeout(tick,1650);
  }
  tick();
}
document.addEventListener("visibilitychange",()=>{if(document.hidden)stopWatch()});
document.addEventListener("click",e=>{if(watchLeft&&!e.target.closest("#watchShift"))stopWatch()},true);
// Any key stops a shift. Enter or Space on Stop watching stops it here and keeps the button from
// starting another, even when a tick rebuilt the button while Space was down. A held Enter that
// started the shift doesn't stop it.
document.addEventListener("keydown",e=>{
  if(!watchLeft)return;
  if(e.target.id==="watchShift"&&(e.key==="Enter"||e.key===" ")){e.preventDefault();if(e.repeat)return}
  stopWatch();
},true);
function hoursBar(r,closed){
  const el=$("hoursBar");el.replaceChildren();
  el.hidden=closed||!read(120)||r>=512||!["past","scene","map"].includes(tab);
  if(el.hidden)return;
  const clock=make("div","hourWeather");
  const gauge=make("div","hourGauge");
  const d=r<16?r:Math.floor((r-16)/31);
  for(let j=0;j<16;j++){
    const a=make("i",j===d?"hot":"");a.style.height=(3+5*read(130,j))+"px";gauge.append(a);
  }
  gauge.setAttribute("aria-hidden","true");
  clock.append(gauge,make("span","",lightNames[read(123)]+" · "+skyNames[read(130,r)]));
  const b=button("Weather dial",openWeather,"hourDial");b.id="openWeather";
  b.append(icon("next"));el.append(clock,b);
  if(tab==="scene"&&read(99)===13){
    const id=read(141),name=id<0||hourBearing>=0?"Cutaway  ·  "+angles[Math.max(0,hourBearing)]:id>=337?["The tea caddy","The long floor","Inside the brass tube","A needle and a lamp","The letter comes back","The two ends meet","Above the flood","A sky indoors"][id-337]:id>=329&&read(181)?lifeTask(read(181)-1):id<=320?visitsTitle():["Salt bed","First green","Paper wings","In flower","Three pips","The wick","A visitor","The pear"][id-321];
    $("viewText").replaceChildren(make("b","","Hours"),make("span","",name));
    canvas.setAttribute("aria-label",rooms[r].name+" · "+name);
  }
}
function hourButton(c,label,style="control wide"){
  if(yes(c))side.append(btn(c,label||hourVerb(c),style));
}
function hint(s){side.append(make("p","layerHint",s))}
function gardenPanel(r){
  const stage=read(129,r),pan=read(127,r),growing=read(135,r),
    fruit=read(133,r),picked=read(137,r),sticky=read(172,r),light=read(97,r)||read(96,r)===2;
  if(!stage&&r!==140&&!yes(723))return;
  const phase=picked?"Harvested":fruit?"Ripe":stemNames[stage];
  section(r===140?"Salt Orchard":"Pear garden",phase);
  if(yes(722)){hourButton(722,"Open the folded paper","primary wide");return}
  if(!stage){
    if(yes(723))hourButton(723,"Plant a pip here",r===140?"primary wide":"control wide");
    return;
  }
  const progress=make("div","growth");
  progress.setAttribute("role","meter");progress.setAttribute("aria-label","Growth");
  progress.setAttribute("aria-valuemin","0");progress.setAttribute("aria-valuemax","36");
  progress.setAttribute("aria-valuenow",String(read(134,r)));
  for(let j=0;j<36;j++)progress.append(make("i",j<read(134,r)?"sprouted":""));
  side.append(progress);
  if(picked){
    if(read(142)){
      hint("Eight visits the Warm Wall each day. Keep a pear to share when you hear her at the door.");
      if(r!==0)hoursWalk(0,"Take a pear home");
    }else hint("A little pruning starts the next crop.");
    hourButton(728,"Prune the branches");return;
  }
  if(fruit){hourButton(726,"Pick the pear","primary wide");return}
  if(!growing){
    if(!pan){hint("The wick needs a water supply. Set a pan under the leak.");hourButton(717,"Set out an enamel pan","primary wide")}
    else if(pan<2){
      hint("The button’s showing. Give condensation up to 90 minutes to cover it, or collect water from wet stone.");
      hourButton(718,"Catch the run-off","primary wide");
    }else hourButton(724,"Feed the cotton wick through the tap","primary wide");
    return;
  }
  if(sticky){
    hint(sticky===2?"The steam is scorching the leaves. Shut the heat and water off at the branch.":"The trough is too wet. Mend the drain, cool the line or wait for the storm to pass.");
    hourButton(735,"Cool and drain this branch");
    if(yes(720))hourButton(720,"Pack the drain with wool");
  }
  if(yes(725))hourButton(725,"Follow the white moth","primary wide");
  if(!light&&!read(136,r)){
    hint("Moths find a lit tree from dusk until dawn. Leave the tin lamp or turn on the spare bulb.");
    hourButton(734,"Light the little bulb");
  }
  const pollen=read(136,r)?"Pollen on the leaves":light?"Light for moths":"Waiting for a moth";
  side.append(make("div","hourStats","Wick fitted  ·  "+pollen));
  if(stage===4&&!read(136,r))hint("The blossoms are open. A moth has to carry pollen before fruit can set.");
}
function dayWork(r,garden){
  const pan=read(127,r),high=read(128,r),job=read(144),latest=read(145),
    wet=dampNames[read(122,r)],shift=machineNames[read(124,r)];
  section("At this address",wet+" · "+shift);
  const bar=make("div","hourWork");
  const add=(c,label)=>{if(yes(c))bar.append(btn(c,label))};
  if(!garden||read(135,r)||!read(129,r)){
    add(717,"Set a pan");add(718,"Fill the pan");if(!side.querySelector('[data-cmd="720"]'))add(720,"Mend drain");add(719,"Loosen cap");
  }
  add(721,"Take a note");
  if(job<0)add(730,"Leave a job");
  if(bar.children.length)side.append(bar);
  if(pan||high)hint([pan?["","Empty pan","Half a pan","Full pan"][pan]:"",high?"Mended drain":""].filter(Boolean).join("  ·  "));
  if(job>=0){
    hint("Kas has the spanner for "+rooms[job].code+". She needs an hour away, longer for distant repairs. She takes familiar passages and comes back. "+(read(146)?read(146)+" minutes of preparation recorded.":""));
    row(btn(1084,"Leave for 1h"),btn(1384,"6 hours"),btn(731,"Cancel job","quiet"));
  }
  if(latest>=0)hint("Last repair at "+rooms[latest].code+" · "+rooms[latest].name+". A new observation is in her field notes.");
  if(read(180)===1)return;
  const nos=read(171);
  hourButton(732,nos?"Call off independent rounds":"Let Kas choose her rounds","quiet wide");
  if(nos){
    hint("Over a break of 90 minutes or more, Kas checks one nearby room she knows, favouring damp stone and loose joints.");
    hourButton(1114,"Leave for 90 minutes");
  }
}
function fieldBook(r){
  const card=make("details","fieldBook"),found=[];
  for(let n=0;n<512;n++)if(read(139,n))found.push(n);
  if(!found.length)return;
  card.append(make("summary","", "Field notes  ·  "+found.length+(found.length===1?" room":" rooms")));
  const menu=make("select","control wide");
  menu.setAttribute("aria-label","Field notes by room");
  for(const n of found)menu.add(new Option(rooms[n].code+"  ·  "+rooms[n].name,n));
  const most=Math.floor(read(148)/6);
  menu.value=String(found.includes(r)?r:found.includes(most)?most:found[0]);
  const leaves=make("div","fieldLeaves");
  function turn(){
    leaves.replaceChildren();
    const n=Number(menu.value);
    for(let j=0;j<6;j++)if(read(139,n)&(1<<j))leaves.append(make("b","",fieldNames[j]),make("p","",text(api.note_at(n,j))));
    if(r!==n)leaves.append(button("Mark this route",()=>setRoute(n),"control wide"));
  }
  menu.onchange=turn;turn();card.append(menu,leaves);side.append(card);
}
function hoursScene(r){
  const c=read(20,read(4)),p=read(150),b=read(129,r),garden=r===140||b;
  const end=c>=740&&c<=751,reading=text(api.line());
  const isCup=c<752&&!r&&(end||![717,718,719,720,721,723,724,725,726,727,728,730,731,732,734,735].includes(c));
  const name=isCup?visitsTitle():r===140?"Salt Orchard":rooms[r].name;
  const copy=isCup?visitsLine():r===140&&!b&&!(read(140)&1)&&(c===729||c===140)?"A channel through the salt ends at an empty iron bowl. A scrap of paper is tucked beneath its rim.":reading||rooms[r].views[0].purpose;
  const last=read(181)-1,recorded=last>=0&&isAway(c)&&!read(154)&&api.episode(last,0)===read(4);
  if(recorded)describe(rooms[r].code+"  /  "+rooms[r].name,lifeTitle(last),lifeLine(last));
  else describe("The Hours Between  /  "+rooms[r].code,name,copy);
  if(!read(154)){
    const idx=read(141),v=make("div","hourCamera");
    const lens=(i,t)=>{
      const on=(idx<0?Math.max(0,hourBearing):hourBearing)===i;
      const b=button(t,()=>{hourBearing=i;drawUI()},"lens");
      b.setAttribute("aria-pressed",String(on));b.dataset.bearing=i;v.append(b);
    };
    if(idx>=0)lens(-1,"Portrait");
    angles.forEach((dir,i)=>lens(i,dir));side.append(v);
  }
  herTime(r,c);
  if(!r){
    if(yes(727))hourButton(727,"Share a pear with Eight","primary wide");
    visitsPanel();if(read(154))return;
  }
  returnLetter(r,c);
  gardenPanel(r);
  if(!r&&(read(140)&1)===0&&p===7)hoursWalk(140,"Visit the Salt Orchard");
  if(!r&&read(142)&&!read(152,0))hint("There’s a pear in her coat. Eight will have to be here to share it.");
  section("Let time pass",read(174,r)+" min to the next reading");
  row(...["15 min","1 hour","6 hours","Dawn"].map((s,i)=>btn(713+i,s,"control"))).classList.add("hourSteps");
  const live=(r||p<4)&&!read(154);
  if(live){
    const b=button(watchLeft?"Stop watching  ·  "+watchLeft:"Watch a shift",runShift,"quiet wide");
    b.id="watchShift";side.append(b);
    hint("Watch advances up to six hours in saved quarter-hour steps. It pauses for company or ripe fruit.");
  }
  if(r===0&&(p!==7||(read(140)&1)))hoursWalk(140,read(140)&1?"Return to the Salt Orchard":"Walk to the Salt Orchard");
  if(r===140&&(!read(137,r)||!read(142)))hoursWalk(0,"Walk home");
  treeBook(r);
  dayWork(r,garden);
  fieldBook(r);
  if(yes(733))hourButton(733,"Wait for the next weather reading","quiet wide");
  if(yes(707))hourButton(707,"Passage to "+rooms[read(109,r)].name,"primary wide");
  if(r!==0&&r!==140)hourButton(710,"Back to story");
  if(point&&waypoint>=0&&waypoint!==r){
    if(!side.querySelector('[data-walk="'+waypoint+'"]'))hoursWalk(waypoint,"Walk to "+rooms[waypoint].code);
    side.append(button("Clear the route",()=>{point=false;waypoint=-1;drawUI()},"quiet wide"));
  }
  passages(r);
}

// Reconstruct a short return letter from the tape. Its two edges are the
// turns the player actually saw. Nothing in the middle of a shutter is read.
function returnLetter(r,cmd){
  const end=read(4),away=isAway(cmd),arrival=cmd===729&&end>1&&read(20,end-1)===r;
  if(end<1||read(154)||(!away&&!arrival&&![714,715,716,733].includes(cmd)))return;
  let t=end-1;
  if(arrival){
    --t;
    while(t>0&&read(21,t)!==r)t--;
    if(!t)return;
  }
  const oldest=t,keys=[128,127,129,133,136,137,139,152,153,125,126,122,124,130,156,160,147,145];
  function snapshot(){
    if(!read(120)||read(154)||f(2048))return null;
    const sites=new Set([r]);
    if(!arrival){
      for(let a=0;a<512;a++)if(read(127,a)||read(129,a)||a===read(144)||a===read(145))sites.add(a);
      sites.add(0);
    }
    return {minute:read(3),sites:new Map(Array.from(sites,n=>[n,keys.map(k=>read(k,n))]))};
  }
  let past;
  try{if(!api.recall(oldest))return;past=snapshot()}
  finally{api.recall(end)}
  if(!past)return;
  const minutes=read(3)-past.minute;if(minutes<15)return;
  const reports=[];
  // A site first worked by Kas on this trip can be compared only if the
  // player already knew it on the earlier turn.
  if(read(147)>past.sites.get(r)[16]&&read(145)>=0&&!past.sites.has(read(145))&&!arrival){
    const n=read(145);let known=false;
    for(let i=oldest;i>=0;i--)if(read(21,i)===n){known=true;break}
    if(known)try{if(api.recall(oldest))past.sites.set(n,keys.map(k=>read(k,n)))}finally{api.recall(end)}
  }
  for(const [n,a] of past.sites){
    const b=keys.map(k=>read(k,n)),changes=[];
    let rank=n===r?5:0;
    const add=(weight,s)=>{rank+=weight;changes.push(s)};
    if(n===b[17]&&a[16]!==b[16])add(90,"Kas came back with the spanner");
    if(!n&&b[14]>a[14]){
      const visits=b[14]-a[14];
      add(65,visits===1?"Eight called":visits+" visits from Eight");
      if(read(150)===3)add(24,cupTraces[b[15]]+" left behind");
    }
    if(!a[3]&&b[3])add(90,"a pear is ripe");
    if(a[2]!==b[2])add(60,stemNames[b[2]].toLowerCase());
    if(!a[4]&&b[4])add(40,"pollen on the leaves");
    if(!a[0]&&b[0])add(40,"the drain is holding");
    if(a[1]!==b[1])add(34,["pan lifted","an empty pan","half a pan","a full pan"][b[1]]);
    if(a[6]!==b[6])add(32,"a new field note");
    if(a[10]<b[10])add(12,"a fresh rim of salt");
    if(a[9]!==b[9])add(4,b[9]===0?"the moths left":b[9]===1?"one white moth":b[9]+" moths");
    if(a[11]!==b[11])add(3,dampNames[a[11]].toLowerCase()+" → "+dampNames[b[11]].toLowerCase());
    if(a[12]!==b[12])add(2,["the motor stopped","the motor caught","the motor is running","the motor is slowing"][b[12]]);
    if(a[13]!==b[13])add(1,skyNames[b[13]].toLowerCase()+" at the inlet");
    if(changes.length)reports.push({n,rank,changes});
  }
  if(!reports.length)return;
  reports.sort((a,b)=>b.rank-a.rank||a.n-b.n);
  const note=make('div','returnLetter');
  note.append(make('div','hourStats',(away?'While you were away':arrival?'Since your last visit':'Across the house')+'  ·  '+duration(minutes)));
  for(const {n,changes} of reports.slice(0,3)){
    const b=button("",()=>openStrata(n,oldest),"quiet wide");
    b.dataset.compare=n;
    b.append(make("strong","",rooms[n].code+"   "+rooms[n].name),make("span","",changes.slice(0,3).join(" · ")),icon("next"));
    b.title="Compare this address with turn "+oldest;
    note.append(b);
  }
  side.append(note);
}

function orchardLetter(n){
  const place=rooms[n].name;
  return "Eight asked for directions to "+place+". I started with the old way. Count the doors. Mind the broken stair. Keep your left hand on the pipe. Then I crossed the lot out. “Turn left at the pear tree.” She laughed so hard she had to sit down. “Which one?”";
}
function treeBook(r){
  if(!read(143))return;
  const beds=[],planted=new Map();
  for(let d=0;d<16;d++){const n=read(173,d);if(n>=0)beds.push(n)}
  for(let t=read(4);t>0&&planted.size<beds.length;t--){
    if(read(20,t)===723)planted.set(read(21,t),t);
  }
  if(planted.size<beds.length){
    for(let i=read(181)-1;i>=0&&planted.size<beds.length;i--)
      if(api.episode(i,4)===5&&api.episode(i,17)===5)planted.set(api.episode(i,3),api.episode(i,0));
  }
  const full=beds.length===16,ripe=beds.filter(n=>read(133,n)).length;
  const paper=make("details","fieldBook"),latest=[...planted].sort((a,b)=>b[1]-a[1])[0]?.[0]??beds[0];
  paper.id="treeBook";
  paper.append(make("summary","",full?"Sixteen Trees  ·  "+ripe+" ripe":"Kas’s orchard  ·  "+beds.length+" / 16"));
  if(full){
    paper.append(make("p","layerHint",orchardLetter(latest)));
    if(ripe===16)paper.append(make("p","goal","“This time,” I tell her, “bring a basket.”"));
  }else if(read(140)&128){
    paper.append(make("p","layerHint","Each circuit has enough water for one tree. A pip from the first pear will take in another room."));
  }
  const select=make("select","control wide"),leaf=make("div","fieldLeaves");
  select.setAttribute("aria-label","Visit a pear tree");
  for(const n of beds){
    const phase=read(137,n)?"Picked":read(133,n)?"Ripe":stemNames[read(129,n)];
    select.add(new Option(rooms[n].code+"  ·  "+rooms[n].name+"  ·  "+phase,n));
  }
  select.value=String(beds.includes(r)?r:latest);
  function turn(){
    const n=+select.value,t=planted.get(n),path=route(r,n).length-1;
    const condition=read(137,n)?"Ready to prune":read(133,n)?"Ready to pick":!read(135,n)?"Needs a wick":
      read(172,n)===2?"Too hot":read(172,n)?"Soaked":read(136,n)?"Pollinated":"Waiting for a moth";
    leaf.replaceChildren(make("b","",condition+"  ·  "+read(134,n)+" / 36"));
    leaf.append(make("p","",dampNames[read(122,n)]+" soil. "+skyNames[read(130,n)]+" at the intake."));
    if(t<read(4))leaf.append(button("Compare with planting  ·  "+t,()=>openStrata(n,t),"quiet wide"));
    if(path>0)leaf.append(button("Walk there  ·  "+(path*7)+" min",()=>{
      walkHere(n);if(read(0)===n&&yes(729))go(729);
    },"control wide"));
  }
  select.onchange=turn;turn();paper.append(select,leaf);side.append(paper);
}
