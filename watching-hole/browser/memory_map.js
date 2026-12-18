/* Each leaf covers one district floor. Only actual walk edges reach the
 * copperplate. The last observation, Kas's prediction, and the water under
 * the floor now are three different measurements. No seek or save here. */
function ilMap(host,initialRoom){
  if(read(360)<=0){host.replaceChildren();return}
  const tier=["Street",...decks],here=read(0),desk=read(363),turn=read(4);
  const fmt=r=>rooms[r].code+" · "+placeName(r);
  const box=(cls,parent)=>{const x=make("div","im"+cls);parent.append(x);return x};
  const id=(x,n)=>{x.id="im"+n;return x};
  const M=id(make("div","imAtlas"),"Atlas");host.replaceChildren(M);
  const ok=()=>M.isConnected&&turn===read(4)&&read(360)>0;
  function action(p,key,title,fn,cls="control"){
    const b=button(title,()=>{if(ok())fn()},cls);
    if(key)id(b,key);p.append(b);return b
  }
  function menu(p,key,title,fn){
    const label=make("label","imLabel",title),x=id(make("select","control"),key);
    label.append(x);p.append(label);x.onchange=()=>{if(ok())fn(+x.value)};return x;
  }
  const address=rooms.map(({id:r,code})=>({
    r,code,d:read(231,r),z:read(232,r),x:read(233,r)%100/10,y:read(234,r)%100/10,
    memory:read(380,r),prediction:read(384,r),depth:read(387,r),visits:[]
  }));
  const leaves=Array.from({length:64},()=>[]);
  for(const p of address)leaves[4*p.d+p.z].push(p);
  const known=address.filter(p=>p.memory>=0),changed=known.slice().sort((a,b)=>
    Math.abs(b.memory-b.depth)-Math.abs(a.memory-a.depth)||read(382,b.r)-read(382,a.r)||a.r-b.r
  );
  for(let i=0;i<read(281);i++){
    const r=api.round_step(i,2);
    if(address[r]&&api.round_step(i,17)<=turn)address[r].visits.push(i);
  }
  let focus=address[initialRoom]||address[here],real=false,cam=0,visit=-1,hits=[];
  const last=read(281)-1,route=new Set(),keyOf=(a,b)=>Math.min(a,b)*2048+Math.max(a,b);
  for(let i=last;i>=Math.max(0,last-23);i--){
    const a=api.round_step(i,1),b=api.round_step(i,2);
    if(a!==b&&adj[a]?.includes(b))route.add(keyOf(a,b));
  }
  const tools=box("Tools",M);
  const dmenu=menu(tools,"District","District",d=>first(d,focus.z));
  const zmenu=menu(tools,"Deck","Floor",z=>first(focus.d,z));
  const rmenu=menu(tools,"Site","Address",select);
  districts.forEach((n,i)=>dmenu.add(new Option(pad(i+1)+" · "+n,i)));
  const main=box("Main",M),left=box("Leaf",main),right=box("Fold",main);
  const tabs=box("Tabs",left);
  const then=action(tabs,"Then","Her map",()=>{real=false;etch()});
  const now=action(tabs,"Now","Survey",()=>{real=true;etch()});
  const counter=make("span","imMeta");tabs.append(counter);
  const sheet=id(make("canvas","imSheet"),"Paper");sheet.width=1536;sheet.height=1110;
  sheet.setAttribute("role","img");left.append(sheet);
  const pen=sheet.getContext("2d",{alpha:false});pen.scale(1.5,1.5);
  const key=box("Key",left);
  const nav=box("Links",left);
  action(nav,"Here","Find Kas",()=>select(here));
  if(address[desk])action(nav,"Desk","Workroom",()=>select(desk));
  const delta=action(nav,"Delta","Most changed",()=>select(changed[0].r));
  delta.disabled=!changed.length||changed[0].depth===changed[0].memory;
  delta.title="Largest difference between her last recorded depth and the current waterline";
  action(nav,"Print","PNG",()=>{
    const a=make("a");a.download="Map-"+focus.code+"-"+(real?"survey":"memory")+"-"+turn+".png";a.href=sheet.toDataURL();a.click()
  },"quiet");
  const exits=box("Exits",left);
  const top=box("Heading",right),code=make("div","imMeta"),name=make("h2");
  top.append(code,name);top.setAttribute("aria-live","polite");
  const cover=id(make("canvas","imCover"),"Plate");cover.width=800;cover.height=480;
  const ctx=cover.getContext("2d",{alpha:false}),ink=ctx.createImageData(800,480);
  right.append(cover);
  const caption=box("Byline",right);caption.setAttribute("aria-live","polite");
  const film=box("Links",right);
  const prev=action(film,"Earlier","Earlier",()=>{visit=visit<0?focus.visits.length-1:visit-1;expose()});
  const later=action(film,"Later","Later",()=>{visit=visit+1===focus.visits.length?-1:visit+1;expose()});
  const present=action(film,"Live","At turn",()=>{visit=-1;expose()});
  const rotate=action(film,"Rotate","",()=>{cam=(cam+1)%4;expose()},"quiet");
  rotate.title="Turn the room clockwise";cover.title=rotate.title;
  cover.onclick=()=>rotate.click();cover.setAttribute("role","img");
  const reading=box("Reading",right);
  const strip=box("History",left);
  if(last>=0){
    const historyCaption=make("div","imMeta","The last 24 stops");
    const pathBox=box("Path",strip);
    strip.prepend(historyCaption);
    for(let i=Math.max(0,last-23);i<=last;i++){
      const r=api.round_step(i,2);
      if(!address[r])continue;
      const link=action(pathBox,"",pad(i+1),()=>{
        const where=address[r].visits.indexOf(i);
        if(where>=0)select(r,where)
      },"imTick");
      link.dataset.step=i;link.title=fmt(r)+" · "+stamp(api.round_step(i,0));
      link.setAttribute("aria-label","Stop "+(i+1)+" · "+link.title);
    }
    historyCaption.textContent=(last<23?"Her trail":"Last 24 stops")+"   /   Tap a stop to see her view";
  }else strip.hidden=true;
  function first(d,z){
    const page=leaves[4*d+z];
    select((page.find(p=>p.r===here)||page.find(p=>p.memory>=0)||page[0]).r)
  }
  function expose(){
    const r=focus.r,j=focus.visits[visit],before=j!==undefined;
    const dir=["NE","SE","SW","NW"][cam];
    for(const n of strip.querySelectorAll(".imTick")){
      const t=+n.dataset.step;
      n.setAttribute("aria-pressed",t===j);
      n.classList.toggle("imWasHere",api.round_step(t,2)===r)
    }
    rotate.textContent=dir+" ↻";rotate.setAttribute("aria-label","Camera facing "+dir+". Turn clockwise");
    prev.disabled=visit===0||!focus.visits.length;later.disabled=present.disabled=!before;
    const ptr=before?api.round_frame(j,0,cam):api.view_place(r,cam);
    if(ptr){paint(ptr,ink);ctx.putImageData(ink,0,0)}else{ctx.fillStyle="#0c100e";ctx.fillRect(0,0,800,480)}
    const tag=before?"Stop "+(j+1)+"  ·  "+stamp(api.round_step(j,0))+"  ·  "+api.round_step(j,10)+" mm":
      "Turn "+turn+"  ·  "+stamp(read(3))+"  ·  "+focus.depth+" mm";
    caption.textContent=ptr?tag:"This room is private.";
    cover.setAttribute("aria-label",fmt(r)+", "+dir+". "+caption.textContent);
    api.frame(activeMode);
  }
  function select(r,which=-1){
    if(!ok()||!address[r])return;
    focus=address[r];M.dataset.room=r;visit=which;
    const {d,z,depth,memory,prediction}=focus,seen=memory>=0,g=k=>read(k,r);
    const page=leaves[4*d+z];
    dmenu.value=d;zmenu.replaceChildren();rmenu.replaceChildren();
    tier.forEach((name,i)=>zmenu.add(new Option(name+" · "+leaves[4*d+i].filter(p=>p.memory>=0).length+"/32",i)));
    for(const p of page)rmenu.add(new Option(fmt(p.r),p.r));
    zmenu.value=z;rmenu.value=r;
    code.textContent=rooms[r].code+"   /   "+(r===here?"Kas is here":r===desk?"Workroom":tier[z]);
    name.textContent=placeName(r);
    exits.replaceChildren(make("div","imMeta","Passages from "+rooms[r].code));
    for(const n of adj[r]){
      const dst=address[n],open=api.street(r,n,1)===1;
      const b=action(exits,"",fmt(n),()=>select(n),"imDoor");b.dataset.to=n;
      b.append(make("small","",!open?"Closed":dst.d!==d?districts[dst.d]:dst.z!==z?tier[dst.z]:api.street(r,n,0)/10+" m"));
    }
    reading.replaceChildren();
    const pinned=delta.dataset.to=String(changed[0]?.r??-1);
    if(!delta.disabled)delta.title="Most changed · "+fmt(+pinned);
    const measures=box("Measures",reading);
    for(const [label,value] of [["Last seen",memory],["Expected",prediction],["Actual",depth]]){
      const cell=make("div");
      cell.append(make("small","",label),make("strong","",value<0?"—":value+" mm"));measures.append(cell)
    }
    const age=g(382),difference=depth-memory;
    const phrase=!seen?"She hasn’t measured this floor. The figure in the middle is her estimate.":
      (age<=0?"Just measured. ":duration(age)+" since her reading. ")+
      (difference===0?"Her pencil mark still touches the waterline.":difference>0?"Her mark is "+difference+" mm underwater.":"Her mark is "+(-difference)+" mm above the water.");
    reading.append(make("div","imPhrase",phrase));
    const fact=(label,s)=>{const line=box("Fact",reading);line.append(make("span","",label),make("span","",s))};
    fact("Her confidence",seen?g(381)+"%  ·  "+g(386)+(g(386)===1?" sighting":" sightings"):"Unrecorded");
    fact("Attachment  /  risk",(g(385)>0?"+":"")+g(385)+"  /  "+g(383));
    fact("Door resistance",(seen?g(388):"—")+" then  /  "+g(392)+" now");
    fact("Damp  /  wear  /  light",g(390)+"  /  "+g(391)+"  /  "+g(395));
    if(g(396)>=0)fact("Stain age",duration(g(396)));
    const source=g(393);
    if(address[source]&&source!==r)action(reading,"Source","Seepage · "+g(394)+"  /  "+fmt(source),()=>select(source),"quiet");
    expose();etch();
  }
  // Draw the district from its surveyed east and south coordinates.
  // The relief and stippling are deterministic for the same address.
  const linen="#e8dbb8",iron="#263335",amber="#a54125",water="#316476",pencil="#877f67";
  const rect=(x,y,w,h,color)=>{pen.fillStyle=color;pen.fillRect(x,y,w,h)};
  function line(x,y,x2,y2,color,w=1){
    pen.beginPath();pen.moveTo(x,y);pen.lineTo(x2,y2);pen.strokeStyle=color;pen.lineWidth=w;pen.stroke()
  }
  function edge(x,y,w,h,color,weight=1){pen.strokeStyle=color;pen.lineWidth=weight;pen.strokeRect(x,y,w,h)}
  function label(text,x,y,size,color=iron,align="left",font="Mono",max=980){
    pen.fillStyle=color;pen.font=size+"px "+font;pen.textAlign=align;pen.fillText(text,x,y,max)
  }
  function circle(x,y,r,c,w){pen.beginPath();pen.arc(x,y,r,0,Math.PI*2);pen.lineWidth=w;pen.strokeStyle=c;pen.stroke()}
  function etch(){
    const {d,z}=focus,page=leaves[4*d+z],recorded=page.filter(p=>p.memory>=0).length;
    then.setAttribute("aria-pressed",!real);now.setAttribute("aria-pressed",real);
    counter.textContent=known.length+" / 2,048 measured";
    sheet.setAttribute("aria-label",districts[d]+" "+tier[z]+", "+(real?"survey":"Kas’s estimate")+". "+recorded+" measured rooms. Select an address above or touch a room.");
    key.textContent=(real?"Blue shows actual depth. ":"Blue shows expected depth. Hatching marks the unmeasured rooms. ")+
      "K marks Kas. A dot marks a passage off this sheet."+
      (page.some(p=>adj[p.r].some(t=>page.some(q=>q.r===t)&&route.has(keyOf(t,p.r))))?" Ochre traces her last 24 stops.":"");
    M.dataset.mode=real?"survey":"memory";
    rect(0,0,1024,740,linen);
    for(let i=0;i<12500;i++){
      const n=Math.imul(i+87,0x67dced5)>>>0;
      rect(n%1024,(n>>>11)%740,1+(i%3),1,i%2?"#65492814":"#fffbe23b")
    }
    for(let x=30;x<1000;x+=24)line(x,90,x,668,"#785b3419");
    for(let y=90;y<=668;y+=24)line(30,y,994,y,"#785b3419");
    edge(12,12,1000,716,pencil,1);edge(17,17,990,706,iron,1);
    label(pad(d+1)+"  /  "+districts[d].toUpperCase(),37,68,48,iron,"left","Poster",660);
    label(tier[z].toUpperCase()+"  ·  "+recorded+" / 32",985,60,24,amber,"right");
    line(30,84,994,84,iron,2);
    const ps=new Map();hits=[];
    for(const p of page){
      const x=z?92+(p.x-1)*120:95+134*p.x,y=z?162+(p.y-1)*141:127+83*p.y;
      const node={x,y,p};ps.set(p.r,node);hits.push(node)
    }
    for(const {x,y,p} of hits)for(const t of adj[p.r]){
      if(t<=p.r||!ps.has(t))continue;
      const target=ps.get(t),marked=focus.r===p.r||focus.r===t,open=api.street(p.r,t,1)===1;
      const color=marked?amber:iron;
      if(!open)pen.setLineDash([7,6]);
      line(x,y,target.x,target.y,color,marked?13:9);
      pen.setLineDash([]);
      if(open)line(x,y,target.x,target.y,linen,marked?5:3);
      if(route.has(keyOf(p.r,t)))line(x,y,target.x,target.y,"#df9a3e",6)
    }
    for(const {x,y,p} of hits){
      const picked=p===focus,unknown=!real&&p.memory<0,mm=real?p.depth:p.prediction;
      const hx=38,hy=z?35:25,a=x-hx,b=y-hy,c=picked?amber:unknown?pencil:iron;
      const cross=adj[p.r].some(t=>!ps.has(t)),base=unknown?"#e6d8b5":"#f8eed4";
      rect(a+4,b+5,hx*2,hy*2,c);
      rect(a,b,hx*2,hy*2,base);
      pen.save();pen.beginPath();pen.rect(a,b,hx*2,hy*2);pen.clip();
      const level=Math.min(hy*2,Math.ceil(Math.sqrt(Math.max(0,mm)/150)*hy*2));
      if(level)rect(a,b+hy*2-level,hx*2,level,"#408193a3");
      if(unknown)for(let i=-100;i<90;i+=8)line(a+i,b+hy*2,a+i+hy*2,b,"#66583d66",1.5);
      if(level)for(let i=0;i<level;i+=7)line(a,b+hy*2-level+i,a+2*hx,b+hy*2-level+i,water,i===0?2:1);
      pen.restore();edge(a,b,2*hx,2*hy,c,picked?5:2);
      if(picked){circle(x,y,Math.max(50,hy+20),amber,3);circle(x-2,y+1,Math.max(53,hy+23),amber+"99",1)}
      const tag=p.r===here?"K":p.r<16?p.code:p.code.slice(-2);
      const w=tag.length>2?67:tag.length===1?26:43;
      rect(x-w/2,y-15,w,31,picked?amber:p.r===here?iron:base);
      label(tag,x,y+10,tag.length>2?20:29,picked||p.r===here?linen:iron,"center");
      if(cross){circle(a+3,b+3,6,linen,4);circle(a+3,b+3,4,amber,6)}
    }
    if(!z){
      const x=95,y=395;
      circle(x,y,44,pencil,1);circle(x,y,37,pencil,1);
      for(let i=0;i<16;i++){
        const u=Math.sin(i*Math.PI/8),v=Math.cos(i*Math.PI/8);
        line(x+u*31,y+v*31,x+u*44,y+v*44,iron,i%4?1:3)
      }
      line(x-52,y,x+52,y,iron,1);line(x,y-57,x,y+57,iron,2);
      line(x-8,y-25,x,y-60,iron,3);line(x+8,y-25,x,y-60,iron,3);label("N",x,y-66,24,iron,"center");
      label(rooms[focus.r].code+"   /   "+placeName(focus.r),965,631,25,iron,"right","Mono",620);
    }
    line(30,676,994,676,iron,2);
    label(real?"SURVEY   /   WATER NOW":"KAS   /   EXPECTED WATER",36,709,21,amber);
    label("0",620,709,19,iron,"right");
    for(let i=0;i<12;i++){const h=Math.ceil(Math.sqrt(i/11)*20);rect(634+20*i,709-h,18,h,water)}
    label("150+ mm",985,709,21,iron,"right")
  }
  const nearest=e=>{
    const b=sheet.getBoundingClientRect(),x=(e.clientX-b.left)*1024/b.width,y=(e.clientY-b.top)*740/b.height;
    let win=null,dist=Infinity;
    for(const h of hits){
      const dx=Math.abs(x-h.x),dy=Math.abs(y-h.y),d=dx*dx+dy*dy;
      if(dx<=60&&dy<=(focus.z?67:42)&&d<dist){win=h;dist=d}
    }return win?.p
  };
  sheet.onpointermove=e=>{const p=nearest(e);sheet.title=p?fmt(p.r):"Choose a room"};
  sheet.onclick=e=>{const p=nearest(e);if(p)select(p.r)};
  select(focus.r)
}
