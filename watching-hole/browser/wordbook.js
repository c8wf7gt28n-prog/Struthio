"use strict";
const $=id=>document.getElementById(id);
function el(tag,cls="",txt=""){
  const node=document.createElement(tag);node.className=cls;node.textContent=txt;return node;
}
function btn(name,handler,cls=""){
  const node=el("button",cls,name);node.onclick=handler;return node;
}
const {places,entries,papers,builders,tenses}=book;
// Match the game's reader. Keep queries, source files and draft exports in
// their original spelling while typesetting published lines and letters.
const typeset=s=>s.replace(/(^|[\s(])'/g,"$1‘").replaceAll("'","’");
const access=document.body.dataset.access;
const allowed=new Set(access?access.split(","):Object.keys(places));
const live=!!access;
if(!live)for(const name of book.marks)allowed.add("~"+name);
const hand=live&&window.frameElement?.hand;
const terms=entries.filter(x=>allowed.has(x.place)),byID=new Map(terms.map(x=>[x.id,x]));
const docs=papers.filter(x=>allowed.has(x.id)),verbs=builders.filter(x=>allowed.has(x.id));
const letters=docs.filter(x=>x.areas);
const documentsByPlace=new Map();
for(const doc of docs)for(const region of doc.areas||[doc.id])documentsByPlace.set(region,doc);
const margins=book.margins.filter(x=>byID.has(x.id)&&byID.has(x.entry));
const echoes=book.echoes.filter(x=>byID.has(x.entry)&&allowed.has("~"+x.id));
const added=x=>margins.filter(y=>y.entry===x.id);
const later=x=>echoes.filter(y=>y.entry===x.id);
const canBuild=new Map(verbs.map(x=>[x.id,x]));
const head=x=>byID.get(x.id+"b");
const groups={r:"Inner rooms",d:"Outer districts",e:"Events",n:"Night shift",l:"Night letters",a:"The Second Address",f:"The Night Ferry",t:"The Fourth Place",b:"The Deep End",h:"Service doors",v:"The Second Cup",g:"Salt Orchard"};
const paired=book.readings.filter(x=>byID.has(x.first)&&byID.has(x.second));
let writing=inkIndex(terms,docs,paired,x=>[...added(x).map(m=>m.note),...later(x).map(e=>e.note)],hand?.notes||[]);
const pairsFor=id=>paired.filter(r=>r.first===id||r.second===id);
const onDesk=x=>x.first?[byID.get(x.first),byID.get(x.second)]:[x];
const origin=x=>onDesk(x).map(w=>w.word).join(" · ");
const labels={read:"readings",word:"words",paper:"papers",build:"verbs"};
const modes={read:paired,word:terms,paper:docs,build:verbs};
const placeOf=x=>x.place||x.id;
const spot=x=>x.first?{code:x.id.toUpperCase(),where:origin(x)}:places[placeOf(x)];
const title=x=>x.title||x.word||head(x).word;
const menu=document.querySelectorAll("nav button");
const start=document.body.dataset.start||"r00b";
const firstPaper=docs.find(x=>x.id===start);
const firstWord=byID.get(start)||byID.get((firstPaper?.areas?.[0]||start)+"b")||terms[0];
let mode="word",rows=[],key=firstWord?.id,alpha=false;
const chosen={read:writing.near(key)[0]?.id||paired[0]?.id,word:key,paper:firstPaper?.id||documentsByPlace.get(firstWord?.place)?.id||docs[0]?.id,
  build:canBuild.has(firstWord?.place)?firstWord.place:verbs[0]?.id};
const sorted={read:false,word:false,paper:false,build:false};
// Inside the game the host keeps the desk, so kept lines and drafts outlive
// one opening of the book. The standalone book keeps them for the page.
// Each opening still starts from the first choices, so the book reads the
// same at a given turn, unless a draft in progress brings its choices back.
const desk=live&&window.frameElement?.desk;
const pick=[0,0,0],lines=desk?.lines||new Set(),drafts=desk?.drafts||new Map();
function areaOptions(){
  const select=$("area");
  select.replaceChildren(new Option(mode==="paper"?"All papers":"All locations",""));
  if(mode==="read"){
    select.options[0].text="All pairings";
    for(const [prefix,name] of Object.entries(groups))
      if(paired.some(r=>onDesk(r).some(w=>w.id.startsWith(prefix))))select.append(new Option(name,prefix));
    return;
  }
  const prefixes=Object.keys(groups).filter(prefix=>modes[mode].some(x=>x.id.startsWith(prefix)));
  for(const prefix of prefixes)select.append(new Option(groups[prefix],prefix));
  for(const prefix of prefixes){
    const group=el("optgroup");group.label=groups[prefix];
    for(const [id,p] of Object.entries(places)){
      if(id.startsWith(prefix)&&allowed.has(id)&&modes[mode].some(x=>placeOf(x)===id)){
        group.append(new Option(p.code+" · "+typeset(p.where),id));
      }
    }
    select.append(group);
  }
}
function go(section,id){
  if(section==="read"&&!id&&mode==="word"&&key)id=writing.near(key)[0]?.id;
  mode=section;alpha=sorted[mode];key=id||chosen[mode];
  $("search").value="";
  $("search").placeholder=mode==="word"?"Find a word":mode==="paper"?"Search papers":mode==="read"?"Search readings":"Search lines";
  for(const b of menu)b.setAttribute("aria-pressed",b.dataset.mode===mode);
  $("nightTab").hidden=mode!=="paper"||!letters.length;
  areaOptions();refresh();
  window.scrollTo(0,0);
}
function match(x,s){
  const p=spot(x),word=x.forms?x:mode==="build"?head(x):null;
  if(!s)return 1;
  if(word&&word.forms.includes(s))return 0;
  if(title(x).toLowerCase().startsWith(s))return 1;
  const text=[p.code,p.where,...Object.values(x),word?.forms||"",...added(x).flatMap(y=>[y.line,y.note]),...later(x).flatMap(y=>[y.title,y.note])].join(" ").toLowerCase().replaceAll("|"," ");
  return text.includes(s)||writing.matches(x.id,s)?2:3;
}
function refresh(){
  const area=$("area").value,query=$("search").value.trim().toLowerCase().replace(/[‘’]/g,"'");
  $("nightTab").setAttribute("aria-pressed",area==="l");
  $("nightTab").textContent=area==="l"?"All papers":"Night post";
  rows=modes[mode].filter(x=>onDesk(x).some(z=>z.id.startsWith(area))&&match(x,query)<3);
  rows.sort((a,b)=>match(a,query)-match(b,query)||(alpha?title(a).localeCompare(title(b),"en"):0));
  const selected=rows.find(x=>x.id===key);
  if(!selected||match(rows[0],query)<match(selected,query))key=rows[0]?.id;
  const label=labels[mode];
  $("total").textContent=rows.length+" "+(rows.length===1?label.slice(0,-1):label);
  $("order").textContent=alpha?"By place ↓":"A–Z ↓";
  $("list").replaceChildren();$("jump").replaceChildren();
  rows.forEach(x=>{
    const b=btn(title(x),()=>show(x.id),"wordrow");
    b.dataset.id=x.id;
    const mark=mode==="word"&&(added(x).length||later(x).length)?" +":"";
    b.append(el("small","",spot(x).code+mark));
    $("list").append(b);$("jump").append(new Option(title(x)+" · "+spot(x).code+mark,x.id));
  });
  if(!rows.length)$("jump").append(new Option("No matches",""));
  $("jump").disabled=!rows.length;
  show(key);
}
function step(dir){
  if(!rows.length)return;
  const n=rows.findIndex(x=>x.id===key);
  show(rows[(n+dir+rows.length)%rows.length].id);
}
function revealCurrent(){
  const list=$("list"),b=list.querySelector("[aria-current=true]");
  if(!b||!list.clientHeight)return;
  const top=b.getBoundingClientRect().top-list.getBoundingClientRect().top;
  if(top<0||top+b.offsetHeight>list.clientHeight)list.scrollTop+=top-(list.clientHeight-b.offsetHeight)/2;
}
window.addEventListener("resize",revealCurrent);
document.fonts.ready.then(revealCurrent);
function show(id){
  const dest=$("detail"),n=rows.findIndex(x=>x.id===id),item=rows[n];
  dest.replaceChildren();
  $("prev").disabled=$("next").disabled=rows.length<2;
  $("position").textContent=(n+1)+" / "+rows.length;
  if(!item){
    $("place").textContent="Index";
    const empty=el("div","nothing");
    empty.append(el("h2","","No matches"),btn("Clear search & filters",()=>go(mode),"textbtn"));
    dest.append(empty);return;
  }
  key=id;chosen[mode]=id;
  const list=$("list");
  for(const b of list.children)b.setAttribute("aria-current",b.dataset.id===id);
  revealCurrent();
  $("jump").value=id;
  const p=spot(item);
  $("place").textContent=p.code+"  /  "+typeset(p.where);
  if(mode==="word")entry(dest,item,p);
  else if(mode==="paper")paper(dest,item);
  else if(mode==="read")second(dest,item);
  else build(dest,item);
}
// The standalone reader and unique procedural prints have their own PNGs.
// In the game, paint the same two inks from the engine's read-only plate.
const printed=new Map();
function pictureSource(slot){
  const n=pictures[slot];
  if(typeof n==="string")return "data:image/png;base64,"+n;
  if(printed.has(n))return printed.get(n);
  const bytes=window.frameElement.wordPlate(n);
  if(bytes.length!==48000)throw Error("Missing print "+n);
  const canvas=document.createElement("canvas");
  canvas.width=800;canvas.height=480;
  const ctx=canvas.getContext("2d",{alpha:false});
  const pic=ctx.createImageData(800,480),rgba=pic.data;
  for(let i=0,j=0;i<800*480;i++,j+=4){
    const ink=bytes[i>>3]&(128>>(i&7));
    rgba[j]=ink?31:243;rgba[j+1]=ink?33:237;rgba[j+2]=ink?29:220;rgba[j+3]=255;
  }
  ctx.putImageData(pic,0,0);
  const url=canvas.toDataURL();
  if(printed.size>=4)printed.delete(printed.keys().next().value);
  printed.set(n,url);
  return url;
}
// Paired prints belong to this turn. Only offer another state of the same
// camera after Kas has seen it, including when the reader opens in History.
function illustration(x,p){
  const fig=el("figure"),img=el("img");
  img.width=800;img.height=480;fig.append(img);
  if(!p.plates){
    img.alt="Aethelgard · "+p.where;
    img.src=pictureSource(p.art);
    return fig;
  }
  const n=p.plates[x.id.endsWith("b")?1:0],shots=[];
  if(n>=313){
    const sequence=n<=316?[313,314,315,316]:n<=320?[317,318,319,320]:
      x.place==="g01"||x.place==="g02"?[325,321,326,322]:[321,322,323,324,327,328];
    for(const id of sequence){
      const v=book.views[id];
      if(allowed.has(v.requires))shots.push([v.button,id]);
    }
  }else if(n>=301){
    shots.push(["Reading",n]);
    if(allowed.has("e06"))shots.push(["Flood",n+4]);
    if(["t00","t01","t02","t03","t04"].every(k=>allowed.has(k)))shots.push(["Tea",n+8]);
  }else if(n<=296&&allowed.has("b02")){
    const first=n>292?n-4:n;
    shots.push(["Full",first],["Empty",first+4]);
  }else shots.push(["",n]);
  const caption=el("figcaption"),controls=el("div","options");
  caption.setAttribute("aria-live","polite");fig.append(caption);
  function present(id){
    const v=book.views[id];
    img.alt=typeset(v.description);img.src=pictureSource(v.art);
    caption.textContent=v.caption;
    Array.from(controls.children).forEach((b,i)=>b.setAttribute("aria-pressed",shots[i][1]===id));
  }
  if(shots.length>1){
    controls.setAttribute("role","group");controls.setAttribute("aria-label","Compare this view");
    for(const [label,id] of shots)controls.append(btn(label,()=>present(id)));
    fig.append(controls);
  }
  present(n);return fig;
}
function entry(dest,x,p){
  const intro=el("div","intro"),left=el("div","entry"),label=el("div","term");
  label.append(el("h2",x.word.length>7?"long":"",x.word),el("div","type",x.kind));
  left.append(label,el("p","meaning",typeset(x.meaning)));
  if(x.forms.length>1){
    const forms=el("div","inflections");
    forms.setAttribute("aria-label","Word forms");
    for(const spelling of new Set(x.forms))forms.append(el("span","",spelling));
    left.append(forms);
  }
  intro.append(left,illustration(x,p));
  const quote=el("blockquote","speech","“"+typeset(x.line)+"”");
  dest.append(intro,quote,el("p","note",typeset(x.note)));
  const links=el("div","actions"),region=x.place;
  if(canBuild.has(region)){
    const twin=byID.get(region+(x.id.endsWith("a")?"b":"a"));
    links.append(btn("See “"+twin.word+"”",()=>go("word",twin.id)));
    const doc=documentsByPlace.get(region);
    if(doc)links.append(btn("Read “"+doc.title+"”",()=>go("paper",doc.id),"readpaper"));
    links.append(btn("Build with “"+byID.get(region+"b").word+"”",()=>go("build",region)));
  }else{
    links.append(btn("More event words",()=>{go("word",x.id);$("area").value="e";refresh()}));
  }
  const other=margins.find(m=>m.id===x.id);
  if(other)links.append(btn("New note on “"+byID.get(other.entry).word+"”",()=>{
    go("word",other.entry);
    const slot=$("margin"+other.id);slot.open=true;slot.scrollIntoView({block:"nearest"});
  }));
  dest.append(links);
  const direct=pairsFor(x.id);
  if(direct.length){
    const pass=el("div","crosslinks");
    pass.append(el("div","label","Second readings"));
    for(const r of direct){
      const y=byID.get(r.first===x.id?r.second:r.first);
      pass.append(btn(r.title+"  ·  "+y.word,()=>go("read",r.id),"textbtn"));
    }
    dest.append(pass);
  }
  const after=later(x);
  if(after.length){
    const section=el("div","margins");
    section.append(el("div","label","In her hand"));
    for(const e of after){
      const d=el("details"),q=$("search").value.trim().toLowerCase().replace(/[‘’]/g,"'");
      d.id="echo"+e.id;d.open=!!q&&(e.title+" "+e.note).toLowerCase().includes(q);
      d.append(el("summary","",typeset(e.title)),el("p","note",typeset(e.note)));
      section.append(d);
    }
    dest.append(section);
  }
  const extras=added(x);
  if(extras.length){
    const section=el("div","margins");
    section.append(el("div","label","In the margin"));
    for(const m of extras){
      const origin=spot(byID.get(m.id));
      const label="tbhvg".includes(m.id[0])?groups[m.id[0]]+" · "+origin.where:origin.where;
      const d=el("details"),toggle=el("summary","",typeset(label));
      d.id="margin"+m.id;
      const q=$("search").value.trim().toLowerCase().replace(/[‘’]/g,"'");
      d.open=!!q&&(m.line+" "+m.note).toLowerCase().includes(q);
      d.append(toggle,el("blockquote","", "“"+typeset(m.line)+"”"),el("p","note",typeset(m.note)),
        btn("See “"+byID.get(m.id).word+"”",()=>go("word",m.id),"textbtn"));
      section.append(d);
    }
    dest.append(section);
  }
}
function second(dest,x){
  const wrap=el("div","second"),pair=onDesk(x);
  wrap.append(el("div","label","Kasandra’s notebook    /    "+x.id.toUpperCase()),el("h2","",typeset(x.title)));
  const links=el("div","pairLinks");
  for(const w of pair)links.append(btn(w.word+"  ·  "+spot(w).code,()=>go("word",w.id),"textbtn"));
  wrap.append(links,el("blockquote","speech","“"+typeset(x.line)+"”"),el("p","note",typeset(x.note)));
  const others=writing.near(x.id).slice(0,3);
  if(others.length){
    const row=el("div","crosslinks");
    row.append(el("div","label","Elsewhere in her notebook"));
    for(const r of others)row.append(btn(r.title,()=>go("read",r.id),"textbtn"));
    wrap.append(row);
  }
  dest.append(wrap);
}
function paper(dest,x){
  const sheet=el("div",x.areas?"document letter":"document");
  if(x.areas){
    const stamp=el("div","stamp");
    stamp.setAttribute("aria-hidden","true");
    stamp.append(el("span","","Night"),el("strong","",spot(x).code),el("span","","Post"));
    sheet.append(stamp);
  }
  sheet.append(el("div","label",x.areas?"Aethelgard   /   Night post":"Aethelgard   /   Found paper"),el("h2","",typeset(x.title)));
  for(const s of x.body.split("|"))sheet.append(el("p","",typeset(s)));
  if(x.reply){
    const reply=el("section","reply");
    reply.append(el("div","label","Kasandra’s reply"));
    for(const s of x.reply.split("|"))reply.append(el("p","",typeset(s)));
    sheet.append(reply);
  }
  const links=el("div","actions");
  for(const region of x.areas||[x.id]){
    if(!allowed.has(region))continue;
    const row=x.areas?el("div","decklinks"):links;
    if(x.areas)row.append(el("div","label",places[region].deck));
    for(const suffix of ["a","b"]){
      const word=byID.get(region+suffix);
      if(word)row.append(btn(x.areas?word.word:"See “"+word.word+"”",()=>go("word",word.id)));
    }
    if(x.areas)links.append(row);
  }
  dest.append(sheet,links);
}
function download(){
  const data="THE WATCHING HOLE    /    Kasandra's draft lines\n\n"+Array.from(lines).join("\n\n")+"\n";
  const a=el("a");a.download="Kasandras-lines.txt";a.href=URL.createObjectURL(new Blob([data],{type:"text/plain"}));
  document.body.append(a);a.click();a.remove();setTimeout(()=>URL.revokeObjectURL(a.href),10000);
}
function build(dest,x){
  const v=head(x),area=el("div","builder"),title=el("div","titleline");
  title.append(el("h2","",v.word),btn("Read her note",()=>go("word",v.id),"textbtn"));
  area.append(title);
  const groups=[tenses.map(([start,i])=>start+" "+v.forms[i]),[x.object1,x.object2,x.object3],[x.ending1,x.ending2,x.ending3]];
  const labels=["Verb form","What follows","Afterthought"],clusters=[];
  const quote=el("blockquote","preview"),count=el("div","count"),toolbar=el("div","buildline"),saved=el("div","saved");
  const source=()=>groups[0][pick[0]]+" "+groups[1][pick[1]]+". "+groups[2][pick[2]];
  if(desk?.last&&desk.last.verb===x.id&&drafts.has(desk.last.source))pick.splice(0,3,...desk.last.pick);
  const remember=()=>{if(desk)desk.last=drafts.has(source())?{verb:x.id,pick:[...pick],source:source()}:null};
  const editor=el("textarea","editor");
  editor.rows=3;editor.setAttribute("aria-label","Edit draft");
  editor.hidden=!drafts.has(source());
  const current=()=>editor.hidden?source():editor.value.trim().replace(/\s+/g," ");
  function loadDraft(){
    editor.hidden=!drafts.has(source());
    editor.value=drafts.get(source())||"";
    redraw();
  }
  const edit=btn("Edit line",()=>{
    if(editor.hidden){drafts.set(source(),source());remember();loadDraft();editor.focus();editor.select()}
    else{drafts.delete(source());remember();loadDraft()}
  },"textbtn edit");
  function limit(){
    const s=current(),n=s?s.split(/\s+/).length:0;
    keep.disabled=lines.has(s)||n===0||n>14;
    keep.textContent=lines.has(s)?"Kept":"Keep line";
    if(hand)inscribe.disabled=!n||n>14||s.length>140||hand.text===s;
    count.textContent=n+" / 14 words";count.classList.toggle("over",n>14);
  }
  editor.oninput=()=>{drafts.set(source(),editor.value);remember();limit()};
  const keep=btn("Keep line",()=>{lines.add(current());redraw()},"solid");
  const note=el("div","myInk"),myLine=el("p"),status=el("div","count");
  const inscribe=btn("Add to Our story",()=>write(current()),"solid");
  const erase=btn("Remove line",()=>write(""),"textbtn");
  function write(s){
    const error=hand.save(s);
    if(!error){
      hand.text=s;
      writing=inkIndex(terms,docs,paired,x=>[...added(x).map(m=>m.note),...later(x).map(e=>e.note)],hand.notes||[]);
    }
    status.textContent=error||(s?"Added to turn "+hand.turn+".":"Line removed.");
    redraw();
  }
  if(hand){
    status.setAttribute("role","status");
    note.append(el("div","label","Your side of the glass   /   Turn "+hand.turn),myLine,inscribe,erase,status,
      el("p","count","Your line goes in Our story and full backups (.whb). Game saves (.whs) carry play only."));
  }
  function redraw(){
    if(hand){
      myLine.textContent=hand.text?"“"+hand.text+"”":"";
      erase.hidden=myLine.hidden=!hand.text;
      inscribe.textContent=hand.text?"Replace your line":"Add to Our story";
    }
    quote.hidden=!editor.hidden;
    quote.textContent="“"+typeset(source())+"”";
    edit.textContent=editor.hidden?"Edit line":"Restore";
    limit();
    clusters.forEach((row,i)=>Array.from(row.children).forEach((b,j)=>b.setAttribute("aria-pressed",pick[i]===j)));
    suggest.disabled=choices.every(d=>lines.has(d.s));
    saved.replaceChildren();saved.hidden=!lines.size;
    if(lines.size){
      const heading=el("div","smallrow");
      heading.append(el("span","label","This session · "+lines.size),btn("Save as text ↓",download,"textbtn"));
      saved.append(heading);
      for(const line of Array.from(lines).reverse()){
        const row=el("div","smallrow");
        row.append(el("p","",line),btn("Remove",()=>{lines.delete(line);redraw()},"textbtn"));
        saved.append(row);
      }
    }
  }
  groups.forEach((values,i)=>{
    const row=el("div","options"),label=el("div","smallrow");
    label.append(el("span","label",labels[i]));
    row.setAttribute("role","group");row.setAttribute("aria-label",labels[i]);
    values.forEach((s,j)=>row.append(btn(s,()=>{pick[i]=j;loadDraft()})));
    clusters.push(row);area.append(label,row);
  });
  const choices=[];
  groups[0].forEach((v,a)=>groups[1].forEach((o,b)=>groups[2].forEach((e,c)=>{
    choices.push({s:v+" "+o+". "+e,part:[a,b,c]});
  })));
  const currentDraft=()=>choices[(pick[0]*groups[1].length+pick[1])*groups[2].length+pick[2]];
  const use=d=>{pick.splice(0,3,...d.part);loadDraft()};
  const another=btn("Next variation",()=>use(choices[(choices.indexOf(currentDraft())+1)%choices.length]),"textbtn");
  const trail=[];
  const suggest=btn("Try a memory",()=>{
    const prior=currentDraft();
    if(prior.s!==trail.at(-1)?.s)trail.push(prior);
    // Prefer remembered past or repeated action when the word has a later meaning.
    const noun=byID.get(x.id+"a");
    const stage=[v,noun].some(w=>added(w).length||later(w).length)?2:
      [v,noun].some(w=>pairsFor(w.id).length)?1:4;
    let choice=writing.choose(choices,v.id,trail,lines,stage);
    if(!choice){
      trail.splice(0,trail.length,prior);choice=writing.choose(choices,v.id,trail,lines,stage);
    }
    if(choice){trail.push(choice);use(choice)}
  },"textbtn");
  suggest.id="memoryDraft";
  suggest.title="Weigh the words in this entry and your latest margins. Vary the rhythm and the ending.";

  toolbar.append(count,another,suggest,edit,keep);
  area.append(quote,editor,toolbar,saved,el("p","count","Try a memory uses her word and recent lines in your margins. "+(desk?"Kept lines and drafts stay here until you close the game.":"Save drafts before closing the book.")));
  if(hand)area.append(note);
  dest.append(area);loadDraft();
}
$("prev").onclick=()=>step(-1);$("next").onclick=()=>step(1);
$("search").oninput=refresh;$("area").onchange=refresh;
$("nightTab").onclick=()=>{
  $("area").value=$("area").value==="l"?"":"l";
  $("search").value="";refresh();
};
$("order").onclick=()=>{alpha=sorted[mode]=!alpha;refresh()};
$("jump").onchange=()=>show($("jump").value);
document.querySelector('[data-mode="read"]').disabled=!paired.length;
for(const b of menu)b.onclick=()=>go(b.dataset.mode);
document.addEventListener("keydown",e=>{
  if(e.ctrlKey||e.metaKey||e.altKey||e.target.matches("input,select,textarea"))return;
  if(e.key==="ArrowLeft"||e.key==="ArrowRight"){e.preventDefault();step(e.key==="ArrowLeft"?-1:1)}
});
$("scope").textContent=live?"From this turn · "+terms.length+" words · "+docs.length+" papers":"All paths · "+paired.length+" readings · "+book.stats.previews+" possible lines";
go(firstPaper?"paper":"word");
