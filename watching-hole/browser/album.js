// Our story. A binding of the player's own journal. The cursor, not the end
// of the tape, is the cut. No page, caption or cross-reference can cross it.
function openAlbum(){
  if(!api||popup.open||f(2048)||read(154))return;
  const end=read(4),memories=new Map();
  const shelter="The Warm Wall",bell="The Night Bell",post="The Night Post",
    chair="Six Minutes",bridge="The Second Address",boat="The Night Ferry",table="The Fourth Place";
  let planted=0,letters=0,wing="",chapter=shelter;
  const seats=["The burnt corner","Two sugars","A paper boat","The other end"];
  const sources=["blanket","spoon","punch","bell"];
  const finalSix=read(51),finalFerry=read(67),placed=read(83);
  // Keep a bounded set of turning points, including optional detours.
  // Only inspect commands and their own events in this linear pass.
  for(let t=0;t<=end;t++){
    const c=read(20,t),r=read(21,t);
    const save=(key,name,part=chapter,back="",mode=0,replace=false)=>{
      if(replace||!memories.has(key))memories.set(key,{t,key,name,part,back,mode});
    };
    if(t===0)save("blanket","The folded blanket");
    if(c===535)save("night","At 02:14",shelter,"blanket");
    if(r===0&&(c===516||c>=520&&c<523)&&(read(24,t)&8192))save("cloth","Above the lamp",shelter,"night");
    if(c===526)save("water","Under the bench",shelter,"blanket");
    if(c===522){
      if(memories.has("bell")&&!memories.has("reply")&&read(15))save("reply","The answer",bell,"bell",5);
      else if(r===3)save("knocks","Three knocks",shelter);
    }
    if(c===531){
      if(r===0&&(read(24,t)&16384))save("cloth","The third stitch",shelter,"night");
      if(r===5)save("drawer","Drawer Nine",shelter);
      if(r===6)save("screen","The woman on the bench",shelter,"knocks");
      if(r===12)save("phone","Half a photograph",shelter);
      if(r>=16)save("copper","Under the plaster",districts[Math.floor((r-16)/31)]);
    }
    if(c>=536&&c<=540)save("switch","The last door",shelter,"drawer");
    if(c===542)save("home","Take me home",shelter,"blanket");
    if(c===534&&r===0&&(read(24,t)&4096))save("latch","From the inside",shelter,"home");
    if(c===541)save("rain","A tin of peas",shelter,"copper");
    if(c>=700&&c<=705)save("pool"+c,["The left shoe","The last drop","Chalk on tile","The empty chair","A swim with Eight","The dry passage"][c-700],"The Deep End",c===700?"home":"pool"+Math.min(c-1,703));
    if(c===707)save("cage","A passage through","Service doors");
    if(c===671)save("print","The teeth of the wheels","Service doors");
    if(c===544||c===675)save("ticket","A ticket in the light",post);
    if((c>=545&&c<=547||c>=676&&c<=678)&&(read(24,t)&8)){
      letters++;
      if(letters===1)save("mail","For Eight",post,"drawer");
      if(letters===4)save("corners","Four brass corners",post,"mail");
    }
    if(c>=548&&c<=550)save("lock","A lock of her own",post,"corners",6,true);
    if(c===551)save("caller","The visitor",post,"lock",6,true);
    if(c===569)save("work","The last letter",post,"mail",6);
    if(isAway(c)){
      // One absence may cover several events. Preserve the scene the
      // player returned to, rather than picturing an unobserved interval.
      let last=0;
      for(let k=0;k<48;k++){
        const event=api.away_event(t,k,0);
        if(event<0)break;
        last=event;
      }
      if(last===9)save("door","Six minutes later",chair,"knocks");
      else if(last===5)save("bell","The line through the wall",bell,"knocks",5);
      else if(last===6)save("alone","A walk of her own",bell,"reply",1);
    }
    if(c===570){chapter=chair;save("chair","The chair",chair,"home")}
    if(c>=573&&c<=575&&finalSix>=5)save("spoon","A teaspoon",chair,"blanket",0,true);
    if(c===577)save("seam","The needle",chair,"cloth");
    if(c===580)save("door","One knock",chair,"knocks");
    if(c===582)save("tea","Tea for two",chair,"spoon");
    if(c===583){chapter=bridge;save("saucer","The saucer",bridge,"tea")}
    if(c===586)save("bridges","Four bridges",bridge);
    if(c>=587&&c<=590)wing=["The laundry","The cinema","The glasshouse","The terminus"][c-587];
    if(c===596)save(wing,wing,bridge,"bridges");
    if(c===602)save("eight","Eight",bridge,"drawer");
    if(c===603||c===604)save("key",c===603?"The only key":"A second key",bridge,"saucer");
    if(c===607)save("letter","In Eight’s hand",bridge,"eight");
    if(c===608){chapter=boat;save("passenger","One passenger left",boat,"letter")}
    if(c===609)save("fare","In the toe of a boot",boat,"drawer");
    if(c===610)save("quay",districts[(r-39)/31],boat,"key");
    if(c===630)save("sound"+r,districts[(r-39)/31],boat,"quay");
    if(c>=632&&c<=639&&finalFerry>=7)save("ten","Ten",boat,"drawer",0,true);
    if(c===641||c===642)save("punch",c===641?"The stub":"Ten minutes",boat,c===641?"fare":"door");
    if(c===643)save("landing",r?"The wheelhouse":"Supper",boat,"tea");
    if(c===712&&!r)save("hotpipe","The second cup","The Hours Between");
    if(c===740)save("visitor8","The wet coat","The Second Cup","hotpipe");
    if(c===741)save("visitTea","While the tea is hot","The Second Cup","visitor8");
    if(c===742||c===743)save("remains","What she left","The Second Cup","visitTea");
    if(c===746)save("gap","The gap","The Second Cup","remains");
    if(c>=747&&c<=750)save("third","A place for you","The Second Cup","gap");
    if(c>=722&&c<=727)save("seed"+c,["Three pips","The trough","Water on a thread","Paper wings","The pear","Two halves"][c-722],"Salt Orchard",c===722?"hotpipe":"seed"+(c-1));
    if(c===723){
      planted++;
      if(planted===16)save("orchard","Which one?","Sixteen Trees","seed723",30);
      else if(planted===2||planted===8)save("bed"+planted,rooms[r].name,"Sixteen Trees","seed723",30);
    }
    if(c===645){chapter=table;save("invitation","An extra place",table,"landing")}
    if(c===646)save("plank","Across the beds",table,"chair");
    if(c===647)save("glass","The glass",table,"screen");
    if(c===648&&placed===15&&read(81)!==5)save("settings","The last chair",table,"plank",0,true);
    // The last accepted placement at a filled seat is the successful one.
    if(c>=653&&c<=656){
      const owner=read(84,c-653);
      if(placed&(1<<owner)){
        const source=owner===3?read(15)?"reply":read(46)===3?"lock":read(40)?"mail":"passenger":
          owner===0&&memories.has("cloth")?"cloth":sources[owner];
        save("place"+owner,seats[owner],table,source,0,true);
      }
    }
    if(c===657){
      if(!memories.has("seat"))save("seat","One empty chair",table,"chair");
      else save("palm","Your side",table,memories.has("cloth")?"cloth":"screen");
    }
    if(c===658||c===659)save("answer",c===658?"One knock":"The cloth",table,"door");
    if(c===660)save("four","The fourth place",table,"blanket");
    if(c===661)save("after","The mending",table,"blanket");
    if(c===521&&t===end&&read(81)>=12&&!r&&!read(1))save("call",tableTitle(),table,"after");
  }
  // Bind the first instance of each activity and each step of the
  // chime, even when they happen inside a single unobserved day.
  for(let i=0;i<read(181);i++){
    const k=api.episode(i,4),result=api.episode(i,17);
    const flags=api.episode(i,78);
    if(flags>=0&&(flags&32)){
      const id=api.episode(i,81);
      memories.set("star"+id,{t:api.episode(i,0),episode:i,key:"star"+id,star:true,
        name:districts[id],part:"The Tin Mouse",back:"",mode:0});
    }
    const key="life"+k+([4,5,6].includes(k)?"-"+result:"");
    if(!memories.has(key))memories.set(key,{t:api.episode(i,0),episode:i,key,
      name:lifeTitle(i),part:"A Life of Her Own",back:k===6&&result>1?"life6-"+(result-1):"",mode:0});
  }
  const current=read(0),here=rooms[current];
  const featured=new Set([...memories.values()].filter(p=>p.episode===undefined).map(p=>p.t));
  for(const [t] of myLines)if(t<=end&&!featured.has(t)){
    memories.set("note"+t,{t,key:"note"+t,name:rooms[read(21,t)].name,part:"Your side of the glass",mode:0,back:""});
  }
  const pages=[...memories.values()].sort((a,b)=>a.t-b.t||(b.episode===undefined)-(a.episode===undefined)||(a.episode||0)-(b.episode||0));
  if(pages.at(-1).t!==end||(pages.at(-1).episode!==undefined&&!pages.some(p=>p.t===end&&p.episode===undefined))){
    const title=tableHere()?tableTitle():atFerry()?ferryTitle():here.name;
    pages.push({t:end,key:"here",name:title,part:current>=512?post:chapter,back:"",mode:0});
  }

  // Lossless indexed PNG. A single stored DEFLATE block holds all 480 rows.
  // Keep the exact ink of the screen without carrying a canvas or a script
  // in the downloaded book. Each image costs under 65 kB including base64.
  const crcTable=Uint32Array.from({length:256},(_,n)=>{
    for(let i=0;i<8;i++)n=(n&1)?(n>>>1)^0xedb88320:n>>>1;
    return n;
  });
  function printFrame(addr){
    const n=101*480,out=new Uint8Array(n+86),dv=new DataView(out.buffer);
    let offset=0;
    function byte(v){out[offset++]=v}
    function long(v){dv.setUint32(offset,v);offset+=4}
    function chunk(type,length,emit){
      long(length);
      const from=offset;
      for(const ch of type)byte(ch.charCodeAt(0));
      emit();
      let crc=-1;
      for(let i=from;i<offset;i++)crc=(crc>>>8)^crcTable[(crc^out[i])&255];
      long(~crc);
    }
    long(0x89504e47);long(0x0d0a1a0a);
    chunk("IHDR",13,()=>{long(800);long(480);[1,3,0,0,0].forEach(byte)});
    chunk("PLTE",6,()=>[244,240,226,4,5,4].forEach(byte));
    chunk("IDAT",n+11,()=>{
      [120,1,1,n,n>>8,~n,(~n)>>8].forEach(byte);
      let a=1,b=0;
      for(let row=0;row<480;row++){
        byte(0);b+=a;
        for(let x=0;x<100;x++){
          const v=U[addr++];byte(v);a+=v;b+=a;
        }
        a%=65521;b%=65521;
      }
      long((b<<16)|a);
    });
    chunk("IEND",0,()=>{});
    if(out.toBase64)return "data:image/png;base64,"+out.toBase64();
    let raw="";
    for(let j=0;j<offset;j+=8192)raw+=String.fromCharCode(...out.subarray(j,Math.min(offset,j+8192)));
    return "data:image/png;base64,"+btoa(raw);
  }
  // The temporary recalls run synchronously. Restore the game cursor and
  // framebuffer even if a page cannot be produced. No play or save call.
  // Decode one illustration on opening, the rest only as needed.
  const leaves=pages.map((p,i)=>({...p,earlier:pages.findIndex((q,j)=>j<i&&q.key===p.back)}));
  function prepare(batch){
    if(batch.every(p=>p.frame))return true;
    try{
      for(const p of batch){
        if(p.frame)continue;
        if(api.recall(p.t)!==1||f(2048))throw Error("Unavailable memory");
        if(p.episode!==undefined){
          const k=p.episode,room=rooms[api.episode(k,3)],addr=api.life_frame(k,4);
          if(!addr||!room)throw Error("Unavailable hour");
          if(p.star){
            const letter=mouseLetter(k);
            p.words="Eight   “"+letter.question+"”   Kas   “"+letter.answer+"”";
          }else p.words=lifeLine(k);
          p.where=p.star?rooms[api.episode(k,77)].code:room.code;p.when=stamp(api.episode(k,1));
          p.frame=printFrame(addr);continue;
        }
        const room=rooms[read(0)],view=room.views[read(1)];
        p.words=p.key==="orchard"?orchardLetter(read(0)):text(api.turn_text(p.t))||view.purpose;
        p.where=room.code;p.when=stamp(read(3));
        p.frame=printFrame(api.frame(p.mode));
      }
      return true;
    }catch(e){
      keep.disabled=true;
      sheet.replaceChildren(make("div","albumLeaf","This page came loose. Your journal is still intact."));
      return false;
    }finally{api.recall(end);api.frame(activeMode)}
  }

  function leaf(n){
    const p=leaves[n],article=make("article","albumLeaf");
    article.id="memory"+n;article.dataset.turn=p.t;
    const image=new Image(800,480);
    image.alt=p.part+" · "+p.name+" · "+p.where;
    image.src=p.frame;
    const border=make("div","albumPrint"),copy=make("div","albumCopy"),line=make("div","albumRule");
    border.append(image);
    line.append(make("span","",p.part),make("span","",pad(n+1)+" / "+pad(leaves.length)));
    copy.append(make("h2","",p.name),make("p","",p.words));
    if(p.episode===undefined&&myLines.has(p.t)){
      const q=make("aside","myMargin");
      q.append(make("b","","Your side of the glass"),make("span","",myLines.get(p.t)));
      copy.append(q);
    }
    if(p.earlier>=0){
      const back=make("a","albumThread","↶  "+pad(p.earlier+1)+"  ·  "+leaves[p.earlier].name);
      back.setAttribute("href","#memory"+p.earlier);
      back.onclick=e=>{e.preventDefault();show(p.earlier);index.focus()};
      copy.append(back);
    }
    const base=make("div","albumRule albumStamp");
    base.append(make("span","",p.when),make("span","",p.where+"  ·  Turn "+p.t));
    article.append(line,border,copy,base);
    return article;
  }
  function download(){
    if(!prepare(leaves))return;
    const top=make("header"),contents=make("details");
    top.append(make("small","","THE WATCHING HOLE    /    09-K"),make("h1","","Our story"));
    contents.append(make("summary","",leaves.length+(leaves.length===1?" page":" pages")+"   ·   Through turn "+end));
    for(const [i,p] of leaves.entries()){
      const link=make("a","",pad(i+1)+"   "+p.name);
      link.setAttribute("href","#memory"+i);contents.append(link);
    }
    top.append(contents);
    const html=['<!doctype html><html lang="en"><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>Our story · The Watching Hole</title>',
      '<style>',albumPaper(),'</style><body>',top.outerHTML];
    for(let i=0;i<leaves.length;i++)html.push(leaf(i).outerHTML);
    html.push('</body></html>');
    const a=make("a");a.href=URL.createObjectURL(new Blob(html,{type:"text/html;charset=utf-8"}));
    a.download="Our-story-turn-"+end+".html";
    a.click();setTimeout(()=>URL.revokeObjectURL(a.href),30000);
  }

  let page=leaves.length-1;
  modal("Our story",true);popup.className="album";
  const bar=make("div","albumBar"),index=make("select","control"),sheet=make("div","albumPage"),actions=make("div","albumActions");
  const prev=button("‹",()=>show(page-1),"quiet"),next=button("›",()=>show(page+1),"quiet");
  const keep=button("Save book",download,"primary");
  const recall=button("View turn",()=>{
    const target=leaves[page].t,k=leaves[page].episode;
    if(k!==undefined)popup.addEventListener("close",()=>openFootsteps(k),{once:true});
    popup.close();mapPast=pastBell=false;tab="past";seek(target);
  },"control");
  prev.id="albumPrev";next.id="albumNext";index.id="albumIndex";keep.id="albumExport";recall.id="albumRecall";
  prev.setAttribute("aria-label","Previous page");next.setAttribute("aria-label","Next page");
  index.setAttribute("aria-label","Choose a memory");
  sheet.setAttribute("aria-live","polite");
  leaves.forEach((p,i)=>index.append(new Option(pad(i+1)+"   ·   "+(myLines.has(p.t)?"✎  ":"")+p.name,String(i))));
  index.onchange=()=>show(+index.value);
  function show(i){
    if(i<0||i>=leaves.length||!prepare([leaves[i]]))return;
    page=i;index.value=String(i);
    sheet.replaceChildren(leaf(i));
    prev.disabled=i===0;next.disabled=i===leaves.length-1;
    recall.textContent="View turn "+leaves[i].t;
    sheet.scrollTop=0;
  }
  const key=e=>{
    if(e.target===index||e.ctrlKey||e.altKey||e.metaKey)return;
    const dest={ArrowLeft:page-1,ArrowRight:page+1,Home:0,End:leaves.length-1}[e.key];
    if(Number.isInteger(dest)){e.preventDefault();show(dest)}
  };
  popup.addEventListener("keydown",key);
  popup.addEventListener("close",()=>{
    popup.removeEventListener("keydown",key);
    if(!popup.open&&popup.classList.contains("album"))body.replaceChildren();
  },{once:true});
  bar.append(prev,index,next);
  actions.append(button("First page",()=>show(0),"quiet"),recall,keep);
  body.append(bar,sheet,actions,make("div","albumHint","Save all "+leaves.length+(leaves.length===1?" page":" pages")+" as a printable offline HTML book."));
  show(page);
}

// Standalone, script-free edition. No game code, tape or hidden pages.
function albumPaper(){return `
*{box-sizing:border-box}
body{background:#171812;color:#eee8d9;margin:0 auto;padding:0 3vw 40px;max-width:860px;font:19px/1.5 Georgia,serif}
header{padding:30px 0 16px}
h1,h2,p{margin:0;font-weight:normal}
h1{font-size:clamp(54px,9vw,95px);line-height:1.2}
small,.albumRule,summary,a{font:13px/1.55 monospace;letter-spacing:.055em}
small,summary{color:#fa9969}
summary{cursor:pointer;padding:8px 0}
a{display:block;padding:5px 0;color:inherit;text-underline-offset:4px}
.albumLeaf{padding:clamp(15px,4vw,36px);margin-bottom:24px;background:#f1ebd9;color:#1b1b16}
.albumRule{display:flex;justify-content:space-between;gap:10px;color:#8b361c;text-transform:uppercase;font-size:clamp(10px,2vw,13px)}
.albumStamp{border-top:1px dashed #918875;padding-top:12px;margin-top:25px;color:#514d40;letter-spacing:.02em}
img{display:block;width:100%;height:auto;margin:18px auto;outline:1px solid #6f6a5e;outline-offset:3px}
h2{font-size:clamp(32px,5.5vw,56px);line-height:1.08;margin:28px 0 14px;letter-spacing:-.025em}
p{font-size:clamp(19px,3.2vw,26px);text-wrap:pretty}
.albumThread{color:#883517;margin-top:16px;width:fit-content}
.myMargin{border-left:2px solid #a14823;padding-left:12px;margin-top:14px;font-style:italic;font-size:19px;overflow-wrap:anywhere}
.myMargin b{display:block;color:#883517;font:11px monospace;text-transform:uppercase;margin-bottom:6px}
@page{margin:16mm}
@media print{
 body{padding:0;color:#15160e;background:white}header{display:none}
 .albumLeaf{margin:0;padding:0;background:white;break-after:page;break-inside:avoid}
 .albumLeaf:last-child{break-after:auto}
 .albumRule{font-size:9pt}img{max-width:155mm;margin:8mm auto}
 h2{font-size:27pt}p{font-size:14pt}.myMargin{font-size:12pt}
}
`}
