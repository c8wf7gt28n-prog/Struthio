/* The Night Rounds. The drawings share one WASM framebuffer. Copy each
 * print immediately, and never seek the underlying decision journal. */
// Recover little stories from the two trails, even inside a single long absence.
// Only earlier completed beds can explain a return. Paused moves do not count.
function foundBeds(n){
  const step=api.round_step,beds=new Map(),returns=[];
  for(let j=0;j<n;j++){
    const k=step(j,2),c=step(j,4);
    if(step(j,6)===2&&(step(j,16)&16))beds.set(k,j);
    if(k!==c&&step(j,3)!==c&&beds.has(c)&&step(j,21)>=0){
      const work=beds.get(c);
      returns.push({arrival:j,work,room:c,together:!!(step(work,16)&2)});
    }
  }
  return returns;
}
function openRounds(i=read(281)-1){
  if(!api||popup.open||read(280)!==1)return;
  const count=read(281),turn=read(4),last=count-1;
  const value=(j,k)=>api.round_step(j,k);
  if(!count||value(last,17)>turn||value(last,0)<0)return;
  const clamp=n=>Math.max(0,Math.min(last,n));
  let at=Number.isInteger(i)?clamp(i):last,cam=0,solo=-1,timer=null;
  const data=k=>value(at,k),code=r=>rooms[r].code;
  const room=r=>rooms[r]?code(r)+" · "+placeName(r):"No address";
  const labels=["Kas","The stray"],compass=["NE","SE","SW","NW"];
  const colours=["#ffab70","#8fd9d1"],paper="#f4ebd2",dark="#101514";
  const catAction=["Walking","Sleeping","Hiding","Playing","Following"];
  const tier=["Street",...decks];
  const tag=(name,node,aria)=>{
    node.id="reel"+name;if(aria)node.setAttribute("aria-label",aria);return node;
  };
  const box=(name,...items)=>{const node=make("div","nr"+name);node.append(...items);return node};
  const btn=(name,caption,run,style="control",aria)=>tag(name,button(caption,run,style),aria);
  const menu=(id,desc,options)=>{
    const el=tag(id,make("select","control"),desc);
    for(const [key,title] of options)el.add(new Option(title,key));
    return el;
  };
  const sheet=(w,h)=>{const c=make("canvas");c.width=w;c.height=h;return c};
  const date=m=>"Day "+pad(1+Math.floor(m/1440))+"  /  "+time(m);
  const pos=(n,j=at)=>value(j,n?4:2);
  const status=(n,j=at)=>n?catAction[value(j,18)]:roundJobs[value(j,6)];
  const flags=[
    [4|16|64|128|512,"Major events"],[4,"Meetings"],[16,"Completed work"],
    [512,"Doorway crossings"],[256,"Cat tracks"],[32,"Floor changes"],
    [1,"New rooms"],[64,"Homecomings"],[128,"Suggestions reached"]
  ];
  const marks=flags.map(()=>[]);
  const entries=Array.from({length:count},(_,j)=>{
    const f=value(j,16);
    flags.forEach(([mask],k)=>{if(f&mask)marks[k].push(j)});
    return {m:value(j,0),floors:[read(232,pos(0,j)),read(232,pos(1,j))],flags:f};
  });
  const beds=foundBeds(count);
  flags.push([0,"Back to a bed"]);marks.push(beds.map(x=>x.arrival));
  const finder=menu("Events","Mark events on the timeline",flags.map(([mask,s],j)=>[j,s+" ("+marks[j].length+")"]));
  for(const opt of finder.options)opt.disabled=!marks[+opt.value].length;
  const available=marks.findIndex(a=>a.length);
  finder.value=Math.max(0,available);finder.disabled=available<0;
  const selected=()=>marks[+finder.value]||[];
  const prevEvent=btn("EarlierEvent","‹",()=>seek(-1),"control","Previous marked event");
  const nextEvent=btn("LaterEvent","›",()=>seek(1),"control","Next marked event");
  const events=box("Events",prevEvent,finder,nextEvent);
  function seek(d){
    const found=d<0?selected().findLast(j=>j<at):selected().find(j=>j>at);
    if(found!==undefined)move(found);
  }
  function markButtons(){
    const a=selected();
    prevEvent.disabled=!a.length||a[0]>=at;
    nextEvent.disabled=!a.length||a.at(-1)<=at;
  }
  finder.onchange=()=>{pause();markButtons();score()};
  const when=tag("When",make("time")),step=tag("Index",make("span"));
  const cameras=compass.map((s,n)=>btn("Cam"+n,s,()=>{
    if(!valid())return;
    pause();cam=n;expose();
  },"quiet","Both cameras facing "+s));
  const save=btn("Print","Save print",download,"quiet");
  const top=box("Top",box("Clock",when,step),box("Cameras",...cameras,save));
  const prints=labels.map((name,n)=>{
    const c=tag(n?"Cat":"Kas",sheet(800,480));c.setAttribute("role","img");
    const g=c.getContext("2d",{alpha:false}),img=g.createImageData(800,480);
    const job=make("span"),address=make("span"),district=make("span");
    const frame=btn("Focus"+n,"",()=>{pause();focus(solo===n?-1:n)},"nrFrame");
    frame.append(c,icon("expandIcon"));
    const earlier=btn("Back"+n,"Earlier here",()=>move(data(20+n)),"quiet","Previous stop here by "+name);
    const head=box("Head",make("strong","",name),job);
    const caption=box("Address",address,district);
    const el=box("Print",head,frame,box("Byline",caption,earlier));el.style.setProperty("--subject",colours[n]);
    return {el,c,g,img,frame,job,address,district,earlier};
  });
  const pair=box("Pair",...prints.map(p=>p.el));
  const track=tag("Track",sheet(1000,100));track.setAttribute("aria-hidden","true");
  const scoreSheet=sheet(1000,100);
  const cursor=tag("Time",make("input"),"Quarter hour on the night rounds");
  cursor.type="range";cursor.min=0;cursor.max=last;cursor.step=1;cursor.disabled=!last;
  cursor.oninput=()=>move(+cursor.value);
  const rail=box("Rail",track,cursor);
  rail.title="Kas in amber, the cat in blue. Each line follows their floor. Diamonds mark events. Drag to choose a quarter hour.";
  const first=btn("First","First",()=>move(0),"quiet");
  const prev=btn("Prev","‹",()=>move(at-1),"control","Previous quarter hour");
  const play=btn("Play","Play",run,"primary");
  const next=btn("Next","›",()=>move(at+1),"control","Next quarter hour");
  const end=btn("Last","Last",()=>move(last),"quiet");
  const speed=menu("Speed","Replay speed",[[1600,"1×"],[800,"2×"],[400,"4×"],[200,"8×"]]);
  speed.value=800;speed.onchange=()=>{if(timer!==null)schedule()};
  const controls=box("Controls",box("Transport",first,prev,play,next,end,speed),events);
  const voice=tag("Line",make("p")),heading=tag("Moment",make("strong")),folio=make("span");
  const slip=box("Slip",box("Rule",heading,folio),voice);
  slip.setAttribute("aria-live","polite");slip.setAttribute("aria-atomic","true");
  const target=tag("Goal",box("Choice")),alt=tag("Alternative",box("Choice")),following=tag("CatGoal",box("Choice"));
  const totals=tag("Totals",box("Totals"));
  const map=btn("Map","District",()=>jump(openDistrict));
  const place=btn("Place","Inspect room",()=>jump(openPlace));
  const whom=menu("Who","Address to inspect",[[2,"Kas"],[4,"The stray"],[5,"Kas’s goal"],[14,"Alternative"],[19,"Cat’s goal"]]);
  whom.onchange=()=>{pause();nav()};
  const links=box("Links",whom,map,place);
  const note=box("Note","Scores show how Kas ranked the two destinations. District and room views open at turn "+turn+".");
  const facts=box("Facts",target,alt,following,links,note);
  const lower=box("Lower",box("Journal",slip,totals),facts);
  const layout=tag("Layout",box("Layout",top,pair,rail,controls,lower));
  const valid=()=>popup.open&&layout.isConnected&&read(280)===1&&read(4)===turn&&read(281)===count;
  function focus(n){
    if(!valid())return;
    solo=n;pair.classList.toggle("nrSolo",n>=0);
    prints.forEach((p,k)=>{
      p.el.hidden=solo!==-1&&solo!==k;
      p.frame.setAttribute("aria-pressed",String(solo===k));
      p.frame.setAttribute("aria-label",solo===k?"Show both rooms":"Enlarge "+labels[k]+"’s room");
    });
    if(n>=0){whom.value=n?4:2;nav()}
  }
  function expose(){
    if(!valid())return;
    try{
      prints.forEach(({c,g,img},n)=>{
        const ptr=api.round_frame(at,n,cam);
        if(ptr){paint(ptr,img);g.putImageData(img,0,0)}
        else{
          g.fillStyle=dark;g.fillRect(0,0,800,480);g.fillStyle=paper;
          g.font="42px Poster";g.fillText("Shutter closed",280,249);
        }
        c.setAttribute("aria-label",labels[n]+" · "+room(pos(n))+" · "+date(data(0))+" · "+compass[cam]);
        c.dataset.room=pos(n);c.dataset.step=at;
      });
    }finally{api.frame(activeMode)}
    cameras.forEach((b,k)=>b.setAttribute("aria-pressed",String(k===cam)));
  }
  function jump(fn){
    if(!valid())return;
    pause();const r=data(+whom.value);
    if(!rooms[r])return;
    popup.addEventListener("close",()=>fn===openPlace?fn(r,cam):fn(r),{once:true});popup.close();
  }
  function nav(){
    for(const opt of whom.options){
      const r=data(+opt.value);
      opt.disabled=!rooms[r];
      if(opt.disabled&&opt.selected)whom.value=2;
    }
    map.title=place.title=room(data(+whom.value));
  }
  function moment(f){
    return f&16?"Work finished":f&128?"Suggested room reached":f&4?"A meeting":f&512?"Passing in the doorway":
      f&64?"Home again":f&2?"Together":f&8?"Work in progress":f&32?"Another floor":f&256?"Paw prints":
      f&1?"New ground":status(0);
  }
  function annotate(){
    const f=data(16),progress=f&8&&data(23)>0?" · "+data(22)+"/"+data(23):"";
    prints.forEach(({job,address,district,earlier},n)=>{
      const r=pos(n),j=data(20+n),water=data(n?25:10);
      job.textContent=status(n)+(n?"":progress);
      address.textContent=room(r);
      district.textContent=districts[read(231,r)]+"  /  "+tier[read(232,r)]+"  /  "+water+" mm";
      earlier.disabled=j<0||j>=at;
      earlier.title=earlier.disabled?"First recorded stop here":date(value(j,0))+" · "+status(n,j);
      earlier.textContent=earlier.disabled?"First stop":"Earlier here";
    });
    heading.textContent=beds.some(x=>x.arrival===at)?"The cat came back":moment(f);folio.textContent="Turn "+data(17);
    voice.textContent=roundLine(at);
    function choice(el,caption,r,score){
      el.replaceChildren(make("small","",caption),make("span","",room(r)),
        make("span","",rooms[r]&&score!==undefined?score+" pts":""));
    }
    choice(target,roundJobs[data(7)]||"Goal",data(5),data(13));
    choice(alt,"Alternative",data(14),data(15));
    choice(following,"Cat’s goal",data(19));
    target.title=alt.title="Kas’s score for this destination";
    const measure=(s,v)=>box("Measure",make("small","",s),make("strong","",v));
    totals.replaceChildren(measure("Walked",(data(24)/10).toFixed(1)+" m"),measure("Rooms",data(30)),
      measure("Fatigue",data(8)+"%"),measure("Cat’s trust",data(9)+"%"));
    nav();
  }
  // Both traces are indexed by recorded steps, with breaks across pauses.
  // Reuse this plate while playing so even a long absence scrubs cheaply.
  const xFor=(j,w)=>last?8+j*(w-16)/last:w/2;
  function score(){
    if(!valid()||!track.clientWidth)return;
    const w=track.clientWidth,h=track.clientHeight;
    track.width=scoreSheet.width=w*2;track.height=scoreSheet.height=h*2;
    const g=scoreSheet.getContext("2d");
    g.scale(2,2);
    const y=k=>19+k*(h-28)/3;
    g.fillStyle=dark;g.fillRect(0,0,w,h);
    g.fillStyle="#24312f";
    for(let j=0;j<count;){
      let b=j+1;
      const day=Math.floor(entries[j].m/1440);
      while(b<count&&Math.floor(entries[b].m/1440)===day)b++;
      if(day%2===0){
        const x=j?xFor(j-.5,w):0;
        g.fillRect(x,0,(b<count?xFor(b-.5,w):w)-x,h);
      }
      j=b;
    }
    g.lineWidth=1;
    for(let k=0;k<4;k++){
      g.fillStyle="#b8caba29";g.fillRect(0,y(k),w,1);
    }
    g.lineJoin="round";
    for(const n of [0,1]){
      g.strokeStyle=colours[n];g.lineWidth=1.8;g.beginPath();
      const yy=e=>y(e.floors[n])+(n?2:-2);
      for(let j=0;j<count;j++){
        const e=entries[j],x=xFor(j,w),a=entries[j-1];
        if(!a||e.m-a.m!==15){
          g.moveTo(x-2,yy(e));g.lineTo(x+2,yy(e));
        }else{
          const b=xFor(j-.5,w);
          g.lineTo(b,yy(a));g.lineTo(b,yy(e));g.lineTo(x,yy(e));
        }
      }
      g.stroke();
    }
    g.fillStyle=paper;
    for(const j of selected()){
      const x=xFor(j,w);
      g.beginPath();g.moveTo(x,2);g.lineTo(x+4,6);g.lineTo(x,10);g.lineTo(x-4,6);g.fill();
    }
    guide();
  }
  function guide(){
    const g=track.getContext("2d"),x=xFor(at,track.width/2);
    g.drawImage(scoreSheet,0,0);
    g.save();g.scale(2,2);
    g.fillStyle="#fef4d727";g.fillRect(x-6,0,12,track.height/2);
    g.fillStyle=paper;g.fillRect(x-1,0,2,track.height/2);
    for(const n of [0,1]){
      const y=19+entries[at].floors[n]*(track.height/2-28)/3+(n?2:-2);
      g.beginPath();g.arc(x,y,4,0,2*Math.PI);g.fillStyle=colours[n];g.fill();
      g.strokeStyle=dark;g.lineWidth=1.5;g.stroke();
    }
    g.restore();
  }
  function show(j){
    if(!valid())return;
    at=clamp(j);cursor.value=at;
    const dateLabel=date(data(0));
    cursor.setAttribute("aria-valuetext",dateLabel+" · Kas at "+room(pos(0))+" · Cat at "+room(pos(1)));
    when.textContent=dateLabel;step.textContent=(at+1)+" / "+count;
    first.disabled=prev.disabled=at===0;
    next.disabled=end.disabled=at===last;
    play.disabled=speed.disabled=last===0;
    markButtons();expose();annotate();guide();
    if(timer===null)play.textContent=at===last?"Replay":"Play";
  }
  function pause(){
    clearTimeout(timer);timer=null;
    play.textContent=at===last?"Replay":"Play";play.setAttribute("aria-pressed","false");
    slip.setAttribute("aria-live","polite");
  }
  function move(j){if(j>=0&&j<count){pause();show(j)}}
  function schedule(){
    clearTimeout(timer);
    timer=setTimeout(()=>{
      if(!valid()||document.hidden||at===last){pause();return}
      show(at+1);
      if(at===last)pause();else schedule();
    },+speed.value);
  }
  function run(){
    if(timer!==null){pause();return}
    if(!valid()||!last)return;
    if(at===last)show(0);
    play.textContent="Pause";play.setAttribute("aria-pressed","true");
    slip.setAttribute("aria-live","off");schedule();
  }
  function keys(e){
    if(!valid()||e.ctrlKey||e.metaKey||e.altKey||e.target.matches("input,select"))return;
    if(e.key==="ArrowLeft"||e.key==="ArrowRight"){
      const d=e.key==="ArrowRight"?1:-1;
      e.preventDefault();if(e.shiftKey)seek(d);else move(at+d);
    }else if(e.key==="Home"||e.key==="End"){e.preventDefault();move(e.key==="Home"?0:last)}
  }
  function download(){
    if(!valid())return;
    pause();
    const print=sheet(1680,980),g=print.getContext("2d");
    g.fillStyle=dark;g.fillRect(0,0,print.width,print.height);
    const ink=(s,x,y,font,c,align="left")=>{
      g.fillStyle=c;g.font=font;g.textAlign=align;g.fillText(s,x,y);
    };
    ink("The Night Rounds",30,71,"64px Poster,sans-serif",paper);
    ink(when.textContent+"    /    "+compass[cam]+"    /    "+step.textContent,1650,66,"26px Mono,monospace",paper,"right");
    for(const n of [0,1]){
      const x=30+820*n;
      g.fillStyle=colours[n];g.fillRect(x,95,800,3);
      ink(labels[n]+"   /   "+status(n),x,142,"29px Sans,sans-serif",colours[n]);
      g.drawImage(prints[n].c,x,161);
      ink(room(pos(n)),x,685,"26px Mono,monospace",paper);
    }
    g.fillStyle=paper;g.fillRect(30,723,1620,227);
    ink(heading.textContent.toUpperCase(),63,773,"26px Mono,monospace","#8b482d");
    const rows=[];
    let size=33;
    do{
      rows.length=0;
      g.font=size+"px Georgia,serif";
      let s="";
      for(const word of voice.textContent.split(/\s+/)){
        const next=s?s+" "+word:word;
        if(g.measureText(next).width>1554){rows.push(s);s=word}
        else s=next;
      }
      rows.push(s);size--;
    }while(rows.length>3&&size>21);
    rows.forEach((s,j)=>ink(s,63,827+44*j,g.font,dark));
    const a=make("a");a.download="The-Night-Rounds-"+(at+1)+"-"+compass[cam]+".png";
    a.href=print.toDataURL();a.click();
  }
  const levels=box("Levels",...tier.map((s,n)=>make("span","",s)));
  rail.prepend(levels);
  const resize=new ResizeObserver(score);
  function hide(){if(document.hidden)pause()}
  function release(){
    if(popup.open&&layout.isConnected)return;
    pause();resize.disconnect();layout.remove();
    popup.removeEventListener("close",release);popup.removeEventListener("keydown",keys);
    document.removeEventListener("visibilitychange",hide);
  }
  modal("The Night Rounds");popup.className="roundCinema";body.append(layout);
  popup.addEventListener("close",release);popup.addEventListener("keydown",keys);
  document.addEventListener("visibilitychange",hide);
  focus(-1);score();show(at);resize.observe(track);popup.scrollTop=0;
}
