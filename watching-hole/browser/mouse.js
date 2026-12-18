/* Two journeys. Only the episodes visible at this history cursor may be
   projected. Both cutaways share a single WASM image buffer. */
function openMouse(initialIndex){
  const hidden=()=>f(2048)||read(154)>0;
  if(!api||popup.open||hidden()||!read(201))return;
  const end=read(4),limit=read(181),first=Math.max(0,read(211)),e=(i,k)=>api.episode(i,k);
  const stops=[],trips=[],events={reply:[],star:[],cross:[],meet:[],wet:[]};
  let side=1;
  for(let i=first;i<limit;i++){
    if(e(i,74)<0||e(i,0)>end)continue;
    const flags=e(i,78),number=e(i,82),j=stops.length;
    if(!trips.length||trips.at(-1).number!==number){
      trips.push({number,start:j,d:e(i,81),target:e(i,77)});
    }
    const trip=trips.at(-1);
    trip.finish=j;
    if(flags&8){trip.reply=j;events.reply.push(j)}
    if(flags&(16|128))trip.home=j;
    if(flags&32)events.star.push(j);
    if(flags&256)events.wet.push(j);
    if(flags&512){events.cross.push(j);side*=-1}
    if(flags&1024)events.meet.push(j);
    stops.push({i,m:e(i,1),kas:e(i,3),tin:e(i,75),flags,trip:trips.length-1,side});
  }
  if(!stops.length)return;
  const last=stops.length-1;
  const tag=(name,el)=>{el.id="tj"+name;return el};
  const label=(el,s)=>{el.setAttribute("aria-label",s);return el};
  const group=(name,...items)=>{const b=make("div","tj"+name);b.append(...items);return b};
  const key=(name,title,run,cls="control")=>tag(name,button(title,run,cls));
  const menu=(name,title,items)=>{
    const sel=label(tag(name,make("select","control")),title);
    for(const [val,text] of items)sel.add(new Option(text,val));
    return sel;
  };
  const tally=bits=>{let n=0;while(bits>0){n+=bits&1;bits>>=1}return n};
  const roomName=r=>rooms[r].code+" · "+rooms[r].name;
  const dates=m=>"Day "+pad(1+Math.floor(m/1440))+" · "+time(m);
  const bearings=["NE","SE","SW","NW"];
  const clip=j=>Math.max(0,Math.min(j,last));
  const ochre="#ffa06c",blue="#92d3e1",cream="#f4ecce",ebony="#10120f";
  let at=last,cam=0,clock=null,expanded=-1,start=0,slots=0;
  let motion=0,paintAt=0;
  const calm=matchMedia("(prefers-reduced-motion: reduce)");
  modal("Two journeys");popup.className="twoJourneys";
  const desk=group("Desk"),viewer=group("Viewer"),log=group("Log");
  desk.append(viewer,log);body.append(desk);
  const valid=()=>popup.open&&desk.isConnected&&read(4)===end&&read(181)===limit&&!hidden();
  // The two prints can be read side by side, or enlarged without changing the bearing.
  const prints=["Kas","Tin mouse"].map((name,n)=>{
    const c=tag(n?"Mouse":"Kas",make("canvas"));
    c.width=800;c.height=480;c.setAttribute("role","img");
    const g=c.getContext("2d",{alpha:false}),image=g.createImageData(800,480);
    const who=make("b","",name),job=make("span"),title=group("Who",who,job);
    const code=make("span"),room=make("span");
    const window=key("Zoom"+n,"",()=>{pause();expanded=expanded===n?-1:n;sizePrints()},"tjZoom");
    window.append(c);window.title="Enlarge or restore this view";
    return {c,g,image,window,job,code,room,el:group("Print",title,window,group("Where",code,room))};
  });
  const pair=group("Pair",...prints.map(p=>p.el));
  function sizePrints(){
    pair.classList.toggle("tjLarge",expanded>=0);
    prints.forEach(({el,window},n)=>{
      el.hidden=expanded>=0&&expanded!==n;
      window.setAttribute("aria-pressed",String(expanded===n));
      label(window,expanded===n?"Show both rooms":n?"Enlarge the mouse’s room":"Enlarge Kas’s room");
    });
  }
  function expose(){
    const a=stops[at];
    try{
      prints.forEach(({c,g,image,job,code,room},n)=>{
        const r=n?a.tin:a.kas;
        const ptr=n?api.mouse_frame(a.i,cam):api.life_frame(a.i,cam);
        if(ptr){paint(ptr,image);g.putImageData(image,0,0)}
        else{g.fillStyle=ebony;g.fillRect(0,0,800,480)}
        label(c,roomName(r)+" · "+dates(a.m)+" · "+bearings[cam]);
        job.textContent=n?["Outward","Waiting","With reply","Home","Recalled"][e(a.i,76)]:lifeTask(a.i);
        code.textContent=rooms[r].code;room.textContent=rooms[r].name;
      });
    }finally{api.frame(activeMode)}
    lenses.forEach((b,k)=>b.setAttribute("aria-pressed",String(k===cam)));
  }
  const lenses=bearings.map((s,n)=>label(key(s,s,()=>{pause();cam=n;expose()}),"Face "+s));
  const when=tag("When",make("time")),position=tag("Step",make("span"));
  const caption=group("Caption",when,position,group("Lenses",...lenses));
  const weave=tag("Weave",make("canvas"));
  weave.setAttribute("role","img");
  const glass=weave.getContext("2d");
  const strip=tag("Strip",make("canvas"));strip.width=1600;strip.height=64;
  strip.setAttribute("aria-hidden","true");
  const ink=make("canvas");ink.width=strip.width;ink.height=strip.height;
  const cursor=label(tag("Time",make("input")),"Hour in Two journeys");
  cursor.type="range";cursor.min=0;cursor.step=1;cursor.max=last;
  cursor.oninput=()=>move(+cursor.value);
  const rail=group("Rail",strip,cursor);
  rail.title="Drag to a recorded hour. Amber marks are replies. Light marks are new stars.";
  const prev=label(key("Prev","‹",()=>move(at-1)),"Earlier hour");
  const next=label(key("Next","›",()=>move(at+1)),"Later hour");
  const play=key("Play","Replay",run,"primary");
  const pace=menu("Speed","Time per hour",[[1800,"1×"],[900,"2×"],[450,"4×"],[225,"8×"]]);
  pace.value=900;pace.onchange=()=>{if(clock!==null)schedule()};
  const head=key("First","First",()=>move(0),"quiet");
  const tail=key("Latest","Latest",()=>move(last),"quiet");
  const transport=group("Transport",head,prev,play,next,pace,tail);
  const ribbon=group("Ribbon",weave,rail);
  viewer.append(pair,caption,ribbon,transport);
  // Numbered spools. Skip directly to the next exchange, crossing or new light.
  const before=label(key("BackTrip","‹",()=>move(trips[stops[at].trip-1].start)),"Previous trip");
  const after=label(key("NextTrip","›",()=>move(trips[stops[at].trip+1].start)),"Next trip");
  const tripMenu=menu("Trip","Mouse trip",trips.map((t,j)=>[j,"Trip "+pad(t.number)+" · "+districts[t.d]]));
  tripMenu.onchange=()=>move(trips[+tripMenu.value].start);
  const tripbar=group("Trips",before,tripMenu,after);
  const waypoints=["start","reply","home"].map((k,n)=>{
    const point=key("To"+k,["Wound","Reply","Home"][n],()=>move(trips[stops[at].trip][k]),"tjStop");
    const hour=make("time");
    point.append(hour);
    return {point,hour,k};
  });
  const steps=group("Steps",...waypoints.map(a=>a.point));
  const title=tag("Title",make("h2")),line=tag("Line",make("p")),signal=tag("Signal",make("span"));
  const hook=make("span"),flip=key("Turn","Unfold letter",()=>{pause();folded=!folded;writeSlip()},"tjFold");
  let folded=true;
  const note=group("Letter",group("Mark",signal,hook),title,line,flip);
  function writeSlip(){
    const i=stops[at].i;
    flip.textContent=folded?"Unfold letter":"Read her notebook";
    flip.setAttribute("aria-expanded",String(!folded));
    if(folded){
      title.textContent=mouseTitle(i)||lifeTitle(i);line.textContent=mouseLine(i)||lifeLine(i);
    }else{
      const letter=mouseLetter(i);title.textContent="From Eight";
      line.textContent=letter.question;
      if(letter.answer)line.append(make("b","","Kas"),document.createTextNode(letter.answer));
    }
  }
  const sky=key("Sky","Letters and stars",()=>{
    if(!valid())return;
    pause();const i=stops[at].i;
    popup.addEventListener("close",()=>openSky(i),{once:true});popup.close();
  },"tjSky");
  const stars=tag("Stars",make("span"));
  sky.append(stars,icon("next"));
  const target=tag("Target",make("div")),progress=make("div");
  const journey=group("Journey",target,progress);
  const jumpMenu=menu("Find","Find a moment",[
    ["reply","Reply"],["star","New star"],["cross","Crossing"],["meet","Together"],["wet","Wet passage"]
  ].map(([code,s])=>[code,s+" ("+events[code].length+")"]));
  for(const item of jumpMenu.options)item.disabled=!events[item.value].length;
  const available=Object.keys(events).find(k=>events[k].length);
  if(available)jumpMenu.value=available;else jumpMenu.disabled=true;
  const jump=key("Jump","Find next",()=>{
    const marks=events[jumpMenu.value];
    if(marks?.length)move(marks.find(j=>j>at)??marks[0]);
  });
  jump.disabled=!available;
  const finder=group("Finder",jumpMenu,jump);
  const look=make("details","tjRead"),cost=tag("Cost",make("p")),chance=tag("Chance",make("p"));
  look.append(make("summary","","How to read the threads"),
    make("p","","Each column is an hour. Kas leaves an amber thread and the mouse a blue one. Threads draw closer in one district, meet in the same room and swap sides when they pass in a doorway. A gap marks time between recorded hours."),
    make("p","","Tap a column to go there. Drag the strip to search the full journal. Tap a picture to enlarge it, then tap again for both rooms."),cost,chance);
  log.append(tripbar,steps,note,sky,journey,finder,look);
  function annotate(){
    const a=stops[at],i=a.i,b=a.flags,p=e(i,76),n=e(i,89),t=trips[a.trip],h=e(i,101);
    const mail=e(i,80),lit=tally(e(i,79));
    const event=b&64?"The whole sky":b&32?"A new star":b&16?"Delivered":b&8?"The reply":
      b&512?"Crossing":b&128?"Back empty":b&4?"At the door":b&1?"Departure":b&1024?"Together":
      ["Outward","Waiting","Homeward","At home","Recalled"][p];
    const wait=h===1?"First hour at the address.":"Waiting here for "+h+" hours.";
    const distance=n===1?"One passage":n+" passages";
    signal.textContent=event;hook.textContent="H "+pad(e(i,92));
    writeSlip();
    for(const {point,hour,k} of waypoints){
      const j=t[k],recorded=j!==undefined;
      point.disabled=!recorded;
      point.setAttribute("aria-current",String(j===at));
      hour.textContent=recorded?time(stops[j].m):"—";
      point.title=recorded?dates(stops[j].m):"No stop on record";
    }
    target.textContent=(p===2||p===4?"Heading home · ":p===3?"At home · ":"Address · ")+roomName(p>=2?0:e(i,77));
    progress.textContent=p===0?distance+" to the letter’s address.":
      p===1?wait:
      p===2?(b&8?"Her reply is rolled inside the mouse.":"Carrying her reply. "+distance+" left."):
      p===4?"Returning without a reply. "+distance+" left.":
      b&128?"Recalled. No new letter.":!(b&2)?"Resting until the next winding.":mail+(mail===1?" letter has":" letters have")+" come home.";
    stars.textContent=lit+" / 16";
    sky.title="Open the letters and the sky at this hour";
    cost.textContent=(e(i,94)?"Quick route":"Sheltered route")+" · "+(a.flags&2?"This passage cost "+e(i,88)+" effort.":"The wheels stood still.")+
      " Wet stone was estimated at "+e(i,90)+"%. The mouse found "+["dry stone","damp stone","wet stone","deep water"][e(i,83)]+".";
    chance.textContent="When the mouse set off, Eight’s estimate for an answer within six hours of arrival was "+e(stops[t.start].i,97)+"%.";
  }
  // A two-strand itinerary. Mark only observed passage crossings. Never
  // imply a route across an interruption or a jump in the recorded world.
  function layout(){
    if(!valid())return;
    const w=Math.max(1,weave.clientWidth),h=weave.clientHeight;
    slots=Math.min(stops.length,Math.max(3,Math.floor(w/73)));
    weave.width=w*2;weave.height=h*2;
    glass.setTransform(2,0,0,2,0,0);
    paintAt=at;drawThreads(at);
  }
  function drawThreads(now){
    const g=glass,w=weave.width/2,h=weave.height/2,m=h/2;
    const width=Math.min(123,w/slots),padX=(w-width*slots)/2;
    start=Math.max(0,Math.min(stops.length-slots,Math.floor(now)-(slots>>1)));
    const X=j=>padX+(j-start+.5)*width;
    g.fillStyle=ebony;g.fillRect(0,0,w,h);
    const x=X(now);
    g.fillStyle="#302f26";g.fillRect(x-width/2,0,width,h);
    g.fillStyle=cream;g.fillRect(x-width/2+1,0,width-2,2);
    const gap=a=>a.kas===a.tin?0:districtOf(a.kas)===districtOf(a.tin)?12:23;
    const point=(j,k)=>m+gap(stops[j])*(k?1:-1)*stops[j].side;
    g.lineJoin=g.lineCap="round";
    const dot=(x,y,r,c)=>{g.fillStyle=c;g.beginPath();g.arc(x,y,r,0,2*Math.PI);g.fill()};
    const type=v=>width<67?v-1:v;
    for(let j=start;j<start+slots;j++){
      const a=stops[j],x=X(j),b=stops[j-1];
      const linked=b&&a.i===b.i+1&&a.m-b.m===60&&e(a.i,2)===b.kas&&e(a.i,74)===b.tin;
      g.fillStyle="#57584d";g.fillRect(x-width/2,8,.6,h-16);
      if(!linked)continue;
      for(const k of [0,1]){
        const from=point(j-1,k),to=point(j,k);
        g.beginPath();g.moveTo(x-width,from);
        const bend=to===m&&from===m?(k?8:-8):0;
        g.bezierCurveTo(x-width*.56,from+bend,x-width*.44,to+bend,x,to);
        g.lineWidth=7;g.strokeStyle=ebony;g.stroke();
        g.lineWidth=2.8;g.strokeStyle=k?blue:ochre;g.stroke();
      }
    }
    g.textAlign="center";g.textBaseline="middle";
    for(let j=start;j<start+slots;j++){
      const a=stops[j],x=X(j),same=a.kas===a.tin;
      g.font=type(12)+"px Mono,monospace";
      for(const k of [0,1]){
        const y=point(j,k),c=k?blue:ochre,up=k?a.side<0:a.side>0;
        g.fillStyle=c;g.fillText(rooms[k?a.tin:a.kas].code,x,up?m-42:m+44,width-4);
        if(!same){dot(x,y,6,ebony);dot(x,y,4,c)}
      }
      if(same){
        dot(x,m,9,ebony);dot(x,m,7,cream);dot(x,m,4,ebony);
      }
      const sig=a.flags&32?"✦":a.flags&8?"✉":a.flags&512?"×":a.flags&16?"✓":"";
      if(sig){
        dot(x,m,11,ebony);g.fillStyle=cream;g.font="bold 17px system-ui,sans-serif";g.fillText(sig,x,m);
      }
      g.fillStyle=j===at?cream:"#aaa997";g.font=type(11)+"px Mono,monospace";
      g.fillText(time(a.m),x,h-11,width-4);
    }
    g.fillStyle=cream;g.beginPath();g.moveTo(x-4,1);g.lineTo(x+4,1);g.lineTo(x,7);g.fill();
    paintAt=now;
  }
  function threads(animate){
    cancelAnimationFrame(motion);
    const src=paintAt;
    if(!animate||calm.matches||Math.abs(src-at)>1.05){drawThreads(at);return}
    const tick=performance.now(),span=Math.min(+pace.value*.75,260);
    function pull(t){
      if(!valid())return;
      const f=Math.max(0,Math.min(1,(t-tick)/span));
      drawThreads(src+(at-src)*f*f*(3-2*f));
      if(f<1)motion=requestAnimationFrame(pull);
    }
    motion=requestAnimationFrame(pull);
  }
  weave.onclick=ev=>{
    const r=weave.getBoundingClientRect(),w=Math.min(123,r.width/slots),x=ev.clientX-r.left-(r.width-w*slots)/2;
    if(x>=0&&x<w*slots)move(start+Math.floor(x/w));
  };
  const X=j=>last?21+j*(ink.width-42)/last:ink.width/2;
  function prepare(){
    const g=ink.getContext("2d");
    g.fillStyle="#21241e";g.fillRect(0,0,ink.width,ink.height);
    g.fillStyle="#777563";g.fillRect(0,31,ink.width,2);
    for(const [j,a] of stops.entries()){
      const x=X(j);
      if(a.flags&1){g.fillStyle=blue;g.fillRect(x,32,2,15)}
      if(a.flags&8){g.fillStyle=ochre;g.fillRect(x-2,13,4,19)}
      if(a.flags&32){g.fillStyle=cream;g.fillRect(x-3,4,6,55)}
    }
  }
  function show(j,animate=false){
    if(!valid())return;
    at=clip(j);const a=stops[at];cursor.value=at;
    if(animate)tinAudio(a.i);
    const g=strip.getContext("2d");
    g.drawImage(ink,0,0);g.fillStyle=ochre;g.fillRect(X(at)-3,0,6,64);
    g.beginPath();g.arc(X(at),32,17,0,Math.PI*2);g.fill();g.lineWidth=4;g.strokeStyle=ebony;g.stroke();
    when.textContent=dates(a.m);position.textContent=(at+1)+" / "+stops.length;
    cursor.setAttribute("aria-valuetext",dates(a.m)+" · "+roomName(a.kas)+" and "+roomName(a.tin));
    label(weave,"Kas at "+roomName(a.kas)+". The mouse at "+roomName(a.tin)+".");
    tripMenu.value=a.trip;before.disabled=!a.trip;after.disabled=a.trip===trips.length-1;
    head.disabled=prev.disabled=!at;tail.disabled=next.disabled=at===last;
    play.disabled=pace.disabled=cursor.disabled=last===0;
    expose();annotate();threads(animate);
  }
  function pause(){clearTimeout(clock);clock=null;play.textContent="Replay"}
  function schedule(){
    clearTimeout(clock);
    clock=setTimeout(()=>{
      if(!valid()||document.hidden||at===last){pause();return}
      show(at+1,true);if(at===last)pause();else schedule();
    },+pace.value);
  }
  function run(){
    if(clock!==null){pause();return}
    if(at===last)show(0);
    play.textContent="Pause";schedule();
  }
  function move(j){pause();show(j,Math.abs(at-j)===1)}
  const resize=new ResizeObserver(layout);
  function keys(evt){
    if(!valid()||evt.ctrlKey||evt.metaKey||evt.altKey||evt.target.matches("input,select"))return;
    if(evt.key==="ArrowRight"||evt.key==="ArrowLeft"){
      evt.preventDefault();const d=evt.key==="ArrowLeft"?-1:1;
      if(evt.shiftKey)lenses[(cam+d+4)%4].click();else move(at+d);
    }else if(evt.key==="Home"||evt.key==="End"){evt.preventDefault();move(evt.key==="Home"?0:last)}
  }
  function hide(){if(document.hidden)pause()}
  function release(){
    if(popup.open&&desk.isConnected)return;
    pause();cancelAnimationFrame(motion);resize.disconnect();desk.remove();
    document.removeEventListener("visibilitychange",hide);
    popup.removeEventListener("keydown",keys);popup.removeEventListener("close",release);
  }
  popup.addEventListener("close",release);popup.addEventListener("keydown",keys);
  document.addEventListener("visibilitychange",hide);
  if(Number.isInteger(initialIndex))at=clip(stops.findIndex(a=>a.i>=Math.min(stops[last].i,initialIndex)));
  sizePrints();prepare();layout();resize.observe(weave);show(at);popup.scrollTop=0;
}
