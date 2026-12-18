/* The Deep End. Rendering and the caption both ask the simulation which
   exposure is current. The reader never owns a second copy of room state. */
const angles=["NE","SE","SW","NW"], bathViews=["Entrance","Diving board","Cubicle","Shoes"], warmViews=["Glass","Bench","Door","Floor"];
const deepVerbs=["Look north-east","Look south-east","Look south-west","Look north-west","Adjust shade","Move the stool","Change chalk","Tin lamp","Take an impression","Exchange settings","Turn water wheel","Trip relay","Bleed steam"];
const bathVerbs=["First window","Second window","Third window","Fourth window","Unlace the shoe","Empty the bath","Test the outline","Behind the glass","Feet in the water","Leave the passage dry","Look again","Service passage","Leave a job","Reel in lamp","Story view"];
function layerVerb(c){return c>=696?bathVerbs[c-696]:deepVerbs[c-662]}
function deepStart(){
  confirmed("Start The Deep End?",()=>{
    if(accept(unpack(ferryTapes[1]))&&[2,4,696].every(c=>api.play(c)===1))resume();
    else problem("The passage to the bath is closed.");
  });
}
function roomLens(r,a){
  if(a<=4)return "Cutaway · "+angles[a-1];
  if(a>8)return ["Drain","The outline","The empty chair","Eight"][a-9];
  return (r===4?bathViews:warmViews)[a-5];
}
function lensBar(r,closed){
  const el=$("lenses"),a=read(99);
  el.replaceChildren();
  el.hidden=tab!=="scene"||closed||yes(532)||r>=512;
  if(el.hidden)return;
  function camera(s,c,selected){
    const b=button(s,()=>go(c),"lens");
    b.disabled=selected||!yes(c);b.setAttribute("aria-pressed",String(selected));b.dataset.lens=c;el.append(b);
  }
  camera("Story",710,!a);
  if(!r||r===4)camera("Windows",696,a>=5&&a<=8);
  camera("Cutaway",662,a>0&&a<=4);
  if(yes(712)||read(120))camera("Hours",read(120)?729:712,a===13);
  el.append(button("Compare",openStrata,"lens compare"));
  if(canLoupe()){
    const loupe=button("Loupe",()=>openLoupe(),"lens compare");
    loupe.id="lpOpen";loupe.title="Magnify the room · L";el.append(loupe);
  }
  if(a===13)return;
  if(a){
    $("viewText").replaceChildren(make("b","",a>8?"Still":pad(1+(a-1)%4)+" / 04"),make("span","",roomLens(r,a)));
    canvas.setAttribute("aria-label",rooms[r].name+" · "+roomLens(r,a));
  }
}
function bathActions(a){
  if(!f(4096))return;
  const n=read(104),tip=[
    "The laces are undone. Look by the ladder.",
    "She wants a rubbing of the wheels before she risks opening the drain.",
    "The chalk is wearing off. Put the stool over the centre mark and draw a cross.",
    "Shade the ceiling light and leave the tin lamp on the stool. See what’s on the other side.",
    "The glass slides. A passage leads straight into the Observation Theater. The water would seal it.",
    "The passage is open. The valve still turns.",
    "Water seals the passage. You can open it again."][n];
  section("The Deep End",n<4?"0"+(n+1)+" / 04":"Afterwards");
  side.append(make("p","layerHint",tip));
  const option=(c,label)=>{if(yes(c))side.append(btn(c,label,"primary wide"))};
  if(n===0&&a!==8)option(699,"Look at the shoes");
  option(700,"Feel inside the left shoe");
  if(n===1&&!read(105,4))option(670,"Take an impression");
  option(701,"Turn the brass valve");
  if((n===2&&!yes(702)||n===3&&!yes(703))&&a>4)option(662,"Work in cutaway");
  option(702,"Kneel beside the outline");
  option(703,"Put a hand to the glass");
  option(705,n===6?"Open the drain again":"Leave the bath empty");
  option(704,"Fill it for Eight");
  if(n>=5&&yes(706))side.append(btn(706,"Look through the glass","quiet wide"));
}
function workshop(r,a){
  const d=r<16?r:Math.floor((r-16)/31),p=read(106),location=read(93,r);
  const local=read(105,r);
  if(a>=1&&a<=4){
    section("In this room",["Dry","Shallow","Deep"][read(91,r)]+" · "+(read(90,r)?"Lit":"Dark"));
    const pair=(c,s,v)=>{
      const b=btn(c,"","control little");
      b.append(make("span","",s),make("strong","",v));return b;
    };
    const items=make("div","apparatus");
    items.append(pair(667,"Stool",["Near","Centre","Far"][location]),pair(666,"Ceiling",["Auto","Shaded","Spare"][read(96,r)]),
      pair(668,"Chalk",read(94,r)?"Cross":"Bare"),p<0||p===r?pair(669,"Tin lamp",p<0?"Carried":"On stool"):pair(709,"Reel in lamp",rooms[p].code));
    side.append(items);
    if(p===r)side.append(btn(708,read(107,r)?"Cancel the job":"Give Kas an hour with the lamp","quiet wide"));
    if(read(107,r))side.append(btn(1084,"Leave for an hour","control wide"));
    else if(read(111,r))side.append(make("p","layerHint","She’s marked the place she chose for the lamp."));
    section("Circuit "+pad(d+1),"32 rooms");
    const controls=make("div","apparatus circuit");
    controls.append(pair(672,"Water",["Shut","Low","High"][read(101,r)]),pair(673,"Relay",read(102,r)?"On":"Off"),pair(674,"Steam",["Cold","Mist","Hot"][read(103,r)]));
    side.append(controls);
    const sub=r===4?"The pool has a separate drain. ":"";
    side.append(make("p","layerHint",sub+"Switch off the relay with water and steam shut to release the service cage."));
    if(!(r===4&&read(104)===1&&!local))row(btn(670,local?"Replace print":"Take a print"),btn(671,"Swap settings")).classList.add("printPair");
    side.append(make("p","layerHint",local===2?"Swap restores this room’s stool, chalk and shade, plus all three circuit controls. Swap again to reverse it.":local?"Print matches. Move something, then swap.":"A print keeps the three controls, stool, shade and chalk. Time and Kas’s choices keep moving."));
  }
}
function layerScene(r){
  const a=read(99),title=roomLens(r,a);
  describe(rooms[r].code+"  /  "+title,rooms[r].name,text(api.line()));
  if(a<=8){
    const lenses=a<=4?angles:r===4?bathViews:warmViews,buttons=lenses.map((s,i)=>btn((a<=4?662:696)+i,s,"control camera"));
    row(...buttons).classList.add("cameraRow");
  }
  if(r===4)bathActions(a);
  if(yes(707))side.append(btn(707,"Passage to "+rooms[read(109,r)].name,"primary wide"));
  workshop(r,a);
  if(!r&&a>4)side.append(make("p","layerHint",read(108,r)===309?"A place has been laid at the end nearest the glass.":read(108,r)===305?"The floor has vanished. Look again when it dries.":"The same four windows remember the flood and the meal."));
  side.append(btn(710,"Back to story","control wide"));
  passages(r);
}

/* The loupe is a read-only camera. A record identifies the exact public
   turn or stop it came from. Scan no further than the history cursor. */
function canLoupe(){
  if(!api||f(2048)||read(154)>0)return false;
  const r=read(0);
  if(r===0&&read(150)===5)return false;
  return read(230)===1||(r>=0&&r<512&&read(30,r)>0);
}
function openLoupe(small=false){
  if(!canLoupe())return;
  const end=read(4),here=read(0),startMode=activeMode;
  const current={room:here,turn:end,when:"Turn "+end+" · "+time(read(3))};
  const pairs=[{last:current}],names=["NE","SE","SW","NW"];
  for(let j=0;j<end;j++)if(read(21,j)===here){
    pairs[0].first={room:here,turn:j,when:"Turn "+j+" · "+time(read(22,j))};
    break;
  }
  // Keep the two books separate. A year can contain a return to a room
  // she first saw on a night round. Each book has its own pair of prints.
  function index(count,at,kind){
    const visits=new Map();
    for(let i=0;i<count;i++){
      const room=at(i,2);
      // A private visit to the Warm Wall is never a selectable exposure.
      if(room<=0||!rooms[room]||at(i,17)>end||at(i,17)<0)continue;
      const stop={room,i,kind,when:(kind==="year"?"Watch ":"Stop ")+(i+1)+" · "+time(at(i,0))};
      const rec=visits.get(room);
      if(!rec)visits.set(room,{first:stop,kind});
      else rec.last=stop;
    }
    pairs.push(...[...visits.values()].filter(v=>v.last)
      .sort((a,b)=>rooms[a.last.room].code.localeCompare(rooms[b.last.room].code)));
  }
  if(read(430)===1)index(read(431),api.year_step,"year");
  if(read(280)===1)index(read(281),api.round_step,"round");
  const lens=read(99);
  let angle=startMode>=43&&startMode<=46?startMode-43:
    startMode>=30&&startMode<=33?startMode-30:lens>=1&&lens<=4?lens-1:0;
  let pair=pairs[0],scale=1,x=.5,y=.5,drag=null;
  const id=(el,name)=>{el.id="lp"+name;return el};
  const pack=(cls,...nodes)=>{const el=make("div","lp"+cls);el.append(...nodes);return el};
  const press=(el,yes)=>el.setAttribute("aria-pressed",String(yes));
  const btn=(name,label,fn)=>id(button(label,fn),name);
  const title=r=>rooms[r].code+" · "+rooms[r].name;
  modal("Living Engravings");
  popup.className="loupe";
  popup.addEventListener("close",()=>{
    if(!popup.open&&plate.isConnected)body.replaceChildren();
  },{once:true});
  const list=id(make("select","control"),"Room");
  list.setAttribute("aria-label","Room and recorded visits");
  list.add(new Option("Here · "+title(here),0));
  for(const kind of ["year","round"]){
    const group=make("optgroup");
    group.label=kind==="year"?"The Long Years":"Night Rounds";
    pairs.forEach((rec,k)=>{
      if(rec.kind!==kind)return;
      const opt=new Option(title(rec.last.room),k);
      opt.dataset.place=rec.last.room;opt.dataset.book=kind;group.append(opt);
    });
    if(group.childElementCount)list.append(group);
  }
  list.onchange=()=>{pair=pairs[+list.value];split.value=+list.value?50:0;reset();refresh()};
  const save=btn("Save","Save PNG",()=>{
    const a=make("a"),v=+split.value,room=pair.last.room;
    a.href=plate.toDataURL("image/png");
    a.download=rooms[room].code+"-"+names[angle]+"-turn-"+end+"-"+plate.width+
      (v>0&&v<100?"-split":v===100?"-earlier":"-later")+".png";a.click();
  });
  const plate=id(make("canvas"),"Plate");
  plate.setAttribute("role","img");
  const g=plate.getContext("2d",{alpha:false});
  const stage=id(pack("Stage",plate),"Stage");
  stage.tabIndex=0;
  const size=btn("Size","",()=>{small=!small;refresh()});
  const bearings=names.map((s,k)=>btn(s,s,()=>{angle=k;reset();refresh()}));
  const zooms=[1,2,4].map(z=>btn("Zoom"+z,z===1?"Fit":z+"×",()=>{scale=z;if(z===1)reset();position()}));
  const tool=pack("Tools",pack("Group",...bearings),pack("Group",...zooms),size);
  const split=id(make("input"),"Split");split.type="range";split.min=0;split.max=100;split.value=0;
  split.setAttribute("aria-label","How much of the earlier visit to show");
  const earlier=btn("Earlier","",()=>{split.value=100;reveal()});
  const later=btn("Later","",()=>{split.value=0;reveal()});
  const compare=pack("Compare",earlier,split,later);
  const cue=id(make("div","lpCue"),"Cue");
  body.append(pack("Head",list,save),stage,compare,tool,cue);
  let before,after;
  function capture(stop){
    let ptr=0;
    if(stop.kind==="year")ptr=(small?api.small_year_frame:api.year_frame)(stop.i,0,angle);
    else if(stop.kind==="round")ptr=(small?api.small_round_frame:api.round_frame)(stop.i,0,angle);
    else{
      if(read(4)!==stop.turn&&!api.recall(stop.turn))return null;
      if(!canLoupe()||read(0)!==stop.room)return null;
      const frame=read(230)===1?(small?api.small_place:api.view_place):
        (small?api.small_section_frame:api.section_frame);
      ptr=frame(stop.room,angle);
    }
    if(!ptr)return null;
    const pic=g.createImageData(plate.width,plate.height);
    paint(ptr,pic);
    return pic;
  }
  function refresh(){
    if(!popup.open||!plate.isConnected||read(4)!==end||!canLoupe())return;
    const w=small?416:800,h=small?240:480;
    plate.width=w;plate.height=h;
    stage.style.aspectRatio=w+"/"+h;
    size.textContent=small?"800 × 480":"416 × 240";
    size.title="Switch to "+size.textContent;size.setAttribute("aria-label",size.title);
    bearings.forEach((b,i)=>press(b,i===angle));
    try{
      // Copy each exposure before the next call reuses the engine's buffer.
      after=capture(pair.last);
      before=pair.first?capture(pair.first):null;
    }finally{
      if(read(4)!==end)api.recall(end);
      api.frame(startMode);
    }
    save.disabled=!after;compare.hidden=!before||!after;
    if(compare.hidden)split.value=0;
    else{
      earlier.textContent=pair.first.when;later.textContent=pair.last.when;
      earlier.setAttribute("aria-label","Earlier · "+pair.first.when);
      later.setAttribute("aria-label","Later · "+pair.last.when);
    }
    reveal();position();
  }
  function blend(){
    if(!after)return;
    const v=+split.value;
    // The thumb travels across the visible crop, even at four times size.
    const k=v===0?0:v===100?plate.width:Math.round(plate.width*(x+(v/100-.5)/scale));
    g.putImageData(after,0,0);
    if(before&&k)g.putImageData(before,0,0,0,0,k,plate.height);
  }
  function reveal(){
    blend();
    const v=+split.value;
    press(earlier,v===100);press(later,v===0);
    split.setAttribute("aria-valuetext",v+"% earlier, "+(100-v)+"% later");
    plate.setAttribute("aria-label",title(pair.last.room)+", "+names[angle]+", "+plate.width+" × "+plate.height+
      (before?", "+split.getAttribute("aria-valuetext"):""));
    stage.style.setProperty("--lpEdge",v+"%");
    stage.classList.toggle("lpWipe",v>0&&v<100);
  }
  split.oninput=reveal;
  function reset(){x=y=.5;scale=1}
  function position(){
    const clamp=v=>Math.max(.5/scale,Math.min(1-.5/scale,v));
    x=clamp(x);y=clamp(y);
    plate.style.transform="translate("+((.5-x*scale)*100)+"%,"+((.5-y*scale)*100)+"%) scale("+scale+")";
    zooms.forEach((b,i)=>press(b,(1<<i)===scale));
    stage.classList.toggle("lpZoom",scale>1);
    if(+split.value>0&&+split.value<100)blend();
    const hint=scale===1?"Tap a detail to magnify it."+
      (compare.hidden?"":" Slide to bring the earlier visit in from the left."):
      "Drag or use the arrow keys to move. Tap to fit.";
    cue.textContent=after?plate.width+" × "+plate.height+" · "+hint:"The glass is closed.";
  }
  stage.onpointerdown=e=>{
    if(e.button!==0||!e.isPrimary||!after)return;
    drag={x,y,i:e.pointerId,a:e.clientX,b:e.clientY,moved:false};
    stage.setPointerCapture(e.pointerId);
  };
  stage.onpointermove=e=>{
    if(!drag||drag.i!==e.pointerId)return;
    const dx=e.clientX-drag.a,dy=e.clientY-drag.b;
    if(Math.abs(dx)+Math.abs(dy)>5)drag.moved=true;
    if(drag.moved&&scale>1){
      x=drag.x-dx/(scale*stage.clientWidth);y=drag.y-dy/(scale*stage.clientHeight);
      position();
    }
  };
  stage.onpointerup=e=>{
    if(!drag||drag.i!==e.pointerId)return;
    if(!drag.moved){
      if(scale>1)reset();
      else{
        const box=stage.getBoundingClientRect();
        x=(e.clientX-box.left)/box.width;y=(e.clientY-box.top)/box.height;scale=2;
      }
      position();
    }
    drag=null;
  };
  stage.onlostpointercapture=stage.onpointercancel=()=>{drag=null};
  stage.onkeydown=e=>{
    const d=.12/scale;
    if(e.key==="ArrowLeft")x-=d;
    else if(e.key==="ArrowRight")x+=d;
    else if(e.key==="ArrowUp")y-=d;
    else if(e.key==="ArrowDown")y+=d;
    else if(e.key==="Enter")scale=scale===1?2:1;
    else return;
    e.preventDefault();position();
  };
  refresh();popup.scrollTop=0;
}
