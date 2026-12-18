/* Fork the day. The left-hand record belongs to the player. The right-hand
   record lives in a disposable, import-free instance with its own memory. */
function openFork(){
  const shut=g=>(g.readout(2,0)&2048)||g.readout(154,0)>0;
  if(!api||popup.open||shut(api)||read(181)<1)return;
  const end=read(4),episodes=read(181),groups=[];
  for(let i=0;i<episodes;i++){
    const turn=api.episode(i,0);
    if(turn<1||turn>end||!isAway(read(20,turn)))continue;
    if(groups.at(-1)?.turn!==turn)groups.push({turn,start:i,pref:api.episode(i,27)});
    groups.at(-1).stop=i+1;
  }
  if(!groups.length)return;
  const names=["Her judgement","Shelter","Exploration","Orchard"],angles=["NE","SE","SW","NW","Story"];
  const id=(n,e)=>{e.id="fk"+n;return e};
  const label=(e,s)=>{e.setAttribute("aria-label",s);return e};
  const key=(n,s,fn,cls="control")=>id(n,button(s,fn,cls));
  const group=(s,...els)=>{const e=make("div","fk"+s);e.append(...els);return e};
  const select=(n,name)=>label(id(n,make("select","control")),name);
  const percent=(n,d)=>Math.round(n*100/d)+"%";
  const nextFrame=()=>new Promise(resolve=>requestAnimationFrame(resolve));
  const entries=(g,start,stop)=>{
    const out=new Map();
    for(let i=start;i<stop;i++){
      const at=k=>g.episode(i,k);
      if(at(0)<0||at(3)<0)continue;
      out.set(at(1),{i,r:at(3),kind:at(4),result:at(17),goal:at(6),site:at(5)});
    }
    return out;
  };
  let twin=null,ram=null,pending=null,closed=false,version=0,timeout=null;
  let pair=[],split=-1,position=0,camera=0,turn=0;
  modal("Fork the day");popup.className="forkDay";
  const desk=group("Desk"),away=select("Away","Recorded absence"),choice=select("Choice","Suggestion for the other day");
  const valid=()=>!closed&&desk.isConnected&&popup.open&&read(4)===end&&read(181)===episodes&&!shut(api);
  const note=id("Note",make("div","fkNote")),busy=id("Busy",make("div","fkLoading"));
  busy.setAttribute("role","status");
  const header=(title,pick)=>{const l=make("label");l.append(make("span","",title),pick);return l};
  const pairBox=group("Pair"),results=group("Results");
  const panels=["Real","Other"].map(s=>{
    const place=id(s+"Room",make("strong")),image=id(s,make("canvas")),task=id(s+"Task",make("span"));
    image.width=800;image.height=480;image.setAttribute("role","img");
    const ctx=image.getContext("2d",{alpha:false}),pixels=ctx.createImageData(800,480);
    pairBox.append(group("Panel",place,image,task));
    return {place,image,task,ctx,pixels};
  });
  const backward=label(key("Prev","‹",()=>step(position-1)),"Previous hour"),
    forward=label(key("Next","›",()=>step(position+1)),"Next hour"),
    run=key("Play","Play both",playPair,"primary"),
    first=key("Split","First split",()=>step(split)),
    exportKey=key("Export","Export other save",download,"quiet");
  const bearings=angles.map((a,i)=>key("Lens"+i,a,()=>{camera=i;step(position)}));
  const timeRange=label(id("Time",make("input")),"Hour in both stories");
  timeRange.type="range";timeRange.min=0;timeRange.step=1;
  timeRange.oninput=()=>step(+timeRange.value);
  const strip=id("Strip",make("canvas")),when=id("When",make("span")),which=id("Which",make("span"));
  strip.width=1600;strip.height=48;strip.setAttribute("aria-hidden","true");
  const overlap=id("Overlap",group("Stats"));
  results.append(pairBox,group("Captions",when,which),strip,timeRange,
    group("Transport",backward,run,forward,first,group("Angles",...bearings)),overlap,
    group("Save",make("span","","The other save ends here. Your live story stays in place."),exportKey));
  results.hidden=true;
  desk.append(group("Choices",header("A / Recorded absence",away),header("B / Other suggestion",choice)),note,busy,results);
  body.append(desk);
  const opts=document.createDocumentFragment();
  for(const g of groups){
    const t=api.episode(g.start,1);
    opts.append(new Option("Turn "+g.turn+" · Day "+(1+Math.floor(t/1440))+" · "+duration(read(20,g.turn)-AWAY),String(g.turn)));
  }
  away.append(opts);away.selectedIndex=groups.length-1;
  away.onchange=chooseDay;choice.onchange=replay;
  function chooseDay(){
    const pref=groups[away.selectedIndex].pref;
    choice.replaceChildren(...names.map((s,i)=>new Option(s+(pref===i?" · as recorded":""),String(i))));
    choice.value=String(pref===2?1:2);
    replay();
  }
  function hide(){
    pause();results.hidden=true;pair=[];
    for(const p of panels){
      p.ctx.clearRect(0,0,800,480);p.place.textContent="";p.task.textContent="";
      label(p.image,"No picture");
    }
  }
  function dispose(){
    closed=true;version++;hide();twin=null;ram=null;pending=null;
    // The shared dialog keeps its children after closing. Drop this tree
    // even if no subsequent reader is opened, releasing the replay buffers.
    desk.remove();
  }
  popup.addEventListener("close",dispose,{once:true});
  function pause(){clearTimeout(timeout);timeout=null;run.textContent="Play both"}
  function playPair(){
    if(timeout!==null){pause();return}
    if(!valid()||!pair.length)return;
    if(position===pair.length-1)display(0);
    run.textContent="Pause";
    function tick(){
      if(!valid()||document.hidden||position>=pair.length-1){pause();return}
      display(position+1);
      if(position>=pair.length-1){pause();return}
      timeout=setTimeout(tick,1200);
    }
    timeout=setTimeout(tick,1200);
  }
  function step(i){pause();if(valid()&&pair.length)display(Math.max(0,Math.min(i,pair.length-1)))}
  function download(){
    if(!valid()||!twin||results.hidden||shut(twin)||!pair.length)return;
    const n=twin.encode(),p=twin.savebuf();
    if(n<16||n>40016)return;
    const blob=new Blob([ram.slice(p,p+n)],{type:"application/octet-stream"});
    const anchor=make("a"),url=URL.createObjectURL(blob);
    anchor.href=url;anchor.download="Aethelgard-fork-"+turn+"-"+choice.value+".whs";
    anchor.click();setTimeout(()=>URL.revokeObjectURL(url),30000);
  }
  // Separate memory is intentional. Never point the player's renderer at
  // the alternate module, including during asynchronous progress updates.
  async function replay(){
    const gen=++version,ok=()=>valid()&&version===gen;
    hide();busy.hidden=false;
    const g=groups[away.selectedIndex],t=g.turn,pref=+choice.value,changed=pref!==g.pref;
    turn=t;
    note.textContent=changed?"Original suggestion · "+names[g.pref]+". Both days give Kas the same amount of time.":
      "Same suggestion, same history. This repeats the original absence exactly.";
    if(changed&&isAway(read(20,t-1)))note.textContent+=" Your suggestion counts as a check-in between absences. It can change when she expects you back.";
    busy.textContent="Opening the other journal…";
    try{
      await nextFrame();if(!ok())return;
      if(!twin){
        pending??=WebAssembly.instantiate(unpack(binary),{});
        const instance=await pending;
        if(!ok())return;
        pending=null;twin=instance.instance.exports;ram=new Uint8Array(twin.memory.buffer);
        const base=api.plates_buf();
        ram.set(U.subarray(base,base+345*48000),twin.plates_buf());
      }
      if(!twin.new_game())throw Error("The other journal could not start.");
      let deadline=performance.now()+10;
      for(let i=1;i<t;i++){
        if(twin.play(read(20,i))!==1)throw Error("The earlier walk could not be reconstructed.");
        if(i%16===0&&performance.now()>deadline){
          busy.textContent="Retracing her steps  ·  "+percent(i,t);
          await nextFrame();if(!ok())return;
          deadline=performance.now()+10;
        }
      }
      if(shut(twin))throw Error("The shutter was closed. Choose another absence.");
      if(changed&&(!twin.allowed(754+pref)||twin.play(754+pref)!==1))
        throw Error("A suggestion was unavailable before this absence.");
      const start=twin.readout(181,0);
      if(twin.play(read(20,t))!==1)throw Error("No space for this extra turn. Try an earlier day.");
      if(shut(twin))throw Error("Kas kept this hour to herself. Try another day.");
      const a=entries(api,g.start,g.stop),b=entries(twin,start,twin.readout(181,0));
      const left=new Set(),right=new Set();
      let tasks=0,moves=0;
      for(const [minute,x] of a){
        const y=b.get(minute);
        if(!y)continue;
        const task=x.kind!==y.kind||x.result!==y.result,move=x.r!==y.r;
        tasks+=Number(task);moves+=Number(move);
        left.add(x.r);right.add(y.r);
        pair.push({minute,x,y,task,move});
      }
      if(!pair.length)throw Error("There are no shared hours to show.");
      split=pair.findIndex(v=>v.task||v.move);
      let common=0;for(const r of left)if(right.has(r))common++;
      const union=left.size+right.size-common;
      const stat=(h,s)=>group("Stat",make("strong","",h),make("span","",s));
      overlap.replaceChildren(stat(percent(tasks,pair.length),"different tasks"),stat(percent(moves,pair.length),"different rooms"),stat(percent(common,union),"room overlap · "+common+" of "+union));
      overlap.title="Task and room changes compare each shared hour. Jaccard overlap divides the number of distinct rooms in both stories by the number in either.";
      if(a.size!==pair.length||b.size!==pair.length)note.textContent+=" Only hours visible on both sides appear.";
      first.disabled=split<0;first.textContent=split<0?"Same path":"First split";
      run.disabled=pair.length<2;timeRange.disabled=pair.length<2;timeRange.max=pair.length-1;
      busy.hidden=true;results.hidden=false;display(Math.max(0,split));
    }catch(e){
      if(!ok())return;
      pending=null;hide();busy.hidden=false;busy.textContent=e instanceof Error?e.message:"This absence could not be replayed.";
    }
  }
  function draw(p,g,item,other){
    const addr=g.life_frame(item.i,camera);
    if(!addr){
      p.ctx.clearRect(0,0,800,480);p.place.textContent="Shutter closed";p.task.textContent="";label(p.image,"Shutter closed");return;
    }
    if(!other)paint(addr,p.pixels);
    else{
      const rgba=p.pixels.data;
      for(let a=0;a<384000;a++){
        const black=ram[addr+(a>>3)]&(128>>(a&7)),j=a*4;
        rgba[j]=black?4:244;rgba[j+1]=black?5:240;rgba[j+2]=black?4:226;rgba[j+3]=255;
      }
    }
    p.ctx.putImageData(p.pixels,0,0);
    const heading=rooms[item.r].name;
    p.place.textContent=(other?"B":"A")+"  /  "+heading;
    const detail=item.kind===7?"Walking · "+lifeKinds[item.goal]:lifeTask(item.i,g);
    p.task.textContent=rooms[item.r].code+" · "+detail;
    label(p.image,(other?"Other day":"Recorded day")+" · "+heading+" · "+detail+" · "+angles[camera]);
  }
  function display(i){
    position=i;
    const row=pair[i];
    try{draw(panels[0],api,row.x,false);draw(panels[1],twin,row.y,true)}
    finally{api.frame(activeMode)}
    timeRange.value=i;timeRange.setAttribute("aria-valuetext",stamp(row.minute));
    backward.disabled=i===0;forward.disabled=i===pair.length-1;
    bearings.forEach((e,j)=>e.setAttribute("aria-pressed",String(j===camera)));
    when.textContent=stamp(row.minute);
    which.textContent=(i+1)+" / "+pair.length+"  ·  "+(row.task&&row.move?"Both changed":row.move?"Room changed":row.task?"Task changed":"Same stop");
    const ctx=strip.getContext("2d"),step=strip.width/pair.length;
    ctx.clearRect(0,0,strip.width,strip.height);
    for(let k=0;k<pair.length;k++){
      const w=Math.max(1,step-Math.min(5,step*.14));
      for(const [j,state] of [pair[k].task,pair[k].move].entries()){
        ctx.fillStyle=state?"#fa8856":"#5d6055";ctx.fillRect(k*step,5+j*22,w,16);
      }
    }
    ctx.strokeStyle="#eee5cc";ctx.lineWidth=4;ctx.strokeRect(i*step+2,2,Math.max(4,step-5),44);
  }
  chooseDay();popup.scrollTop=0;
}
