/* Six Minutes is entered at the Warm Wall. Controls read the native
 * state, including turns replayed under History. */
const sixTitles=["Six Minutes","The chair","Four circles","Under the door","The paper strip","Her teaspoon","The little fold","A cross in wool","The second lamp","The listener","A hand's width","Across the sill","Tea for two"];
const dayTitles=["First tea","Bootlaces","The washing line","One more page"];
const sixActions=["Inspect the chair","Draw a chalk line","Hold it to the lamp","Tap once","Tap twice","Tap three times","Tuck the spoon into the fold","Stitch a cross","Turn the light towards the door","Listen at the door","Give one soft knock","Offer the spoon","Set a second place"];
function sixStart(){
  confirmed("Start Six Minutes?",()=>{
    if(accept(unpack(chairTape)))resume();
    else problem("Could not open the chair sample.");
  });
}
function sixCaption(){
  const n=read(51),last=read(20,read(4));
  if(last>=570&&last<583 || isAway(last)&&[2,3,9,10].includes(n)&&read(54)>0)return text(api.line());
  return text(api.six_note());
}
function sixPane(){
  const s=read(51),v=read(1);
  if(!s){
    side.append(btn(570,"Six Minutes · Inspect the chair","primary wide"));
  }else if(v!==0){
    side.append(btn(512,(read(57)?"Return to "+bridgeTitle():s===12?"Return to the table":"Six Minutes · "+sixTitles[s]),"control wide"));
  }else{
    describe("Six Minutes  /  B5-02   ·   "+pad(s)+" / 12",sixTitles[s],sixCaption());
    if(s===4){
      section("Knock each group in order",(read(52)+1)+" / 3");
      const holes=make("div","rhythm");
      Array.from(String(read(53))).forEach((x,i)=>{
        let mark=make("div",i<read(52)?"heard":i===read(52)?"listening":"", "●".repeat(+x));
        mark.setAttribute("aria-label",x+" holes"+(i<read(52)?", heard":""));holes.append(mark);
      });
      side.append(holes);
      row(...[1,2,3].map(k=>{
        const b=btn(572+k,String(k),"control punch");
        b.setAttribute("aria-label",sixActions[k+2]);return b;
      }));
      side.append(make("p","muted","Count the holes from the left. Play one group at a time with 1, 2 or 3."));
    }else{
      for(let n=571;n<=582;n++)if(yes(n))side.append(btn(n,sixActions[n-570],"primary wide"));
      if(s===2||s===9){
        const m=6-read(54);
        side.append(btn(AWAY+m,(s===2?"Give her ":"Stay quiet for ")+m+(m===1?" minute":" minutes"),s===2?"primary wide":"control wide"));
        side.append(make("p","muted",realTime?"Or leave the game here and return in "+m+" min. Leave Kas at home while the clock runs.":"The manual time button above works with real time paused."));
      }
    }
    if(s===12){
      if(yes(583))side.append(btn(583,"The Second Address · Lift the cup","primary wide"));
      const compare=button("See how the room changed",()=>compareRoom(0,read(4)),"control wide");
      side.append(compare);
      side.append(btn(513,"See what Kas is doing","quiet wide"));
    }
  }
  if(v===1&&read(56)<105&&s){
    describe("Off the clock  /  B5-02","A quiet hour","I shall need a few minutes to myself. I'm perfectly capable of being boring.");
    side.append(btn(AWAY+15,"Leave for fifteen minutes","primary wide"));
  }
  if(v===1&&read(56)>=105){
    const name=dayTitles[read(56)-105];
    describe("Off the clock  /  B5-02",name,text(api.bench_note()));
    if(s)side.append(btn(AWAY+360,"Come back in six hours","primary wide"));
  }
}
function sixSound(cmd){
  if(cmd>=573 && cmd<=575){
    const n=cmd-572;
    for(let j=0;j<n;j++){
      tone(169,.19,j*.23,.18,69);tone(372,.07,j*.23,.04,100);
    }
    if(read(52)||read(51)===5)tone(245,.42,n*.23+.18,.06,126);
  }else if(cmd===579||cmd===580)tone(137,.44,0,.115,53);
  else if(cmd===582){tone(972,.65,0,.055,946);tone(834,.57,.33,.04,820)}
  else tone(726,.22,0,.04,139);
}
/* Compare memories without moving the playhead or changing either save.
 * Never reveal the view while the shutter is closed. */
function compareRoom(a,b,place,link=null){
  if(f(2048)||a>=b)return;
  const here=read(4),room=read(21,a);
  if(!link&&room!==read(21,b))return;
  const pairs=[];
  try{
    for(const t of [a,b]){
      if(!api.recall(t)||f(2048))return;
      const image=document.createElement("canvas"); image.width=800;image.height=480;
      const c=image.getContext("2d"),buffer=c.createImageData(800,480);
      paint(api.frame(link&&t===a?link.mode:0),buffer);c.putImageData(buffer,0,0);
      pairs.push({image,caption:stamp(read(3))+(link?"":" · "+rooms[room].views[read(1)].key.replaceAll("_"," "))});
    }
  }finally{api.recall(here)}
  modal((place||rooms[room].name)+" · Then and now",true);
  const surface=document.createElement("canvas"),brush=surface.getContext("2d");
  surface.width=800;surface.height=480;surface.className="compare";surface.setAttribute("role","img");
  surface.setAttribute("aria-label","Room at turn "+a+" on the left and turn "+b+" on the right");
  const slider=make("input","scrub");slider.type="range";slider.min=0;slider.max=800;slider.value=400;
  slider.setAttribute("aria-label","Reveal the earlier view");
  const drawMemory=()=>{
    const x=+slider.value;
    brush.drawImage(pairs[1].image,0,0);
    if(x)brush.drawImage(pairs[0].image,0,0,x,480,0,0,x,480);
    if(x>0&&x<800){brush.fillStyle="#fa8856";brush.fillRect(x-1,0,2,480)}
  };
  slider.oninput=drawMemory;
  function move(e){
    const bounds=surface.getBoundingClientRect();
    slider.value=(e.clientX-bounds.left)*800/bounds.width;drawMemory();
  }
  surface.onpointerdown=e=>{surface.setPointerCapture(e.pointerId);move(e)};
  surface.onpointermove=e=>{if(surface.hasPointerCapture(e.pointerId))move(e)};
  const labels=make("div","row compareLabels");
  labels.append(button("Earlier · "+pairs[0].caption,()=>{slider.value=800;drawMemory()},"quiet"),
    button("Later · "+pairs[1].caption,()=>{slider.value=0;drawMemory()},"quiet"));
  body.append(surface,slider,labels);drawMemory();
  if(link)for(const t of [a,b]){
    const p=make("p","tableQuote",text(api.turn_text(t)).replace(/(^|[\s(])'/g,"$1‘").replaceAll("'","’"));
    p.prepend(make("small","",(t===a?"Then":"Now")+" · "+rooms[read(21,t)].name));body.append(p);
  }
}
