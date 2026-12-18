/* The Night Rounds, section plates. An oblique axonometric projection of
 * the four surveyed storeys, using one horizontal scale. The gaps between
 * decks are enlarged for legibility. Each shaft has a common plan position.
 * Paths use the previous and next door of each resident, never a guessed
 * straight line between two rooms with visits. */
function openDistrict(r=read(0)){
  if(!api||popup.open||read(280)!==1)return;
  if(!Number.isInteger(r)||!rooms[r])r=read(0);
  const turn=read(4),when=stamp(read(3)),steps=read(281),kas=read(0),cat=read(283);
  const valid=()=>popup.open&&layout.isConnected&&read(280)===1&&turn===read(4);
  const tiers=["Street",...decks],works=["Drying line","Bed","Lantern","Brace"];
  const ink="#091519",paper="#f6e8c7",copper="#e9ac6a",teal="#78e1db",orange="#ff8349",faint="#a9beb6";
  const pigments=[["#634b30","#d8b477"],["#485043","#b8c899"],["#254656","#70b7cc"],["#513938","#e19a7d"]];
  const fields=[
    ["Architecture"],["Centrality",318,0,100,""],["Shelter",317,0,100,""],["Comfort",314,0,100,""],
    ["Temperature",310,50,300," °C"],["Humidity",313,0,100,"%"],["Light",311,0,100,""],
    ["Noise",312,0,100,""],["Wear",307,0,100,""],["Water",241,0,250," mm"],
    ["Kas stops",300,0,1,""],["Cat stops",301,0,1,""],
    ["Mould risk",315,0,100,""],["Draught",316,0,100,""],["Insulation",325,0,100,""],
    ["Condensation",326,0,100,""],["Drying time",329,0,1," min"],["Fittings",308,0,4,""]
  ];
  const clamp=(n,l,h)=>Math.max(l,Math.min(h,n));
  const sites=rooms.map(({id:i,code})=>({
    i,code,x:read(233,i),y:read(234,i),z:read(235,i)/100,d:read(231,i),t:read(232,i),
    use:read(256,i),mask:read(253,i),work:read(308,i),mat:read(248,i)
  }));
  const sections=Array.from({length:16},(_,d)=>sites.filter(s=>s.d===d));
  const ways=[];
  for(const a of sites)for(const i of adj[a.i])if(i>a.i)ways.push({a,b:sites[i],open:api.street(a.i,i,1)===1});
  const log=[];
  for(let n=Math.max(0,steps-384);n<steps;n++){
    const get=k=>api.round_step(n,k);
    log.push({minute:get(0),from:[get(1),get(3)],to:[get(2),get(4)],meet:!!(get(16)&4)});
  }
  let focus=sites[r],whole=false,angle=3,lens=0,span=96,values=[],trail=new Map(),pending=0,hit=[];
  const reset=()=>({x:500,y:500,z:1});
  let view=reset(),tileHalf=0;
  const key=(a,b)=>Math.min(a,b)*2048+Math.max(a,b);
  function trace(){
    trail=new Map();
    if(!span)return;
    for(const row of log.slice(-span))for(let w=0;w<2;w++){
      const a=row.from[w],b=row.to[w];
      if(a===b||!sites[a]||!sites[b]||!adj[a].includes(b))continue;
      const id=key(a,b);trail.set(id,(trail.get(id)||0)|(1<<w));
    }
  }
  function sample(){
    values=lens?sites.map(a=>read(fields[lens][1],a.i)):[];
    if(!lens)return;
    const k=fields[lens][1];
    if(k===308)values=values.map(v=>works.filter((_,j)=>v&(1<<j)).length);
    if([300,301,329].includes(k))fields[lens][3]=Math.max(1,...values);
  }
  function mix(a,b,t){
    const hex=s=>parseInt(s.slice(1),16),v=hex(a),w=hex(b);
    return "rgb("+[16,8,0].map(k=>Math.round((v>>k&255)*(1-t)+(w>>k&255)*t)).join(",")+")";
  }
  const cold="#235574",mild="#79bcab",hot="#ffad55";
  function shade(a){
    const [,k,lo,hi]=fields[lens];
    let v=clamp((values[a.i]-lo)/(hi-lo),0,1);
    if(k===300||k===301||k===241)v=Math.sqrt(v);
    return v<.5?mix(cold,mild,v*2):mix(mild,hot,v*2-1);
  }
  function unit(n){
    const [,k,,,suffix]=fields[lens];return (k===310?(n/10).toFixed(1):n)+suffix;
  }
  const pinColor=i=>i===kas?orange:i===cat?teal:paper;
  const rand=n=>()=>{n=(Math.imul(1664525,n)+1013904223)>>>0;return n/4294967296};
  function line(g,x,y,X,Y,c,w=1){
    g.strokeStyle=c;g.lineWidth=w;g.beginPath();g.moveTo(x,y);g.lineTo(X,Y);g.stroke();
  }
  function dot(g,x,y,r,c,w=0){
    g.beginPath();g.arc(x,y,r,0,2*Math.PI);
    if(w){g.strokeStyle=c;g.lineWidth=w;g.stroke()}else{g.fillStyle=c;g.fill()}
  }
  function poly(g,pts,fill,stroke,width=1){
    g.beginPath();g.moveTo(...pts[0]);for(let i=1;i<pts.length;i++)g.lineTo(...pts[i]);
    g.closePath();
    if(fill){g.fillStyle=fill;g.fill()}
    if(stroke){g.strokeStyle=stroke;g.lineWidth=width;g.stroke()}
  }
  function textAt(g,x,y,t,size,c=paper,font="Mono",align="left",limit=3000,edge=0){
    g.textAlign=align;g.textBaseline="middle";g.font=size+"px "+font+",sans-serif";
    if(edge){g.lineWidth=edge;g.strokeStyle=ink;g.strokeText(t,x,y,limit)}
    g.fillStyle=c;g.fillText(t,x,y,limit);
  }
  function box(g,x,y,w,h,c){g.fillStyle=c;g.fillRect(x,y,w,h)}
  const makePlate=(w,h=w)=>{const c=make("canvas");c.width=w;c.height=h;return c};
  function paperStock(w,h){
    const c=makePlate(w,h),g=c.getContext("2d"),rng=rand(26193);
    const wash=g.createRadialGradient(w*.46,h*.42,30,w*.46,h*.42,Math.max(w,h)*.71);
    wash.addColorStop(0,"#243739");wash.addColorStop(.7,"#122124");wash.addColorStop(1,"#091518");
    box(g,0,0,w,h,wash);
    for(let i=0;i<80000;i++)box(g,rng()*w,rng()*h,1+rng()*2,1,rng()>.46?"#000d1235":"#dacfa922");
    return c;
  }
  const ground=paperStock(1800,1800);
  // Quarter-turns preserve the same stair axis. Only the paper offset
  // is different for each storey. z remains in metres within each floor.
  function project(){
    const list=whole?sites:sections[focus.d],pool=new Map(),floors=tiers.map(()=>[]);
    let min=Infinity,max=-Infinity;
    for(const a of list){
      const x=[a.x,-a.y,-a.x,a.y][angle],y=[a.y,a.x,-a.y,-a.x][angle];
      // Skew the city-wide view slightly so parallel shafts remain
      // individually traceable across streets on the same diagonal.
      const bias=whole?.065:0,u=x-y-bias*(x+y),v=x+y+bias*(x-y);
      const p={a,u,v,h:v*.226-a.z*.96};
      min=Math.min(min,p.u);max=Math.max(max,p.u);
      floors[a.t].push(p);pool.set(a.i,p);
    }
    const s=whole?828/(max-min+22):845/(max-min+22);
    const layers=floors.map((points,t)=>{
      const mid=147+t*234,lo=Math.min(...points.map(p=>p.h)),hi=Math.max(...points.map(p=>p.h));
      const shaft=points.find(p=>p.a.mask&48);
      for(const p of points){
        p.x=500+(p.u-(min+max)/2)*s;
        p.y=mid+(p.h-(lo+hi)/2)*s;
      }
      points.sort((p,q)=>p.v-q.v||p.u-q.u);
      return {points,mid,shaft,ways:[],lifts:[]};
    });
    for(const e of ways){
      const p=pool.get(e.a.i),q=pool.get(e.b.i);
      if(!p||!q)continue;
      (p.a.t===q.a.t?layers[p.a.t].ways:layers[Math.min(p.a.t,q.a.t)].lifts).push([p,q,e.open]);
    }
    return {layers,pool,s};
  }
  // Local coordinates in the projected floor plane. A brick is painted
  // right wall, left wall, then lid. Heights below are in metres.
  function brick(g,x,y,z,dx,dy,h,top,left,right,edge){
    const a=x-y,b=(x+y)*.226-z,d=dx*.226,e=dy*.226;
    const p=[a,b],q=[a+dx,b+d],r=[a+dx-dy,b+d+e],s=[a-dy,b+e];
    const P=[a,b-h],Q=[q[0],q[1]-h],R=[r[0],r[1]-h],S=[s[0],s[1]-h];
    if(h){
      poly(g,[s,r,R,S],left,edge,.105);
      poly(g,[r,q,Q,R],right,edge,.105);
    }
    poly(g,[P,Q,R,S],top,edge,.11);
  }
  function furniture(g,a,light){
    const dark="#26302c",face="#695737",cap="#e5d7ae";
    const block=(x,y,w,d,h,c=cap)=>brick(g,x,y,0,w,d,h,c,face,dark,ink);
    // Small silhouettes identify the underlying use of the room.
    switch(a.use){
      case 0: break;
      case 1: block(-3,-3.3,2,.6,.5);break;
      case 2:case 14:
        for(let i=0;i<3;i++)block(-3+i*1.65,-3.4,1.4,1.4,1+(a.i+i)%3*.45);break;
      case 3:case 5:case 6:case 7:
        block(-3,-3.3,4.2,1.55,1);block(-2.8,-3,.8,.9,1.55,light);break;
      case 4:case 13:{
        const h=1.55+(a.i%3)*.35;
        for(let x=-2.8;x<1;x+=2.8){
          const px=x+2.4,py=(x-2.4)*.226;
          box(g,px-.91,py-h,1.82,h,dark);box(g,px-.78,py-h,.55,h,face);
          g.beginPath();g.ellipse(px,py-h,.92,.4,0,0,2*Math.PI);g.fillStyle=cap;g.fill();
          line(g,px,py-h,px,py-h-.64,light,.36);
        }break;
      }
      case 8:case 15:
        line(g,-.5,-.9,-.5,-3.9,cap,.22);poly(g,[[-.5,-3.9],[1.8,-3.7],[-.5,-3]],light);break;
      case 9:case 10:
        block(-3.3,-3.4,2.4,1.75,1.1);block(-3,-3.05,1.65,1.05,1.12,dark);break;
      case 11:
        block(-3.1,-3.2,3.9,1.7,.6);block(-3.1,-3.2,1.1,1.7,.91,light);break;
      case 12:
        block(-3,-3,1.2,1.2,.8);block(-1.3,-3,1.2,1.2,.8);break;
    }
  }
  function cell(g,p,s,detail){
    const a=p.a,[low,high]=pigments[a.t],lit=a.work&4;
    const top=lens?shade(a):mix(low,high,.25+((a.mat*17+a.i*13)%23)/52);
    g.save();g.translate(p.x,p.y);g.scale(s,s);
    if(whole)g.transform(1,.065*.226,-.065/.226,1,0,0);
    if(!detail){
      brick(g,-4.45,-4.45,-2,8.9,8.9,2,top,low,ink,ink);g.restore();return;
    }
    // Stone plinth and ruled edge. The openings in two rear walls follow
    // world bearings rotated into this view, even after turning the plate.
    brick(g,-4.65,-4.65,-1.75,9.3,9.3,1.65,low,"#54432f",ink,ink);
    brick(g,-4.55,-4.55,-.1,9.1,9.1,.1,top,high,low,ink);
    for(let j=0;j<9;j++){
      const X=-8.7+j,Y=.15+j*.226;
      line(g,X,Y,X,Y+1.29,"#100f125e",.13);
      line(g,-X,Y,-X,Y+1.32,"#f8e5ba40",.09);
    }
    for(let i=-3;i<=3;i+=1.4)line(g,i+4,(i-4)*.226,i-4,(i+4)*.226,"#302a2040",.075);
    const north=1<<((4-angle)%4),west=1<<((7-angle)%4);
    const rear=(dx,dy,k,tall)=>{
      const height=tall?1.75:.95;
      const wall=(off,len)=>brick(g,-4.5+dx*off,-4.5+dy*off,0,dx?len:.45,dy?len:.45,height,high,"#62533f","#343c38",ink);
      if(a.mask&k){wall(0,3.3);wall(5.7,3.3)}else wall(0,9);
    };
    rear(1,0,north,a.use!==15);rear(0,1,west,a.use===2||a.use===14);
    furniture(g,a,high);
    if(a.work&1){
      for(const x of [-5.6,-1])line(g,x,0,x,-2.4,paper,.14);
      line(g,-5.6,-2.4,-1,-2.4,paper,.11);box(g,-4.55,-2.4,1.2,1.05,paper);box(g,-2.9,-2.4,1.1,1.4,copper);
    }
    if(a.work&2)brick(g,1,-3.7,0,3,1.4,.8,paper,low,ink,ink);
    if(a.work&8){line(g,-7,-.8,-4,-2.5,copper,.3);line(g,-7,-2.5,-4,-.8,copper,.3)}
    if(lit){
      const grad=g.createRadialGradient(3,-2,.15,3,-2,5);
      grad.addColorStop(0,"#fff7b8");grad.addColorStop(.2,"#ffb943af");grad.addColorStop(1,"#ff8a2300");
      dot(g,3,-2,5,grad);dot(g,3,-2,.49,"#fff6bc");
    }
    g.restore();
  }
  function route(g,p,q,open,width,lift=false){
    const dx=q.x-p.x,dy=q.y-p.y,len=Math.hypot(dx,dy)||1;
    const tape=trail.get(key(p.a.i,q.a.i))||0;
    const draw=(offset,color,w)=>line(g,p.x-dy*offset/len,p.y+dx*offset/len,q.x-dy*offset/len,q.y+dx*offset/len,color,w);
    if(lift){
      draw(0,"#07141899",width*6);
      draw(-2*width,copper,width*.7);draw(2*width,copper,width*.7);
      for(let i=width*2;i<len;i+=width*3.5){
        const x=p.x+i*dx/len,y=p.y+i*dy/len;
        line(g,x-1.9*width,y,x+1.9*width,y,"#efc37aaf",width*.67);
      }
    }else{
      draw(0,"#081115dc",width*2.95);
      if(!open)g.setLineDash([width*3,width*3]);
      draw(0,open?(p.a.d===q.a.d?"#f8ebc4ba":copper):"#e67a6b",width*.86);g.setLineDash([]);
    }
    if(tape){
      const w=width*(tape===3?1.25:1.95);
      if(tape&1)draw(tape===3?-w*.68:0,orange,w);
      if(tape&2)draw(tape===3?w*.68:0,teal,w);
    }
  }
  function pin(g,p,color,sz,chosen){
    const x=p.x,y=p.y;
    if(chosen){
      dot(g,x,y,sz*1.2,ink,sz*.42);dot(g,x,y,sz*1.2,paper,sz*.19);
      for(const d of [1,-1])line(g,x+d*sz*1.2,y,x+d*sz*1.75,y,paper,sz*.21);
    }
    dot(g,x,y,sz*.73,ink);dot(g,x,y,sz*.5,color);
    if(p.a.i===kas&&kas===cat)dot(g,x,y,sz*.27,teal);
  }
  function paint(g,camera,printing=false){
    const {layers,pool,s}=project(),zoom=camera.z;
    const detail=!whole||zoom>2.6,w=whole?1.05:2.1;
    g.save();g.beginPath();g.rect(0,0,1000,1000);g.clip();g.lineJoin="round";
    g.drawImage(ground,0,0,1000,1000);
    g.translate(500,500);g.scale(zoom,zoom);g.translate(-camera.x,-camera.y);
    const tech=whole?.45:1;
    for(let t=3;t>=0;t--){
      const {mid,points,ways:roads,lifts}=layers[t];
      // Registration grid on the drawing plane, with no false connections.
      for(let i=-10;i<=10;i++){
        const x=500+i*22,y=mid+i*5;
        line(g,x-220,y+50,x+220,y-50,"#c7be9135",.65);
        line(g,1000-x-220,y-50,1000-x+220,y+50,"#c7be9135",.65);
      }
      for(const [p,q] of lifts)route(g,p,q,true,whole?.68:2.25,true);
      for(const [p,q,open] of roads)if(p.a.d!==q.a.d)route(g,p,q,open,1.5);
      for(const p of points)cell(g,p,s,detail);
      for(const [p,q,open] of roads)if(p.a.d===q.a.d)route(g,p,q,open,w);
      if(whole)for(const [p,q,open] of roads)if(p.a.d!==q.a.d&&trail.has(key(p.a.i,q.a.i)))route(g,p,q,open,1.5);
      for(const p of points){
        const {a,x,y}=p;
        const crossed=adj[a.i].some(i=>trail.has(key(a.i,i)));
        if(a.mask&48){
          const b=whole?5:13;
          poly(g,[[x-b,y],[x,y-b*.48],[x+b,y],[x,y+b*.48]],ink,copper,tech*2);
          for(let j=-1;j<=1;j++)line(g,x+j*b*.3,y-b*.22,x+j*b*.3,y+b*.22,copper,tech*1.5);
        }else{
          dot(g,x,y,tech*3.65,ink);
          dot(g,x,y,tech*(crossed?2.15:1.55),crossed?paper:"#ecdcb4");
        }
        if(a.work&&(!detail||lens)){
          dot(g,x+3.5*s,y-1.4*s,tech*4,ink);
          dot(g,x+3.5*s,y-1.4*s,tech*2.6,copper);
        }
        if(zoom>=2.7&&!whole||zoom>=8&&whole){
          const size=whole?1.9:6.7;
          textAt(g,x,y+1.61*s,a.code,size,paper,"Mono","center",12*s,size*.25);
        }
      }
      if(whole){
        for(const p of points)if(p.a.mask&48){
          const a=p.a;
          if(a.d===focus.d||zoom>1.4){
            textAt(g,p.x,p.y-15,districts[a.d],Math.max(7,13/Math.sqrt(zoom)),paper,"Sans","center",106,4/Math.sqrt(zoom));
          }
        }
      }
    }
    for(const i of new Set([kas,cat,focus.i])){
      const p=pool.get(i);if(!p)continue;
      const size=(whole?10:14)/Math.sqrt(zoom);
      pin(g,p,pinColor(i),size,i===focus.i);
      if(span&&(i===kas||i===cat)){
        const color=pinColor(i),right=p.x<735,label=kas===cat?"KAS + CAT":i===kas?"KAS":"CAT";
        const x=p.x+size*(right?1.55:-1.55),y=p.y-size*2.25;
        line(g,p.x,p.y-size*.7,x,y,ink,size*.31);line(g,p.x,p.y-size*.7,x,y,color,size*.13);
        textAt(g,x+(right?1:-1)*size*.27,y,label,size*1.08,color,"Mono",right?"left":"right",122,size*.5);
      }
    }
    g.restore();
    if(!printing){
      tileHalf=9.3*s*zoom;
      hit=Array.from(pool.values(),p=>({a:p.a,x:(p.x-camera.x)*zoom+500,y:(p.y-camera.y)*zoom+500}));
    }
    // Marginal instruments stay fixed when the section moves underneath.
    if(zoom===1){
      for(let t=0;t<4;t++){
        const y=t*234+50,{points,shaft}=layers[t],c=pigments[t][1];
        const alts=points.map(p=>p.a.z),elev=whole?Math.min(...alts).toFixed(1)+"…"+Math.max(...alts).toFixed(1)+" m":shaft.a.z.toFixed(2)+" m";
        textAt(g,24,y-11,"0"+(t+1),15,c,"Mono","left",100,3);
        textAt(g,24,y+11,tiers[t].toUpperCase(),25,paper,"Poster","left",130,4);
        textAt(g,24,y+36,elev,14,faint,"Mono","left",123,3);
        line(g,25,y+53,55,y+53,c,2);
        const n=points.filter(p=>p.a.work).length;
        if(n)textAt(g,973,y,n+" fitted",15,copper,"Mono","right",148,4);
      }
    }
    // The arrow points along world north in the same projection as the rooms.
    const nx=[1,1,-1,-1][angle],ny=[-1,1,1,-1][angle];
    g.save();g.translate(934,925);g.rotate(Math.atan2(ny*.226,nx));
    poly(g,[[-23,0],[0,-6],[23,0],[0,6]],ink,copper,1.2);poly(g,[[0,-6],[23,0],[0,6]],paper);
    g.restore();
    textAt(g,934+nx*38,925+ny*9,"N",17,paper,"Mono","center",25,3);
    const metres=whole?50:10,bias=whole?.065:0,bar=s*zoom*metres*Math.hypot(1-bias,.226*(1+bias));
    const n=bar>250?metres/5:metres,len=bar*n/metres;
    for(let j=0;j<4;j++)box(g,26+len*j/4,966,len/4,5,j%2?copper:paper);
    textAt(g,39+len,968,n+" m on axis",15,faint,"Mono","left",120,4);
    textAt(g,971,968,(whole?"ALL DISTRICTS":districts[focus.d].toUpperCase())+"   /   "+(whole?2048:128)+" ROOMS",16,paper,"Mono","right",470,4);
  }
  const tag=(el,id,desc)=>{el.id="section"+id;if(desc)el.setAttribute("aria-label",desc);return el};
  const panel=(cls,...items)=>{const d=make("div","ax"+cls);d.append(...items);return d};
  const act=(id,title,fn,cls="control")=>tag(button(title,fn,cls),id);
  const option=(e,s,i)=>{const o=make("option","",s);o.value=i;e.append(o)};
  function menu(id,desc,labels,handler){
    const e=tag(make("select","control"),id,desc);
    labels.forEach((v,i)=>option(e,v,i));e.onchange=()=>handler(+e.value);return e;
  }
  const paperView=tag(makePlate(1450),"Plate","Section view. Arrows select adjacent rooms. Plus and minus zoom. Home fits all floors.");
  paperView.tabIndex=0;
  const tip=panel("Tip");tip.hidden=true;
  const district=menu("District","Choose a district",districts,d=>{
    const a=sections[d].find(s=>s.t===focus.t&&(s.mask&48));select(a.i);
  });
  const address=menu("Room","Room in this district",[],i=>select(i));
  const layer=menu("Lens","Colour rooms by",fields.map(row=>row[0]),i=>{lens=i;sample();refresh()});
  const path=menu("Trail","How far back to trace both residents",["No trails","24 steps","96 steps","384 steps"],n=>{
    span=[0,24,96,384][n];trace();refresh();
  });path.value="2";
  const minus=act("Minus","−",()=>zoom(view.z/1.6)),plus=act("Plus","+",()=>zoom(view.z*1.6));
  minus.setAttribute("aria-label","Zoom out");plus.setAttribute("aria-label","Zoom in");
  const rotate=act("Rotate","Turn 90°",()=>{angle=(angle+1)%4;view=reset();redraw()});
  const show=act("View","Whole city",()=>{whole=!whole;view=reset();refresh()});
  const fit=act("Fit","Fit",()=>{view=reset();redraw()});
  const save=act("Save","Save print",download);
  const file=panel("Ticket"),guide=panel("Legend"),exits=panel("Passages"),count=make("span");
  const kasPin=act("Kas","Find Kas",()=>select(kas)),catPin=act("Cat","Find cat",()=>select(cat));
  for(const [pin,i] of [[kasPin,kas],[catPin,cat]]){
    pin.append(make("small","",districts[sites[i].d]+" · "+sites[i].code));
  }
  const stair=act("Stair","Nearest stair",()=>select(read(320,focus.i)),"quiet");
  const landmark=act("Landmark","Landmark",()=>select(read(319,focus.i)),"quiet");
  const board=panel("Board",panel("Row",district,show),panel("Mount",paperView,tip),panel("Row",minus,plus,fit,rotate,save));
  const atlas=panel("Side",panel("Row",layer,path),guide,panel("Row",kasPin,catPin),address,file,
    panel("Row",act("Place","Room view",()=>jump(()=>openPlace(focus.i)),"primary"),
      act("Plan","Flat map",()=>jump(()=>openCity(focus.i))),act("Route","Route",()=>jump(()=>openRoute(focus.i)))),
    panel("Bar",make("span","","Passages"),count),exits,panel("Row",stair,landmark),
    panel("Guide","Select a room to inspect it. Drag to pan. Pinch or scroll to zoom. Floor gaps are enlarged. Diamond hatches mark stairs. Each trail step lasts 15 minutes."));
  const layout=panel("Layout",board,atlas);
  file.setAttribute("aria-live","polite");
  function jump(fn){
    if(!valid())return;
    popup.addEventListener("close",fn,{once:true});popup.close();
  }
  function select(i,hold=false){
    if(!sites[i])return;
    focus=sites[i];if(!hold){whole=false;view=reset()}
    refresh();
  }
  function keyItems(){
    const items=[[orange,"Kas"],[teal,"Cat"],[paper,"Selected"],[copper,"Stair"]];
    if(lens){
      const [,k,lo,hi]=fields[lens];
      items.push([null,unit(lo)+" – "+unit(hi)+(k===241?"+":"")]);
    }
    return items;
  }
  function refresh(){
    show.textContent=whole?"District":"Whole city";show.setAttribute("aria-pressed",whole);
    const a=focus,i=a.i,field=k=>read(k,i);
    district.value=a.d;
    address.replaceChildren();
    for(let t=0;t<4;t++){
      const group=make("optgroup");group.label=tiers[t];
      for(const p of sections[a.d])if(p.t===t)option(group,p.code+" · "+placeName(p.i),p.i);
      address.append(group);
    }
    address.value=i;
    guide.replaceChildren();
    for(const [c,t] of keyItems()){
      const item=make("span"),key=make("i",c?"":"axGradient");
      key.style.background=c||"linear-gradient(90deg,"+cold+","+mild+","+hot+")";item.append(key,t);guide.append(item);
    }
    const cell=(k,n)=>{const el=make("span");el.append(make("small","",k),n);return el};
    const status=works.filter((_,j)=>a.work&(1<<j)).join(" · ");
    file.replaceChildren(panel("Top",make("span","",tiers[a.t]+"  /  "+a.code),make("span","",a.z.toFixed(2)+" m")),
      make("strong","",placeName(i)),
      panel("Line",useNames[a.use]+"  ·  "+terrainNames[a.mat]+(lens?"  ·  "+fields[lens][0]+" "+unit(values[i]):"")),
      panel("Grid",cell("Centrality",field(318)+"/100"),cell("Comfort",field(314)+"/100"),cell("To stairs",(field(321)/10).toFixed(1)+" m"),
        cell("Kas stops",field(300)),cell("Cat stops",field(301)),cell("Water",field(241)+" mm")),
      panel("Line",status||"No fittings yet"));
    count.textContent=field(322)+(field(322)===1?" independent route":" independent routes");
    stair.disabled=field(320)===i;landmark.disabled=field(319)===i;
    stair.title=placeName(field(320));landmark.title=placeName(field(319));
    stair.textContent=stair.disabled?"At the stair":"Stair · "+rooms[field(320)].code;
    landmark.textContent=landmark.disabled?"At a landmark":"Landmark · "+(field(327)/10).toFixed(1)+" m";
    exits.replaceChildren();
    for(const j of adj[i]){
      const b=sites[j],up=b.t<a.t,down=b.t>a.t,open=api.street(i,j,1)===1;
      const jump=button("",()=>select(j),"quiet");
      jump.append(make("span",up||down?"axStair":"",up?"↑ Up":down?"↓ Down":b.code),
        placeName(j),make("span","",open?(api.street(i,j,0)/10).toFixed(1)+" m":"Shut"));
      jump.title=districts[b.d]+" / "+tiers[b.t]+" / "+b.code;exits.append(jump);
    }
    count.title="Edge-disjoint routes to other stair shafts";
    paperView.dataset.room=i;paperView.dataset.size=whole?2048:128;
    redraw();
  }
  function redraw(){
    tip.hidden=true;minus.disabled=view.z<=1;plus.disabled=view.z>=14;
    paperView.dataset.zoom=view.z.toFixed(3);paperView.dataset.angle=angle;
    if(pending)return;
    pending=requestAnimationFrame(()=>{
      pending=0;if(!valid())return;
      const w=clamp(Math.round(paperView.clientWidth*Math.max(devicePixelRatio,1.7)),950,2050);
      if(paperView.width!==w)paperView.width=paperView.height=w;
      const g=paperView.getContext("2d");g.setTransform(w/1000,0,0,w/1000,0,0);
      paint(g,view);
    });
  }
  function bound(){
    const limit=500/view.z;
    view.x=clamp(view.x,limit,1000-limit);view.y=clamp(view.y,limit,1000-limit);
  }
  function zoom(z,x=500,y=500){
    z=clamp(z,1,14);
    const k=1/view.z-1/z;
    view.x+=(x-500)*k;view.y+=(y-500)*k;view.z=z;
    bound();redraw();
  }
  const point=e=>{const b=paperView.getBoundingClientRect();return [(e.clientX-b.x)*1000/b.width,(e.clientY-b.y)*1000/b.height]};
  function nearest([x,y]){
    let best=null,limit=Math.max(whole?9:24,10000/paperView.clientWidth);
    for(const p of hit){
      const dx=x-p.x,dy=(y-p.y)/.226,b=whole?.065:0;
      const diamond=(Math.abs(dx+b*dy)+Math.abs(dy-b*dx))/(1+b*b);
      if(diamond<=tileHalf)return p.a;
      const d=Math.hypot(p.x-x,p.y-y);
      if(d<limit){limit=d;best=p.a}
    }
    return best;
  }
  const touches=new Map();let moved=false;
  paperView.onpointerdown=e=>{
    if(e.button!==0)return;
    moved=!!touches.size;touches.set(e.pointerId,point(e));tip.hidden=true;paperView.setPointerCapture(e.pointerId);
  };
  paperView.onpointermove=e=>{
    const pt=point(e),[x,y]=pt,old=touches.get(e.pointerId);
    if(!old){
      if(touches.size||e.pointerType==="touch")return;
      const a=nearest(pt);tip.hidden=!a;
      if(a){
        tip.textContent=a.code+" · "+placeName(a.i)+" · "+(lens?unit(values[a.i]):tiers[a.t]);
        tip.style.left=clamp(x*paperView.clientWidth/1000+14,0,paperView.clientWidth-tip.offsetWidth)+"px";
        tip.style.top=(y*paperView.clientHeight/1000+(y<180?18:-tip.offsetHeight-10))+"px";
      }
      return;
    }
    const dx=x-old[0],dy=y-old[1];
    if(!moved&&Math.hypot(dx,dy)*paperView.clientWidth<4800)return;
    moved=true;const other=[...touches.values()].find(o=>o!==old);
    touches.set(e.pointerId,pt);view.x-=dx/view.z/(other?2:1);view.y-=dy/view.z/(other?2:1);
    if(other){
      const len=p=>Math.hypot(p[0]-other[0],p[1]-other[1]);
      zoom(view.z*len(pt)/Math.max(.01,len(old)),(x+other[0])/2,(y+other[1])/2);
    }else{bound();redraw()}
  };
  paperView.onpointerup=e=>{
    if(!touches.delete(e.pointerId)||moved)return;
    const a=nearest(point(e));if(a)select(a.i,!whole);
  };
  paperView.onpointercancel=paperView.onlostpointercapture=e=>touches.delete(e.pointerId);
  paperView.onpointerleave=()=>{tip.hidden=true};
  paperView.addEventListener("wheel",e=>{
    e.preventDefault();zoom(view.z*Math.exp(-e.deltaY*(e.deltaMode?.045:.0019)),...point(e));
  },{passive:false});
  paperView.onkeydown=e=>{
    if(e.key==="Home")fit.click();
    else if(e.key==="+"||e.key==="=")plus.click();
    else if(e.key==="-")minus.click();
    else if(e.key==="Enter")select(focus.i);
    else if(["ArrowRight","ArrowLeft","ArrowUp","ArrowDown"].includes(e.key)){
      const list=adj[focus.i],i=list.find(j=>api.street(focus.i,j,6)==={ArrowRight:2,ArrowLeft:8,ArrowUp:1,ArrowDown:4}[e.key]);
      if(i!==undefined)select(i);
    }else return;
    e.preventDefault();
  };
  function timeline(g,x,y,w,h){
    const data=log.slice(-96),gap=h/3,px=i=>x+210+(w-220)*(i+.5)/Math.max(1,data.length);
    tiers.forEach((title,t)=>{
      textAt(g,x,y+gap*t,title,29,faint,"Sans");
      line(g,x+190,y+gap*t,x+w,y+gap*t,"#5c7068",1.5);
    });
    if(!data.length){
      textAt(g,x+w/2,y+h/2,"The first round has yet to begin.",34,paper,"Sans","center",1300,9);return;
    }
    data.forEach((row,i)=>{
      if(i%12===0||row.meet)line(g,px(i),y-15,px(i),y+h+14,row.meet?copper:"#5b6458",row.meet?3:1);
      if(i%24===0)textAt(g,px(i),y+h+51,time(row.minute),24,faint,"Mono","center");
    });
    for(const who of [0,1]){
      const c=who?teal:orange,py=i=>y+sites[data[i].to[who]].t*gap+(who?5:-5);
      for(let i=0;i<data.length;i++){
        if(i){
          const m=(px(i-1)+px(i))/2;
          line(g,px(i-1),py(i-1),m,py(i-1),c,4);line(g,m,py(i-1),m,py(i),c,4);line(g,m,py(i),px(i),py(i),c,4);
        }
        dot(g,px(i),py(i),3.8,c);
      }
    }
  }
  function download(){
    if(!valid()||save.disabled)return;
    save.disabled=true;save.textContent="Printing…";
    const c=paperStock(2520,3470),g=c.getContext("2d");
    for(const m of [30,42]){
      g.lineWidth=m===30?3:1;g.strokeStyle="#be9664";g.strokeRect(m,m,c.width-2*m,c.height-2*m);
    }
    textAt(g,95,107,"THE WATCHING HOLE     /     FIELD ATLAS     •     02",32,copper);
    textAt(g,90,216,"THE NIGHT ROUNDS",153,paper,"Poster");
    textAt(g,96,314,whole?"Aethelgard    /    16 districts    /    48 ladder passages":
      districts[focus.d]+"    /    128 rooms    /    Three ladder passages",32,faint);
    textAt(g,2424,107,when,31,paper,"Mono","right");
    textAt(g,2424,194,fields[lens][0].toUpperCase(),64,copper,"Poster","right");
    textAt(g,2424,259,focus.code+"  ·  "+placeName(focus.i),33,paper,"Sans","right",800);
    textAt(g,2424,315,span?"Trails   /   "+Math.min(log.length,span)+" steps":"Trails off",28,faint,"Mono","right");
    g.save();g.translate(96,383);g.scale(2.328,2.328);paint(g,reset(),true);g.restore();
    g.strokeStyle="#c59e6e";g.lineWidth=2;g.strokeRect(96,383,2328,2328);
    const marks=keyItems();
    marks.forEach(([color,title],j)=>{
      const x=121+2200*j/marks.length,y=2787;
      if(title==="Stair")poly(g,[[x-19,y],[x,y-12],[x+19,y],[x,y+12]],ink,copper,3);
      else if(title==="Selected")dot(g,x,y,14,color,4);
      else if(color)dot(g,x,y,12,color);
      else{
        const range=g.createLinearGradient(x-12,y,x+70,y);
        range.addColorStop(0,cold);range.addColorStop(.5,mild);range.addColorStop(1,hot);
        box(g,x-12,y-8,84,16,range);
      }
      textAt(g,x+(color?27:92),y,title,32,paper,"Sans");
    });
    line(g,96,2850,2424,2850,copper,2);
    textAt(g,96,2916,"TWO LIVES UNDER ONE ROOF",54,paper,"Poster");
    textAt(g,2424,2916,"Last "+Math.min(log.length,96)+" steps   /   Gold lines mark meetings",26,faint,"Mono","right");
    timeline(g,96,3007,2328,210);
    line(g,96,3310,2424,3310,"#9f8261",1.5);
    textAt(g,96,3360,"Floor gaps enlarged. "+(whole?"Floor ranges":"Stair elevations")+" in metres. Each step lasts 15 minutes on rounds.",26,faint);
    textAt(g,2424,3360,"TURN   "+turn,26,copper,"Mono","right");
    c.toBlob(blob=>{
      save.disabled=false;save.textContent="Save print";
      if(!blob||!valid())return;
      const a=make("a");a.href=URL.createObjectURL(blob);
      a.download="Night-Rounds-"+(whole?"City":districts[focus.d].replaceAll(" ","-"))+"-"+turn+".png";
      a.click();setTimeout(()=>URL.revokeObjectURL(a.href),30000);
    },"image/png");
  }
  modal("The Night Rounds  /  Section");popup.className="sectionBook";body.append(layout);
  const resize=new ResizeObserver(redraw);resize.observe(paperView);
  popup.addEventListener("close",function cleanup(){
    if(popup.open&&layout.isConnected)return;
    popup.removeEventListener("close",cleanup);resize.disconnect();cancelAnimationFrame(pending);
    if(layout.isConnected)layout.remove();
  });
  trace();refresh();
}
