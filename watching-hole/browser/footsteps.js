/* Footsteps. Each exposure belongs to a recorded decision, even if many
   decisions share one command. The player's cursor is never our playhead. */
function openFootsteps(initialIndex){
  const privateNow=()=>f(2048)||read(154)>0;
  if(!api||popup.open||privateNow()||read(181)<1)return;
  const end=read(4),count=read(181),get=(i,k)=>api.episode(i,k);
  const valid=()=>popup.open&&desk.isConnected&&read(4)===end&&read(181)===count&&!privateNow();
  const dir=["NE","SE","SW","NW"];
  const label=(el,s)=>{el.setAttribute("aria-label",s);return el};
  const tag=(name,el)=>{el.id="fp"+name;return el};
  const group=(cls,...els)=>{const el=make("div","fp"+cls);el.append(...els);return el};
  const key=(name,s,action,style="control")=>tag(name,button(s,action,style));
  const clip=(v,n)=>Math.max(0,Math.min(v,n-1));
  const fullTime=m=>"Day "+pad(1+Math.floor(m/1440))+"  ·  "+time(m);
  const roomName=r=>rooms[r].code+"  ·  "+rooms[r].name;
  const utterance=i=>lifeTask(i)||lifeKinds[get(i,4)];
  const shortDate=m=>pad(1+Math.floor(m/1440))+" / "+time(m);
  const records=[];
  // Index only the prefix exposed by this cursor. An excluded hour breaks
  // the ink path. A gap between absences never becomes an invented walk.
  for(let i=0;i<count;i++){
    const t=get(i,0),r=get(i,3);
    if(t<0||t>end||r<0||r>=512)continue;
    records.push({i,t,r,d:districtOf(r),m:get(i,1),k:get(i,4),prior:get(i,16)});
  }
  if(!records.length)return;
  let active=Number.isInteger(initialIndex)?clip(initialIndex,count):count-1;
  let tape=records,pos=0,angle=0,illustrated=true,split=false,firstStop=false,clock=null;
  let pageSize=0,firstShown=-1,lastShown=-1,scrollCall=0;
  modal("Footsteps");
  popup.className="footsteps";
  const desk=group("Desk"),viewer=group("Viewer"),reader=group("Reader");
  body.append(desk);desk.append(viewer,reader);

  const when=tag("When",make("time")),address=tag("Room",make("span"));
  const prior=key("Prior","First stop",()=>{pause();firstStop=!firstStop;expose()},"");
  const heading=group("Heading",when,prior,address);
  const frame=tag("View",make("canvas"));
  frame.width=800;frame.height=480;frame.setAttribute("role","img");
  const ctx=frame.getContext("2d",{alpha:false});
  const now=ctx.createImageData(800,480),old=ctx.createImageData(800,480);
  const blade=group("Blade"),wipe=tag("Wipe",label(make("input"),"Share showing the earlier visit"));
  wipe.type="range";wipe.min=0;wipe.max=100;wipe.value=50;
  const print=group("Print",frame,blade,wipe);
  const glass=group("Glass",print);
  const portrait=key("Portrait","Story",()=>{pause();split=false;illustrated=true;expose()});
  const turns=dir.map((s,i)=>label(key(s,s,()=>orient(i)),"Cutaway "+s));
  const compare=key("Compare","Compare",()=>{pause();split=!split;firstStop=false;expose()});
  const lenses=group("Lenses",portrait,...turns,compare);
  const place=tag("Circuit",make("span")),index=tag("Index",make("span"));
  const plot=tag("Plot",make("canvas"));plot.width=1440;plot.height=168;plot.setAttribute("aria-hidden","true");
  const cursor=tag("Time",label(make("input"),"Decision in the replay"));
  cursor.type="range";cursor.min=0;cursor.step=1;
  const rail=group("Rail",plot,cursor);
  const back=label(key("Prev","‹",()=>move(pos-1)),"Previous decision");
  const forward=label(key("Next","›",()=>move(pos+1)),"Next decision");
  const play=key("Play","Replay",run,"primary");
  const pace=tag("Speed",label(make("select","control"),"Playback speed"));
  for(const [v,s] of [[4200,"1×"],[2100,"2×"],[700,"6×"],[280,"15×"]])pace.add(new Option(s,v));
  pace.onchange=()=>{if(clock!==null)schedule()};
  const latest=key("Last","Latest",()=>move(tape.length-1),"quiet");
  const transport=group("Transport",back,play,forward,pace,latest);
  viewer.append(heading,glass,lenses,group("Position",place,index),rail,transport);

  const code=make("span"),visit=make("span"),title=tag("Title",make("h2")),line=tag("Line",make("p"));
  const note=group("Note",group("Stamp",code,visit),title,line);
  const choice=tag("Choice",make("span"));
  const why=key("Mind","See her choices",()=>{
    if(!valid()||!tape.length)return;
    pause();
    popup.addEventListener("close",()=>openMind(active),{once:true});
    popup.close();
  },"quiet");
  why.append(icon("next"));
  const decision=group("Choice",choice,why);
  const find=tag("Find",label(make("input","control"),"Search rooms and tasks"));
  find.type="search";find.placeholder="Room or task";find.autocomplete="off";
  const pick=tag("Filter",label(make("select","control"),"Filter decisions"));
  for(const [value,name] of [["all","All steps"],["trip","This absence"],["here","This room"],
    ["return","Revisits"],["first","First stops"],["surprise","Wet surprises"],["tie","Close calls"]]){
    pick.add(new Option(name,value));
  }
  for(const [i,name] of lifeKinds.entries())if(records.some(a=>a.k===i))pick.add(new Option(name,String(i)));
  const search=group("Search",find,pick);
  const caption=tag("Details",make("span")),clear=key("Clear","Clear filters",reset,"");
  const strip=group("Ledger"),list=tag("List",group("List",strip));
  list.setAttribute("role","group");label(list,"Recorded decisions");
  const noResult=tag("Empty",group("Empty",make("h2","","No matches"),key("Reset","Show all steps",reset)));
  viewer.append(noResult);
  reader.append(note,decision,search,group("Count",caption,clear),list);

  function pause(){clearTimeout(clock);clock=null;play.textContent="Replay"}
  function schedule(){
    clearTimeout(clock);
    clock=setTimeout(()=>{
      if(!valid()||document.hidden||pos>=tape.length-1){pause();return}
      display(pos+1);
      if(pos===tape.length-1)pause();else schedule();
    },+pace.value);
  }
  function run(){
    if(clock!==null){pause();return}
    if(!valid()||tape.length<2)return;
    if(pos===tape.length-1)display(0);
    play.textContent="Pause";schedule();
  }
  function move(j){
    pause();if(valid()&&tape.length)display(clip(j,tape.length));
  }
  function orient(j){
    pause();angle=(j+4)%4;illustrated=false;expose();
  }
  function divide(){
    if(!split||!tape.length)return;
    const x=+wipe.value*8;
    ctx.putImageData(now,0,0);
    if(x)ctx.putImageData(old,0,0,0,0,x,480);
    blade.style.left=wipe.value+"%";
    wipe.setAttribute("aria-valuetext",wipe.value+"% earlier visit");
  }
  function expose(){
    if(!valid()||!tape.length)return;
    const a=tape[pos],i=a.i,first=get(i,20);
    const earlierAvailable=first>=0&&first<a.prior&&get(first,3)===a.r;
    const p=firstStop&&earlierAvailable?first:a.prior,previous=p>=0&&p<i&&get(p,3)===a.r;
    if(!previous)split=false;
    let illustratedNow=illustrated&&!split&&get(i,29)>=0;
    let ptr=0,earlier=0;
    try{
      if(split){
        earlier=api.life_frame(p,angle);
        if(earlier)paint(earlier,old);else {split=false;illustratedNow=false}
      }
      ptr=api.life_frame(i,illustratedNow?4:angle);
      if(ptr)paint(ptr,now);
    }finally{api.frame(activeMode)}
    prior.hidden=!split||!earlierAvailable;
    prior.textContent=firstStop?"Prior stop":"First stop";
    prior.title=firstStop?"Show the preceding stop on the left":"Show her first stop on the left";
    compare.disabled=!previous||!ptr;
    compare.title=previous?"Compare with her stop at "+fullTime(get(p,1)):"She has no earlier stop here";
    compare.setAttribute("aria-pressed",String(split));
    portrait.disabled=get(i,29)<0;
    portrait.setAttribute("aria-pressed",String(illustratedNow));
    turns.forEach((b,n)=>b.setAttribute("aria-pressed",String(!illustratedNow&&angle===n)));
    print.classList.toggle("fpSplit",split&&!!ptr);
    wipe.hidden=blade.hidden=!split||!ptr;
    if(!ptr){
      ctx.fillStyle="#0c0e0c";ctx.fillRect(0,0,800,480);
      label(frame,"No picture");return;
    }
    when.textContent=split?"Left · "+shortDate(get(p,1)):fullTime(a.m);
    address.textContent=split?"Right · "+shortDate(a.m):roomName(a.r);
    label(frame,roomName(a.r)+" · "+(illustratedNow?"Story":dir[angle])+" · "+
       (split?fullTime(get(p,1))+" compared with ":"")+fullTime(a.m));
    if(split)divide();else ctx.putImageData(now,0,0);
  }

  /* A row for each circuit, one column for each included decision. The
     moving head rides a transparent native range, including on touch. */
  const ink=make("canvas"),width=ink.width=plot.width,height=ink.height=plot.height;
  const x=j=>tape.length<2?width/2:24+(width-48)*j/(tape.length-1);
  const y=d=>16+9*d;
  function trace(){
    const g=ink.getContext("2d");
    g.fillStyle="#10120f";g.fillRect(0,0,width,height);
    for(let d=0;d<16;d++){
      g.fillStyle=d%4?"#272a24":"#41453a";g.fillRect(0,y(d),width,1.4);
    }
    // For long tapes, count stops in each time slice. A shaded cell
    // always contains a recorded visit. No interpolation across circuits.
    if(tape.length>144){
      const columns=144,counts=new Uint32Array(16*columns);
      for(let i=0;i<tape.length;i++)counts[16*Math.floor(i*columns/tape.length)+tape[i].d]++;
      g.fillStyle="#f0e9d7";
      const size=(width-48)/columns,max=Math.ceil(tape.length/columns);
      for(let i=0;i<columns;i++)for(let d=0;d<16;d++){
        const n=counts[16*i+d];if(!n)continue;
        g.globalAlpha=.29+.71*Math.sqrt(n/max);
        g.fillRect(24+i*size,y(d)-3,size-1,7);
      }
      g.globalAlpha=1;return;
    }
    // No line represents the period when the player was present.
    g.lineJoin="round";
    g.strokeStyle="#9b9887";g.lineWidth=2.6;g.beginPath();
    let earlier;
    tape.forEach((a,j)=>{
      const X=x(j),Y=y(a.d);
      if(earlier&&earlier.t===a.t&&earlier.i+1===a.i){
        g.lineTo(X,Y);
      }else g.moveTo(X,Y);
      earlier=a;
    });
    g.stroke();
    const size=Math.max(2,Math.min(6,width/(tape.length*2.4)));
    g.fillStyle="#f0e9d7";
    tape.forEach((a,j)=>{
      if(j&&tape[j-1].t!==a.t){
        g.fillStyle="#0a0b09";
        g.fillRect((x(j)+x(j-1))/2-2,0,4,height);
        g.fillStyle="#f0e9d7";
      }
      g.fillRect(x(j)-size,y(a.d)-size,size*2,size*2);
    });
  }
  function needle(){
    const g=plot.getContext("2d");
    g.drawImage(ink,0,0);
    if(!tape.length)return;
    const X=x(pos),Y=y(tape[pos].d);
    g.fillStyle="#fa8856";g.fillRect(X-2,0,4,height);
    g.fillStyle="#11120e";g.strokeStyle="#fa8856";g.lineWidth=5;
    g.beginPath();g.arc(X,Y,13,0,Math.PI*2);g.fill();g.stroke();
    g.fillStyle="#fa8856";g.fillRect(X-5,Y-5,10,10);
  }

  /* Keep a long absence playable on a phone. Only the visible stops and
     a few neighbours need buttons, even in a journal with years of walks. */
  const lineHeight=51;
  function populate(){
    scrollCall=0;
    if(!valid())return;
    const left=Math.max(0,Math.floor(list.scrollTop/lineHeight)-6);
    const right=Math.min(tape.length,Math.ceil((list.scrollTop+list.clientHeight)/lineHeight)+6);
    if(left!==firstShown||right!==lastShown){
      firstShown=left;lastShown=right;
      const fragment=document.createDocumentFragment();
      for(let j=left;j<right;j++){
        const a=tape[j],b=button("",()=>move(j),"fpStop");
        b.style.top=j*lineHeight+"px";b.style.height=lineHeight+"px";
        b.dataset.index=j;b.dataset.episode=a.i;
        b.append(make("time","",time(a.m)),group("Entry",make("span","",utterance(a.i)),make("small","",roomName(a.r))));
        label(b,fullTime(a.m)+" · "+utterance(a.i)+" · "+roomName(a.r));fragment.append(b);
      }
      strip.replaceChildren(fragment);
    }
    for(const b of strip.children){
      const current=+b.dataset.index===pos;
      b.setAttribute("aria-current",String(current));b.tabIndex=current?0:-1;
    }
  }
  function follow(){
    const top=pos*lineHeight;
    if(top<list.scrollTop||top+lineHeight>list.scrollTop+list.clientHeight)
      list.scrollTop=Math.max(0,top-(list.clientHeight-lineHeight)/2);
    populate();
  }
  function display(j){
    pos=j;const a=tape[pos],empty=!a;
    noResult.hidden=!empty;note.hidden=decision.hidden=empty;
    for(const panel of [heading,glass,lenses,rail,transport])panel.inert=empty;
    for(const node of [cursor,pace,play])node.disabled=tape.length<2;
    back.disabled=empty||pos===0;latest.disabled=forward.disabled=empty||pos===tape.length-1;
    if(empty){
      pause();ctx.fillStyle="#121410";ctx.fillRect(0,0,800,480);
      index.textContent=place.textContent=when.textContent=address.textContent="";
      label(frame,"No matching decisions");return;
    }
    active=a.i;cursor.value=pos;
    cursor.setAttribute("aria-valuetext",fullTime(a.m)+" · "+roomName(a.r)+" · "+utterance(a.i));
    place.textContent="Circuit "+pad(a.d+1)+"  ·  "+districts[a.d];
    index.textContent=(j+1)+" / "+tape.length;
    code.textContent=utterance(a.i);
    visit.textContent="T "+a.t;
    note.title="Stop "+get(a.i,21)+" at "+rooms[a.r].name;
    title.textContent=lifeTitle(a.i)||utterance(a.i);
    line.textContent=lifeLine(a.i);
    const other=get(a.i,8);
    const alternative=other===get(a.i,6)&&get(a.i,7)!==get(a.i,5)?"Another room":lifeKinds[other];
    choice.textContent=other<0?"One option":(get(a.i,9)-get(a.i,10)<=5?"Close call  ·  ":"Also considered  ·  ")+alternative;
    why.title="See the decision behind "+utterance(a.i);
    expose();needle();follow();
  }

  let trip=-1,room=-1;
  function accepts(a){
    switch(pick.value){
      case "all":return true;
      case "trip":return a.t===trip;
      case "here":return a.r===room;
      case "return":return a.prior>=0;
      case "first":return a.prior<0;
      case "surprise":return get(a.i,14)>=2&&get(a.i,15)<50;
      case "tie":return get(a.i,8)>=0&&get(a.i,9)-get(a.i,10)<=5;
      default:return a.k===+pick.value;
    }
  }
  function filter(){
    if(!valid())return;
    pause();
    const words=find.value.trim().toLowerCase().split(/\s+/).filter(Boolean);
    tape=records.filter(a=>{
      if(!accepts(a))return false;
      if(!words.length)return true;
      a.search??=(roomName(a.r)+" "+districts[a.d]+" "+lifeKinds[a.k]+" "+utterance(a.i)).toLowerCase();
      return words.every(w=>a.search.includes(w));
    });
    clear.hidden=pick.value==="all"&&!words.length;
    const n=new Set(tape.map(a=>a.r)).size;
    rail.title=tape.length>144?"Drag to scrub. Each row is one circuit. Brighter marks mean more stops.":
      "Drag to follow Kas. Each row is one circuit. Breaks mark separate absences or skipped steps.";
    caption.textContent=tape.length+" "+(tape.length===1?"step":"steps")+"  ·  "+n+" "+(n===1?"room":"rooms");
    cursor.max=Math.max(0,tape.length-1);
    firstShown=lastShown=-1;
    strip.replaceChildren();strip.style.height=tape.length*lineHeight+"px";
    list.scrollTop=0;
    let j=tape.findIndex(a=>a.i===active);
    if(j<0){j=tape.findIndex(a=>a.i>=active);if(j<0)j=Math.max(tape.length-1,0)}
    trace();display(j);
  }
  function reset(){find.value="";pick.value="all";filter()}
  pick.onchange=()=>{trip=get(active,0);room=get(active,3);filter()};
  find.oninput=filter;
  cursor.oninput=()=>move(+cursor.value);
  wipe.oninput=divide;
  list.onscroll=()=>{if(!scrollCall)scrollCall=requestAnimationFrame(populate)};
  const sizing=new ResizeObserver(()=>{if(valid()&&tape.length&&list.clientHeight!==pageSize){pageSize=list.clientHeight;follow()}});
  sizing.observe(list);
  function keys(e){
    if(!valid()||e.ctrlKey||e.metaKey||e.altKey||e.target.matches("input,select")||!tape.length)return;
    if(e.key==="ArrowLeft"||e.key==="ArrowRight"){
      e.preventDefault();const d=e.key==="ArrowLeft"?-1:1;
      if(e.shiftKey)orient(angle+d);else move(pos+d);
    }
    if(e.key==="Home"||e.key==="End"){e.preventDefault();move(e.key==="Home"?0:tape.length-1)}
  }
  const hide=()=>{if(document.hidden)pause()};
  popup.addEventListener("keydown",keys);
  document.addEventListener("visibilitychange",hide);
  // A preceding dialog can post its close event after this one opens.
  function release(){
    if(popup.open&&desk.isConnected)return;
    popup.removeEventListener("close",release);
    pause();sizing.disconnect();cancelAnimationFrame(scrollCall);
    document.removeEventListener("visibilitychange",hide);popup.removeEventListener("keydown",keys);
    desk.remove();
  }
  popup.addEventListener("close",release);
  filter();popup.scrollTop=0;
}
