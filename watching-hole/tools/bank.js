/* Optional authoring export. Produce a card of real frames by playing
 * a legal tour through the same game used in the offline HTML. No fabricated
 * states. No sector or device-specific padding. Offsets count bytes. */
'use strict';
const fs=require('node:fs'),crypto=require('node:crypto'),assert=require('node:assert/strict');
const path=require('node:path');
const {rooms,edges}=JSON.parse(fs.readFileSync("build/atlas.json","utf8"));
const game=new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync("build/watch.wasm"))).exports;
const mem=new Uint8Array(game.memory.buffer);
mem.set(fs.readFileSync("assets/ink.pak"),game.plates_buf());
const budget=Number(process.env.BANK_MB||512)*1000000;
assert([256000000,512000000].includes(budget),"Choose BANK_MB=256 or 512");
const compact=budget===256000000;
const out=process.argv[2];
if(out)fs.mkdirSync(out);
const file=name=>path.join(out,name);
const fd=out?fs.openSync(file('frames.bin'),'wx'):null;
const records=[],index=new Map(), cameras=new Set();
let bytes=0;
const read=k=>game.readout(k,0);
const step=c=>assert.equal(game.play(c),1,"rejected "+c+" from "+read(0));
const sum=data=>crypto.createHash("sha256").update(data).digest("hex");
function raster(small,mode){
  const start=small?game.small_frame(mode):game.frame(mode),length=small?12480:48000;
  const image=mem.subarray(start,start+length);
  assert.equal(image.length,length);
  if(!(read(2)&2048)){
    assert(image.some(x=>x!==255)&&image.some(x=>x!==0),"empty view in room "+read(0));
  }else assert(image.every(x=>x===255));
  const key=sum(image);
  if(!index.has(key)){
    index.set(key,bytes);
    if(out)assert.equal(fs.writeSync(fd,image),length);
    bytes+=length;
  }
  return {offset:index.get(key),length,sha256:key};
}
function snap(state,mode=0){
  const id=read(0),view=read(1),room=rooms[id];
  if(!mode)cameras.add(id+"."+view);
  records.push({id,code:room.code,view,name:room.views[view].key,state,mode,turn:read(5),
    full:raster(false,mode),small:raster(true,mode)});
}
function views(state){
  const id=read(0);
  for(let v=0;v<rooms[id].views.length;v++){
    if(read(1)!==v)step(512+v);
    snap(state);
  }
}
const seen=new Set();
function explore(id){
  assert.equal(read(0),id);
  seen.add(id);
  if(id<16)views("home");
  else{
    views("intact");
    step(543);views("chalk");
    if(game.allowed(531)){
      step(531);views("collected_chalk");
      step(543);views("collected");
    }else step(543);
  }
  for(const edge of edges){
    if(edge.to>=512||edge.from!==id||!["LIFT","DOOR","CRAWL","LADDER"].includes(edge.kind)||
       !edge.open||seen.has(edge.to))continue;
    step(edge.to);explore(edge.to);step(id);
  }
}
assert.equal(game.new_game(),1);
views('opening');
step(535);snap("night");step(531);snap("covered");
for(const cmd of [8,3,522,8,1,526,8,0,531,2,4,10,529,9,531,15,531,11,5,531,12,531,13,531,6,531,14,7,537,542,14,6,5,11,15,0,532,534]){
  step(cmd);
  if(game.allowed(532)||read(2)&2048 || read(2)&4096)snap("chapter");
  else views("chapter");
  if(cmd===526 ||cmd===529)snap("water",1);
  if(cmd===537){snap("coat",2);snap("archive",3);}
}
if(out) {
  const length=game.encode();
  fs.writeFileSync(file("After-the-shutter.whs"),mem.slice(game.savebuf(),game.savebuf()+length),{flag:'wx'});
}
explore(0);
step(541);snap("rain");snap("survey",4);
// Keep the recovered v2 tour intact and append a second, versioned
// sequence for the bell apparatus and its independent clock.
const oldSize=game.encode(),original=mem.slice(game.savebuf(),game.savebuf()+oldSize);
assert.equal(game.new_game(),1);snap("kit",5);
for(const m of [15,45,120,180,120]){step(1024+m);snap("stage_"+read(13),5)}
step(522);snap("answered",5);
step(1024+120);snap("new_passage",1);
for(const row of records.slice(-8))row.save="Night-Bell.whs";
const sampleSize=game.encode(),sample=mem.slice(game.savebuf(),game.savebuf()+sampleSize);
mem.set(original,game.savebuf());assert.equal(game.decode(oldSize),1);
assert.equal(read(11),48);
assert.equal(seen.size,512);
assert.equal(cameras.size,1043);
const links=rooms.map(()=>[]);
for(const e of edges)if(e.open&&["DOOR","LADDER","CRAWL","LIFT"].includes(e.kind))links[e.from].push(e.to);
const walk=r=>step(r<512?r:46080+r-512);
function reach(dest){
  const paths=[[read(0)]],found=new Set(paths[0]);
  for(const path of paths){
    const last=path[path.length-1];
    if(last===dest){for(const r of path.slice(1))walk(r);return}
    for(const more of links[last]){
      if(found.has(more))continue;
      found.add(more);paths.push([...path,more]);
    }
  }
  throw Error("No path to "+dest);
}
function example(name){
  if(!out)return;
  const n=game.encode();
  fs.writeFileSync(file(name+".whs"),mem.slice(game.savebuf(),game.savebuf()+n),{flag:"wx"});
}
function descend(id){
  assert.equal(id,read(0));
  seen.add(id);
  if(compact)snap("night");else views("night");
  if(game.allowed(544)){
    step(544);
    if(!compact){
      views("ticket_taken");
      step(543);views("ticket_chalk");step(543);
      snap("deck_map",1);
    }
  }
  for(const n of links[id]){
    if(n<512||seen.has(n))continue;
    walk(n);descend(n);walk(id);
  }
}
const startNight=records.length;
for(let d=0;d<16;d++){
  const hub=512+96*d;
  reach(hub);
  descend(hub);
  assert.equal(read(50),3*(d+1));
  const order=String(game.readout(43,d));
  assert.equal(order.length,3);
  for(const index of order){
    const holes=game.readout(41,3*d+Number(index)-1);
    assert.ok(holes>=1&&holes<=3);step(544+holes);
  }
  assert.equal(read(40),d+1);
  snap("delivered");snap("night_post",7);
  step(552);snap("workbench",6);
  if(d===3){
    example("Four-Letters");
    for(const cmd of [550,549,548]){step(cmd);snap("sign",6);step(551);snap("visitor",6)}
    step(551);snap("second_call",6);
  }
}
example("Last-Round");
step(569);snap("inside",6);
for(const x of records.slice(startNight))x.save="Grand-Tour.whs";
example("Grand-Tour");
console.log("Grand tour",read(5),"turns,",read(6),"events,",read(40),"letters,",read(50),"tickets.");
// Two journal branches share their first ten minutes. Use the same portable
// sample supplied with the player and store both completed command tapes.
const ferryPlates=new Set();
for(const quiet of [true,false]){
  const home=fs.readFileSync("extras/panel-bank/After-the-shutter.whs");
  mem.set(home,game.savebuf());assert.equal(game.decode(home.length),1);
  const start=records.length, name=quiet?"Quiet-Round":"Knock-Round";
  function action(c){
    step(c);
    if(quiet || read(51)>=10)snap("six_minutes_"+String(read(51)).padStart(2,"0")+(quiet?"_quiet":"_knock"));
  }
  action(570);action(571);action(1030);action(572);
  for(const n of String(read(53)))action(572+Number(n));
  for(const c of [576,577,578,579,quiet?1030:580,581,582])action(c);
  assert.equal(read(51),12);assert.equal(read(55),quiet?2:1);
  if(quiet){
    step(513);
    for(let i=0;i<4;i++){
      step(1024+360);
      snap("off_the_clock_"+read(56));
    }
    step(512);
    // Revisit a district landmark with different amounts of time away.
    reach(16);snap("first_landing");
    for(let n=1;n<=4;n++){walk(17);walk(16);snap("return_"+n)}
    reach(0);
  }
  for(const r of records.slice(start))r.save=name+".whs";
  example(name);
  // Walk both decisions on independent tapes. In each room, sample
  // arrival, removal, installation and the new wide view separately.
  const branch=quiet?"copy":"key";
  const keyStart=records.length, keyName=quiet?"Two-Keys":"One-Key";
  function at(c,label){
    step(c);snap("address_"+branch+"_"+label);
  }
  at(583,"saucer");at(584,"wallpaper");at(585,"stair");at(586,"concourse");
  const course=quiet?[4,1,3,2]:[2,1,4,3];
  const sites=["hub","laundry","cinema","glasshouse","terminus"];
  const tool=[-1,595,594,592,593];
  for(const w of course){
    at(586+w,sites[w]+"_first");
    at(591,sites[w]+"_find");
    step(597);
  }
  snap("address_"+branch+"_outward",8);
  for(const w of [1,3,2,4]){
    step(586+w);
    at(tool[w],sites[w]+"_fit");
    at(596,sites[w]+"_running");
    step(597);
  }
  assert.equal(read(57),5);
  snap("address_"+branch+"_clock");
  for(const [i,w] of course.reverse().entries())
    at(597+w,i===3?"below":"strike_"+(i+1));
  snap("address_"+branch+"_rewound",8);
  at(602,"window");at(quiet?604:603,"choice");at(605,"home");
  reach(read(65));at(606,"envelope");reach(0);at(607,"letter");
  assert.equal(read(57),quiet?13:12);
  for(const r of records.slice(keyStart))r.save=keyName+".whs";
  example(keyName);

  // The long trip calls at all sixteen piers. The spare key starts Kas at
  // the other end of the chart and she hears the three witnesses in reverse.
  const sailingStart=records.length, voyage=quiet?"Pilot":"Supper";
  const route=quiet?[15,11,7,3,4,8]:[2,3,4,8,7,6,5,9,10,11,12,16,15,14,13,14,15,11,7,8];
  function ferry(label,mode=0){
    if(!mode && read(74)>=229)ferryPlates.add(read(74));
    snap("ferry_"+voyage.toLowerCase()+"_"+label,mode);
  }
  function act(cmd,label){step(cmd);ferry(label)}
  act(608,"call");act(609,"ticket");act(610,"dock");act(611,"wheel");act(612,"cast_off");
  assert.equal(read(68),quiet?16:1);
  ferry("berths",16);
  const ports=new Set();
  function landing(){
    const pier=read(68),number=String(pier).padStart(2,"0");
    assert.equal(read(79),pier);
    assert.equal(read(1),0);
    if(ports.has(pier))return;
    ports.add(pier);
    ferry("pier_"+number+"_wide");
    ferry("chart_"+number,9);
    act(513,"pier_"+number+"_detail");
    if(game.allowed(630)){
      act(630,"listen_"+number);
      ferry("berths_"+number,16);
    }
  }
  landing();
  for(const [i,to] of route.entries()){
    if(!game.allowed(612+to)){
      step(629);
      ferry("tide_"+(i+1),9);
    }
    step(612+to);
    landing();
  }
  if(!quiet)assert.equal(read(69),0xffff);
  assert.equal(read(71),7);
  if(read(1)!==0)step(512);
  ferry("terminal");
  ferry("final_chart",9);
  act(631,"directory");
  const correct=read(72);
  act(632+(correct^1),"wrong");
  assert.equal(read(67),6);
  act(632+correct,"found");
  ferry("solved",16);
  act(640,"aboard");
  if(quiet){
    act(642,"privacy");
    act(1024+10,"fire");
  }else act(641,"punch");
  act(643,"ending");
  assert.equal(read(67),quiet?12:11);
  for(const r of records.slice(sailingStart))r.save=voyage+".whs";
  example(voyage);
  const firstPlace=records.length, ending=quiet?"The-Cloth":"One-Knock";
  function place(c,key){
    step(c);snap("fourth_place_"+(quiet?"cloth_":"knock_")+key);
  }
  place(645,"invitation");place(646,"plank");place(647,"steam");place(648,"table");
  for(const i of quiet?[3,2,1,0]:[0,1,2,3]){
    const seat=[0,1,2,3].find(j=>game.readout(84,j)===i);
    place(649+i,"pick_"+i);
    if(!read(83))place(653+(seat^1),"mistake");
    place(653+seat,"memory_"+i);assert.equal(read(85),277+i);
    place(648,"laid_"+i);
  }
  place(657,"chair");place(657,"palm");
  place(quiet?659:658,"answer");
  if(quiet)for(let i=1;i<=3;i++)place(1025,"wait_"+i);
  place(660,"dawn");place(661,"blanket");
  for(let i=1;i<=7;i++)place(521,"call_"+i);
  for(const r of records.slice(firstPlace))r.save=ending+".whs";
  example(ending);
}
for(let i=229;i<273;i++)assert(ferryPlates.has(i),"missing ferry illustration "+i);
// The Deep End. These plates and live cutaways come from one legal tape.
// All rooms remain freely rotatable even when no static panel was banked.
{
  const start=records.length;
  const tape=fs.readFileSync("extras/panel-bank/Two-Keys.whs");
  mem.set(tape,game.savebuf());assert.equal(game.decode(tape.length),1);
  const snapLens=(code,caption,mode=0)=>{
    if(code!==null)step(code);
    snap("deep_end_"+caption,mode);
    records.at(-1).save="Deep-End.whs";
    records.at(-1).name=caption.replaceAll("_"," ");
  };
  function around(prefix,c){
    for(let a=0;a<4;a++)snapLens(null,prefix+"_"+a,c+a);
  }
  around("reading",34);
  around("bed",30);
  step(672);step(672);around("flood",34);around("water_line",30);
  step(672);step(710);
  step(2);step(4);
  for(let i=0;i<4;i++)snapLens(696+i,"full_"+i);
  snapLens(700,"ticket");
  snapLens(670,"impression");
  around("basin",30);
  snapLens(701,"valve");
  for(let i=0;i<4;i++)snapLens(696+i,"dry_"+i);
  around("chalk_floor",30);
  snapLens(662,"work");
  snapLens(667,"stool");
  snapLens(668,"cross");
  snapLens(702,"outline");
  snapLens(666,"hood");
  snapLens(669,"lamp");
  snapLens(703,"glass");
  snapLens(705,"empty");
  snapLens(707,"passage");around("theater",30);
  snapLens(707,"return");
  snapLens(704,"friends");
  step(669);step(710);
  step(2);step(0);
  snapLens(662,"shelter");
  snapLens(670,"paper");snapLens(672,"rise");snapLens(674,"steam");
  snapLens(673,"blackout");snapLens(671,"swap");snapLens(673,"service");
  snapLens(707,"cage");snapLens(669,"wick");snapLens(708,"job");
  step(1084);snapLens(null,"an_hour",30);
  reach(0);
  if(!compact){
    for(let id=0;id<16;id++){reach(id);around("interior_"+id,30)}
    for(let d=0;d<16;d++){
      reach(16+31*d);around("post_"+d,30);
      for(const offset of [5,21,30]){
        reach(16+31*d+offset);around("counter_"+d+"_"+offset,30);
        step(675);snapLens(null,"ticket_"+d+"_"+offset,31);
      }
    }
  }
  example("Deep-End");
  console.log("The Deep End",records.length-start,"additional exposures",read(5),"turns");
}
// A continuous replay, from the sound of the door to two halves of a pear.
{
  const start=records.length,tape=fs.readFileSync('extras/panel-bank/Two-Keys.whs');
  mem.set(tape,game.savebuf());assert.equal(game.decode(tape.length),1);
  function photo(caption,mode=0){
    snap("hours_"+caption,mode);
    records.at(-1).save="Hours.whs";
    records.at(-1).name=caption.replaceAll("_"," ");
  }
  const captured=new Set();
  function picture(name){
    const plate=read(141);captured.add(plate);photo(name);
  }
  for(const [i,c] of [712,740,741,742,743,744,746,748].entries()){
    step(c);assert.equal(read(141),313+i);
    picture('cup_'+i);if(i!==5)photo('home_'+i,30);
  }
  for(const c of [751,2,4,140,729])step(c);
  picture("garden_0");photo("salt_0",30);
  step(722);picture("pips");step(723);step(717);photo("pan",30);
  step(715);step(724);picture("wick");step(734);
  let previous=1,moth=false;
  for(let i=1;i<=220&&!game.allowed(726);i++){
    step(713);
    const stage=game.readout(129,140);
    if(stage>previous){
      previous=stage;picture("garden_"+(stage-1));photo("salt_"+(stage-1),30);
    }
    if(!moth&&stage===3&&game.allowed(725)){step(725);picture("moth");moth=true}
  }
  assert.equal(previous,4);
  photo("ripe",30);
  step(726);picture("pear");
  assert.equal(captured.size,16);
  step(4);step(2);step(0);step(729);
  if(read(150)===2)step(742);
  if(read(150)===3)step(1024+read(159));
  if(!read(150))step(740);
  step(727);photo("two_halves",30);step(742);step(743);photo("seeds");
  step(744);step(746);step(748);photo("hello_again",30);
  for(const c of [751,2,4,140,729,728,720,721])step(c);
  for(let t=0;t<28;t++){
    step(733);photo("weather_"+String(t).padStart(2,'0'),30);
  }
  for(let i=0;i<4;i++)photo("bearing_"+i,30+i);
  example("Hours");
  console.log("The Hours Between",records.length-start,"exposures",read(5),"turns");
}
// Autonomous samples use unbroken 60-minute waits on a single legal tape.
// Render the portrait using mode 38 so no old camera IDs are added.
{
  const tape=fs.readFileSync('extras/panel-bank/Two-Keys.whs');
  mem.set(tape,game.savebuf());assert.equal(game.decode(tape.length),1);
  step(712);step(752);
  const first=records.length,art=new Set();
  const action=['sleep','repair','door','pencil','tea','garden','chime','walk','shelter','listen'];
  for(let h=1;h<=344;h++){
    step(1084);const i=h-1;
    assert.equal(read(181),h);
    const k=game.episode(i,4),result=game.episode(i,17),pic=game.episode(i,29);
    const label='life_'+String(h).padStart(3,'0')+'_'+action[k]+'_'+result;
    const photo=(mode,suffix)=>{
      snap(label+suffix,mode);
      const row=records.at(-1);row.save='Her-Path.whs';
      row.name=action[k]+' · hour '+h;
      const address=game.life_frame(i,mode===38?4:mode-30);
      assert(address&&row.full.sha256===sum(mem.subarray(address,address+48000)));
    };
    if(!art.has(pic)){photo(38,'_story');art.add(pic)}
    if(!compact||h<=12||[27,28,185,200,230,241].includes(h))photo(30,'_ne');
    if(!compact&&(k===6||[1,4,7,14,24,185,200,230,241,343].includes(h)))
      for(let v=1;v<4;v++)photo(30+v,['_ne','_se','_sw','_nw'][v]);
  }
  for(let i=329;i<=336;i++)assert(art.has(i),'Missing life portrait '+i);
  example("Her-Path");
  console.log('A Life of Her Own',records.length-first,'samples from',read(181),'decisions',read(5),'turns');
}
// The Tin Mouse. Mode 39..42 follows the second actor in all four bearings.
{
  const tape=fs.readFileSync('extras/panel-bank/Two-Keys.whs');
  mem.set(tape,game.savebuf());assert.equal(game.decode(tape.length),1);
  step(712);step(752);step(761);
  const first=records.length,art=new Set();
  const shots=compact?[5,157]:[1,2,3,4,5,6,9,11,12,17,20,22,29,36,55,96,144,157,624];
  function photograph(h,mode,suffix){
    const i=h-1,mouse=mode>=39,stepAt=mouse?game.episode(i,75):game.episode(i,3);
    const label='mouse_'+String(h).padStart(3,'0')+'_'+suffix;
    snap(label,mode);
    const row=records.at(-1);row.save='Winding-Key.whs';row.id=stepAt;row.code=rooms[stepAt].code;
    if(mouse)row.view=mode-39;
    row.name='Tin mouse · hour '+h;
    const ptr=mouse?game.mouse_frame(i,mode-39):game.life_frame(i,mode===38?4:mode-30);
    assert(ptr&&row.full.sha256===sum(mem.subarray(ptr,ptr+48000)),'Recalled '+label);
  }
  for(let h=1;h<=624;h++){
    step(1084);assert.equal(read(181),h);
    const pic=game.episode(h-1,29);
    if(pic>=337&&!art.has(pic)){photograph(h,38,'plate_'+pic);art.add(pic)}
    if(shots.includes(h)){
      photograph(h,h===5?32:30,'kas');photograph(h,h===5?41:40,'rail');
    }
  }
  assert.equal(art.size,8);assert(game.episode(623,78)&512);
  assert.equal(read(205),65535);
  example('Winding-Key');
  console.log('Tin Mouse',records.length-first,'captures',read(206),'letters',read(5),'turns');
}
assert.equal(seen.size,2048);
assert.equal(cameras.size,compact?2579:5651);

assert(bytes<=budget,"frames exceed the chosen decimal MB limit");
if(out){
  fs.closeSync(fd);
  const pack=fs.readFileSync(file('frames.bin'));
  assert.equal(pack.length,bytes);
  for(const row of records)for(const entry of [row.full,row.small]){
    assert.equal(sum(pack.subarray(entry.offset,entry.offset+entry.length)),entry.sha256);
  }
  fs.writeFileSync(file('frames.json'),JSON.stringify({format:1,ink:1,bitOrder:"msb",
    full:[800,480],small:[416,240],bytes,sha256:sum(pack),records},null,2)+'\n',{flag:'wx'});
  fs.writeFileSync(file("tour.whs"),original,{flag:'wx'});
  fs.writeFileSync(file("Night-Bell.whs"),sample,{flag:'wx'});
  console.log("Wrote and verified",out);
}
console.log(cameras.size,"camera positions,",records.length,"state samples,",index.size,
  "distinct rasters,",bytes,"bytes across both display sizes.");
console.log("Frame budget",budget,"bytes. Metadata, saved history and device reserves are separate.");
