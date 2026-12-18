// The dark atlas. The curved lines are walked edges, never implied links.
// A node earns its colour only on the decision that updated its value.
function openThread(){
  if(!api||popup.open||!read(181)||f(2048)||read(154))return;
  const max=read(181)-1,end=read(4),e=(i,k)=>api.episode(i,k);
  const records=Array.from({length:max+1},(_,i)=>[e(i,2),e(i,3),e(i,69)]);
  const ochre="#ffa16d",slate="#8bbfcd",ivory="#eee8d7",muted="#b9b6a8";
  let at=-1,chosen=-1,loop=null;
  modal("Her map");popup.className="thread";
  const group=(c,...els)=>{const out=make('div','th'+c);out.append(...els);return out};
  const sheet=make("canvas");sheet.id="thChart";sheet.width=1200;sheet.height=992;sheet.setAttribute("role","img");
  const ctx=sheet.getContext('2d');
  const tag=make("span"),count=make("span"),plot=make("select","control");
  plot.setAttribute("aria-label","Colour rooms by");
  plot.add(new Option("What she expects","value"));plot.add(new Option("Time spent","visits"));
  const speed=button("Replay",toggle,"control");speed.id="thReplay";
  const scrub=make("input","scrub");scrub.type="range";scrub.min=0;scrub.max=max;scrub.id="thTime";
  scrub.setAttribute("aria-label","Decision on her map");
  const place=make("select","control wide");place.id="thPlace";place.setAttribute("aria-label","A place she knows");
  const back=button("‹",()=>go(at-1),"quiet"),next=button("›",()=>go(at+1),"quiet");
  back.setAttribute("aria-label","Earlier decision");next.setAttribute("aria-label","Later decision");
  const glass=make("canvas");glass.width=800;glass.height=480;glass.id="thGlass";
  glass.setAttribute("role","img");glass.setAttribute("aria-label","The room at this decision");
  const g=glass.getContext("2d"),pixels=g.createImageData(800,480);
  const title=make("h3"),line=make("p"),ink=make("p","thInk"),value=make("span"),more=make("details");
  const enter=button("See this moment",jump,"primary wide");
  const legend=make('div','thLegend');
  more.append(make("summary","","How a place changes"),make("p","","After an hour, Kas revises the value of the place she started from. She uses what happened and three quarters of the value she expected at the end of the walk. She closes a quarter of the gap, rounding to whole points. The score stays between −60 and +60."),
    make("p","","Only walks she took on her own appear here. Larger marks mean more time spent. The white ring follows her. Pick a dot to read her latest memory of that place."));
  const detail=group("Detail",place,glass,group("Labels",tag,value),title,line,ink,enter,more);
  const board=group("Board",group("Controls",plot,count),sheet,legend,group("Seek",back,scrub,next,speed));
  body.append(group("Layout",board,detail));
  const good=()=>popup.open&&sheet.isConnected&&read(4)===end&&read(181)===max+1;
  // Six by five night streets plus the spur and its interior. A serpentine
  // ordering brings the bridges to the next district close to one another.
  const origin=d=>[300*(d%8<4?d%4:3-d%4),248*Math.floor(d/4)];
  const coords=rooms.slice(0,512).map((_,r)=>{
    const d=districtOf(r),[x,y]=origin(d),j=(r-16)%31;
    if(r<16)return [x+26,y+30];
    return [x+26+(j%6)*49,y+66+Math.floor(j/6)*32];
  });
  const signed=x=>x>0?"+"+x:String(x);
  const v=new Int16Array(512),seen=new Int32Array(512),hits=new Int32Array(512),source=new Int32Array(512);
  const lines=new Map();
  function update(k){
    const [a,b,n]=records[k];v[a]=n;hits[b]++;seen[a]=seen[b]=k;source[a]=k;
    if(a!==b){const key=Math.min(a,b)*512+Math.max(a,b);lines.set(key,(lines.get(key)||0)+1)}
  }
  function draw(){
    ctx.fillStyle="#10120f";ctx.fillRect(0,0,1200,992);
    for(let d=0;d<16;d++){
      const [x,y]=origin(d);
      ctx.fillStyle=(d+Math.floor(d/4))%2?"#1a1c18":"#181a16";
      ctx.fillRect(x+3,y+3,294,242);
      ctx.fillStyle=muted;ctx.font="22px Mono,monospace";ctx.fillText(districts[d].toUpperCase(),x+52,y+37,236);
    }
    const route=(a,b,color,w)=>{
      const [x,y]=coords[a],[u,z]=coords[b];ctx.strokeStyle=color;ctx.lineWidth=w;
      ctx.beginPath();ctx.moveTo(x,y);
      if(districtOf(a)!==districtOf(b))ctx.bezierCurveTo(x,y-52,u,z-52,u,z);
      else ctx.lineTo(u,z);
      ctx.stroke();
    };
    ctx.lineCap="round";
    for(const [k,n] of lines)route(k>>9,k&511,"#827d6b",Math.min(10,2+Math.sqrt(n)));
    const [a,b]=records[at];
    if(a!==b)route(a,b,ivory,5);
    function disk(x,y,r,fill){ctx.fillStyle=fill;ctx.beginPath();ctx.arc(x,y,r,0,2*Math.PI);ctx.fill()}
    for(let n=0;n<512;n++){
      const [x,y]=coords[n];
      if(seen[n]===-1){disk(x,y,2.2,"#393b33");continue}
      const size=6+Math.min(7,Math.sqrt(hits[n]));
      const colour=plot.value==="visits"?hits[n]>3?ochre:muted:v[n]>0?ochre:v[n]<0?slate:muted;
      if(b===n)disk(x,y,size+6,ivory);
      disk(x,y,size+3,"#121410");disk(x,y,size,colour);
      if(n===chosen){ctx.strokeStyle=ivory;ctx.lineWidth=2.5;ctx.strokeRect(x-16,y-16,32,32)}
    }
    legend.textContent=plot.value==="value"?"Amber · rewarding     Blue · costly     Grey · neutral":"Amber · four or more stops     Grey · fewer stops";
  }
  function explain(){
    const k=seen[chosen],j=source[chosen];
    const p=api.life_frame(k,0);if(p){paint(p,pixels);g.putImageData(pixels,0,0)}
    api.frame(activeMode);
    glass.setAttribute("aria-label",rooms[records[k][1]].name+" at the end of decision "+(k+1));
    tag.textContent="Step "+(k+1)+"   /   "+stamp(e(k,1));
    value.textContent="Value "+signed(v[chosen]);
    title.textContent=lifeTitle(k);line.textContent=lifeLine(k);
    ink.textContent=j<0?"She has just arrived. There’s no experience to score here yet.":
      "Step "+(j+1)+"  ·  "+rooms[chosen].code+"   "+signed(e(j,65))+" → "+signed(e(j,69))+"\n"+
      "Outcome "+signed(e(j,67))+"   /   Next place "+signed(e(j,66));
    enter.textContent="See step "+(k+1)+" in Footsteps";
  }
  function set(t){
    if(!good())return;
    t=Math.max(0,Math.min(max,t));
    if(t<=at||at<0){seen.fill(-1);source.fill(-1);hits.fill(0);v.fill(0);lines.clear();at=-1}
    while(at<t)update(++at);
    chosen=records[at][1];scrub.value=at;back.disabled=!at;next.disabled=at===max;
    const list=[];
    for(let i=0;i<512;i++)if(seen[i]>=0)list.push(new Option(rooms[i].code+"  ·  "+rooms[i].name+"  ("+hits[i]+")",i));
    place.replaceChildren(...list);place.value=chosen;
    count.textContent=list.length+" rooms  /  "+(at+1)+" steps";
    sheet.setAttribute("aria-label","Her routes through decision "+(at+1)+". She is at "+rooms[chosen].name);
    draw();explain();
  }
  function stop(){clearTimeout(loop);loop=null;speed.textContent="Replay"}
  function go(n){stop();set(n)}
  function toggle(){
    if(loop!==null){stop();return}
    function advance(){
      if(!good())return;
      set(at===max?0:at+Math.max(1,Math.ceil((max+1)/180)));
      if(at===max)stop();else loop=setTimeout(advance,330);
    }
    speed.textContent="Pause";advance();
  }
  function jump(){const k=seen[chosen];stop();popup.addEventListener("close",()=>openFootsteps(k),{once:true});popup.close()}
  function focusRoom(n){stop();chosen=n;place.value=n;draw();explain()}
  sheet.onclick=ev=>{
    const box=sheet.getBoundingClientRect(),x=(ev.clientX-box.left)*1200/box.width,y=(ev.clientY-box.top)*992/box.height;
    let dist=40,n=-1;
    coords.forEach(([u,z],i)=>{if(seen[i]<0)return;const gap=Math.hypot(u-x,z-y);if(gap<dist){dist=gap;n=i}});
    if(n>=0)focusRoom(n);
  };
  plot.onchange=draw;place.onchange=()=>focusRoom(+place.value);scrub.oninput=()=>go(+scrub.value);
  popup.addEventListener("close",stop,{once:true});set(max);popup.scrollTop=0;
}
