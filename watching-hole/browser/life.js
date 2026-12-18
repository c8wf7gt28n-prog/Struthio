const lifeKinds=["Sleep","Mend","Explore","Study","Tea","Garden","Chime","Walk","Shelter","Listen","Tin mouse"];
const lifeCommands=["A Life of Her Own","Change time alone","Her judgement","Keep the house dry","Find new rooms","Care for the orchard","Call her home","A star in the margin","A mark of caution"];
function lifeTask(i,engine=api){
  const k=engine.episode(i,4),s=engine.episode(i,17);
  if(k===10)return "Pierced a reply";
  if(k===3)return ["Water marks","Moth dust","A salt line","The motor","A quiet room","Plant study"][s];
  if(k===4)return ["Tea with Eight","A pear for Eight","Waiting for Eight"][s];
  if(k===5)return ["Set a pan","Fitted a wick","Lit the bulb","Picked a pear","Pruned a tree","Planted a pip","Mended the drain","Found three pips","Followed a moth"][s];
  if(k===6)return ["","Chose the vent","Collected keys","Cut the thread","Tied each key","Tuned the gaps","Hung the chime"][s];
  return ["Fell asleep","Packed the joint","Opened a new door","","","","","On the road","Found shelter","Stopped to listen"][k]||"";
}
function beginLife(month=false){
  confirmed(month?"Spend a month apart?":"Spend a day apart?",()=>{
    if(accept(unpack(ferryTapes[1]))&&[712,752,month?45664:2464].every(c=>api.play(c)===1))resume();
    else problem("I couldn’t find her notebook.");
  });
}
function lifeReaders(){
  if(!read(181)||read(154)||f(2048))return;
  if(tab!=="scene")tinReaders();
  const opener=button("Footsteps",()=>openFootsteps(),"primary");
  opener.id="lifeReplay";
  const why=button("The balance",()=>openMind(),"control");why.id="lifeWhy";
  row(opener,why).classList.add("lifeLinks");
  const map=button("Her map",openThread,"control");map.id="lifeThread";
  const other=button("Fork the day",()=>openFork(),"control");other.id="lifeFork";
  row(map,other).classList.add("lifeLinks");
  if(read(191)===6){
    const keys=button("Play the wind chime",()=>openChimes(),"control wide");keys.id="lifeMusic";side.append(keys);
  }
}
function herTime(r,cmd){
  if(read(154))return;
  if(!read(180)){
    if(yes(752)){
      const offer=make("details","fieldBook");
      offer.id="lifeOffer";
      offer.append(make("summary","","A Life of Her Own"),make("p","layerHint","Let Kas go out while you’re away. She can walk on, make repairs, tend and share fruit, or spend a day on an idea of her own. Her decisions enter History. You can pause at any time."),btn(752,"Give Kas her own time","primary wide"));
      side.append(offer);
    }
    return;
  }
  tinDesk();
  const n=read(181),active=read(180)===1,latest=n-1;
  section("A Life of Her Own",active?(n===1?"1 decision":n+" decisions"):"Paused");
  if(n){
    const same=api.episode(latest,0)===read(4);
    if(!same)hint("Last entry  ·  "+rooms[api.episode(latest,3)].code+"  /  "+lifeTask(latest));
    else{
      let i=latest,set=new Set();
      while(i>=0&&api.episode(i,0)===read(4)){set.add(api.episode(i,3));i--}
      const count=latest-i;
      const s=make("div","lifeRibbon");
      s.title="Each mark represents one decision, up to the last 72.";
      for(let j=Math.max(i+1,n-72);j<n;j++){
        const b=make("i");b.style.height=5+api.episode(j,11)*.21+"px";b.dataset.note=api.episode(j,4);s.append(b);
      }
      const l=make("p","layerHint","She spent "+duration(cmd-AWAY)+" away from the glass. "+count+(count===1?" entry":" entries")+" across "+set.size+(set.size===1?" room.":" rooms."));
      side.append(s,l);
    }
    lifeReaders();
  }else hint("Leave for an hour to see her first decision. Closing the page also counts when the real-time clock is on.");
  if(active&&read(144)<0&&n<read(198)){
    const controls=make("div","lifeAway");
    for(const [min,t] of [[60,"1 hour"],[480,"8 hours"],[1440,"1 day"],[10080,"7 days"]]){
      const b=btn(1024+min,t);b.setAttribute("aria-label","Leave for "+t);controls.append(b);
    }
    section("Leave her alone",read(197)?(60-read(197))+" min to next step":"");
    side.append(controls);
  }else if(n>=read(198))hint("Her notebook is full. Export the story before starting another.");
  else if(read(144)>=0)hint("The repair you marked takes priority over her own plans. Check the job below.");
  const desk=make("details","fieldBook");desk.id="lifeChoices";
  const requests=["Her judgement","Shelter","Exploration","Orchard"];
  desk.append(make("summary","","Make a suggestion  ·  "+requests[read(185)]));
  const prefs=make("div","hourWork");
  for(let i=0;i<4;i++){
    const b=btn(754+i,requests[i]);b.setAttribute("aria-pressed",String(read(185)===i));prefs.append(b);
  }
  desk.append(make("p","layerHint","A suggestion changes the weight she gives a task. It stays until you change it."),prefs);
  if(n&&read(189)<n){
    const goal=api.episode(latest,6);
    desk.append(make("p","layerHint","Her last aim was “"+lifeKinds[goal]+"”. Leave a mark by it. She’ll carry it into her next decision."),btn(759,"Encourage this","control wide"),btn(760,"Ask her to be cautious","control wide"));
  }
  desk.append(btn(758,read(186)?"Take back the call":"Call her home next time","control wide"),btn(753,active?"Pause her own time":"Resume her own time","quiet wide"));
  side.append(desk);
  const stage=read(191),dest=read(190);
  if(stage){
    const line=["","A pencil cross over the vent.","Four old keys in her pocket.","Four lengths of thread.","A loose knot at the head of each key.","She’s listening for the right distance between them.","Four keys moving in the draught."];
    hint(rooms[dest].code+"  /  "+line[stage]);
    if(r!==dest)hoursWalk(dest,stage===6?"Go to the wind chime":"Go to her workbench");
  }
  if(r!==0&&r!==140)hoursWalk(0,"Walk home");
}
