function waterStart(wave){
  confirmed(wave?"Catch the water downstairs?":"Unfold the survey?",()=>{
    if(accept(unpack(ferryTapes[1]))&&[712,752,761,802,...(wave?[48016,803,803]:[])].every(c=>api.play(c)===1)){
      resume();
      if(wave)popup.addEventListener("close",()=>openPlace(544),{once:true});
    }else problem("Couldn’t open this survey.");
  });
}
function worldBar(r){
  if(read(230)!==1){
    if(yes(802))side.append(button("Unfold the survey · The Watershed",()=>go(802),"control wide"));
    return;
  }
  dutyBar(r);
  const row=make("div","worldBar wide");
  for(const [id,txt,fn] of [["Atlas","City atlas",()=>openCity(r)],["Place","Inspect room",()=>openPlace(r)],["Route","Routes",()=>openRoute()]]){
    const b=button(txt,fn,id==="Place"?"primary":"control");b.id="world"+id;row.append(b);
  }
  side.append(row);
}

// Listen to the room. The fundamental follows the nearest machine. The
// bearing, loss, slap-back and irregular droplets follow the survey.
function hearPlace(r){
  if(!ctx)$("audio").click();
  if(!ctx||read(230)!==1)return;
  ctx.resume();
  const g=k=>read(k,r),src=g(257),pitch=49+src%23,level=.015+.00062*g(245),
    pan=Math.max(-.85,Math.min(.85,(read(233,src)-g(233))/45)),wet=g(241),hops=g(262);
  const echo=(2*Math.sqrt(g(261))+4*g(240))/343;
  tone(pitch,2.3,0,level,pitch,pan);
  for(let i=0;i<5;i++){
    const t=i*(.32+(src%7)*.019),hz=pitch*(2+g(248)%3);
    tone(hz,.42,t,level/(1+hops/5),hz*.985,pan);
    if(g(240)>1)tone(hz,.3,t+echo,level*.26,hz*.97,-pan);
  }
  for(let i=0;i<Math.min(16,Math.ceil(wet/5));i++){
    let x=(i*37+g(233)+r)%67;
    tone(500+x*6,.15,.03*x,.025,240+x,-.78+x/42);
  }
}
function openPlace(r=read(0),initial=0){
  if(read(230)!==1||!Number.isInteger(r)||!rooms[r])return;
  stopWatch();
  const here=read(0),g=k=>read(k,r),tier=["Street",...decks],id=rooms[r].code,d=g(231);
  const turn=read(4),live=turn===read(5)&&tab!=="past",start=read(269),date=stamp(read(3));
  const caption=i=>rooms[i].code+" · "+placeName(i);
  const low=g(236),first=g(259),source=g(263),clock=g(266),span=g(265),left=g(264);
  const address=(i,a=angle)=>openPlace(i,a);
  const mark=(el,k)=>{el.id="well"+k;return el};
  const group=(p,cls="wellRow")=>{const c=make("div",cls);p.append(c);return c};
  const add=(p,s,fn,key,cls="control")=>{
    const b=button(s,fn,cls);if(key)mark(b,key);p.append(b);return b
  };
  const link=fn=>{popup.addEventListener("close",fn,{once:true});popup.close()};
  const valid=()=>popup.open&&root.isConnected&&read(4)===turn&&read(230)===1;
  let angle=initial&3,earlier=turn,split=50;
  modal("The Watershed  /  "+id);
  popup.className="well";
  const root=mark(make("div","wellLayout"),"Layout");root.dataset.room=r;
  const picture=group(root,"wellPicture"),panel=group(root,"wellPanel");
  const compass=["NE","SE","SW","NW"];
  const head=group(picture,"wellTop");
  head.append(make("span","",districts[d]+"  /  "+tier[g(232)]),make("span","",date));
  const title=make("h2","",placeName(r));picture.append(title);
  const glass=group(picture,"wellGlass"),sheet=mark(make("canvas"),"Ink");
  sheet.width=800;sheet.height=480;glass.append(sheet);
  sheet.setAttribute("role","img");sheet.setAttribute("aria-label","Cutaway of "+placeName(r));
  sheet.title="Turn one quarter clockwise";sheet.onclick=()=>{angle=(angle+1)&3;drawSheet()};
  const pen=sheet.getContext("2d",{alpha:false}),slide=pen.createImageData(800,480);
  const angles=group(picture),cams=compass.map((label,i)=>add(angles,label,()=>{angle=i;drawSheet()},"Cam"+i));
  const listen=add(angles,"Listen",()=>hearPlace(r),"Listen");
  listen.title="Play a brief sound from this room. Turns sound on.";
  add(angles,"PNG",()=>{
    const a=make("a");a.href=sheet.toDataURL();a.download=id+"-"+compass[angle]+"-turn-"+turn+".png";a.click();
  },"Save");
  const note=make("p","wellVoice",placeVoice(r));picture.append(note);
  const controls=group(picture,"wellCompare");
  const label=make("div","wellTop"),before=make("span"),after=make("span","","Now · "+g(241)+" mm");
  label.append(before,after);controls.append(label);
  function slider(id,name,min,max,value,fn){
    const a=mark(make("input","scrub"),id);a.type="range";a.min=min;a.max=max;a.value=value;
    a.setAttribute("aria-label",name);a.oninput=()=>fn(+a.value);return a;
  }
  const shutter=slider("Shutter","Reveal earlier room",0,100,50,n=>{split=n;drawSheet()});
  const choose=group(controls);
  const timebar=slider("History","Compare an earlier survey turn",start,turn,turn,n=>{earlier=n;drawSheet()});
  const then=add(choose,"First survey",()=>{earlier=start;timebar.value=start;drawSheet()},"Then");
  choose.append(timebar);
  const restore=add(choose,"Reset",()=>{earlier=turn;timebar.value=turn;drawSheet()},"Now");
  controls.append(shutter,make("small","wellHint","Choose a past turn, then slide the divider across the same room."));
  controls.hidden=turn===start;
  function drawSheet(){
    if(!valid())return;
    sheet.setAttribute("aria-label",caption(r)+", "+compass[angle]+" cutaway at "+date);
    cams.forEach((b,i)=>b.setAttribute("aria-pressed",String(angle===i)));
    const ptr=api.view_place(r,angle);listen.disabled=!ptr;
    if(!ptr){
      pen.fillStyle="#10130f";pen.fillRect(0,0,800,480);pen.fillStyle="#ded1b3";pen.font="34px Poster";pen.fillText("Shutter closed",295,245);return;
    }
    paint(ptr,slide);pen.putImageData(slide,0,0);
    before.textContent="Compare earlier turns";shutter.hidden=true;
    then.disabled=earlier===start;restore.disabled=earlier===turn;
    if(earlier>=turn)return;
    try{
      if(!api.recall(earlier)||!read(230)){before.textContent="Private turn";return}
      const old=api.view_place(r,angle);
      if(!old){before.textContent="Private turn";return}
      paint(old,slide);
      const edge=8*split;
      if(edge)pen.putImageData(slide,0,0,0,0,edge,480);
      if(edge!==0&&edge<800){pen.fillStyle="#ee824c";pen.fillRect(edge-1,0,3,480)}
      before.textContent="Turn "+earlier+" · "+time(read(3))+" · "+g(241)+" mm";
      shutter.hidden=false;
    }finally{api.recall(turn)}
  }
  function apply(cmd,next=r){
    if(!valid()||!yes(cmd))return;
    go(cmd);
    if(read(230)!==1){popup.close();return}
    address(next);
  }
  const links=group(panel);
  add(links,"City atlas",()=>link(()=>openCity(r)),"Atlas");
  add(links,"Walk a route",()=>link(()=>openRoute(r===here?undefined:r)),"Route");
  if(r!==here)add(links,"Find Kas",()=>address(here),"Kas");
  const tag=make("div","wellTag",here===r?"Kas is here":g(252)?"Kas has stopped here "+g(252)+(g(252)===1?" time":" times"):"Kas hasn’t stopped here");
  panel.append(tag);
  if(read(280)===1)nightReadings(r,panel,live,{link,add,group,apply});
  const stats=group(panel,"wellStats");
  for(const [n,v] of [["Depth",g(241)+" mm"],["High mark",g(242)+" mm"],["Throughflow",g(249)+" L/min"],
      ["Height",(g(235)/100).toFixed(2)+" m"],["Air",(g(244)/10).toFixed(1)+" °C"],["Floor area",g(261)+" m²"]]){
    const s=make("span");s.append(make("small","",n),make("strong","",v));stats.append(s);
  }
  const timer=group(panel,"wellTop");
  timer.append(make("span","","Water  /  Next 6 hours"),make("span","","mm"));
  const chart=mark(make("canvas"),"Chart");chart.width=860;chart.height=158;
  chart.setAttribute("role","img");chart.setAttribute("aria-label","Water depth over the next 6 hours");
  const values=Array.from({length:25},(_,i)=>api.forecast(r,i));
  const forecastLabel=make("small","wellHint");
  function plot(i){
    const c=chart.getContext("2d"),top=Math.max(20,Math.ceil(Math.max(...values)/20)*20);
    c.fillStyle="#101612";c.fillRect(0,0,860,158);
    c.font="21px Mono";c.lineWidth=2;
    for(let k=0;k<7;k++){
      c.fillStyle="#38423b";c.fillRect(38+130*k,12,1,103);
      c.fillStyle="#cec9b9";c.textAlign="center";c.fillText(k?"+"+k+"h":"now",38+130*k,145);
    }
    for(let j=0;j<25;j++){
      const h=Math.max(2,values[j]*100/top);
      c.fillStyle=j===i?"#ff9564":values[j]>=105?"#94d9cf":"#509d96";c.fillRect(24+j*32.5,115-h,28,h);
    }
    forecastLabel.textContent=(i?time(read(3)+15*i):"Now")+" · "+values[i]+" mm   /   Peak "+Math.max(...values)+" mm at "+time(read(3)+values.indexOf(Math.max(...values))*15);
  }
  chart.setAttribute("aria-label","Forecast in 15 minute steps, millimetres. "+values.join(", "));
  chart.onpointermove=chart.onpointerdown=e=>{const box=chart.getBoundingClientRect();plot(Math.max(0,Math.min(24,Math.round(((e.clientX-box.left)*860/box.width-38)/32.5))))};
  panel.append(chart,forecastLabel);plot(0);
  const actions=group(panel);
  if(live){
    for(const [c,t] of [[803,"+ 15 min"],[804,"+ 1 hr"],[805,"+ 6 hr"]])add(actions,t,()=>apply(c),"Tick"+c).disabled=!yes(c);
  }else actions.append(make("small","wellHint","History · Viewing turn "+turn+" of "+read(5)));
  const tank=group(panel,"wellTank");
  const lead=make("div","wellTop");lead.append(make("span","",left?"Following the release":"Test the drains"),make("span","",left?duration(Math.max(0,left*15-read(3)%15))+" left":"38,400 L"));
  tank.append(lead);
  if(left){
    let front=source;
    for(let i=0;i<clock&&read(236,front)>=0;i++)front=read(236,front);
    const lag=g(267),status=lag<0?"This room is off its path.":lag>clock?"Reaches this room in "+duration(15*(lag-clock)-read(3)%15)+".":clock<lag+span?"The release is passing through here.":"The release has passed through.";
    tank.append(make("small","wellHint","From "+caption(source)+". "+status));
    const follow=group(tank);
    add(follow,"Front · "+rooms[front].code,()=>address(front),"Front");
    if(live)add(follow,"Follow 15 min",()=>apply(803,read(236,front)>=0?read(236,front):front),"Follow","primary").disabled=!yes(803);
  }else if(live){
    tank.append(make("small","wellHint","Release here at the next quarter hour. Water moves one drain every 15 min. This changes the city."));
    const test=group(tank);
    add(test,"Fast · 1 hr",()=>apply(48000+r),"Fast").disabled=!yes(48000+r);
    add(test,"Slow · 2 hr",()=>apply(50048+r),"Slow").disabled=!yes(50048+r);
  }else tank.append(make("small","wellHint","The tank was idle at this turn."));
  const drain=group(panel,"wellDrain");
  drain.append(make("div","wellTag",g(238)+" upstream "+(g(238)===1?"room":"rooms")+" incl. this one · "+(low<0?"Outfall":duration(g(237)*15)+" to outfall")));
  if(low>=0)add(drain,"Downstream  →  "+caption(low),()=>address(low),"Down");
  if(first!==r)add(drain,"Headwater  ↑  "+caption(first),()=>address(first),"Up");
  const doors=group(picture,"wellDoors");
  const compassNames={1:"N",2:"E",4:"S",8:"W",16:"UP",32:"DN"};
  doors.append(make("div","wellTag","Adjoining rooms · inspect without moving"));
  for(const n of adj[r]){
    const distance=(api.street(r,n,0)/10).toFixed(1),dir=compassNames[api.street(r,n,6)];
    const b=add(doors,"",()=>address(n),"Exit"+n,"wellDoor");
    b.append(make("i","",dir),make("span","",caption(n)),make("span","",distance+" m"));
  }
  const info=make("small","wellHint",terrainNames[g(248)]+" · "+useNames[g(256)]+" · light "+g(246)+"/100 · draught "+g(247)+"/100 · sound "+g(245)+"/100");
  doors.append(info);
  const nearest=g(257);
  if(nearest!==r)add(doors,"Machinery at "+caption(nearest),()=>address(nearest),"Source","help");
  body.append(root);popup.scrollTop=0;drawSheet();
}
