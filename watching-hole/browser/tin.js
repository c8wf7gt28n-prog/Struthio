// The hand on this side of the glass can wind the spring and suggest a
// district. Neither control can move the mouse directly or answer for Kas.
function tinVerb(c){
  if(c>=786&&c<802)return "Brass tooth · "+districts[c-786];
  if(c===766||c===767)return c===766?"Leave them the light":"Ask for a window";
  if(c>=770&&c<786)return "Next letter · "+districts[c-770];
  return ["The Tin Mouse","Eight chooses","Recall the mouse","Change its route","Wind the key again"][c-761]||"";
}
function tinSample(hours){
  confirmed(hours===72?"Pick up the tin mouse?":"See the completed sky?",()=>{
    if(accept(unpack(ferryTapes[1]))&&[712,752,761,1024+hours*60].every(c=>api.play(c)===1))resume();
    else problem("The key won’t turn.");
  });
}
function tinReaders(){
  if(!read(201)||read(211)>=read(181))return;
  const trace=button("Two journeys",()=>openMouse(),"control"),ceiling=button("A sky indoors",()=>openSky(),"primary");
  trace.id="mouseReplay";ceiling.id="mouseSky";
  row(trace,ceiling).classList.add("lifeLinks");
  if(read(205)===65535){
    const key=button("The seventeenth light",openCuts,read(222)?"control wide":"primary wide");
    key.id="tinKey";side.append(key);
    if(read(222))hint(rooms[read(223)].name+"  ·  "+read(226)+" quiet "+(read(226)===1?"visit":"visits"));
  }
}
function tinDesk(){
  if(!read(201)){
    if(yes(761)){
      const offer=make("details","fieldBook");offer.id="tinOffer";
      offer.append(make("summary","","The Tin Mouse"),make("p","layerHint","Eight brought a clockwork mouse with a paper tube under its belly. Let her write to Kas. Each district’s first answer lights a star at home."),btn(761,"Wind the tin mouse","primary wide"));
      side.append(offer);
    }
    return;
  }
  const count=read(206),lights=read(205),lit=lights.toString(2).split('1').length-1,phase=read(203),r=read(202);
  section("The Tin Mouse",lit+" / 16 stars");
  const loc=rooms[r].code+"  ·  "+rooms[r].name;
  const label=["Taking a question to "+(rooms[read(204)]?.name||"Kas"),"Waiting for Kas","Bringing her reply home",read(219)?"Winding at home · "+read(219)+" h left":"Ready for a letter","Called back empty"][phase];
  const box=make("div","tinNow"),strips=make("div","tinLamps");
  for(let k=0;k<16;k++){
    const on=!!(lights&(1<<k)),hole=make("i",on?"lit":"");
    hole.title=districts[k]+(on?" · lit":" · unlit");strips.append(hole);
  }
  box.append(strips,make("strong","",label),make("small","",loc+"  /  "+count+" "+(count===1?"reply":"replies")+" home"));side.append(box);
  tinReaders();
  const settings=make("details","fieldBook");settings.id="tinDesk";
  settings.append(make("summary","","Wind and address"),make("p","layerHint","Each hour alone, it can cross one doorway. Kas can follow the ticking or let it wait. A reply lights the lamp only when it reaches home."));
  if(yes(765))settings.append(btn(765,"Wind again now","primary wide"));
  if(yes(763))settings.append(btn(763,"Call it home empty","control wide"));
  const dir=make("select","control wide");dir.id="tinRoute";dir.setAttribute("aria-label","District for the next letter");
  dir.add(new Option("Let Eight choose",762));
  districts.forEach((name,k)=>{if(read(214)&(1<<k))dir.add(new Option(name+" · "+(lights&(1<<k)?"lit":"unlit"),770+k))});
  const wish=read(208);dir.value=wish<0?762:770+wish;
  const send=button("Set the next address",()=>{if(yes(+dir.value))go(+dir.value)},"control wide");
  send.id="tinAddress";dir.onchange=()=>send.disabled=!yes(+dir.value);dir.onchange();
  settings.append(make("p","layerHint","Keep sending to a district or let Eight pick a new one each time. Changes begin with the next letter."),dir,send);
  if(yes(764))settings.append(make("p","layerHint",(read(212)?"Fewest doors":"Sheltered route")+" · "+read(216)+" crossings, "+read(217)+" wet."),btn(764,read(212)?"Favor dry passages":"Use the fewest doors","control wide"));
  side.append(settings);
}
// Only the local sound switch enables these voices. The same constellation
// sounds the same pitch in the letter reader, at the lock and on the road.
function tinNote(d,delay=0,pan=0){
  if(!ctx||d<0||d>15)return;
  const pitch=220*Math.pow(2,[0,3,5,7,10,12,15,17,19,22,24,27,29,31,34,36][d]/12);
  tone(pitch,1.06,delay,.048,pitch*.998,pan);
  tone(pitch*2.017,.21,delay,.014,pitch*2.01,pan);
  tone(pitch*1.5,.64,delay+.13,.023,pitch*1.49,pan*.4);
}
function tinAudio(i){
  if(!ctx||i<0||api.episode(i,74)<0)return;
  const f=api.episode(i,78),d=api.episode(i,81),pan=d/12-.625;
  if(f&2){
    const high=f&256?520:1300;
    tone(high,.046,0,.028,167,pan);
    tone(high*.76,.035,.059,.017,260,pan+.06);
  }
  if(f&8)for(let j=0;j<3;j++)tone(1630+j*80,.043,.045*j,.032,355,-pan);
  if(f&16)tinNote(d,.095,pan);
}
