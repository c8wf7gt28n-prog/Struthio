/* Keys in the vent. A read-only instrument. The same eight short, synthetic
 * impulses drive both the browser audio and the exported, uncompressed score.
 * There is no microphone, stored audio or wall-clock input to the score. */
function openChimes(){
  const covered=()=>f(2048)||read(154)>0;
  if(!api||popup.open||covered()||read(191)!==6||!read(181))return;
  const end=read(4),count=read(181),site=read(190),e=(i,k)=>api.episode(i,k);
  const pitch=["D4","F4","G4","A4","D5","F5","G5","A5"],semitones=[0,3,5,7,12,15,17,19];
  const days=[];
  for(let i=0;i<count;i++){
    const t=e(i,1);
    if(t<0)continue;
    const d=1+Math.floor(t/1440);
    if(!days.length||days[days.length-1].day!==d)days.push({day:d,steps:[]});
    days[days.length-1].steps.push(i);
  }
  if(!days.length)return;
  let sheet=days.length-1;
  if(sheet&&days[sheet].steps.length<4&&days[sheet-1].steps.length>days[sheet].steps.length)sheet--;
  // A room keeps its key even across long absences. The Warm Wall is the
  // tonic. A previous visit adds a ghost note from the same brass blank.
  function measure(i,j){
    const room=e(i,3),kind=e(i,4),energy=e(i,11),rain=e(i,23),last=e(i,16);
    const sig=Math.imul(room,2654435761)>>>0;
    const key=(sig>>>30)+(((sig>>>28)&3)===3?4:0);
    const beats=kind===0?6:kind===7?2:kind===3||kind===9?4:3;
    const duration=beats*225+(energy<28?225:0)+(j%4===3?225:0);
    const level=(kind===0?.48:kind===2?1:.85)*(.86+energy*.0014);
    const echo=last>=0?.19+.027*Math.min(6,e(i,21)):0;
    return {i,key,level,duration,room,echo,delay:210+rain*36,minute:e(i,1)};
  }
  const rate=22050,tail=rate*3,cache=[];
  function ring(key){
    if(cache[key])return cache[key];
    const samples=new Float32Array(tail),f0=293.664768*Math.pow(2,semitones[key]/12);
    // Decaying inharmonic modes of a struck key, including a paired mode
    // a few cents high. The lower mode is the shared sounding board.
    for(const [ratio,level,loss] of [[1,.198,2.2],[1.003,.077,2.9],[.5,.050,2.6],
       [2.016,.051,4.2],[2.69,.033,6.9],[4.13,.019,11],[6.27,.015,34]]){
      let a=level,w=2*Math.PI*f0*ratio/rate;
      const decay=Math.exp(-(loss+.04*key)/rate);
      for(let n=0;n<tail;n++,a*=decay)samples[n]+=a*Math.sin(w*n);
    }
    for(let n=0;n<100;n++)samples[n]*=n/100;
    for(let n=0;n<640;n++)samples[tail-1-n]*=n/640;
    return cache[key]=samples;
  }
  const AC=window.AudioContext||window.webkitAudioContext;
  let local=!!(AC&&ctx),engine,bus,running=false,index=0,score=[],timer=0,raf=0,ended=false;
  const buffers=[],voices=new Set(),reduced=matchMedia("(prefers-reduced-motion: reduce)");
  modal("Keys in the vent");popup.classList.add("chimes");
  const id=(node,n)=>{node.id="kc"+n;return node};
  const group=(k,...nodes)=>{const b=make("div","kc"+k);b.append(...nodes);return b};
  const hint=(b,t)=>{b.title=t;b.setAttribute("aria-label",t);return b};
  const stage=group("Stage"),desk=group("Desk"),alive=()=>!ended&&popup.open&&desk.isConnected&&end===read(4)&&!covered();
  const mute=id(button("",toggle,"quiet"),"Sound"),listen=id(button("",play,"primary"),"Play");
  const download=id(button("Save WAV",saveMusic,"control"),"Save");
  const pick=id(hint(make("select","control"),"Day of the melody"),"Day");
  for(const entry of days)pick.add(new Option("Day "+pad(entry.day)+" · "+entry.steps.length+(entry.steps.length===1?" note":" notes")));
  pick.selectedIndex=sheet;pick.onchange=()=>choose(pick.selectedIndex);
  const back=hint(button("‹",()=>choose(sheet-1)),"Previous day"),on=hint(button("›",()=>choose(sheet+1)),"Next day");
  const venue=make("span","kcVenue",rooms[site].code+"   /   "+rooms[site].name);
  const header=group("Header",venue,group("Browse",back,pick,on));
  const scoreBox=group("Strip"),trace=id(make("canvas"),"Strip");
  trace.width=1200;trace.height=108;trace.setAttribute("aria-hidden","true");
  const scrub=id(hint(make("input"),"Note in Kas’s melody"),"Time");
  scrub.type="range";scrub.min=0;scrub.step=1;
  scrub.oninput=()=>{pause();show(+scrub.value);strike(score[index])};
  scoreBox.append(trace,scrub);
  const where=id(make("strong"),"Room"),date=id(make("span"),"When"),what=id(make("span"),"Action");
  const earlier=hint(button("‹",()=>step(-1),"control"),"Previous note");
  const next=hint(button("›",()=>step(1),"control"),"Next note");
  const jump=id(button("Footsteps",()=>{
    if(!alive())return;
    const target=score[index].i;
    popup.addEventListener("close",()=>openFootsteps(target),{once:true});popup.close();
  },"quiet"),"Jump");jump.append(icon("next"));
  const controls=group("Controls",earlier,listen,next,mute,download);
  const caption=group("Caption",group("Info",date,where,what),jump);
  const note=make("div","kcNote","Each room has a note. Every return leaves an echo. Touch the keys or play a day.");
  desk.append(header,stage,scoreBox,controls,caption,note);body.append(desk);
  // Wind the four keys on a single engraved rail. The copper figures
  // travel as rigid pendulums. Only the free ends of the strings swing.
  const lens=document.createElementNS("http://www.w3.org/2000/svg","svg");
  lens.setAttribute("viewBox","0 0 640 326");lens.setAttribute("aria-hidden","true");
  stage.append(lens);
  const width=160,heights=[117,83,124,89],stems=[112,98,112,98];
  const bows=[
    "M-13 -13A18 18 0 1 1 13 -13A19 19 0 1 1 10 20L7 29H-7L-10 20A19 19 0 1 1 -13 -13Z"+
    "M-10 -24A10 10 0 1 0 10 -24A10 10 0 1 0 -10 -24ZM-28 4A10 10 0 1 0 -8 4A10 10 0 1 0 -28 4ZM8 4A10 10 0 1 0 28 4A10 10 0 1 0 8 4Z",
    "M0 -30A30 30 0 1 1 -.02 -30ZM0 -21A21 21 0 1 0 .02 -21Z"
  ];
  const range=(n,fn)=>Array.from({length:n},(_,k)=>fn(k)).join("");
  let seed=site+1;
  const rnd=()=>((seed=Math.imul(seed,1664525)+1013904223)>>>0)/4294967296;
  const motif=(k)=>{
    const l=stems[k],y=heights[k],h=k%2?30:41,x=80+k*width;
    const web=k%2?'<circle r="25.5" fill="none" stroke="#171813" stroke-width="1.1"/>':'<circle r="3" cy="-4" fill="#171813"/>';
    const bit=range(2,j=>'<path d="M4 '+(l-24+j*13)+'h'+(14+Math.floor(rnd()*9))+'v9H4Z"/>');
    return `<g transform="translate(${x} 37)">
      <g class="kcSwing">
        <path d="M0 0L-2 ${y-h}Q-8 ${y-h+8} 1 ${y-h+8}T2 ${y-h-5}L1 0" stroke-width="1.4"/>
        <path d="M0 6 Q-11 17 -6 19T1 9 Q4 21 10 17 T2 11L5 27" stroke-width="1.5"/>
        <path d="M-5 6L4 4M-4 3L5 1M-5 9L4 7" stroke-width="2.5"/>
        <g transform="translate(0 ${y})">
          <g class="kcBrass" stroke-width="1.2">
            <path d="M-5 24H5V${l+5}Q0 ${l+9} -5 ${l+5}Z"/>
            <path fill-rule="evenodd" d="${bows[k%2]}"/>${web}
            <path d="M-9 26 H9L13 31L9 38 H-9L-13 31Z"/>
            <path d="M-8 41H8V44H-8Z M-8 ${l-36}H8V${l-33}H-8Z"/>
            <g transform="scale(${k===1?-1:1} 1)">${bit}</g>
            <path d="M-2 38V${l+4}M-9 30H9" stroke="#171813" stroke-width="1.6"/>
            <path d="M-6 34H6 M-7 36H7" stroke="#171813" stroke-width="1.1"/>
          </g>
          <path d="M0 ${-h-10}l-2 14 M3 ${-h-9}l-1 13" stroke="#151612" stroke-width="2"/>
          <path class="kcGlint" d="M-34 -20L-45 -27 M-42 -4L-57 -6 M-41 14L-54 20 M34 -19L46 -25 M43 -4L55 -5 M41 15L53 21" stroke-width="2"/>
        </g>
      </g>
      <circle cy="-9" r="7" fill="#090a08" stroke-width="2"/><ellipse cy="-5" rx="3.3" ry="8.5" stroke-width="2"/>
    </g>`;
  };
  lens.innerHTML=`<defs>
    <pattern id="kcCut" width="5" height="5" patternUnits="userSpaceOnUse" patternTransform="rotate(26)"><rect width="5" height="5" fill="currentColor"/><path d="M0 0V5" stroke="#171712" stroke-width="1.4"/></pattern>
    <pattern id="kcShade" width="5" height="5" patternUnits="userSpaceOnUse" patternTransform="rotate(38)"><path d="M0 0V5" stroke="#373931" stroke-width="2"/></pattern>
  </defs>
  <rect width="640" height="326" fill="#0c0d0b" stroke="none"/>
  <g stroke="#393b32" stroke-width="1.5">
    <circle cx="320" cy="220" r="186" fill="url(#kcShade)"/>
    <circle cx="320" cy="220" r="162" fill="#0a0b09"/>
    ${range(36,j=>'<path transform="rotate('+j*10+' 320 220)" d="M320 58V115 M314 40L326 41"/>')}
    ${range(6,j=>'<circle cx="320" cy="220" r="'+[190,181,165,160,105,99][j]+'"/>')}
    ${range(10,j=>'<path d="M0 '+(50+j*26)+'H'+(j<6?219-j*17:121)+' M640 '+(50+j*26)+'H'+(j<6?421+j*17:519)+'"/>')}
    ${range(155,j=>'<path stroke="#2c2d28" d="M'+Math.floor(650*rnd())+' '+Math.floor(265*rnd()+34)+'l-'+Math.floor(rnd()*10+3)+' '+Math.floor(rnd()*10+2)+'"/>')}
  </g>
  <g stroke="#979583" stroke-width="1.3">
    <path d="M0 15H640V36H0Z" fill="url(#kcShade)"/><path d="M0 18H640 M0 39H640"/>
    ${range(5,j=>'<g transform="translate('+(j*width)+' 0)"><path d="M-16 13H16V41H-16Z" fill="#1c1d19"/><path d="M-12 15V39M12 15V39"/><circle cy="27" r="6"/><path d="M-3 30L3 23"/></g>')}
    <path d="M15 10L85 0M80 15L94 0M565 15L555 0M620 12L565 0M0 296H640"/>
    ${range(90,j=>'<path stroke="#626353" d="M'+Math.floor(rnd()*640)+' '+Math.floor(15+20*rnd())+'h'+Math.floor(1+12*rnd())+'"/>')}
  </g>${range(4,motif)}`;
  const strings=[...lens.querySelectorAll(".kcSwing")];
  const keys=strings.map((s,k)=>{
    const key=hint(button(pitch[k],()=>strike({key:k,level:.85,echo:0}),"kcKey"),"Strike "+pitch[k]);
    key.dataset.key=k;stage.append(key);return key;
  });
  const motion=strings.map(()=>({v:0,a:0}));
  let then=0;
  function animate(now){
    raf=0;if(!alive())return;
    let moving=false;
    const t=Math.min(.04,(now-then)/1000);then=now;
    for(let k=0;k<motion.length;k++){
      const m=motion[k],length=.0022*(heights[k]+stems[k]*.39);
      // Semi-implicit damped pendulum with hard stops on either side.
      m.v-=t*(9.81/length*Math.sin(m.a)+2.9*m.v);
      m.a+=t*m.v;
      if(Math.abs(m.a)>.21){m.a=Math.sign(m.a)*.21;m.v*=-.3}
      if(reduced.matches||Math.abs(m.a)+Math.abs(m.v)<.002){m.a=m.v=0}
      else moving=true;
      strings[k].setAttribute("transform","rotate("+(m.a*180/Math.PI)+")");
    }
    if(moving)raf=requestAnimationFrame(animate);
  }
  function unavailable(){
    local=false;mute.disabled=true;mute.textContent="Silent";
    note.textContent="This browser can play the score silently. Save WAV to hear it in another player.";
    labels();
  }
  function prepare(){
    if(!local||!alive())return;
    try{
      if(!engine){engine=new AC();bus=engine.createGain();bus.connect(engine.destination)}
      if(engine.state!=="running")engine.resume().catch(()=>{if(alive())unavailable()});
    }catch(_){unavailable()}
  }
  // A new gain bus on stop makes even an already queued echo silent.
  function silence(){
    if(!engine)return;
    const time=engine.currentTime;
    bus.gain.setTargetAtTime(0,time,.008);
    for(const v of voices)v.stop(time+.04);
    voices.clear();
    bus=engine.createGain();bus.connect(engine.destination);
  }
  function strike(n){
    if(!alive())return;
    const k=n.key%4,m=motion[k];
    strings.forEach((g,j)=>{
      g.classList.toggle("kcLit",j===k);
      keys[j].classList.toggle("kcLit",j===k);
      keys[j].textContent=pitch[j===k?n.key:j];
    });
    if(!reduced.matches){
      m.v=(m.a>0||(!m.a&&k%2)?-1:1)*1.16;
      if(!raf){then=performance.now();raf=requestAnimationFrame(animate)}
    }
    if(!local)return;
    if(!running)prepare();
    if(!local||!engine)return;
    const at=engine.currentTime;
    function blow(d,level){
      if(voices.size>=24)return;
      if(!buffers[n.key]){
        const buf=engine.createBuffer(1,tail,rate);
        buf.getChannelData(0).set(ring(n.key));buffers[n.key]=buf;
      }
      const v=engine.createBufferSource(),gain=engine.createGain();
      v.buffer=buffers[n.key];gain.gain.value=level;v.connect(gain);gain.connect(bus);
      voices.add(v);v.onended=()=>voices.delete(v);v.start(at+d/1000);
    }
    blow(0,n.level);if(n.echo)blow(n.delay,n.level*n.echo);
  }
  function labels(){
    listen.textContent=running?"Pause":local?"Play melody":"Play silently";
    if(!mute.disabled){
      mute.setAttribute("aria-pressed",String(local));
      mute.replaceChildren(icon(local?"sound":"mute"),make("span","",local?"Sound on":"Sound off"));
    }
  }
  function toggle(){
    local=!local;
    if(local){prepare();if(!running)strike(score[index])}else silence();
    labels();
  }
  function draw(){
    const g=trace.getContext("2d"),w=trace.width,h=trace.height,span=(w-54)/Math.max(1,score.length-1);
    g.fillStyle="#11120f";g.fillRect(0,0,w,h);
    g.lineWidth=1;
    for(let j=0;j<8;j++){
      g.strokeStyle=j%4?"#32342e":"#5c5d50";g.beginPath();g.moveTo(0,94-j*11.5);g.lineTo(w,94-j*11.5);g.stroke();
    }
    for(let j=0;j<score.length;j++){
      const n=score[j],x=score.length===1?w/2:27+j*span,y=94-n.key*11.5;
      if(j===index){
        g.strokeStyle="#fa8856";g.lineWidth=3;g.beginPath();g.moveTo(x,0);g.lineTo(x,h);g.stroke();
        g.fillStyle="#fa885634";g.fillRect(x-19,0,38,h);
      }
      g.fillStyle=j===index?"#fa8856":"#e3ddce";
      g.beginPath();g.arc(x,y,j===index?11:8,0,2*Math.PI);g.fill();
      if(n.echo){g.beginPath();g.arc(x+15,y,3.5,0,2*Math.PI);g.fill()}
    }
  }
  function show(i){
    index=i;
    const n=score[i];
    scrub.value=i;
    scrub.setAttribute("aria-valuetext",time(n.minute)+", "+rooms[n.room].name+", "+pitch[n.key]);
    where.textContent=rooms[n.room].name;what.textContent=lifeTask(n.i);
    date.textContent=time(n.minute)+"   /   "+pad(i+1)+" of "+pad(score.length)+"   /   "+pitch[n.key];
    jump.dataset.episode=String(n.i);earlier.disabled=!i;next.disabled=i===score.length-1;
    draw();
  }
  function step(d){pause();show(index+d);strike(score[index])}
  function pause(){
    clearTimeout(timer);running=false;labels();silence();
  }
  function play(){
    if(running){pause();return}
    if(!alive())return;
    prepare();running=true;labels();
    function tick(i){
      if(!alive()||document.hidden||!running){pause();return}
      if(i===score.length){running=false;labels();return}
      show(i);strike(score[i]);timer=setTimeout(()=>tick(i+1),score[i].duration);
    }
    tick(index===score.length-1?0:index);
  }
  function choose(d){
    pause();sheet=d;pick.selectedIndex=d;
    score=days[d].steps.map(measure);scrub.max=score.length-1;
    scrub.disabled=score.length===1;back.disabled=!d;on.disabled=d===days.length-1;
    strings.forEach((s,j)=>{s.classList.remove("kcLit");keys[j].classList.remove("kcLit");keys[j].textContent=pitch[j]});
    show(0);
  }
  function saveMusic(){
    if(!alive())return;
    // Each group covers at most one game day. Render the full day even
    // if the player is parked on a single note.
    const offset=ms=>Math.round(ms*rate/1000);
    const mix=new Float32Array(tail+offset(score.reduce((t,n)=>t+n.duration,0)));
    let t=0;
    for(const n of score){
      const sound=ring(n.key),a=offset(t),b=offset(t+n.delay);
      for(let j=0;j<sound.length;j++){
        const sample=sound[j]*n.level;
        mix[a+j]+=sample;if(n.echo)mix[b+j]+=sample*n.echo;
      }
      t+=n.duration;
    }
    const samples=new ArrayBuffer(44+2*mix.length),dv=new DataView(samples);
    const str=(p,s)=>{for(const c of s)dv.setUint8(p++,c.charCodeAt(0))};
    const u16=(p,x)=>dv.setUint16(p,x,true),u32=(p,x)=>dv.setUint32(p,x,true);
    str(0,"RIFF");u32(4,dv.byteLength-8);str(8,"WAVEfmt ");u32(16,16);u16(20,1);u16(22,1);
    u32(24,rate);u32(28,2*rate);u16(32,2);u16(34,16);str(36,"data");u32(40,mix.length*2);
    for(let j=0;j<mix.length;j++)dv.setInt16(44+j*2,Math.round(32767*Math.min(1,Math.max(-1,mix[j]))),true);
    const a=make("a");a.download="Kas-Day-"+pad(days[sheet].day)+".wav";
    a.href=URL.createObjectURL(new Blob([samples],{type:"audio/wav"}));
    a.click();setTimeout(()=>URL.revokeObjectURL(a.href),30000);
  }
  function hidden(){if(document.hidden)pause()}
  document.addEventListener("visibilitychange",hidden);
  function dispose(){
    // The shared dialog can be reopened before a queued close event fires.
    if(popup.open&&desk.isConnected)return;
    popup.removeEventListener("close",dispose);
    ended=true;clearTimeout(timer);cancelAnimationFrame(raf);
    document.removeEventListener("visibilitychange",hidden);
    if(engine)engine.close().catch(()=>{});
  }
  popup.addEventListener("close",dispose);
  if(!AC)unavailable();
  choose(sheet);popup.scrollTop=0;
}
