/* A room, held still while the tape moves. Only the comparison cursor is
 * private to this reader. Never mutate the journal or yield inside recall. */
function openStrata(requested,earlierTurn){
  if(!api||popup.open||(f(2048)||read(154)>0))return;
  const end=read(4),here=read(0),first=new Map(),which=[];
  for(let t=0;t<=end;t++){
    const r=read(21,t);
    which.push(r);
    if(r>=0&&r<512&&!first.has(r)&&rooms[r])first.set(r,t);
  }
  if(read(180)){
    for(let i=0;i<read(181);i++){
      const r=api.episode(i,3),t=api.episode(i,0);
      if(r>=0&&(!first.has(r)||first.get(r)>t))first.set(r,t);
    }
  }
  if(!first.size)return;
  const fields=[
    [91,"Water","Dry","Shallow","Deep"],
    [90,"Light","Dark","Lit"],
    [92,"Steam","Clear","Mist","Thick"],
    [93,"Stool","Near","Centre","Far"],
    [94,"Chalk","Bare","Cross"],
    [98,"Tracks","None","Wet"],
    [97,"Tin lamp","Absent","On stool"],
    [96,"Ceiling","Auto","Shaded","Spare"],
    [95,"Wear","0 / 4","1 / 4","2 / 4","3 / 4","4 / 4"],
    [101,"Pressure","Shut","Low","High"],
    [102,"Circuit","Off","On"],
    [103,"Heat","Cold","Warm","Hot"],
    [109,"Passage","Shut","Open"],
    [105,"Print","None","Matches","Differs"],
    [107,"Lamp job","Idle","Requested"],
    [111,"Kas’s work","None","Done"],
    [130,"Rain","Clear","Drizzle","Rain","Squall"],
    [122,"Stone","Dry","Damp","Wet","Saturated"],
    [123,"Light outside","Night","Dawn","Day","Dusk"],
    [124,"Machinery","Idle","Rising","Working","Slowing"],
    [125,"Moths","None","One","Two","Three"],
    [126,"Mineral crust","None","Dust","Crystals","Heavy"],
    [127,"Pan","None","Empty","Half","Full"],
    [128,"Drain","Old","Mended"],
    [129,"Tree","None","Pip","Shoot","Sapling","Blossom"],
    [133,"Fruit","None","Ripe"],
    [152,"Eight","Away","Here"],
    [153,"Cups","None","One","Two","Three"],
    [170,"Kas","Still","Sleeping","Mending","Reading","Tending","Listening"]
  ];
  if(!read(120))fields.splice(16);
  if(read(180))fields.push([192,"Hours alone"],[200,"Place value"],[193,"Last activity",...lifeKinds]);
  const names=["NE","SE","SW","NW"];
  const activeLens=read(99);
  let r=here,start,at,angle=activeLens>=5&&activeLens<=8?activeLens-5:Math.max(0,read(100))%4;
  let from,to,points,stops,events,batch,playing,prior,base,rows,previous;
  const number=t=>String(t).padStart(3,"0");
  const valid=()=>popup.open&&canvas.isConnected&&read(4)===end;
  const element=(el,id,label)=>{
    el.id="strata"+id;
    if(label)el.setAttribute("aria-label",label);
    return el;
  };
  const choice=(id,label,entries=[])=>{
    const node=element(make("select","control"),id,label);
    for(const [v,s] of entries)node.add(new Option(s,v));
    return node;
  };
  const slider=(id,label,max)=>{
    const input=element(make("input","scrub"),id,label);
    input.type="range";input.min=0;input.max=max;
    return input;
  };
  const group=(cls,...nodes)=>{
    const box=make("div","st"+cls);box.append(...nodes);return box;
  };
  const btn=(id,label,fn,aria,cls="control")=>element(button(label,fn,cls),id,aria);
  modal("Room history");
  popup.className="strata";
  const address=choice("Room","Rooms visited through turn "+end,
    [...first].map(([id])=>[id,rooms[id].code+" · "+rooms[id].name]));
  const lens=choice("Lens","View type",[["cut","Cutaway"],["window","Window"]]);
  if(activeLens>=5&&activeLens<=8)lens.value="window";
  const mode=choice("Mode","Compare pictures",[["before","Still"],["wipe","Split"],["difference","Changes"]]);
  const earlier=btn("L","↶",()=>rotate(-1),"Previous angle","quiet");
  const later=btn("R","↷",()=>rotate(1),"Next angle","quiet");
  const direction=element(make("span"),"Angle");
  const old=element(make("span"),"Old"),final=element(make("span"),"Final");
  const canvas=element(make("canvas"),"Frame");
  canvas.width=800;canvas.height=480;canvas.setAttribute("role","img");
  const ctx=canvas.getContext("2d",{alpha:false}),diff=ctx.createImageData(800,480);
  const wipe=slider("Wipe","Share of the frame showing the selected turn",100);
  wipe.value=50;
  const key=element(make("div","stKey"),"Key"),blade=make("div","stBlade");
  const plate=group("Plate",canvas,blade);
  const picture=group("Picture",group("Head",address,lens),
    group("Dates",old,final),plate,
    group("Tools",earlier,direction,later,mode),group("Guide",wipe,key));
  const back=btn("Prev","Previous",()=>step(-1),"Previous landmark");
  const play=btn("Play","Play",()=>playing?pause():run(),null,"primary");
  const next=btn("Next","Next",()=>step(1),"Next landmark");
  earlier.title="Previous angle · Shift + ←";later.title="Next angle · Shift + →";
  back.title="Previous landmark · ←";next.title="Next landmark · →";
  const timeline=slider("Time","Select a turn",end);
  const status=element(make("span"),"Count"),when=element(make("time"),"When");
  const index=choice("Index","Jump to a landmark");
  const filter=choice("Filter","Landmark filter",[
    ["all","All marks"],["visit","Visits"],["change","Changes"],["remote","While away"]]);
  const marks=element(make("canvas"),"Marks");
  marks.width=900;marks.height=36;marks.setAttribute("aria-hidden","true");
  const caption=element(make("div","stCaption"),"Caption");
  const changes=element(make("div","stLedger"),"Changes");
  const jump=btn("Seek","Open in History",()=>{
    pause();popup.close();mapPast=pastBell=false;tab="past";seek(at);
  },null,"quiet");
  const legend=group("Legend",make("span","","Visit"),make("span","","Change away"),make("span","","Other"));
  const notes=group("Notes",group("Time",status,when),marks,timeline,legend,
    group("Steps",back,play,next),group("Stops",filter,index),caption,changes,jump);
  body.append(group("Layout",picture,notes));
  function recall(t){
    if(read(4)!==t&&api.recall(t)!==1)throw Error("Turn unavailable");
    return !(f(2048)||read(154)>0);
  }
  function atCursor(fn){
    // Both api.frame and section_frame reuse the main screen's scratch buffer.
    // Restore the underlying screen even on failure or when the shutter was down.
    try{return fn()}
    finally{recall(end);api.frame(activeMode)}
  }
  function values(){
    // Never disclose an unexplored destination in a passage readout.
    return fields.map(([k])=>k===109?Number(read(k,r)>=0):read(k,r));
  }
  function frame(t){
    if(!recall(t))return null;
    const addr=lens.value==="window"?api.window_frame(r,angle):api.section_frame(r,angle);
    if(!addr)return null;
    const image=ctx.createImageData(800,480);
    paint(addr,image);
    return {image,state:values()};
  }
  function compare(){
    // Tint only the ink that changed. The underlying two samples are always
    // direct copies of the monochrome renderer at exactly the same angle.
    const a=from.image.data,b=to.image.data,out=diff.data;
    let n=0;
    for(let i=0;i<a.length;i+=4){
      if(a[i]===b[i]){
        const pale=b[i]>128;
        out[i]=pale?110:14;out[i+1]=pale?110:16;out[i+2]=pale?101:14;
      }else{
        const ink=b[i]<128;
        out[i]=ink?255:112;out[i+1]=ink?128:220;out[i+2]=ink?65:226;
        n++;
      }
      out[i+3]=255;
    }
    key.replaceChildren(make("span","stAdded","Ink added"),make("span","stLost","Ink lifted"),
      make("span","",n?(n<384?"<0.1":(n/3840).toFixed(1))+"% changed":"No change"));
    ctx.putImageData(diff,0,0);
  }
  function split(){
    if(!from||!to)return;
    const x=Math.round(wipe.value*8);
    ctx.putImageData(to.image,0,0);
    if(x)ctx.putImageData(from.image,0,0,0,0,x,480);
    blade.style.left=wipe.value+"%";
  }
  function present(){
    const canCompare=!!(from&&to&&at!==end),method=canCompare?mode.value:"before";
    mode.disabled=!canCompare;
    blade.hidden=wipe.hidden=method!=="wipe";
    key.hidden=!wipe.hidden;
    plate.classList.toggle("stSplit",!wipe.hidden);
    direction.textContent=(lens.value==="cut"?names:r===0?["Glass","Bench","Door","Floor"]:["Entrance","Diving board","Cubicle","Shoes"])[angle];
    old.textContent="Turn "+number(at);
    final.textContent="Through "+number(end);
    const label=rooms[r].name+" · "+lens.selectedOptions[0].text+" "+direction.textContent+" · Turn "+at;
    if(method==="wipe"){
      old.textContent="Left · "+number(at);final.textContent="Right · "+number(end);
    }
    canvas.setAttribute("aria-label",!from?"The shutter is down":label+(method==="before"?"":" compared to turn "+end));
    if(!from){
      ctx.fillStyle="#080907";ctx.fillRect(0,0,800,480);
      ctx.fillStyle="#ede7d5";ctx.textAlign="center";ctx.font="26px Mono, monospace";
      ctx.fillText("The shutter is down.",400,245);
      key.textContent="Kas kept this turn to herself.";
    }else if(method==="difference")compare();
    else if(method==="wipe")split();
    else{
      ctx.putImageData(from.image,0,0);
      key.textContent=start===end?"First visit. Come back after another turn.":
        at===end?"Last turn in this history. Rewind to compare.":"Split or highlight changes against turn "+number(end)+".";
    }
  }
  function ledger(){
    changes.replaceChildren();
    if(!from||!to)return;
    const a=from.state,b=to.state;
    const row=(name,one,two,cls)=>group("Row "+cls,make("span","",name),make("span","",one),make("span","",two));
    const rest=make("details"),summary=make("summary");
    rest.append(summary);
    let n=0;
    changes.append(row("Room","T "+number(at),"T "+number(end),"stHeader"));
    fields.forEach((field,i)=>{
      const changed=a[i]!==b[i];
      (changed?changes:rest).append(row(field[1],field[2+a[i]]??String(a[i]),field[2+b[i]]??String(b[i]),changed?"stChanged":""));
      if(changed)n++;
    });
    if(n!==fields.length){
      summary.textContent=n?"Unchanged · "+(fields.length-n):at===end?"Room details":"Room details · unchanged";
      rest.open=!!rows;rest.ontoggle=()=>{if(rest.isConnected)rows=rest.open};
      changes.append(rest);
    }
  }
  function info(){
    const e=events.get(at),where=which[at],cmd=read(20,at);
    timeline.value=at;
    timeline.setAttribute("aria-valuetext","Turn "+at+" of "+end);
    when.textContent=stamp(read(22,at));
    status.textContent="Turn "+number(at);
    const title=!from?"Shutter closed":at===start?"First visit":e?.arrival?"Return visit":
      e?.departure?"Kas left":where===r?"Kas is here":"Kas elsewhere";
    const action=from?verb(cmd,where,at):"";
    caption.replaceChildren(make("b","",title+(from&&where!==r?" · "+rooms[where].name:"")),
      make("div","",action||(!from?"This moment is private.":"Turn "+number(at))));
    if(from&&e?.change)caption.append(make("small",e.remote?"stLost":"stAdded",e.effect));
    jump.textContent="View turn "+number(at)+" in History";
    jump.disabled=!from;
    syncIndex();
    ledger();present();
  }
  function show(t,reset=false){
    if(!valid())return;
    at=Math.max(start,Math.min(t,end));
    atCursor(()=>{
      if(reset)to=frame(end);
      from=at===end?to:frame(at);
    });
    info();
  }
  function rotate(by){
    angle=(angle+by+4)%4;show(at,true);
  }
  function pause(){
    clearInterval(playing);playing=null;play.textContent="Play";
  }
  function run(){
    if(stops.length<2)return;
    if(at>=stops.at(-1).turn)show(stops[0].turn);
    play.textContent="Pause";
    playing=setInterval(()=>{
      if(!valid())return pause();
      const e=stops.find(p=>p.turn>at);
      if(e)show(e.turn);
      if(!e||e===stops.at(-1))pause();
    },1050);
  }
  function step(d){
    pause();
    const e=d<0?stops.findLast(p=>p.turn<at):stops.find(p=>p.turn>at);
    if(e)show(e.turn);
  }
  function syncIndex(){
    const i=stops.findIndex(e=>e.turn>=at);
    back.disabled=!stops.length||stops[0].turn>=at;
    next.disabled=!stops.length||stops.at(-1).turn<=at;
    play.disabled=stops.length<2;
    // A long run can have 20,000 marks. Keep select menus responsive.
    const page=Math.floor((i<0?Math.max(0,stops.length-1):i)/256);
    if(page!==prior){
      prior=page;
      index.replaceChildren(new Option(stops.length?stops.length+" marks":"No marks",""));
      if(page)index.add(new Option("Earlier marks…",stops[page*256-1].turn));
      for(const e of stops.slice(page*256,page*256+256)){
        index.add(new Option(number(e.turn)+" · "+e.title,e.turn));
      }
      if(stops.length>page*256+256)index.add(new Option("Later marks…",stops[page*256+256].turn));
    }
    index.disabled=!stops.length;
    index.value=i>=0&&stops[i].turn===at?String(at):"";
  }
  function filterPoints(){
    pause();
    stops=points.filter(e=>filter.value==="all"||e[filter.value]);
    prior=null;syncIndex();
    const rail=marks.getContext("2d");
    rail.clearRect(0,0,900,36);
    for(const e of stops){
      const h=e.visit?35:e.remote?26:15;
      rail.fillStyle=e.visit?"#f4eedf":e.remote?"#70dce2":"#fa8856";
      rail.fillRect((e.turn-start)/Math.max(1,end-start)*894,36-h,6,h);
    }
    marks.title="White · visits   Blue · changes while away   Orange · other marks";
    legend.hidden=stops.length<2;
  }
  function scan(){
    // Look for actual room changes, including actions in other districts.
    // Work in short synchronous batches so the cursor cannot escape into
    // the save timer or the rest of the game, even on the longest tapes.
    if(!valid())return;
    const until=performance.now()+12;
    atCursor(()=>{
      for(;base<=end;){
        const t=base++,visit=which[t]===r,arrival=visit&&(!t||which[t-1]!==r);
        const departure=!visit&&which[t-1]===r;
        const state=recall(t)?values():null;
        // A Window may change even when all the switches stay put.
        if(state&&(r===0||r===4))state.window=read(108,r);
        const delta=state&&previous?fields.filter((d,i)=>previous[i]!==state[i]):[];
        const windowChanged=state&&previous&&state.window!==previous.window;
        const change=delta.length>0||!!windowChanged,remote=change&&!visit;
        const shutter=!!state!==!!previous;
        const cmd=read(20,t);
        const local=visit&&(cmd>=666&&cmd<=674||cmd>=700&&cmd<=751);
        if(arrival||departure||change||shutter||local||t===end){
          const title=!state?"Shutter closed":t===start?"First visit":shutter?"Shutter opened":
            arrival?"Return":departure?"Departure":change?(remote?"Away · ":"")+(delta.map(d=>d[1]).join(", ")||"Window"):
            local?verb(cmd,r,t):"Last turn";
          const effect=delta.map(field=>{
            const i=fields.indexOf(field);
            return field[1]+" · "+(field[2+previous[i]]??previous[i])+" → "+(field[2+state[i]]??state[i]);
          }).join("   /   ")||(windowChanged?"Window · Scene changed":"");
          const e={turn:t,arrival,departure,visit:arrival,change,remote,title,effect};
          points.push(e);events.set(t,e);
        }
        previous=state;
        if(performance.now()>=until)break;
      }
    });
    if(base<=end){
      index.replaceChildren(new Option("Indexing…",""));
      batch=requestAnimationFrame(scan);
    }else{filterPoints();info()}
  }
  function chooseRoom(id){
    pause();cancelAnimationFrame(batch);
    r=id;address.value=String(id);start=first.get(id);
    lens.hidden=!((r===0||r===4)&&typeof api.window_frame==="function");
    if(lens.hidden)lens.value="cut";
    filter.value="all";
    timeline.min=start;timeline.disabled=start===end;
    base=start;previous=null;points=[];events=new Map();
    filterPoints();show(start,true);scan();
  }
  address.onchange=()=>chooseRoom(+address.value);
  lens.onchange=()=>show(at,true);
  mode.onchange=present;
  filter.onchange=filterPoints;
  index.onchange=()=>{if(index.value!==""){pause();show(+index.value)}};
  timeline.oninput=()=>{pause();show(+timeline.value)};
  wipe.oninput=split;
  function drag(e){
    if(wipe.hidden)return;
    const rect=canvas.getBoundingClientRect();
    wipe.value=Math.round((e.clientX-rect.left)*100/rect.width);
    split();
  }
  canvas.onpointerdown=e=>{if(!wipe.hidden){canvas.setPointerCapture(e.pointerId);drag(e)}};
  canvas.onpointermove=e=>{if(canvas.hasPointerCapture(e.pointerId))drag(e)};
  function keys(e){
    if(!valid()||e.target.matches("select,input")||e.ctrlKey||e.metaKey||e.altKey)return;
    if(e.key==="ArrowLeft"||e.key==="ArrowRight"){
      e.preventDefault();
      const d=e.key==="ArrowLeft"?-1:1;
      if(e.shiftKey)rotate(d);else step(d);
    }
  }
  popup.addEventListener("keydown",keys);
  popup.addEventListener("close",()=>{
    cancelAnimationFrame(batch);pause();popup.removeEventListener("keydown",keys);
  },{once:true});
  if(Number.isInteger(requested)&&first.has(requested)&&Number.isInteger(earlierTurn)){
    lens.value="cut";mode.value="wipe";angle=Math.max(0,hourBearing);
    chooseRoom(requested);show(Math.max(first.get(requested),Math.min(end,earlierTurn)),true);
  }else chooseRoom(first.has(r)?r:which.findLast(id=>first.has(id)));
  popup.scrollTop=0;
}
