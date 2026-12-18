/* Survey routes use only open walking edges. Distances are integer decimetres,
 * heights centimetres and water millimetres throughout the search. */
function watershedPaths(start,goal){
  if(!api||read(230)!==1||![start,goal].every(r=>Number.isInteger(r)&&rooms[r]))return [];
  const n=rooms.length,links=Array(n),water=rooms.map(({id})=>read(241,id));
  function exits(a){
    return links[a]??=adj[a].filter(b=>api.street(a,b,1)===1).map(b=>({
      room:b,dm:api.street(a,b,0),points:api.street(a,b,4)
    }));
  }
  // Dijkstra, using a local binary heap. An older entry for a room may
  // remain in the queue after a better label supersedes it.
  function search(mode,limit=Infinity){
    const best=new Float64Array(n).fill(Infinity),prev=new Int32Array(n).fill(-1);
    const heap=[];
    function offer(i,value){
      if(value>=best[i])return;
      best[i]=value;
      let k=heap.length;
      while(k){
        const p=(k-1)>>1;
        if(heap[p].value<=value)break;
        heap[k]=heap[p];k=p;
      }
      heap[k]={i,value};
    }
    offer(start,mode==="water"?water[start]:0);
    while(heap.length){
      const {i,value}=heap[0],last=heap.pop();
      if(heap.length){
        let k=0;
        while(2*k+1<heap.length){
          let child=2*k+1;
          if(child+1<heap.length&&heap[child+1].value<heap[child].value)child++;
          if(heap[child].value>=last.value)break;
          heap[k]=heap[child];k=child;
        }
        heap[k]=last;
      }
      if(value!==best[i])continue;
      if(i===goal)break;
      for(const e of exits(i)){
        const j=e.room;
        if(water[j]>limit)continue;
        const cost=mode==="water"?Math.max(value,water[j]):value+e[mode];
        if(cost<best[j]){prev[j]=i;offer(j,cost)}
      }
    }
    if(mode==="water")return best[goal];
    if(best[goal]===Infinity)return [];
    const nodes=[];
    for(let i=goal;i!==-1;i=prev[i])nodes.push(i);
    let distance=0,effort=0,climb=0,descent=0,bridges=0,peak=0;
    return nodes.reverse().map((room,i)=>{
      const a=nodes[i-1],edge=k=>i?api.street(a,room,k):0;
      const dm=edge(0),rise=edge(3),points=edge(4),bridge=edge(2)===1;
      distance+=dm;effort+=points;climb+=Math.max(0,rise);descent+=Math.max(0,-rise);
      bridges+=Number(bridge);peak=Math.max(peak,water[room]);
      return {room,dm,rise,bridge,points,direction:edge(6),height:read(235,room),depth:water[room],
        distance,effort,climb,descent,bridges,peak};
    });
  }
  // A deeper room farther on can erase an earlier advantage in depth.
  // First establish the smallest feasible ceiling, then find the shortest
  // route under that ceiling. Include both endpoints in the maximum.
  const shortest=search("dm");
  if(!shortest.length)return [[],[],[]];
  const driest=search("water");
  return [shortest,search("points"),driest===shortest.at(-1).peak?shortest:search("dm",driest)];
}

function openRoute(dest,origin=read(0)){
  if(!api||popup.open||read(230)!==1)return;
  if(!Number.isInteger(origin)||!rooms[origin])origin=read(0);
  // The sample's three routes from Warm Wall to the Lens Workshop
  // take different paths and reach markedly different depths.
  if(!Number.isInteger(dest)||!rooms[dest])dest=origin===0?13:0;
  let turn=read(4),mode=0,paths,steps,index=0;
  const live=()=>popup.open&&layout.isConnected&&turn===read(4)&&read(230)===1;
  const floor=["Street","Dispatch","Pumpworks","Lodgings"];
  const bearings={1:"North",2:"East",4:"South",8:"West",16:"Up",32:"Down"};
  const m=dm=>(dm/10).toFixed(1)+" m",z=cm=>(cm/100).toFixed(2)+" m";
  const code=i=>rooms[i].code;
  const label=i=>code(i)+"  ·  "+placeName(i);
  const named=(el,id,desc)=>{
    el.id="path"+id;if(desc)el.setAttribute("aria-label",desc);return el;
  };
  const box=(key,...items)=>{const el=make("div","ph"+key);el.append(...items);return el};
  const act=(id,t,fn,kind="control")=>named(button(t,fn,kind),id);
  const district=i=>districts[read(231,i)],tier=i=>floor[read(232,i)];
  const matchText=s=>s.toLowerCase().replace(/[^a-z0-9]/g,"");
  const directory=rooms.map(({id})=>({id,text:matchText(label(id)+" "+district(id)+" "+tier(id)+" "+rooms[id].name)}));
  // Both fields search the complete city, including unvisited rooms.
  // A cancelled search restores its endpoint without altering the path.
  function endpoint(key,title,get,choose){
    const input=named(make("input","control"),key,title+" · Search by room, code or district");
    const list=named(make("div","phResults"),key+"Options",title);
    input.type="search";input.autocomplete="off";input.spellcheck=false;
    input.placeholder="Room, code or district";input.setAttribute("role","combobox");
    input.setAttribute("aria-autocomplete","list");input.setAttribute("aria-controls",list.id);
    list.setAttribute("role","listbox");
    let hits=[],pos=-1;
    function close(){
      list.hidden=true;list.replaceChildren();
      input.setAttribute("aria-expanded","false");input.removeAttribute("aria-activedescendant");
      input.dataset.room=get();input.value=label(get());input.title=label(get());input.scrollLeft=0;
    }
    function point(i){
      if(!hits.length)return;
      if(pos>=0)list.children[pos].setAttribute("aria-selected","false");
      pos=Math.max(0,Math.min(i,hits.length-1));
      const item=list.children[pos];
      input.setAttribute("aria-activedescendant",item.id);item.setAttribute("aria-selected","true");
      if(item.offsetTop<list.scrollTop)list.scrollTop=item.offsetTop;
      else if(item.offsetTop+item.offsetHeight>list.scrollTop+list.clientHeight)
        list.scrollTop=item.offsetTop+item.offsetHeight-list.clientHeight;
    }
    function show(){
      if(!live())return;
      const terms=input.value.split(/\s+/).map(matchText).filter(Boolean);
      hits=directory.filter(a=>terms.every(t=>a.text.includes(t))).map(a=>a.id);
      const opts=document.createDocumentFragment();
      for(const i of hits){
        const item=box("Option",make("span","",label(i)),make("small","",district(i)+"  /  "+tier(i)));
        item.setAttribute("role","option");item.dataset.room=i;item.id=list.id+i;
        opts.append(item);
      }
      if(!hits.length)opts.append(box("Option","No matching room"));
      input.removeAttribute("aria-activedescendant");
      input.setAttribute("aria-expanded","true");list.replaceChildren(opts);list.hidden=false;
      pos=-1;list.scrollTop=0;point(terms.length?0:hits.indexOf(get()));
    }
    function accept(i){
      if(!live())return;
      choose(i);input.blur();close();plan();
    }
    input.onfocus=()=>{input.value="";show()};
    input.oninput=show;
    input.onblur=close;
    input.onkeydown=e=>{
      if(e.key==="Escape"){e.preventDefault();e.stopPropagation();input.blur()}
      if(e.key==="Enter"&&pos>=0){e.preventDefault();accept(hits[pos])}
      if(e.key==="ArrowDown"||e.key==="ArrowUp"){
        e.preventDefault();point(pos+(e.key==="ArrowUp"?-1:1));
      }
    };
    list.onmousedown=e=>e.preventDefault();
    list.onclick=e=>{
      const opt=e.target.closest("[data-room]");
      if(opt)accept(+opt.dataset.room);
    };
    const caption=make("label","",title);caption.htmlFor=input.id;
    close();return {el:box("Endpoint",caption,input,list),close};
  }
  const from=endpoint("From","From",()=>origin,i=>origin=i);
  const to=endpoint("To","To",()=>dest,i=>dest=i);
  const swap=act("Swap","Swap",()=>{if(live()){[origin,dest]=[dest,origin];plan()}},"quiet");
  const endpoints=box("Endpoints",from.el,swap,to.el);
  const choices=["Shortest","Least effort","Least water"].map((s,i)=>
    act(["Distance","Effort","Water"][i],s,()=>{if(live()){mode=i;display()}}));
  const totals=named(box("Totals"),"Totals");totals.setAttribute("aria-live","polite");
  const graph=named(make("canvas"),"Profile","Elevation and water depth by distance. Use Left and Right to select rooms.");
  graph.tabIndex=0;graph.setAttribute("role","slider");graph.setAttribute("aria-valuemin","0");
  const plot=box("Plot",graph);
  const slip=named(box("Slip"),"Slip");slip.setAttribute("aria-live","polite");
  const find=act("City","Show on map",()=>jump(openCity));
  const inspect=act("Place","Look inside",()=>jump(openPlace));
  const hint=named(box("Hint"),"Hint");
  const list=named(box("List"),"Steps","Passages in order");
  const count=make("span"),date=make("span");
  const here=act("Here","Start here",()=>{if(live()){origin=read(0);plan()}},"quiet");
  const next=act("Walk","Walk one passage",walk,"primary");
  const status=named(box("Status"),"Status");status.setAttribute("role","status");
  const goBar=box("Go",next,here);
  const layout=box("Layout",endpoints,
    box("Board",box("Modes",...choices),totals,plot,slip,box("Pair",find,inspect),hint),
    box("Itinerary",box("Title",count,date),goBar,status,list));
  function jump(fn){
    if(!live()||!steps.length)return;
    const r=steps[index].room;
    popup.addEventListener("close",()=>fn(r),{once:true});popup.close();
  }
  function walkable(){
    return live()&&origin===read(0)&&tab!=="past"&&turn===read(5)&&steps.length>1&&
      api.street(origin,steps[1].room,1)===1&&yes(walking(steps[1].room));
  }
  function walk(){
    if(!walkable())return;
    const target=steps[1].room;
    go(walking(target));
    if(read(230)!==1||read(0)!==target||read(4)!==turn+1){popup.close();return}
    turn=read(4);origin=target;plan();
  }
  function plan(){
    from.close();to.close();
    paths=watershedPaths(origin,dest);display();
  }
  function display(){
    steps=paths[mode];index=0;
    const end=steps.at(-1),num=steps.length-1;
    choices.forEach((a,i)=>a.setAttribute("aria-pressed",String(i===mode)));
    for(const e of [plot,totals,slip,find.parentNode])e.hidden=!end;
    list.replaceChildren();date.textContent=stamp(read(3));
    here.hidden=origin===read(0);
    next.hidden=!here.hidden;next.disabled=!walkable();
    if(!end){
      count.textContent="No route";next.textContent="No passage";
      status.textContent="No open walk connects these two rooms.";
      hint.textContent="Try another address.";return;
    }
    const metric=(name,value)=>box("Figure",make("small","",name),make("strong","",value));
    totals.replaceChildren(metric("Distance",m(end.distance)),metric("Effort",end.effort+" pts"),
      metric("Peak depth",end.peak+" mm"),metric("Climb",z(end.climb)),metric("Descent",z(end.descent)),
      metric("Bridges",String(end.bridges)));
    count.textContent=num+(num===1?" passage":" passages")+"  ·  "+(num?duration(7*num):"0m");
    next.textContent=num?"Walk to "+code(steps[1].room):"At destination";
    status.textContent=(turn!==read(5)||tab==="past")?"History is read-only. Return to the live room to walk.":
      !here.hidden?"Preview from "+code(origin)+". Choose Start here to leave from "+code(read(0))+".":
      !num?"You’re here. Choose another destination.":
      next.disabled?"Walking is unavailable this turn.":"One passage takes 7 minutes. The route updates after each step.";
    hint.textContent=["Shortest walk in three dimensions.",
      "Effort includes slope, ladders and wet ground.",
      "Shortest walk with the lowest possible peak depth, including both ends."][mode]+
      " Water is measured at the selected turn. A diamond marks a bridge, the only walking link between two parts of the city.";
    steps.forEach((s,i)=>{
      const item=button("",()=>pick(i,false),"phStep");
      item.dataset.room=s.room;
      const info=i?(bearings[s.direction]||"Walk")+"  ·  "+m(s.dm)+"  ·  "+
        (s.rise>0?"+":"")+z(s.rise)+"  ·  "+s.points+" pts":"Start  ·  "+district(s.room);
      const route=box("Leg",make("small","",code(s.room)),s.bridge?make("span","","Bridge"):"");
      item.append(make("span","phNo",pad(i)),box("Stop",route,make("strong","",placeName(s.room)),make("small","",info)));
      list.append(item);
    });
    graph.setAttribute("aria-valuemax",num);
    list.scrollTop=0;pick(0,false);
  }
  function pick(i,reveal){
    if(!live()||i<0||i>=steps.length)return;
    list.children[index].removeAttribute("aria-current");
    const s=steps[index=i],item=list.children[i];
    item.setAttribute("aria-current","step");
    if(reveal&&(item.offsetTop<list.scrollTop||item.offsetTop+item.offsetHeight>list.scrollTop+list.clientHeight))
      list.scrollTop=item.offsetTop-(list.clientHeight-item.offsetHeight)/2;
    const details=district(s.room)+"  /  "+tier(s.room);
    const numbers=m(s.distance)+" along route  ·  "+z(s.height)+" elevation  ·  "+s.depth+" mm water";
    slip.replaceChildren(box("Stamp",make("span","",details),make("span","",code(s.room))),
      make("strong","",placeName(s.room)),box("Values",numbers));
    graph.setAttribute("aria-valuenow",i);
    graph.setAttribute("aria-valuetext",pad(i)+" · "+label(s.room)+" · "+numbers);
    draw();
  }
  // Distance along the walk drives both plots. The lower strip is a
  // separate scale for water samples so even shallow puddles are legible.
  let xs=[];
  function draw(){
    if(!live()||!steps.length||!graph.clientWidth)return;
    const w=graph.clientWidth,h=graph.clientHeight,k=Math.max(2,devicePixelRatio);
    graph.width=Math.round(w*k);graph.height=Math.round(h*k);
    const g=graph.getContext("2d");g.scale(graph.width/w,graph.height/h);
    const copper="#ffac70",ivory="#fff1cb",foam="#81e2dd",ink="#0d1b1d",mist="#bac9b8";
    const left=49,right=w-22,width=right-left,top=36,base=h-100,wet=h-66,bottom=h-26;
    const total=steps.at(-1),heights=steps.map(p=>p.height/100);
    const low=Math.min(...heights),high=Math.max(...heights);
    const pitch=Math.max(.1,(high-low)/4),unit=10**Math.floor(Math.log10(pitch));
    const gap=[1,2,5,10].find(n=>n*unit>=pitch)*unit;
    const lo=Math.floor(low/gap),hi=Math.ceil(high/gap);
    const min=hi-lo<2?lo-1:lo,max=hi-lo<2?hi+1:hi;
    const Y=t=>base-(base-top)*(t-min)/(max-min);
    const ys=heights.map(a=>Y(a/gap));
    const mm=total.peak||1,depth=steps.map(p=>bottom-(bottom-wet)*p.depth/mm);
    xs=steps.map(p=>total.distance?left+width*p.distance/total.distance:left+width/2);
    const line=(x,y,a,b,color,size=1)=>{
      g.beginPath();g.moveTo(x,y);g.lineTo(a,b);g.strokeStyle=color;g.lineWidth=size;g.stroke();
    };
    const dot=(x,y,r,c)=>{g.fillStyle=c;g.beginPath();g.arc(x,y,r,0,Math.PI*2);g.fill()};
    const text=(s,x,y,c,align="left")=>{
      g.fillStyle=c;g.textAlign=align;g.fillText(s,x,y);
    };
    const ground=g.createLinearGradient(0,0,0,h);
    ground.addColorStop(0,"#192d2d");ground.addColorStop(1,"#0b1517");
    g.fillStyle=ground;g.fillRect(0,0,w,h);
    g.font=(w<390?11:12)+"px Mono,monospace";g.textBaseline="middle";
    text("ELEVATION  /  m",12,16,copper);
    text("WATER  /  mm",12,wet-16,foam);
    text("Select a room",w-12,wet-16,mist,"right");
    for(let j=min;j<=max;j++){
      const y=Y(j);
      line(left-5,y,right+5,y,j?"#b8ccbc49":"#d2eacaa3");
      text((j*gap).toFixed(gap<1?1:0),left-9,y,mist,"right");
      if(j>min)line(left,Y(j-.5),right,Y(j-.5),"#93b0a018");
    }
    const divs=Math.max(4,Math.floor(width/36));
    for(let n=0;n<=divs;n++){
      const x=left+n*width/divs;line(x,top,x,base,"#b4c8a825");
      line(x,wet,x,bottom,"#b4c8a825");line(x,bottom,x,bottom+4,mist);
    }
    line(left,wet,right,wet,"#7cd5ca40");line(left,bottom,right,bottom,"#98c6c3a0");
    text("0",left-9,bottom,mist,"right");if(total.peak)text(mm,left-9,wet,foam,"right");
    if(total.distance){
      text("0 m",left,bottom+14,mist,"center");text(m(total.distance),w-10,bottom+14,mist,"right");
      if(width>230)text("Distance walked",w/2,bottom+14,mist,"center");
    }else text("0 m",xs[0],bottom+14,mist,"center");
    if(steps.length>1){
      g.save();g.beginPath();g.moveTo(left,base);
      xs.forEach((x,i)=>g.lineTo(x,ys[i]));g.lineTo(right,base);g.closePath();g.clip();
      const slope=g.createLinearGradient(0,top,0,base);
      slope.addColorStop(0,"#fba55c80");slope.addColorStop(1,"#cd673a15");
      g.fillStyle=slope;g.fillRect(left,top,width,base-top);
      for(let x=left;x<right+base-top;x+=7)line(x,top,x+top-base,base,"#ffbd8338",.85);
      for(let y=base-5;y>top;y-=6)line(left,y,right,y,"#10171336");
      g.restore();
    }
    for(let i=1;i<xs.length;i++){
      const a=xs[i-1],x=xs[i],y=ys[i-1],b=ys[i];
      line(a,y,x,b,ink,5);line(a,y,x,b,copper,2.5);
      if(steps[i].bridge){
        const cx=(a+x)/2,cy=(y+b)/2;
        g.save();g.translate(cx,cy);g.rotate(Math.PI/4);
        g.fillStyle=ink;g.fillRect(-3,-3,6,6);g.strokeStyle=ivory;g.lineWidth=1.3;
        g.strokeRect(-3,-3,6,6);g.restore();
      }
    }
    for(let i=0;i<xs.length;i++){
      const x=xs[i],y=ys[i],d=depth[i];
      dot(x,y,3.4,ink);dot(x,y,2,copper);
      if(steps[i].depth){
        line(x,bottom,x,d,"#41b4b3",3);dot(x,d,2.4,foam);
      }else dot(x,bottom,1.5,"#a7d9d5");
    }
    const x=xs[index],y=ys[index];
    g.setLineDash([2,3]);line(x,top-7,x,base+3,ivory);line(x,wet-4,x,bottom+3,ivory);g.setLineDash([]);
    dot(x,y,10,"#ffa15a44");dot(x,y,6,ivory);dot(x,y,4,ink);dot(x,y,2,copper);
    dot(x,depth[index],4,ink);dot(x,depth[index],2.8,foam);
    const tag=pad(index)+" · "+code(steps[index].room);
    text(tag,w-11,16,ivory,"right");
  }
  function trace(e){
    if(!live()||!xs.length)return;
    const p=e.clientX-graph.getBoundingClientRect().left;
    let i=0;
    while(i+1<xs.length&&p>(xs[i]+xs[i+1])/2)i++;
    if(i!==index)pick(i,true);
  }
  graph.onpointerdown=e=>{
    if(!e.isPrimary||e.button!==0)return;
    graph.setPointerCapture(e.pointerId);trace(e);
  };
  graph.onpointermove=e=>{if(graph.hasPointerCapture(e.pointerId))trace(e)};
  graph.onkeydown=e=>{
    const i={ArrowLeft:index-1,ArrowRight:index+1,ArrowUp:index+1,ArrowDown:index-1,
      Home:0,End:steps.length-1}[e.key];
    if(!Number.isInteger(i))return;
    e.preventDefault();pick(i,true);
  };
  modal("Walking routes");popup.className="pathfinder";body.append(layout);
  plan();popup.scrollTop=0;
  const size=new ResizeObserver(draw);size.observe(graph);
  popup.addEventListener("close",()=>size.disconnect(),{once:true});
}
