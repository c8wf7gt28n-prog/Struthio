/* Sixteen pressure gauges and their shared rainfall recorder.
 * A station reports regional weather. Everything else needs a visit.
 * This instrument reads the tape and never advances or edits it. */
function openWeather(){
  const shut=()=>f(2048)||read(154)>0;
  if(!api||popup.open||read(120)!==1||shut())return;
  const end=read(4),liveTape=read(5),origin=read(0);
  let start=end;
  for(;start>0&&read(20,start)!==712;--start){}
  const lensNow=read(99);
  let at=end,d=districtOf(origin),room=origin<512?origin:-1,field=0;
  let angle=lensNow>=5&&lensNow<=8?lensNow-5:Math.max(0,read(100))%4;
  let batch,playing,base=start,snapshot;
  const weather=["Clear","Drizzle","Rain","Squall"],shift=["Idle","Rising","Running","Slowing"],
    pan=["No pan","Empty","Half full","Full"],growth=["No plant","Pip","Shoot","Sapling","Bloom"];
  const labels=[weather,shift,pan,growth],names=["Rain","Works","Pans","Roots"];
  const title=["Rain at each circuit intake","Highest machinery phase seen","Fullest pan in each circuit","Tallest plant in each circuit"];
  const find=["dry floor","running motor","filled pan","plant"];
  const light=["Night","Dawn","Day","Dusk"],wet=["Dry","Damp","Wet","Saturated"],
    bearings=["NE","SE","SW","NW"],paper="#f4efdd",ink="#0b0d0b",rust="#fa8856";
  const id=(node,s)=>{node.id="wx"+s;return node};
  const group=(cls,...nodes)=>{const e=make("div","wx"+cls);e.append(...nodes);return e};
  const hint=(b,s)=>{b.title=s;b.setAttribute("aria-label",s);return b};
  const choice=(name,go,cls="control")=>button(name,go,cls);
  const adjust=(node,key,current)=>node.setAttribute(key,String(current));
  const index=(district,j)=>j===0?district:16+district*31+j-1;
  const num=(i)=>i===0?"IN":pad(i);
  const timestamp=n=>"T "+String(n).padStart(3,"0");
  const upright=()=>popup.open&&board.isConnected&&read(4)===end&&read(5)===liveTape;
  function atTurn(t,fn,restoreImage=false){
    // No animation callback, save or timer can ever see an intermediate cursor.
    try{
      if(read(4)!==t&&!api.recall(t))return null;
      return fn();
    }finally{
      if(read(4)!==end)api.recall(end);
      if(restoreImage)api.frame(activeMode);
    }
  }
  modal("Rain register");
  popup.classList.add("weather");
  const board=group("Desk"),left=group("Instrument"),right=group("Inspect");
  board.append(left,right);body.append(board);
  const switches=group("Switches"),lens=group("Wheel"),dial=id(make("canvas"),"Dial");
  dial.width=dial.height=800;dial.setAttribute("aria-hidden","true");lens.append(dial);
  const centre=id(group("Centre"),"Centre"),sky=make("strong"),ticker=make("span");
  centre.append(sky,ticker);lens.append(centre);
  const channels=names.map((s,i)=>{
    const b=choice(s,()=>{field=i;present()});
    b.title=title[i];switches.append(b);return b;
  });
  const gauges=districts.map((name,i)=>{
    const b=choice(pad(i+1),()=>station(i),"wxGauge"),rad=i*Math.PI/8;
    b.style.left=(50+42.5*Math.sin(rad))+"%";b.style.top=(50-42.5*Math.cos(rad))+"%";
    b.dataset.station=String(i);lens.append(b);return b;
  });
  dial.onclick=e=>{
    const box=dial.getBoundingClientRect(),x=(e.clientX-box.left)/box.width-.5,y=(e.clientY-box.top)/box.height-.5;
    if(Math.hypot(x,y)>.295)station((16+Math.round(Math.atan2(x,-y)*8/Math.PI))%16);
  };
  const legend=group("Legend"),needle=make("span"),clock=make("time");
  const header=group("Stamp",clock,needle);
  const trace=id(make("canvas"),"Trace");trace.width=880;trace.height=90;
  trace.setAttribute("role","img");
  const slider=id(make("input","scrub"),"Time");slider.type="range";slider.min=start;slider.max=end;
  slider.step=1;slider.value=end;slider.disabled=start===end;
  slider.setAttribute("aria-label","Turn on the rain register");
  const older=hint(choice("‹",()=>move(at-1)),"Previous turn"),
    next=hint(choice("›",()=>move(at+1)),"Next turn"),
    play=id(choice("Replay rain",replay),"Play"),
    last=id(choice("Latest",()=>move(end)),"Last");
  const caption=id(group("TraceKey"),"TraceKey");
  const recorder=group("Recorder",header,trace,slider,caption,group("TimeKeys",older,play,next,last));
  left.append(switches,lens,legend,recorder);

  const stationName=id(make("h2"),"Station"),front=id(make("div","wxFront"),"Front"),
    status=group("Station",stationName,front),grid=id(group("Grid"),"Rooms"),
    note=make("span"),count=make("span"),report=group("Count",note,count);
  const cells=Array.from({length:32},(_,i)=>{
    const b=choice(num(i),()=>{pause();room=index(d,i);show(at)},"wxCell");
    grid.append(b);return b;
  });
  const address=id(make("strong"),"Room"),direction=id(make("span"),"Angle");
  const previous=hint(choice("‹",()=>turn(-1)),"Turn cutaway left"),
    following=hint(choice("›",()=>turn(1)),"Turn cutaway right");
  const camera=group("Room",address,previous,direction,following);
  const picture=id(make("canvas"),"View");picture.width=800;picture.height=480;
  picture.setAttribute("role","img");picture.setAttribute("aria-label","Cutaway of the room in this weather");
  const ctx=picture.getContext("2d",{alpha:false}),image=ctx.createImageData(800,480);
  const cover=id(group("Cover"),"Cover"),glass=group("Glass",picture,cover),
    details=id(group("Details"),"Details"),go=id(choice("Mark route",mark,"primary"),"Route");
  const nearest=id(choice("",()=>{
    const dest=snapshot?.near[field];
    if(dest==null||!upright()||at!==end||end!==liveTape||shut())return;
    pause();room=dest;d=districtOf(dest);show(at);
  }),"Find");
  const record=group("Record",glass,details);
  const pick=make("select","control");pick.id="wxPick";pick.setAttribute("aria-label","Circuit");
  for(let i=0;i<16;i++)pick.add(new Option(pad(i+1)+" · "+districts[i],String(i)));
  pick.onchange=()=>station(+pick.value);
  status.append(pick);right.append(status,report,grid,camera,record,group("Destinations",nearest,go));
  function station(i){
    if(!upright()||!snapshot)return;
    d=i;room=-1;show(at);
  }
  function turn(j){if(!snapshot||!snapshot.image)return;angle=(angle+j+4)%4;show(at)}
  function mark(){
    if(!upright()||at!==end||end!==liveTape||tab==="past"||shut()||!f(4096)||room<0||read(30,room)<1)return;
    popup.close();setRoute(room);
  }
  // Same passage gates as the route planner. The search may cross a passage
  // that Kas has not taken before, but can only name a place she knows.
  function nearestKnown(groups){
    const queue=[origin],seen=new Set(queue),flags=read(2),found=Array(4).fill(null);
    for(const a of queue){
      if(a<512){
        const row=groups[districtOf(a)].rows[a<16?0:1+(a-16)%31];
        if(row){
          const [floor,work,water,plant]=row.levels;
          if(floor===0)found[0]??=a;
          if(work===2)found[1]??=a;
          if(water>=2)found[2]??=a;
          if(plant)found[3]??=a;
          if(found.every(k=>k!==null))break;
        }
      }
      for(const b of adj[a])if(!seen.has(b)&&!farGate(a,b,flags)){
        seen.add(b);queue.push(b);
      }
    }
    return found;
  }
  function take(){
    if(!read(120)||shut())return null;
    const groups=[];
    for(let i=0;i<16;i++){
      const rows=[],values=[read(130,i),-1,-1,-1];
      let known=0,water=0,dry=0,running=0,roots=0;
      for(let k=0;k<32;k++){
        const r=index(i,k);
        if(read(30,r)<1){rows.push(null);continue}
        known++;
        const bucket=read(127,r),plant=read(129,r),work=read(124,r),floor=read(122,r);
        if(!floor)dry++;
        if(work===2)running++;
        if(plant)roots++;
        if(bucket>=2)water++;
        values[1]=Math.max(values[1],work);
        values[2]=Math.max(values[2],bucket);
        values[3]=Math.max(values[3],plant);
        rows.push({r,levels:[floor,work,bucket,plant]});
      }
      groups.push({rows,values,known,dry,water,running,roots,until:read(174,i)});
    }
    if(room<0)room=groups[d].rows.find(Boolean)?.r??-1;
    const here=room>=0&&read(30,room)>0;
    const info=here?[
      ["Light",light[read(123,room)]],["Floor",wet[read(122,room)]],
      ["Motor",shift[read(124,room)]],["Pan",pan[read(127,room)]],
      ["Roots",read(137,room)?"Picked":read(133,room)?"Ripe":growth[read(129,room)]],["Drain",read(128,room)?"Mended":"Original"],
      ["Moths",["None","One","Two","Three"][read(125,room)]],
      ["Scale",["None","Dust","Crystals","Heavy"][read(126,room)]]
    ]:[];
    const ptr=here?api.section_frame(room,angle):0;
    if(ptr)paint(ptr,image);
    const near=at===end&&end===liveTape&&tab!=="past"&&f(4096)?nearestKnown(groups):[];
    return {groups,info,near,image:!!ptr,sky:read(121),until:read(131),minute:read(3),light:read(123,d),kas:read(0)};
  }
  function show(t){
    if(!upright())return;
    at=Math.min(end,Math.max(start,t));
    snapshot=atTurn(at,take,true);
    present();
  }
  function present(){
    const w=snapshot,c=w?.groups[d],priv=!w,visible=!!w?.image;
    for(let i=0;i<4;i++){
      adjust(channels[i],"aria-pressed",field===i);channels[i].disabled=priv;
    }
    for(let i=0;i<16;i++){
      const b=gauges[i],a=w?.groups[i].values[field];
      b.disabled=priv;
      adjust(b,"aria-pressed",d===i&&!priv);
      hint(b,priv?"Shutter closed":pad(i+1)+" · "+districts[i]+" · "+(labels[field][a]||"Uncharted"));
    }
    drawDial(w);
    sky.textContent=w?weather[w.sky]:"Closed";
    ticker.textContent=w?"Roof · "+duration(w.until):"Private";
    legend.replaceChildren();
    if(w){
      for(const [i,item] of labels[field].entries()){
        const mark=make("i");mark.style.setProperty("--wx",i);
        const label=make("span");label.append(mark,item);legend.append(label);
      }
    }else legend.textContent="No reading";
    stationName.textContent=w?pad(d+1)+" · "+districts[d]:"The shutter is closed";
    front.textContent=w?(field===0?weather[c.values[0]]+" · "+duration(c.until):labels[field][c.values[field]]||"—"):"";
    pick.value=w?String(d):"";pick.disabled=priv;
    note.textContent=w?"IN interior  /  01–31 street":"";
    count.textContent=w?c.known+" seen · "+[c.dry+" dry",c.running+" running",c.water+" with water",c.roots+" planted"][field]:"";
    for(let i=0;i<32;i++){
      const b=cells[i],slot=c?.rows[i],r=index(d,i);
      b.disabled=!slot;b.dataset.address=slot?String(r):"";
      b.textContent=slot?num(i):"·";
      b.classList.toggle("kas",!!slot&&r===w.kas);
      b.style.setProperty("--wx",slot?slot.levels[field]:0);
      adjust(b,"aria-pressed",!!slot&&r===room);
      hint(b,slot?(r===w.kas?"Kas · ":"")+rooms[r].code+" · "+rooms[r].name+" · "+
        (field===0?wet:labels[field])[slot.levels[field]]:priv?"Shutter closed":"Uncharted");
    }
    address.textContent=visible?rooms[room].code+" · "+rooms[room].name:w?"No reading":"Private";
    direction.textContent=visible?bearings[angle]:"—";
    previous.disabled=following.disabled=!visible;
    details.replaceChildren();
    picture.hidden=!visible;cover.hidden=visible;details.hidden=!visible;
    record.classList.toggle("blank",!visible);
    if(visible){
      picture.setAttribute("aria-label",address.textContent+" from "+bearings[angle]);
      ctx.putImageData(image,0,0);
      for(const [item,value] of w.info)details.append(group("Line",make("span","",item),make("b","",value)));
    }else{
      ctx.fillStyle=ink;ctx.fillRect(0,0,800,480);picture.setAttribute("aria-label","No picture");
      cover.textContent=!w?"Kas has closed the shutter.":c.known?"Kas hasn’t reached this room yet. Select a marked address.":"The gauge reaches here. Kas hasn’t.";
    }
    let steps=0;
    if(visible&&at===end&&end===liveTape&&tab!=="past"&&f(4096)&&!shut()&&room!==origin&&read(30,room)>0)
      steps=Math.max(0,route(origin,room).length-1);
    const dest=w?.near[field];
    nearest.textContent=dest==null?"No "+find[field]:"Nearest "+find[field];
    nearest.disabled=dest==null||dest===room;
    nearest.hidden=!w?.near.length;
    go.disabled=!steps;
    go.textContent=steps?"Mark route · "+steps+(steps===1?" passage":" passages"):
      !w?"Private":!visible?"No address":at!==end||tab==="past"?"Reading history":room===origin?"Kas is here":"No open route";
    clock.textContent=w?stamp(w.minute)+" · "+light[w.light]:"Shutter closed";
    needle.textContent=timestamp(at)+" / "+end;
    slider.value=at;adjust(slider,"aria-valuetext",needle.textContent+" · "+clock.textContent);
    older.disabled=at===start;next.disabled=last.disabled=at===end;
    graph();
  }

  /* The face is drawn in two inks. Each dark glass gauge contains discrete
     curved divisions instead of encoding the readings by colour alone. */
  function drawDial(w){
    const g=dial.getContext("2d"),full=Math.PI*2,step=full/16;
    g.save();g.clearRect(0,0,800,800);g.translate(400,400);
    const line=(x,y,X,Y,c=paper,p=2)=>{
      g.beginPath();g.moveTo(x,y);g.lineTo(X,Y);g.lineWidth=p;g.strokeStyle=c;g.stroke();
    };
    const ring=(x,y,r,c=paper,p=2,fill=null,a=0,b=full)=>{
      g.beginPath();g.arc(x,y,r,a,b);
      if(fill){g.fillStyle=fill;g.fill()}
      if(p){g.lineWidth=p;g.strokeStyle=c;g.stroke()}
    };
    const fan=(small,large,span,colour)=>{
      const start=-Math.PI/2-span;
      g.beginPath();g.arc(0,0,large,start,start+span*2);
      g.arc(0,0,small,start+span*2,start,true);g.closePath();g.fillStyle=colour;g.fill();
    };
    ring(0,0,397,paper,2,ink);ring(0,0,389,paper,4);ring(0,0,379);
    for(let i=0;i<16;i++){
      g.save();g.rotate(step*i);
      const n=w?.groups[i].values[field]??-1;
      if(i===d&&w)fan(309,376,step*.471,rust);
      g.save();g.rotate(-step/2);line(0,-378,0,-241,paper,1.5);g.restore();
      if(n<0){line(-9,-274,9,-274,"#817f73",3)}
      else{
        const levels=labels[field].length-1;
        for(let j=0;j<levels;j++){
          const radius=248+(j+.5)*54/levels;
          if(j<n)ring(0,0,radius,i===d?rust:paper,54/levels-4,null,-Math.PI/2-step*.42,-Math.PI/2+step*.42);
          else ring(0,-radius,2,"",0,paper);
        }
      }
      g.restore();
    }
    for(const r of [307,241,233,201,193])ring(0,0,r,paper,r===233?4:1.7);
    for(let i=0;i<96;i++){
      g.save();g.rotate(i*full/96);line(0,-227,0,i%6?-217:-203,paper,i%6?1.8:4);g.restore();
    }
    if(w){
      g.save();g.rotate(d*step);
      g.beginPath();g.moveTo(0,-240);g.lineTo(-14,-191);g.lineTo(14,-191);g.closePath();g.fillStyle=rust;g.fill();g.restore();
      // An engraved weather window with a rotating minute hand.
      g.save();g.rotate(full*((w.minute%60)/60));ring(0,-215,8,rust,3,ink);g.restore();
      const cloud=(x,y,k)=>{
        g.save();g.translate(x,y);g.scale(k,k);
        g.beginPath();g.moveTo(-100,19);g.bezierCurveTo(-142,17,-144,-31,-100,-33);
        g.bezierCurveTo(-96,-76,-42,-78,-28,-64);
        g.bezierCurveTo(4,-109,65,-94,78,-38);
        g.bezierCurveTo(128,-48,153,19,97,19);g.closePath();g.fillStyle=ink;g.fill();
        g.strokeStyle=paper;g.lineWidth=5;g.stroke();g.clip();
        for(let i=-36;i<34;i+=7)line(-140,i-7,145,i+8);
        for(let i=-34;i<24;i+=8)line(-112,i,48,i+81);
        g.restore();
      };
      g.save();g.translate(0,-60);
      if(!w.sky){
        for(let i=0;i<48;i++){g.save();g.rotate(full*i/48);line(0,-62,0,i%2?-76:-94,paper,i%2?2:3);g.restore()}
        ring(0,0,54,paper,4,paper);
        if(w.light===0)ring(22,-13,48,ink,0,ink);
        for(let i=34;i<75;i+=8)line(-105,i,105,i+1,i<55?ink:paper,4);
      }else{
        if(w.sky===1)ring(51,-44,44,paper,2,paper);
        cloud(-32,-11,.79);cloud(20,3,.89);
        for(let i=0;i<4+w.sky*4;i++){
          const x=-98+i*196/(3+w.sky*4),y=31+((i*13+Math.floor(w.minute/4))%18);
          line(x,y,x-7*w.sky,y+20+i%3*5,paper,3);
        }
        if(w.sky===3){
          g.beginPath();g.moveTo(10,21);g.lineTo(-24,64);g.lineTo(-4,64);g.lineTo(-16,98);
          g.lineTo(34,45);g.lineTo(14,45);g.lineTo(33,20);g.closePath();g.strokeStyle=ink;g.lineWidth=6;g.stroke();g.fillStyle=paper;g.fill();
        }
      }
      g.restore();
    }else{
      for(let i=0;i<5;i++)line(-105,-130+26*i,105,-130+26*i,paper,6);
    }
    g.restore();
  }

  // Each sample is a recorded turn. A gap is never interpolated across a
  // closed shutter, even when a whole stratum fits in a single screen pixel.
  const points=new Uint8Array((end-start+1)*17).fill(255);
  const offset=t=>(t-start)*17;
  const jumps=[],plot=make("canvas");
  plot.width=trace.width;plot.height=trace.height;
  const span=trace.width-1;
  const x=t=>end>start?Math.round((t-start)/(end-start)*span):span;
  let plotted=-1,stationPlotted=-1;
  function recordTrace(){
    const g=plot.getContext("2d");
    g.fillStyle=ink;g.fillRect(0,0,trace.width,trace.height);
    for(let v=0;v<4;v++){g.fillStyle="#414337";g.fillRect(0,78-v*22,span,1)}
    for(const [k,tint] of [[0,paper],[1+d,rust]]){
      g.lineWidth=4;g.strokeStyle=tint;g.beginPath();let lastY;
      for(let t=start;t<base;t++){
        const v=points[offset(t)+k];
        if(v===255){lastY=undefined;continue}
        const y=78-v*22-(k?4:-4),u=x(t);
        if(lastY===undefined)g.moveTo(u,y);else g.lineTo(u,lastY);
        g.lineTo(u,y);g.lineTo(u+2,y);lastY=y;
      }
      g.stroke();
    }
    plotted=base;stationPlotted=d;
  }
  function graph(){
    // Only move the needle when scrubbing the same circuit. A long tape
    // contains up to 20,000 recorded steps per line.
    if(plotted!==base||stationPlotted!==d)recordTrace();
    const g=trace.getContext("2d");g.drawImage(plot,0,0);
    g.fillStyle=rust;g.fillRect(Math.max(0,Math.min(span-3,x(at)-2)),0,4,90);
    caption.replaceChildren(make("span","","Roof"),make("span","",snapshot?"Circuit "+pad(d+1):"Circuit"),
      make("small","",start===end?"First reading":base<=end?"Inking…":timestamp(start)+" – "+timestamp(end)));
    trace.setAttribute("aria-label","Rain by turn at the roof and circuit "+pad(d+1)+". A break marks a closed shutter.");
    play.disabled=base<=end||start===end;
  }
  function pause(){clearTimeout(playing);playing=0;play.textContent="Replay rain"}
  function move(t){pause();show(t)}
  function replay(){
    if(playing){pause();return}
    if(at===end)show(start);
    play.textContent="Pause";
    const advance=()=>{
      if(!upright()||at===end){pause();return}
      show(jumps.find(t=>t>at)??end);
      if(at===end)pause();else playing=setTimeout(advance,850);
    };
    playing=setTimeout(advance,850);
  }
  function scan(){
    if(!upright())return;
    const limit=performance.now()+12;
    atTurn(base,()=>{
      while(base<=end){
        if(read(4)!==base&&api.recall(base)!==1)throw Error("Rain record missing");
        const n=offset(base);
        if(!shut()&&read(120)){
          points[n]=read(121);
          for(let i=0;i<16;i++)points[n+i+1]=read(130,i);
        }
        // The storm can be moving clockwise even if this station and the
        // roof are unchanged. Replay every recorded step of the whole front.
        if(base===start||base===end)jumps.push(base);
        else for(let j=n;j<n+17;j++)if(points[j]!==points[j-17]){jumps.push(base);break}
        base++;if(performance.now()>=limit)break;
      }
    });
    if(base<=end)batch=requestAnimationFrame(scan);
    else graph();
  }
  slider.oninput=()=>move(+slider.value);
  trace.onclick=e=>{
    const box=trace.getBoundingClientRect();
    move(start+Math.round((end-start)*(e.clientX-box.left)/box.width));
  };
  popup.addEventListener("close",()=>{cancelAnimationFrame(batch);pause()},{once:true});
  show(end);scan();popup.scrollTop=0;
}
