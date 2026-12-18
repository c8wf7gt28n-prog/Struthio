/* Eight's paper cylinder. Holes are cut at the instant a letter reaches
 * Warm Wall. All dates are taken from the decision tape, including when
 * opening the lamp from a replay in the middle of a long absence. */
function openSky(initialIndex){
  if(!api||popup.open||!read(201)||f(2048)||read(154))return;
  const count=read(181),turn=read(4),start=read(211),e=(i,k)=>api.episode(i,k);
  const cap=Number.isInteger(initialIndex)?Math.min(initialIndex,count-1):count-1;
  if(cap<start||start<0||e(cap,74)<0)return;
  const sent=[];
  for(let i=start;i<=cap;i++)if(e(i,78)&16)sent.push(i);
  const intact=()=>popup.open&&glass.isConnected&&read(4)===turn&&read(181)===count&&!f(2048)&&!read(154);
  const name=(el,id,desc)=>{el.id="sky"+id;if(desc)el.setAttribute("aria-label",desc);return el};
  const group=(s,...nodes)=>{const box=make("div","sk"+s);box.append(...nodes);return box};
  const act=(id,t,fn,cls="control")=>name(button(t,fn,cls),id);
  const W=1600,H=1050,PI=Math.PI,TAU=PI*2;
  const canvas=()=>{const c=make("canvas");c.width=W;c.height=H;return c};
  const glass=name(canvas(),"Glass"),ctx=glass.getContext("2d");
  const ground=canvas(),holes=canvas(),shade=canvas();
  const ink="#090d0e",parchment="#f9efd5",gold="#ffac68",mist="#a2b5ac";
  const selected=name(make("select","control"),"District","Letters by district");
  const older=act("Older","Earlier letter",()=>choose(pos-1),"quiet");
  const later=act("Later","Later letter",()=>choose(pos+1),"quiet");
  const arrival=act("Then","Sky on arrival",()=>{then=!then;refresh()});
  const follow=act("Journey","Follow the mouse",jump,"primary");
  const save=act("Save","Save print",download);
  const spin=act("Spin","Rotate",rotate,"quiet");
  const angle=name(make("input","scrub"),"Turn","Turn the lamp");
  angle.type="range";angle.min=0;angle.max=W;angle.step=1;
  const total=name(make("span"),"Total"),date=make("span");
  const title=make("strong"),address=make("span"),stampNo=make("b"),delivered=make("span");
  const question=name(make("p"),"Question"),answer=name(make("p"),"Answer");
  const first=make("span","skFrom","Eight"),second=make("span","skFrom","Kas");
  const slip=group("Letter",group("Receipt",title,stampNo),address,first,question,second,answer,delivered);
  slip.setAttribute("aria-live","polite");slip.setAttribute("aria-atomic","true");
  const hint=make("div","skHint");
  const board=group("Board",group("Counts",total,date),glass,group("Dial",spin,angle,save),hint);
  const book=group("Book",selected,slip,group("Actions",older,later),group("Actions",arrival,follow));
  const layout=group("Layout",board,book);
  modal("A sky indoors");popup.className="planetarium";body.append(layout);
  glass.setAttribute("role","img");
  const still=matchMedia("(prefers-reduced-motion: reduce)").matches;
  let then=false,pos=sent.length-1,until=cap,chosen=-1,shift=0,raf=0,hold=null,mask=0;
  const last=Array(16),firsts=Array(16),seen=Array(16);
  const mod=x=>(x%W+W)%W;
  function rng(n){return ()=>{n=(Math.imul(n,1664525)+1013904223)>>>0;return n/4294967296}}
  function dot(g,x,y,r,c){
    g.fillStyle=c;g.beginPath();g.arc(x,y,r,0,TAU);g.fill();
  }
  function draw(g,pts,c,width=1,fill=false){
    g.beginPath();
    for(let j=0;j<pts.length;j+=2)g.lineTo(pts[j],pts[j+1]);
    if(fill){g.fillStyle=c;g.fill()}else{g.lineWidth=width;g.strokeStyle=c;g.stroke()}
  }
  function halo(g,x,y,w,h,c){
    g.save();g.translate(x,y);g.scale(w,h);
    const v=g.createRadialGradient(0,0,0,0,0,1);
    v.addColorStop(0,c);v.addColorStop(1,c.slice(0,7)+"00");g.fillStyle=v;g.fillRect(-1,-1,2,2);g.restore();
  }
  function glint(g,x,y,r,c){
    draw(g,[x,y-r,x+r*.12,y-r*.14,x+r*.68,y,x+r*.12,y+r*.14,x,y+r,x-r*.12,y+r*.14,x-r*.68,y,x-r*.12,y-r*.14],c,1,true);
  }
  // A still woodcut beneath the moving projection. Every building is
  // drawn once. Windows in the reflection break up at different depths.
  function city(){
    const g=ground.getContext("2d"),rand=rng(82313);
    const sky=g.createLinearGradient(0,0,0,H);
    for(const [s,c] of [[0,"#060809"],[.37,"#101c1e"],[.69,"#596760"],[.78,"#252d29"],[1,ink]])sky.addColorStop(s,c);
    g.fillStyle=sky;g.fillRect(0,0,W,H);
    halo(g,846,743,770,290,"#e2c69991");
    for(let j=0;j<36;j++){
      const y=490+rand()*242,x=rand()*W;
      for(let n=0;n<13;n++){
        g.fillStyle="#feead60e";g.fillRect(x+rand()*130,y+rand()*24,rand()*150,1+rand()*2);
      }
    }
    const block=(x,y,w,h,c)=>{g.fillStyle=c;g.fillRect(x,y,w,h)};
    function terrace(layer){
      const dark=["#3e4944","#222c2a","#0c1415"][layer],light=["#aeb6a85c","#c8cfb18f","#e2d5b9ad"][layer];
      for(let x=-30;x<W;){
        const w=(20+rand()*56)*(1+layer*.42),h=18+rand()*75+layer*9;
        const y=715+layer*37-h-Math.pow(Math.abs(800-x)/810,2)*56;
        block(x,y,w+2,820-y,dark);
        const kind=Math.floor(rand()*5);
        if(kind<2){
          draw(g,[x-6,y+1,x+w*.42,y-21,x+w+6,y+1],dark,1,true);
          draw(g,[x-6,y,x+w*.42,y-21,x+w+6,y],light,1.7);
          block(x+w*.7,y-31,6,28,dark);block(x+w*.7-2,y-32,10,3,dark);
        }else if(kind===2){
          const a=x+w/2,b=Math.min(29,w*.4);
          dot(g,a,y,b,dark);block(a-1,y-b-18,2,24,dark);
          draw(g,[a-b,y,a-b*.62,y-b*.8,a,y-b,a+b*.62,y-b*.8],light,1.6);
        }else{
          block(x-2,y-4,w+4,5,dark);block(x,y-4,w,1.5,light);
          if(rand()<.6)block(x+6,y-36,3,34,dark);
        }
        block(x+2,y,1,h,light);
        for(let a=x+8;a<x+w-5;a+=10+layer*2)for(let b=y+10;b<798;b+=15){
          if(rand()<.6)continue;
          block(a,b,3+layer,5+layer*1.5,rand()<.33?"#f7c585d6":light);
        }
        x+=w;
      }
    }
    terrace(0);terrace(1);
    // Suspension bridge, twin pylons and distant trusses.
    for(const x of [385,1200]){
      for(const dx of [-15,15]){
        block(x+dx-6,552,12,228,"#172020");
        block(x+dx-5,553,2,172,mist);
        block(x+dx-1,527,2,32,ink);
        dot(g,x+dx,527,3,gold);
      }
      for(let y=554;y<700;y+=35){
        draw(g,[x-15,y,x+15,y,x+15,y+33,x-15,y,x-15,y+33,x+15,y],"#1b2525",4);
      }
    }
    for(const [a,b] of [[-170,385],[385,1200],[1200,1760]]){
      const rope=[];
      for(let j=0;j<=40;j++){
        const x=a+(b-a)*j/40,y=565+460*j/40*(1-j/40);
        rope.push(x,y);block(x,y,2,704-y,"#1b2220");
      }
      draw(g,rope,"#989f8a",6);draw(g,rope,ink,3.5);
    }
    block(0,700,W,13,ink);block(0,699,W,2,"#d8c59e");
    for(let x=30;x<W;x+=54)block(x,696,6,4,"#f8c685");
    terrace(2);
    // Narrow strips of water mirror the actual windows above.
    block(0,815,W,235,"#202a2b");
    for(let j=0;j<202;j++){
      const h=Math.round(j*.8),dx=(rand()-.5)*(14+h*.55);
      g.globalAlpha=.33+rand()*.51;
      g.drawImage(ground,0,813-h,W,1,dx,815+j,W,1);
    }
    g.globalAlpha=1;
    for(let j=0;j<1350;j++){
      const c=rand()<.75?"#070b0acc":rand()>.72?"#ffbc72aa":"#dddec842";
      block(rand()*W,816+rand()*204,rand()*40+4,rand()*2+1,c);
    }
    for(const x of [120,316,1205,1450])for(let n=0;n<48;n++){
      block(x+rand()*48-35,816+rand()*107,rand()*18+6,1.8,"#fbd09a92");
    }
    const fade=g.createLinearGradient(0,873,0,H);
    fade.addColorStop(0,"#090c0d00");fade.addColorStop(1,"#06080a");
    block(0,873,W,180,fade);
    // The two readers on a shared landing. The bright contour is cut
    // out of the far bank's reflected light.
    const jetty="#040708",rim="#e5ce9c";
    block(361,974,850,100,jetty);block(357,972,858,3,rim);
    for(let x=380;x<1200;x+=32)block(x,982,2,55,"#bda38530");
    for(const x of [426,516,1084,1174]){
      block(x-8,903,16,71,jetty);block(x-11,904,22,4,rim);
      draw(g,[x-4,913,x-4,966],mist,2);
    }
    for(const offset of [0,18])draw(g,[5,867+offset,202,929+offset,425,914+offset,524,936+offset,633,928+offset],jetty,5);
    draw(g,[1092,918,1178,914,1362,948,1598,901],jetty,5);
    function watcher(x,y,curl,lean){
      g.save();g.beginPath();g.rect(0,0,W,974);g.clip();g.translate(x,y);g.scale(lean,1);
      const outline=[-82,969-y,-78,128,-80,116,-70,81,-62,78,-62,70,-52,62,-20,46,-19,19,18,14,23,39,39,54,56,59,66,72,73,107,78,129,84,149,82,974-y];
      draw(g,outline,rim,5);draw(g,outline,jetty,1,true);
      const folds=[[-62,80,-42,69,-53,81,-64,104],[-76,134,-68,94,-71,124],[-59,134,-57,112,-47,105],[-24,56,-8,69,22,56],[37,57,54,70,62,94],[38,113,46,107,51,91,58,110,57,131],[63,92,65,105,73,133]];
      for(const path of folds)draw(g,path,"#d6c59851",1.8);
      draw(g,[-60,73,-35,58,-9,63,31,50,56,61,28,68,3,78,-18,71,-38,67,-60,73],"#debf905d",2.5);
      if(curl){
        const head=[-54,81,-48,40,-43,19,-37,-11,-26,-29,-9,-39,16,-33,32,-20,39,4,41,29,57,57,46,83,26,104,2,91,-27,112];
        draw(g,head,jetty,1,true);
        for(let j=0;j<33;j++){
          const cx=rand()*71-35,cy=rand()*87,sz=rand()*8+7;
          dot(g,cx,cy,sz,jetty);
        }
        // Irregular locks fall from a common parting and fan outward.
        for(let j=0;j<27;j++){
          const b=j/26,t=2*b-1,root=t*23,x=t*36;
          const end=64+rand()*46-Math.abs(t)*6;
          let y=-38+t*t*14+rand()*4,off=0,k=0;
          g.beginPath();g.moveTo(root,y);
          g.bezierCurveTo(root+t*16+8,y+4,root+t*14-5,-17,x,-10);y=-10;
          while(y<end){
            y+=17+rand()*10;off=(k++%2?1:-1)*(2+rand()*8);

            const xc=x+Math.sin(y*.075+b*4)*6+t*(y*.11);
            g.bezierCurveTo(xc+off,y-11,xc-off,y-8,xc+off*.4,y);
          }
          g.lineWidth=rand()*1.6+.9;g.strokeStyle=j%4?"#d9bd906c":rim;g.stroke();
        }
        draw(g,[-9,-37,-23,-32,-28,-24,-37,-18,-40,-6],rim,2);
      }else{
        const bob=[-39,35,-35,1,-32,-18,-17,-32,4,-35,27,-26,37,-9,41,14,48,32,33,28,39,38,24,35,12,41,-23,43,-18,36,-32,44,-28,34];
        draw(g,bob,rim,2.6);draw(g,bob,jetty,1,true);
        for(let j=-32;j<36;j+=3){
          const tail=24+rand()*16;
          g.beginPath();g.moveTo(3+j*.18,-33);
          g.bezierCurveTo(j,-27+Math.abs(j)*.25,j*.9,8,j*1.15+2,tail);
          g.lineWidth=j%4?1.25:2.2;g.strokeStyle=j%4?"#f6e3bc40":"#f6e3bc83";g.stroke();
        }
        draw(g,[-33,5,-25,1,-17,3,-7,1,13,4,22,2,36,7],"#e8d5a253",2.8);
      }
      g.restore();
    }
    halo(g,800,865,250,130,"#e4c49036");
    watcher(719,814,true,1);watcher(875,838,false,-1);
    // A tiny wound mouse waits on the landing.
    halo(g,982,958,76,56,"#f1cb805f");
    g.fillStyle=jetty;g.beginPath();g.ellipse(982,963,25,11,0,0,TAU);g.fill();g.strokeStyle=rim;g.lineWidth=1.5;g.stroke();
    draw(g,[959,963,948,961,941,955,939,945,947,949],"#ba986c",1.5);
    draw(g,[990,957,1014,968,989,970],jetty,1,true);dot(g,994,953,6,jetty);
    draw(g,[981,955,981,940,973,935,974,930,982,934,989,930,991,936,981,940],rim,2.2);
    dot(g,1001,964,1.9,gold);
    const dust=shade.getContext("2d");
    for(let i=0;i<47000;i++){
      dust.fillStyle=rand()>.5?"#e4eee512":"#04091329";
      dust.fillRect(rand()*W,rand()*H,rand()*1.5+.5,1.5);
    }
  }
  // Eight cut each figure around the first hole from that district.
  // Later answers add a fringe of needle marks to the circumference.
  const figures=[
    [[-51,23,-29,49,35,49,52,23,-51,23],[-7,21,-7,-50,34,7,-7,7],[-14,-34,-44,8,-14,8,-14,-34]],
    [[-53,6,-37,39,31,39,46,6,-53,6],[43,8,59,7,61,20,32,30],[-26,-8,-16,-21,-28,-34,-19,-50],[11,-9,21,-22,9,-32,19,-45]],
    [[-56,0,-30,-20,15,-27,45,1,15,27,-27,18,-56,0],[41,1,63,-18,63,19,41,1],[-5,-23,14,-44,19,-21],[-23,-10,-14,1,-25,15]],
    [[-38,-6,12,-18,46,-51,46,30,12,-1,-39,8,-38,-6],[-30,7,-24,42,-7,42,-16,4],[59,-25,66,-10,59,6]],
    [[-12,49,-27,18,-18,-19,13,-38,47,-43,40,-10,25,23,-12,49],[-41,55,-13,22,15,-5,46,-43],[-11,18,-5,-18],[-8,17,21,14]],
    [[-51,-10,-28,-44,30,-44,54,-10,0,48,-51,-10],[-51,-10,54,-10],[-28,-44,-17,-10,0,48,19,-10,30,-44],[-17,-10,0,-44,19,-10]],
    [[-32,-40,11,-51,41,-22,36,9,12,28,-27,21,-42,-8,-32,-40],[-8,26,-10,55,8,55,9,26],[-21,-3,14,-33],[-9,5,17,-18]],
    [[0,-56,12,-16,53,-15,22,9,34,48,0,25,-36,49,-23,9,-54,-13,-12,-16,0,-56]],
    [[-48,-22,47,-22],[0,-41,0,44],[-22,44,22,44],[-40,-22,-59,18,-19,18,-40,-22],[37,-22,17,18,58,18,37,-22]],
    [[-35,-43,-7,-37,12,-46,34,-40,43,-23,32,3,24,46,12,52,1,11,-19,50,-29,44,-32,13,-46,-23,-35,-43]],
    [[-51,14,-41,-11,-28,-19,2,-2,35,-18,55,-2],[0,-5,-5,-34,17,-47,35,-41,14,-21,0,-18],[-50,39,-34,28,-6,42,25,26,55,42]],
    [[-51,-32,51,-32,51,37,-51,37,-51,-32],[-51,-32,0,11,51,-32],[-51,37,-13,2],[51,37,14,2]],
    [[-22,-45,5,-31,-4,-7,-28,4,-51,-13,-48,-37,-22,-45],[-7,-3,42,44,55,30,44,19,34,28,22,15,31,5]],
    [[-26,-52,26,-52,26,-34,10,-30,10,-7,42,20,33,45,-35,45,-44,20,-10,-7,-10,-30,-26,-34,-26,-52],[-33,14,-10,23,23,11,36,20]],
    [[-52,33,-33,13,-27,-27,-5,-40,19,-37,34,-14,38,12,52,33,-52,33],[-13,34,0,52,12,34],[-5,-42,0,-56,7,-41]],
    [[-60,17,-19,-31,0,-51,54,10,16,-2,0,55,-14,0,-60,17],[-17,-27,0,-10,23,-27],[0,-11,0,49]]
  ];
  const centers=[[96,120],[316,190],[526,96],[691,185],[886,120],[1099,190],[1303,121],[1480,157],
    [146,359],[345,448],[546,332],[786,429],[989,370],[1178,453],[1330,307],[1513,394]];
  const pins=d=>{
    const [x,y]=centers[d],i=firsts[d];if(i<0)return [x,y];
    return [x+(e(i,77)*19%27-13),y+(e(i,1)%39-19)];
  };
  function pierce(){
    const g=holes.getContext("2d"),rnd=rng(719);
    g.clearRect(0,0,W,H);
    for(let n=0;n<3240;n++){
      const x=rnd()*W;
      const y=n<1400?rnd()*589:265+131*Math.cos(x/W*TAU)+133*(rnd()+rnd()+rnd()-1.5);
      const r=n%89===0?2.1:.5+1.15*rnd();
      dot(g,x,y,r,n%7===0?"#faefd3aa":"#cfeddf47");
    }
    for(let n=0;n<27;n++){
      const x=rnd()*W,y=rnd()*467;
      draw(g,[x,y,x+10+25*rnd(),y-5-rnd()*10],"#dedeb450",1.4);
    }
    // Amber holes correspond to one actual delivery. A small arc from
    // the previous district is etched only when the next hole exists.
    const order=firsts.map((_,d)=>d).filter(d=>firsts[d]>=0).sort((a,b)=>firsts[a]-firsts[b]);
    for(let n=1;n<order.length;n++){
      let [x,y]=pins(order[n-1]),[xx,yy]=pins(order[n]);
      if(xx-x>W/2)xx-=W;if(x-xx>W/2)xx+=W;
      for(const dx of [-W,0,W]){
        g.save();g.translate(dx,0);
        g.beginPath();g.moveTo(x,y);g.quadraticCurveTo((x+xx)/2,Math.max(23,(y+yy)/2-90),xx,yy);
        g.lineWidth=1.2;g.strokeStyle="#d5aa6f5e";g.setLineDash([3,9]);g.stroke();g.restore();
      }
    }
    for(let d=0;d<16;d++){
      const [u,v]=pins(d),i=firsts[d];
      if(i<0){
        g.beginPath();g.arc(u,v,8,0,TAU);g.lineWidth=1.7;g.strokeStyle="#adbaad6e";g.stroke();continue;
      }
      const pick=d===chosen,c=pick?gold:parchment;
      g.save();g.translate(u,v);
      if(pick){
        halo(g,0,0,112,112,"#ed873738");
        g.strokeStyle="#f9a965a0";g.lineWidth=1.7;g.beginPath();g.arc(0,0,87,0,TAU);g.stroke();
        for(let j=0;j<4;j++){draw(g,[0,80,0,94],gold,3);g.rotate(PI/2)}
      }
      halo(g,0,0,54,54,pick?"#f6935152":"#e8f3e421");
      const n=seen[d]-1;
      for(let j=0;j<n;j++){
        const a=-PI/2+TAU*j/Math.max(n,20),dx=Math.cos(a),dy=Math.sin(a);
        draw(g,[dx*74,dy*74,dx*80,dy*80],c,1.9);
      }
      const r=rng(e(i,77)*9157+i),alpha=(r()-.5)*.29;
      g.rotate(alpha);g.lineCap="round";g.lineJoin="round";
      for(const path of figures[d]){
        draw(g,path,pick?"#ffc18a":"#dcd8bdc9",pick?2.85:2.1);
        for(let j=0;j<path.length;j+=2){
          const x=path[j],y=path[j+1],size=2+r()*1.45;
          dot(g,x,y,size+2,"#070c0f");dot(g,x,y,size,c);
        }
      }
      const [x,y]=figures[d][0];
      halo(g,x,y,28,28,pick?"#ff9e5fd9":"#e7fbd5ae");
      glint(g,x,y,pick?28:22,c);dot(g,x,y,4,parchment);
      g.restore();
    }
  }
  function project(){
    ctx.drawImage(ground,0,0);
    const s=Math.round(shift);ctx.drawImage(holes,s,0);ctx.drawImage(holes,s-W,0);
    ctx.drawImage(shade,0,0);
    angle.value=s;angle.setAttribute("aria-valuetext",Math.round(s*360/W)+" degrees");
  }
  function stop(){cancelAnimationFrame(raf);raf=0;spin.textContent=still?"Turn":"Rotate";spin.setAttribute("aria-pressed","false")}
  function rotate(){
    if(raf){stop();return}
    if(still){shift=mod(shift+200);project();return}
    let t=performance.now();
    const frame=ms=>{
      if(!intact()){stop();return}
      shift=mod(shift+Math.min(80,ms-t)*.045);t=ms;project();raf=requestAnimationFrame(frame);
    };
    spin.textContent="Pause";spin.setAttribute("aria-pressed","true");raf=requestAnimationFrame(frame);
  }
  function refresh(){
    if(!intact())return;
    stop();
    const i=sent[pos];
    until=then?i:cap;mask=e(until,79);last.fill(-1);firsts.fill(-1);seen.fill(0);
    for(let n=0;n<sent.length&&sent[n]<=until;n++){
      const d=e(sent[n],81);if(!seen[d])firsts[d]=sent[n];
      last[d]=n;seen[d]++;
    }
    const stars=seen.filter(Boolean).length;
    total.textContent=stars+" / 16 stars";date.textContent=stamp(e(until,1));
    selected.replaceChildren();
    for(let d=0;d<16;d++)if(mask&(1<<d)){
      selected.add(new Option(districts[d]+"  ·  "+seen[d]+(seen[d]===1?" letter":" letters"),d));
    }
    older.disabled=pos<=0;later.disabled=pos+1>=sent.length;
    selected.hidden=arrival.hidden=later.parentNode.hidden=!sent.length;
    if(sent.length){
      chosen=e(i,81);selected.value=chosen;
      const room=rooms[e(i,77)],letter=mouseLetter(i);
      title.textContent=districts[chosen];address.textContent=room.code+"   ·   "+room.name;
      stampNo.textContent=pad(pos+1)+" / "+pad(sent.length);
      question.textContent=letter.question;answer.textContent=letter.answer;
      delivered.textContent="Delivered   /   "+stamp(e(i,1))+"   ·   Step "+(i+1);
      arrival.textContent=then?"Restore sky":"Sky on arrival";
      arrival.setAttribute("aria-pressed",String(then));arrival.disabled=!then&&i===cap;
      follow.textContent="Replay trip "+e(i,82);
      hint.textContent=then?"Only stars lit by the time this letter arrived are visible.":"Tap a figure to read its latest letter. Drag the sky to turn the lamp. Each short mark around a figure is another reply.";
      const x=mod(pins(chosen)[0]+shift);
      if(x<100||x>W-100)shift=mod(W/2-pins(chosen)[0]);
    }else{
      title.textContent="The uncut paper";address.textContent="Warm Wall";stampNo.textContent="00";
      first.hidden=second.hidden=true;
      question.textContent="Eight has rolled a sheet of paper round the lamp.";
      answer.textContent="When the mouse brings a reply home, a star will shine through the holes Kas made. Each district has its own shape.";
      hint.textContent="Give them more time apart to see a first star.";
    }
    glass.setAttribute("aria-label",total.textContent+" over the roofs of Aethelgard"+(chosen<0?"":". Selected district "+districts[chosen]));
    pierce();project();
  }
  function choose(n){if(n<0||n>=sent.length)return;pos=n;refresh();tinNote(chosen,0,chosen/12-.625)}
  function jump(){
    if(!intact())return;
    const i=sent[pos]??cap;stop();popup.addEventListener("close",()=>openMouse(i),{once:true});popup.close();
  }
  function download(){
    if(!intact())return;
    stop();
    const print=canvas(),lines=[],g=print.getContext("2d");
    for(const s of [question.textContent,answer.textContent]){
      g.font="36px Georgia,serif";let line="";
      for(const word of s.split(/\s+/)){
        if(g.measureText(line+" "+word).width>1250){lines.push(line);line=""}
        line+=(line?" ":"")+word;
      }
      lines.push(line);lines.push(null);
    }
    print.height=H+(sent.length?303+lines.length*49:170);
    g.fillStyle=ink;g.fillRect(0,0,W,print.height);g.drawImage(glass,0,0);
    const label=(x,y,line,font,color)=>{g.fillStyle=color;g.font=font;g.fillText(line,x,y)};
    label(58,H+85,"A SKY INDOORS","72px Poster,sans-serif",parchment);
    g.textAlign="right";label(W-58,H+75,total.textContent+"    /    "+date.textContent,"30px Mono,monospace",gold);
    g.textAlign="left";
    if(sent.length){
      draw(g,[58,H+124,W-58,H+124],"#525348",2);
      label(58,H+183,title.textContent.toUpperCase()+"   /   "+address.textContent,"30px Mono,monospace",mist);
      let y=H+260,who="EIGHT";
      for(const line of lines){
        if(line===null)who="KAS";
        else{
          if(who)label(58,y,who,"30px Mono,monospace",gold);who="";
          label(224,y,line,"36px Georgia,serif",parchment);
        }
        y+=49;
      }
      label(58,print.height-52,"LETTER "+stampNo.textContent+"    /    "+delivered.textContent,"26px Mono,monospace",mist);
    }
    const a=make("a");a.href=print.toDataURL("image/png");a.download="A-Sky-Indoors-"+(until+1)+"-"+(pos+1)+".png";a.click();
  }
  selected.onchange=()=>choose(last[+selected.value]);
  angle.oninput=()=>{stop();shift=+angle.value;project()};
  glass.onpointerdown=ev=>{
    if(!ev.isPrimary||ev.button!==0)return;
    stop();glass.setPointerCapture(ev.pointerId);hold=[ev.pointerId,ev.clientX,ev.clientY,shift,false];
  };
  glass.onpointermove=ev=>{
    if(!hold||ev.pointerId!==hold[0])return;
    const dx=ev.clientX-hold[1];
    if(hold[4]||Math.abs(dx)>5){hold[4]=true;shift=mod(hold[3]+dx*W/glass.clientWidth);project()}
  };
  glass.onpointercancel=()=>{hold=null};
  glass.onpointerup=ev=>{
    if(!hold||ev.pointerId!==hold[0])return;
    const moved=hold[4]||Math.abs(ev.clientY-hold[2])>6;hold=null;
    if(moved||!intact())return;
    const box=glass.getBoundingClientRect(),x=mod((ev.clientX-box.left)*W/box.width-shift),y=(ev.clientY-box.top)*H/box.height;
    let near=104,n=-1;
    for(let d=0;d<16;d++)if(last[d]>=0){
      const [u,v]=pins(d),dx=Math.abs(u-x),dist=Math.hypot(Math.min(dx,W-dx),v-y);
      if(dist<near){near=dist;n=last[d]}
    }
    choose(n);
  };
  popup.addEventListener("close",stop,{once:true});city();refresh();popup.scrollTop=0;
}
