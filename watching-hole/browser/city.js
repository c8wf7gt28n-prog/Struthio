/* Survey of the four floors. All coordinates, gradients, walks and water
 * samples come from the tape's current position. Only the relief between
 * the samples is interpolated. Distances on the plates are plan distances. */
function openCity(r=read(0)){
  if(!api||popup.open||read(230)!==1)return;
  if(!Number.isInteger(r)||!rooms[r])r=read(0);
  const turn=read(4),date=stamp(read(3)),intact=()=>popup.open&&layout.isConnected&&read(230)===1&&turn===read(4);
  const tierNames=["Street","Dispatch","Pumpworks","Lodgings"];
  const layers=["Water now","Water in 1 h","Water in 3 h","Stops","Elevation","Drainage"];
  const nodes=rooms.map(({id:i,code})=>({
    i,code,d:read(231,i),t:read(232,i),x:read(233,i),y:read(234,i),z:read(235,i)/100,
    down:read(236,i),catchment:read(238,i),mm:[read(241,i),read(250,i),read(260,i)],
    visits:read(252,i),shaft:!!(read(253,i)&48)
  }));
  const inlets=nodes.map(()=>[]);
  for(const a of nodes)if(a.down>=0)inlets[a.down].push(a.i);
  const floors=tierNames.map((title,t)=>{
    const points=nodes.filter(a=>a.t===t),walks=[];
    for(const a of points)for(const i of adj[a.i]){
      const b=nodes[i];
      if(b.t===t&&i>a.i)walks.push({a,b,open:api.street(a.i,i,1)===1});
    }
    const lo=Math.min(...points.map(a=>a.z)),hi=Math.max(...points.map(a=>a.z));
    return {title,t,points,walks,lo,hi,shafts:points.filter(a=>a.shaft).sort((a,b)=>a.d-b.d)};
  });
  // A long concourse can pass directly under an unrelated hub. Choose
  // the shallowest bowed symbol that clears other room dots. The endpoints
  // and all distance readings remain the surveyed ones in both directions.
  const bows=new Map();
  for(const {a,b} of floors[0].walks){
    if(a.d===b.d)continue;
    const dx=b.x-a.x,dy=b.y-a.y,length=Math.hypot(dx,dy);
    let best=Infinity,curve;
    for(let i=0;i<33;i++){
      const bend=Math.ceil(i/2)*(i%2?-2:2);
      if(Math.abs(bend)>=best)break;
      const cx=-dy/length*bend,cy=dx/length*bend;
      let cost=Math.abs(bend);
      for(const p of floors[0].points){
        if(p===a||p===b)continue;
        const t=((p.x-a.x)*dx+(p.y-a.y)*dy)/(length*length);
        if(t<=0||t>=1)continue;
        const q=4*t*(1-t),x=a.x+dx*t+cx*q,y=a.y+dy*t+cy*q;
        const clearance=Math.max(0,5-Math.hypot(x-p.x,y-p.y));
        cost+=clearance*clearance*8;
      }
      if(cost<best){best=cost;curve={x:(a.x+b.x)/2+cx*2,y:(a.y+b.y)/2+cy*2}}
    }
    bows.set(a.i*2048+b.i,curve);bows.set(b.i*2048+a.i,curve);
  }
  const maxMM=Math.max(1,...nodes.map(a=>Math.max(...a.mm)));
  const maxStops=Math.max(1,...nodes.map(a=>a.visits));
  const paper="#f6e9c8",honey="#fac17b",rust="#ff824d",foam="#8de7dd",pitch="#091315",fog="#aec4bc";
  const rad=Math.PI*2,clamp=(a,l,h)=>Math.max(l,Math.min(h,a));
  function seed(n){return ()=>{n=(Math.imul(1664525,n)+1013904223)>>>0;return n/4294967296}}
  function canvas(w,h=w){const c=make("canvas");c.width=w;c.height=h;return c}
  function rect(g,x,y,w,h,c){g.fillStyle=c;g.fillRect(x,y,w,h)}
  function ring(g,x,y,r,c,w=0){
    g.beginPath();g.arc(x,y,r,0,rad);
    if(w){g.lineWidth=w;g.strokeStyle=c;g.stroke()}else{g.fillStyle=c;g.fill()}
  }
  function line(g,x,y,X,Y,c,w=1){
    g.strokeStyle=c;g.lineWidth=w;g.beginPath();g.moveTo(x,y);g.lineTo(X,Y);g.stroke();
  }
  function label(g,x,y,text,size,color=paper,font="Mono",align="left",limit=5000,halo=0){
    g.textAlign=align;g.textBaseline="middle";g.font=size+"px "+font+",sans-serif";
    if(halo){g.lineWidth=halo;g.strokeStyle=pitch;g.strokeText(text,x,y,limit)}
    g.fillStyle=color;g.fillText(text,x,y,limit);
  }
  // Round the interval up to a useful etched division, in metres.
  const divisions=[.01,.02,.05,.1,.2,.25,.5,1,2,5,10,20,50,100];
  const interval=f=>divisions.find(n=>n>=(f.hi-f.lo)/28)||100;
  // Inverse-cube distance weighting samples at 2.5 m. Shading uses local
  // relief, with a fixed north-west light across every district.
  const N=200,delta=2.5,origin=-60;
  function engraved(f){
    const span=N*delta,Z=new Float32Array((N+1)**2),step=interval(f);
    const rand=seed(341299+f.t),c=canvas(span*4),g=c.getContext("2d");
    for(let j=0,k=0;j<=N;j++)for(let i=0;i<=N;i++,k++){
      const x=origin+i*delta,y=origin+j*delta;
      let total=0,z=0;
      for(const a of f.points){
        const r2=(a.x-x)**2+(a.y-y)**2;
        if(!r2){z=a.z;total=1;break}
        const weight=1/(r2*Math.sqrt(r2));z+=a.z*weight;total+=weight;
      }
      Z[k]=z/total;
    }
    // A continuous wash under the ruled lines. Sparse engraved hachures
    // follow the direction of fall instead of a screen-space texture.
    const wash=canvas(N),w=wash.getContext("2d"),pix=w.createImageData(N,N),strokes=new Path2D();
    const contours=[new Path2D(),new Path2D()];
    // Keep the same illumination across sheets. Each storey is printed
    // in its own wash, including dry rooms with no water tint.
    const [red,green,blue]=[[36,38,22],[52,35,11],[19,35,49],[52,22,14]][f.t];
    for(let j=0;j<N;j++)for(let i=0;i<N;i++){
      const k=i+(N+1)*j,x=i*delta,y=j*delta;
      const a=Z[k],b=Z[k+1],c=Z[k+N+2],d=Z[k+N+1];
      const dx=b+c-a-d,dy=d+c-a-b,m=Math.hypot(dx,dy);
      const h=((a+b+c+d)*.25-f.lo)/Math.max(.01,f.hi-f.lo);
      const light=clamp((dx+dy)/step,-2,2)*6+rand()*3;
      const p=4*(i+j*N);
      pix.data[p]=11+red*h+light;pix.data[p+1]=26+green*h+light;pix.data[p+2]=31+blue*h+light;pix.data[p+3]=255;
      if(m>.4*step){
        const len=Math.min(1.8,m/step);
        for(let z=0;z<3;z++){
          const X=x+rand()*delta,Y=y+rand()*delta;
          strokes.moveTo(X,Y);strokes.lineTo(X+dx/m*len,Y+dy/m*len);
        }
      }
      const lo=Math.min(a,b,c,d),hi=Math.max(a,b,c,d);
      for(let index=Math.floor(lo/step)+1;index*step<=hi;index++){
        const level=index*step,path=contours[index%5===0?1:0];
        // March the cell clockwise, resolving saddle cells with the centre.
        const cuts=[];
        if((a<level)!==(b<level))cuts.push([x+delta*(level-a)/(b-a),y]);
        if((b<level)!==(c<level))cuts.push([x+delta,y+delta*(level-b)/(c-b)]);
        if((c<level)!==(d<level))cuts.push([x+delta*(level-d)/(c-d),y+delta]);
        if((d<level)!==(a<level))cuts.push([x,y+delta*(level-a)/(d-a)]);
        if(cuts.length===4&&((a+b+c+d)/4<level)!==(a<level))cuts.push(cuts.shift());
        for(let l=0;l+1<cuts.length;l+=2){path.moveTo(...cuts[l]);path.lineTo(...cuts[l+1])}
      }
    }
    w.putImageData(pix,0,0);g.scale(4,4);g.drawImage(wash,0,0,span,span);
    for(const [path,col,width] of [[strokes,"#050f13a3",.26],[contours[0],"#d5d3a266",.26],[contours[1],"#e2cf9e88",.45]]){
      g.strokeStyle=col;g.lineWidth=width;g.stroke(path);
    }
    for(let i=0;i<75000;i++)rect(g,rand()*span,rand()*span,.25+rand()*.55,.25,rand()<.5?"#f2dfb232":"#000a103d");
    return c;
  }
  function compass(g,x,y,r){
    g.save();g.translate(x,y);
    for(const [a,c] of [[.8,honey],[.74,"#c3925d"],[.37,"#c3925d"]])ring(g,0,0,r*a,c,r*.012);
    for(let i=0;i<48;i++){
      line(g,0,-r*.8,0,-r*(i%3?.84:.89),honey,r*.013);g.rotate(rad/48);
    }
    for(let i=0;i<8;i++){
      const h=r*(i%2?.61:1);
      for(const s of [-1,1]){
        g.beginPath();g.moveTo(0,-h);g.lineTo(r*.125*s,-r*.125);g.lineTo(0,0);
        g.closePath();g.fillStyle=s>0?pitch:(i===0?rust:paper);g.fill();g.strokeStyle=honey;g.lineWidth=.013*r;g.stroke();
      }
      g.rotate(rad/8);
    }
    ring(g,0,0,.1*r,pitch);ring(g,0,0,.065*r,honey);
    label(g,0,-1.17*r,"N",r*.34,paper,"Mono","center");g.restore();
  }
  const home={x:190,y:180,z:1};
  let focus=nodes[r],layer=0,relief=true,view={...home},pending=0,plate=null;
  // Flow is a forest, independent of the walking graph. Use the real
  // receivers all the way through the shafts, so one print can trace the
  // selected room's contributors and outlet on different floors.
  const basin=new Int8Array(nodes.length),feed="#79c8ff";
  function watershed(){
    basin.fill(0);
    const queue=[focus.i];
    for(let j=0;j<queue.length;j++){
      for(const i of inlets[queue[j]])if(!basin[i]){basin[i]=-1;queue.push(i)}
    }
    for(let a=focus;a&&!basin[a.i];a=nodes[a.down])basin[a.i]=1;
  }
  const stream=a=>basin[a.i]<0?feed:basin[a.i]>0?honey:"#82aaa5";
  function paint(g,side,f,eye,print=false){
    const scale=side*eye.z/420,dx=side/2-eye.x*scale,dy=side/2-eye.y*scale;
    const X=a=>a.x*scale+dx,Y=a=>a.y*scale+dy;
    const u=side/900,z=eye.z,unit=u*Math.sqrt(z),room=clamp(1.96*scale,1.9*u,11*u);
    const selected=focus.t===f.t;
    g.save();g.beginPath();g.rect(0,0,side,side);g.clip();g.lineJoin="round";
    rect(g,0,0,side,side,"#122325");
    if(relief){
      if(!plate||plate.t!==f.t)plate={t:f.t,image:engraved(f)};
      g.drawImage(plate.image,dx+origin*scale,dy+origin*scale,N*delta*scale,N*delta*scale);
    }
    // Grid ticks are intersections, never additional rooms or exits.
    for(let i=-50;i<=430;i+=25){
      const major=i%100===0,c=major?"#e0c69637":"#d3d9b515",w=major?.8*u:.5*u;
      line(g,dx+i*scale,0,dx+i*scale,side,c,w);line(g,0,dy+i*scale,side,dy+i*scale,c,w);
      if(major)for(let j=0;j<410;j+=100){
        const x=dx+i*scale,y=dy+j*scale,k=5*unit;
        line(g,x-k,y,x+k,y,"#e3c17d99",u);line(g,x,y-k,x,y+k,"#e3c17d99",u);
      }
    }
    // The old trunk connections can span several districts. Knock a narrow
    // gap under each express link, then redraw the local walks over them.
    const drawRoad=(a,b,col,width,dash=[])=>{
      const bend=bows.get(a.i*2048+b.i);
      g.setLineDash(dash);
      g.beginPath();g.moveTo(X(a),Y(a));
      if(bend)g.quadraticCurveTo(X(bend),Y(bend),X(b),Y(b));
      else g.lineTo(X(b),Y(b));
      g.strokeStyle=col;g.lineWidth=width;g.stroke();g.setLineDash([]);
    };
    const local=[],trunk=[];
    for(const e of f.walks)(e.a.d===e.b.d?local:trunk).push(e);
    for(const set of [trunk,local]){
      for(const {a,b} of set)drawRoad(a,b,"#081114de",5.1*unit);
      for(const {a,b,open} of set)drawRoad(a,b,open?(set===trunk?"#e2a770":"#efddac"):"#ed9579",1.95*unit,open?[]:[3.6*unit,3.2*unit]);
    }
    if(layer===5){
      for(const a of f.points){
        const b=nodes[a.down];
        if(!b||b.t!==a.t)continue;
        const color=stream(a);
        drawRoad(a,b,color,unit*((basin[a.i]?2.8:1.6)+Math.log2(a.catchment)*.45));
        g.save();g.translate(X(a)*.45+X(b)*.55,Y(a)*.45+Y(b)*.55);
        g.rotate(Math.atan2(b.y-a.y,b.x-a.x));g.scale(unit,unit);
        g.beginPath();g.moveTo(4,0);g.lineTo(-3,-3.6);g.lineTo(-3,3.6);g.closePath();g.fillStyle=color;g.fill();g.restore();
      }
    }
    if(selected&&layer!==5)for(const i of adj[focus.i]){
      const b=nodes[i];
      if(b.t===f.t&&api.street(focus.i,i,1)===1)drawRoad(focus,b,rust,3*unit);
    }
    for(const a of f.points){
      const x=X(a),y=Y(a);
      if(x<-80||y<-80||x>side+80||y>side+80)continue;
      let v=0,color=paper;
      if(layer<=2){
        v=Math.sqrt(a.mm[layer]/maxMM);
        color=v?("hsl("+(197-27*v)+" "+(51+27*v)+"% "+(48+30*v)+"%)"):paper;
      }else if(layer===3&&a.visits){v=Math.log1p(a.visits)/Math.log1p(maxStops);color=rust}
      else if(layer===4){v=(a.z-f.lo)/Math.max(.01,f.hi-f.lo);color="hsl("+(185-160*v)+" 58% "+(48+28*v)+"%)"}
      else if(layer===5){v=Math.log2(a.catchment)/11;color=a.down<0?rust:stream(a)}
      const radius=room*(.79+v*.69);
      if(v>.05){g.globalAlpha=.16;ring(g,x,y,radius+3.4*unit,color);g.globalAlpha=1}
      ring(g,x,y,radius+1.35*unit,pitch);ring(g,x,y,radius,color);
      if(a.shaft){
        const sz=Math.max(6*unit,radius+1.6*unit);
        g.save();g.translate(x,y);g.rotate(Math.PI/4);
        g.lineWidth=1.9*unit;g.strokeStyle=honey;g.strokeRect(-sz,-sz,2*sz,2*sz);g.restore();
      }
      if(a.i<16)ring(g,x,y,radius+2.4*unit,honey,1.3*unit);
      if(z>=3.5){
        const field=layer<=2?a.mm[layer]+" mm":layer===3?plural(a.visits,"stop"):layer===4?a.z.toFixed(2)+" m":a.catchment+" fed";
        const s=clamp(3.2*z,16,23)*u;
        const offset=a===focus?room*1.7+6*unit:radius+2*unit;
        label(g,x,y+offset+s*.6,z>=6?placeName(a.i):a.code,s,paper,"Sans","center",scale*9,4*u);
        if(z>=6)label(g,x,y+offset+s*1.8,field,s*.82,fog,"Mono","center",scale*9,3*u);
      }
    }
    for(const a of nodes.slice(0,16)){
      const x=X(a)+(f.t?45:32)*scale,y=Y(a)-(f.t?7:12)*scale;
      if(x<-100*scale||x>side+100*scale||y<0||y>side)continue;
      const size=clamp(17*Math.sqrt(z),17,30)*u;
      label(g,x,y,districts[a.d].toUpperCase(),size,paper,"Poster","center",84*scale,5*u);
    }
    if(f.t&&z<3.5){
      // A surveyed level at each shaft makes even a completely dry floor
      // identifiable and comparable with the aligned section on the print.
      for(const a of f.shafts){
        const x=X(a)+35*scale,y=Y(a)+45*scale;
        const s=clamp(13*Math.sqrt(z),13,24)*u;
        label(g,x,y,"◇ "+a.z.toFixed(2)+" m",s,honey,"Mono","center",70*scale,3*u);
      }
    }
    if(selected){
      const x=X(focus),y=Y(focus),rr=Math.max(room*1.7+4*unit,12*u);
      ring(g,x,y,rr,pitch,5*u);ring(g,x,y,rr,rust,3*u);
      for(const [i,j] of [[1,0],[0,1],[-1,0],[0,-1]])if(j!==1||z<3.5)line(g,x+i*rr,y+j*rr,x+i*(rr+6*u),y+j*(rr+6*u),rust,2.5*u);
    }
    if(!print&&z<2)compass(g,side-40*u,48*u,25*u);
    const metres=z<2?50:z<4?25:z<8?10:5,x=27*u,y=side-27*u,m=metres*scale;
    rect(g,x-9*u,y-17*u,m+92*u,34*u,"#0c1516e5");
    for(let j=0;j<4;j++)rect(g,x+j*m/4,y-3*u,m/4,6*u,j%2?"#84694c":paper);
    label(g,x+m+9*u,y,metres+" m",16*u,paper);
    if(relief)label(g,side-24*u,y,interval(f)+" m contours",15*u,fog,"Mono","right",210*u,4*u);
    g.restore();
  }
  const tag=(el,id,aria)=>{el.id="city"+id;if(aria)el.setAttribute("aria-label",aria);return el};
  const block=(cls,...els)=>{const el=make("div","ct"+cls);el.append(...els);return el};
  const act=(id,t,fn,cls="control")=>tag(button(t,fn,cls),id);
  const add=(el,title,n)=>{const opt=make("option","",title);opt.value=n;el.append(opt)};
  const menu=(id,aria,values,fn)=>{
    const el=tag(make("select","control"),id,aria);
    values.forEach((t,n)=>add(el,t,n));el.onchange=()=>fn(+el.value);return el;
  };
  const glass=tag(canvas(1300),"Canvas","Floor plan. Select with the arrow keys. Zoom with plus and minus. Home fits the city.");
  glass.tabIndex=0;
  const hint=block("Overlay");hint.hidden=true;
  const district=menu("District","District",districts,d=>pick(floors[focus.t].points.find(a=>a.d===d),true));
  const tier=menu("Tier","Floor",tierNames,t=>{
    const dist=a=>(a.x-focus.x)**2+(a.y-focus.y)**2;
    pick(floors[t].points.filter(a=>a.d===focus.d).reduce((a,b)=>dist(a)<dist(b)?a:b),view.z>1);
  });
  const address=menu("Room","Address on this floor",[],i=>pick(nodes[i],true));
  const field=menu("Field","Map layer",layers,i=>{layer=i;refresh()});
  const contours=act("Contour","Contours",()=>{relief=!relief;refresh()},"quiet");
  const minus=act("Out","−",()=>zoom(view.z/1.65)),plus=act("In","+",()=>zoom(view.z*1.65));
  minus.setAttribute("aria-label","Zoom out");plus.setAttribute("aria-label","Zoom in");
  const fit=act("Fit","Full floor",()=>{view={...home};redraw()});
  const near=act("Near","Locate",()=>pick(focus,true));
  const file=block("File"),legend=block("Legend"),paths=block("ExitBox"),count=make("span");
  const caption=block("Cap",make("span","","Passages"),count);
  const save=act("Save","Save four-floor print",download);
  const board=block("Board",block("Row",district,tier),block("Frame",glass,hint),block("Row",minus,plus,fit,near));
  const sidePanel=block("Side",block("Row",field,contours),legend,address,file,
    block("Row",act("Place","Look inside",()=>jump(openPlace),"primary"),act("Route","Plan route",()=>jump(openRoute))),
    caption,paths,save,block("Help","Tap a room or follow a passage to inspect it. Drag to pan. Pinch or scroll to zoom. Long links bend for clarity. Contours estimate the slope between rooms."));
  const layout=block("Layout",board,sidePanel);
  file.setAttribute("aria-live","polite");file.setAttribute("aria-atomic","true");
  function jump(fn){
    if(!intact())return;
    popup.addEventListener("close",()=>fn(focus.i),{once:true});popup.close();
  }
  function pick(a,locate){
    focus=a;
    if(locate){
      const hub=nodes[a.d];
      view=view.z>4.05?{x:a.x,y:a.y,z:view.z}:{x:hub.x+(a.t?45:30),y:hub.y+(a.t?24:29),z:4};
    }
    refresh();
  }
  function key(){
    return layer<=2?[[paper,"Dry"],["#37afd0","Water"],[foam,"Peak "+maxMM+" mm"]]:
      layer===3?[[paper,"No stops"],[rust,"Stops, up to "+maxStops]]:
      layer===4?[["#49bfbf","Low floor"],["#e9bd91","High floor"]]:
      [[feed,"Feeds this room"],[honey,"Drains away"],[rust,"Outlet"]];
  }
  function refresh(){
    const a=focus,i=a.i,f=floors[a.t];
    tier.value=a.t;district.value=a.d;
    address.replaceChildren();
    for(const b of f.points)if(b.d===a.d)add(address,b.code+"   ·   "+placeName(b.i),b.i);
    address.value=i;
    contours.setAttribute("aria-pressed",relief);
    if(layer===5)watershed();
    legend.replaceChildren();
    for(const [color,title,cls] of [...key(),[null,"Shaft","ctLift"],[null,"Shut","ctClosed"]]){
      const mark=make("i",cls),item=make("span");
      if(color)mark.style.background=color;item.append(mark,title);legend.append(item);
    }
    const measure=(k,v)=>{const el=make("span");el.append(make("small","",k),v);return el};
    const data=block("Numbers",...a.mm.map((n,j)=>measure(["Now","+ 1 hour","+ 3 hours"][j],n+" mm")));
    const rule=block("Rule",make("span","",districts[a.d]+"  /  "+f.title),make("span","",a.code));
    file.replaceChildren(rule,make("strong","",placeName(i)),
      block("Words",a.x+" m E   ·   "+a.y+" m S   ·   "+a.z.toFixed(2)+" m elevation"),
      block("Words",terrainNames[read(248,i)]+"   ·   "+(read(244,i)/10).toFixed(1)+" °C   ·   "+a.visits+(a.visits===1?" stop":" stops")),
      data,block("Rule",make("span","",a.down<0?"Outlet":"Drains to "+nodes[a.down].code),make("span","",read(249,i)+" L/min")));
    if(layer===5){
      const receiver=nodes[a.down];
      file.append(block("Words",(a.catchment-1)+" upstream · "+(receiver?
        "Next stop on "+tierNames[receiver.t]:"At the district outlet")));
    }
    paths.replaceChildren();
    for(const j of adj[i]){
      const b=nodes[j],active=api.street(i,j,1)===1,dz=b.t-a.t;
      const path=button("",()=>pick(b,view.z>1),"quiet");
      path.append(make("span",dz?"ctVert":"",dz<0?"↑ Up":dz>0?"↓ Down":b.code),placeName(j),
        make("span","",active?(api.street(i,j,0)/10).toFixed(1)+" m":"Shut"));
      if(layer===5&&(j===a.down||b.down===i)){
        path.classList.add(j===a.down?"ctOutflow":"ctInflow");
      }
      path.title=b.code+" · "+districts[b.d]+" · "+tierNames[b.t]+(active?"":" · closed for walking");
      paths.append(path);
    }
    count.textContent=f.points.length+" rooms on floor";
    glass.dataset.room=i;glass.dataset.floor=a.t;
    redraw();
  }
  function redraw(){
    hint.hidden=true;minus.disabled=view.z<=1;plus.disabled=view.z>=12;
    glass.dataset.zoom=view.z.toFixed(3);
    if(pending)return;
    pending=requestAnimationFrame(()=>{
      pending=0;if(!intact())return;
      const size=clamp(Math.ceil(glass.clientWidth*Math.max(1.5,devicePixelRatio)),900,1800);
      if(glass.width!==size){glass.width=size;glass.height=size}
      paint(glass.getContext("2d"),size,floors[focus.t],view);
    });
  }
  function bounds(){
    const k=210*(1-1/view.z);
    view.x=clamp(view.x,home.x-k,home.x+k);view.y=clamp(view.y,home.y-k,home.y+k);
  }
  function zoom(next,px=.5,py=.5){
    next=clamp(next,1,12);
    const diff=420*(1/view.z-1/next);
    view.x+=diff*(px-.5);view.y+=diff*(py-.5);
    view.z=next;bounds();redraw();
  }
  const point=ev=>{
    const rect=glass.getBoundingClientRect();
    return [(ev.clientX-rect.left)/rect.width,(ev.clientY-rect.top)/rect.height];
  };
  function nearest([px,py]){
    const x=view.x+(px-.5)*420/view.z,y=view.y+(py-.5)*420/view.z;
    let best=null,limit=Math.max(4.5,21*420/(glass.clientWidth*view.z));
    for(const a of floors[focus.t].points){
      const d=Math.hypot(x-a.x,y-a.y);
      if(d<=limit){best=a;limit=d}
    }
    return best;
  }
  const hands=new Map();
  let dragged=false,anchor;
  glass.onpointerdown=e=>{
    if(e.button!==0)return;
    if(!hands.size){anchor=point(e);dragged=false}else dragged=true;
    hands.set(e.pointerId,point(e));glass.setPointerCapture(e.pointerId);hint.hidden=true;
  };
  glass.onpointermove=e=>{
    const pt=point(e),[x,y]=pt,old=hands.get(e.pointerId);
    if(!old){
      if(hands.size||e.pointerType==="touch")return;
      const a=nearest(pt);hint.hidden=!a;
      if(a){
        hint.textContent=a.code+"  ·  "+placeName(a.i)+"  ·  "+(layer<=2?a.mm[layer]+" mm":layer===3?plural(a.visits,"stop"):layer===4?a.z.toFixed(2)+" m":a.catchment+" in basin");
        hint.style.left=clamp(x*glass.clientWidth+14,0,glass.clientWidth-hint.offsetWidth)+"px";
        hint.style.top=(y*glass.clientHeight+(y>.25?-hint.offsetHeight-10:20))+"px";
      }
      return;
    }
    if(Math.hypot(x-anchor[0],y-anchor[1])*glass.clientWidth>5)dragged=true;
    if(!dragged)return;
    const other=Array.from(hands.values()).find(p=>p!==old),div=other?2:1;
    hands.set(e.pointerId,pt);
    view.x-=(x-old[0])*420/view.z/div;view.y-=(y-old[1])*420/view.z/div;
    if(other){
      const len=p=>Math.hypot(p[0]-other[0],p[1]-other[1]);
      zoom(view.z*len(pt)/Math.max(.001,len(old)),(x+other[0])/2,(y+other[1])/2);
    }else{bounds();redraw()}
  };
  glass.onpointerup=e=>{
    if(!hands.delete(e.pointerId)||dragged)return;
    const a=nearest(point(e));if(a)pick(a,false);
  };
  glass.onpointercancel=glass.onlostpointercapture=e=>hands.delete(e.pointerId);
  glass.onpointerleave=()=>{hint.hidden=true};
  glass.addEventListener("wheel",e=>{
    e.preventDefault();zoom(view.z*Math.exp(-e.deltaY*(e.deltaMode?.04:.0018)),...point(e));
  },{passive:false});
  glass.onkeydown=e=>{
    const axis={ArrowLeft:[-1,0],ArrowRight:[1,0],ArrowUp:[0,-1],ArrowDown:[0,1]}[e.key];
    if(axis){
      let choice=null,best=Infinity;
      for(const a of floors[focus.t].points){
        const x=a.x-focus.x,y=a.y-focus.y,dot=x*axis[0]+y*axis[1],score=dot+Math.abs(y*axis[0]-x*axis[1])*3;
        if(dot>0&&score<best){best=score;choice=a}
      }
      if(choice)pick(choice,view.z>1);
    }else if(e.key==="Home")fit.click();
    else if(e.key==="+"||e.key==="=")plus.click();
    else if(e.key==="-")minus.click();
    else if(e.key==="Enter")near.click();
    else return;
    e.preventDefault();
  };
  // Cross-section through the sixteen ladders, in postal order. Horizontal
  // spacing in this strip is categorical. Only elevation shares a scale.
  function section(g,x,y,w,h){
    const shafts=floors.flatMap(f=>f.shafts);
    const lo=Math.floor(Math.min(0,...shafts.map(a=>a.z))),hi=Math.ceil(Math.max(0,...shafts.map(a=>a.z)));
    const X=d=>x+140+(w-180)*d/15,Y=z=>y+h*(hi-z)/Math.max(.1,hi-lo);
    const step=divisions.find(n=>n>=(hi-lo)/6)||100;
    for(let v=Math.ceil(lo/step)*step;v<=hi;v+=step){
      line(g,x+88,Y(v),x+w,Y(v),v?"#526159":"#ca9969",v?1:2.5);
      label(g,x+77,Y(v),Number(v.toFixed(2))+" m",20,v?fog:honey,"Mono","right");
    }
    for(let d=0;d<16;d++){
      const a=floors[0].shafts[d],b=floors[3].shafts[d];
      if(!a||!b)continue;
      const px=X(d),top=Y(a.z),base=Y(b.z);
      for(let j=top+4;j<base;j+=7)line(g,px-8,j,px+8,j,"#9d9a7d",1.4);
      for(const j of [-8,8])line(g,px+j,top,px+j,base,honey,1.7);
      label(g,px,y+h+40,districts[d].split(" ")[0],19,d===focus.d?rust:paper,"Sans","center",125);
    }
    floors.forEach((f,k)=>{
      const color=[honey,"#c4c99b","#74d1c9","#71add1"][k];
      for(let i=1;i<f.shafts.length;i++){
        const a=f.shafts[i-1],b=f.shafts[i];
        line(g,X(a.d),Y(a.z),X(b.d),Y(b.z),color,2.5);
      }
      for(const a of f.shafts){
        ring(g,X(a.d),Y(a.z),10,pitch);ring(g,X(a.d),Y(a.z),6,color);
      }
    });
  }
  function download(){
    if(!intact()||save.disabled)return;
    save.disabled=true;save.textContent="Preparing print…";
    const c=canvas(2520,3400),g=c.getContext("2d"),rand=seed(921461);
    rect(g,0,0,c.width,c.height,"#111d1f");
    for(let i=0;i<125000;i++)rect(g,rand()*2520,rand()*3400,rand()*5,1.5,rand()<.5?"#dccc9815":"#0207083a");
    for(const a of [30,42]){
      g.lineWidth=a===30?3:1;g.strokeStyle="#bd9366";g.strokeRect(a,a,2520-2*a,3400-2*a);
    }
    label(g,96,105,"THE WATCHING HOLE     /     FIELD ATLAS     •     01",32,honey);
    label(g,90,205,"THE WATERSHED",154,paper,"Poster");
    label(g,96,307,"2,048 rooms    /    16 districts    /    4 floors    /    48 ladder passages",32,fog);
    compass(g,2297,208,105);
    label(g,2115,111,date,32,paper,"Mono","right");
    label(g,2115,189,layers[layer].toUpperCase(),62,foam,"Poster","right");
    label(g,2115,250,focus.code+"  ·  "+placeName(focus.i),32,rust,"Sans","right",750);
    label(g,2115,306,districts[focus.d]+"  /  "+tierNames[focus.t],27,fog,"Mono","right");
    line(g,96,358,2424,358,honey,2);
    floors.forEach((f,n)=>{
      const x=96+1194*(n%2),y=450+1234*Math.floor(n/2),s=1134;
      label(g,x,y-41,pad(n+1)+"   "+f.title.toUpperCase(),49,paper,"Poster");
      label(g,x+s,y-39,f.lo.toFixed(2)+" to "+f.hi.toFixed(2)+" m   /   "+f.points.length+" rooms",24,fog,"Mono","right");
      g.save();g.translate(x,y);paint(g,s,f,home,true);g.restore();
      g.lineWidth=1.4;g.strokeStyle="#b79461";g.strokeRect(x-1,y-1,s+2,s+2);
    });
    const items=[...key(),[honey,"Shaft elevation"],[rust,"Selected room"],["#ed9579","Shut passage"]];
    items.forEach(([color,text],i)=>{
      const x=112+2328*i/items.length,y=2878;
      if(text==="Shut passage"){g.setLineDash([7,5]);line(g,x-12,y,x+18,y,color,4);g.setLineDash([])}
      else if(text==="Shaft elevation"){
        g.save();g.translate(x,y);g.rotate(Math.PI/4);g.strokeStyle=honey;g.lineWidth=3;g.strokeRect(-10,-10,20,20);g.restore();
      }else ring(g,x,y,11,color,text==="Selected room"?4:0);
      label(g,x+29,y,text,28,paper,"Sans");
    });
    line(g,96,2935,2424,2935,honey,2);
    label(g,96,2990,"THE SIXTEEN SHAFTS",50,paper,"Poster");
    label(g,2424,2990,"Elevation above datum   /   Postal order   /   Equal spacing",25,fog,"Mono","right");
    section(g,96,3047,2328,185);
    label(g,96,3324,"Dots mark rooms. Long links bend for clarity."+(relief?" Contours interpolate between floor samples.":""),25,fog,"Mono");
    label(g,2424,3324,"TURN   "+turn,24,honey,"Mono","right");
    c.toBlob(blob=>{
      save.disabled=false;save.textContent="Save four-floor print";
      if(!blob||!intact())return;
      const link=make("a");link.href=URL.createObjectURL(blob);
      link.download="Watershed-"+turn+"-"+layer+".png";link.click();
      setTimeout(()=>URL.revokeObjectURL(link.href),30000);
    },"image/png");
  }
  modal("The Watershed  /  Atlas");popup.className="city";body.append(layout);
  const resize=new ResizeObserver(redraw);resize.observe(glass);
  // A different dialog's close event may still be queued when opening
  // via keyboard in rapid succession. Do not detach the new atlas.
  popup.addEventListener("close",function cleanup(){
    if(popup.open&&layout.isConnected)return;
    popup.removeEventListener("close",cleanup);
    resize.disconnect();cancelAnimationFrame(pending);plate=null;
    if(layout.isConnected)layout.remove();
  });
  refresh();
}
