/* The pocket list, station drawing, lift and hint all consult the selected
 * game cursor. Every live operation goes through the regular interpreter. */
let housePlanner=null;
const benchNames=["Warm Wall","Kitchen","Theater","Service Hatch","Tool roll"];
const keyJobs=["Soften wax","Press the lock","Smoke the blank","Trace the wards","File the teeth","Fit the key"];
const keyStock=["Wax","Brass","Ward file","Blue glass"];
function houseVerb(c){
  if(c===840)return "The House Key";
  if(c<=848)return (c<845?"Pack · ":"Set down · ")+keyStock[(c-841)%4];
  if(c<=854)return keyJobs[c-849];
  return c===855?"Parcel lift · home":"Parcel lift · "+districts[c-856];
}
function houseSample(i){
  confirmed(["Start The House Key?","Join Kas at the vise?","Ride the parcel lift?"][i],()=>{
    if(!accept(unpack(houseTapes[i])))return problem("Couldn’t open the key journal.");
    resume();popup.addEventListener("close",()=>openHouse(),{once:true});
  });
}
function bookDoors(){
  const box=make("div","bookDoors");
  const way=button("Ways forward",()=>openGates(),"quiet");way.id="gates";box.append(way);
  const unlocked=read(340)===1;
  if(unlocked||(tab!=="past"&&yes(840))){
    const working=unlocked&&read(341)===8;
    const b=button(working?"Parcel lift":unlocked?"Key bench":"The House Key",()=>{
      if(!unlocked)go(840);
      if(read(340)===1)openHouse();
    },working&&read(349)>=0?"primary":"control");
    b.id="keyDoor";box.append(b);
  }
  if(tab==="past"){
    const b=button("Objects",()=>openKeeps(),"quiet");b.id="pastKeeps";box.append(b);
  }
  side.append(box);
}
function openHouse(){
  if(popup.open||read(340)!==1)return;
  stopWatch();
  housePlanner??=buildKeyPlan(api,adj);
  const plan=housePlanner,labels=benchNames;
  const interactive=tab!=="past"&&read(4)===read(5);
  let cursor=read(4),view=Math.max(0,read(343)),guide=false,selected=-1;
  let line=text(api.line()),small=false,last=read(20,cursor);
  const live=()=>interactive&&popup.open&&read(340)===1&&read(4)===read(5)&&cursor===read(4);
  const say=()=>last>=840&&last<872?line:"I’ve stitched two loops inside the lining. If I leave something on a bench it ought to be there when I get back.";
  modal("The House Key");popup.className="house";
  const grid=make("div","hkGrid");body.append(grid);
  const ctl=(id,name,fn,cls="control")=>{const b=button(name,fn,cls);b.id="hk"+id;return b};
  function advance(c){
    if(!live()||!yes(c))return;
    go(c);
    if(read(340)!==1||read(4)===cursor){popup.close();return}
    last=c;line=text(api.line());cursor=read(4);selected=-1;
    view=Math.max(0,read(343));paintDesk();
  }
  function visit(s){
    // A walk records turns, so it waits like any other action while another tab's save is in the way.
    // The choice between the two stories is behind this dialog, so close it and show the choice.
    if(conflict){popup.close();$("conflictNote")?.scrollIntoView({block:"nearest"});return}
    if(!live())return;
    const path=plan.path(read(0),s).slice(1);
    if(!path.length||path.length+read(5)>20000)return;
    for(const to of path){
      if(!live()||!yes(walking(to))||api.play(walking(to))!==1)break;
      cursor=read(4);last=walking(to);
      if(read(340)!==1)break;
    }
    waypoint=-1;point=false;clockInfo="";store();drawUI();
    if(read(340)!==1){popup.close();return}
    view=s;selected=-1;line="";
    if(read(343)!==s){last=840;line="We stopped at "+rooms[read(0)].name+". I’ll look for another way."}
    paintDesk();
  }
  function paintDesk(){
    const phase=read(341),v=read(344),r=read(0),station=read(343),count=read(354),finished=phase===8;
    const here=i=>read(342,i),ready=i=>here(i)===4||here(i)===view;
    const wax=phase<6?phase%3:2,smoked=phase>=3;
    const names=[["Hard wax","Soft wax","Impression"][wax],["Brass blank","Smoked brass","Traced brass","Cut key","Fitted key"][phase<3?0:phase<=5?1:phase-4],"Ward file","Blue glass"];
    const done=[wax>=1,wax===2,smoked,phase>=6,phase>=7,finished];
    const tip=finished?null:plan.next(v,r);
    const edge=(el,cmd)=>{if(guide&&tip&&tip.command===cmd)el.classList.add("hkBest");return el};
    const frame=make("div","hkLeft"),panel=make("div","hkRight");
    grid.replaceChildren(frame,panel);
    const head=make("div","hkHead");
    head.append(make("span","",(interactive?"Kas":"Recall")+"  /  "+rooms[r].code+" · "+rooms[r].name),make("span","",stamp(read(3))));frame.append(head);
    const sheet=make("canvas","hkPlate");sheet.id="hkPlate";
    const mode=finished?51:47+view;sheet.width=small?416:800;sheet.height=small?240:480;
    const g=sheet.getContext("2d",{alpha:false}),ink=g.createImageData(sheet.width,sheet.height);
    paint(small?api.small_frame(mode):api.frame(mode),ink);g.putImageData(ink,0,0);api.frame(activeMode);
    sheet.setAttribute("role","img");sheet.setAttribute("aria-label",(finished?"Parcel lift":labels[view])+". "+names.map((s,n)=>s+" · "+labels[here(n)]).join(". "));
    sheet.onclick=e=>{
      const box=sheet.getBoundingClientRect();
      if((e.clientY-box.top)/box.height<.695)return;
      const i=Math.floor((e.clientX-box.left)/box.width*4);
      if(i<4){selected=i;paintDesk();$("hkItem"+i)?.focus()}
    };
    frame.append(sheet);
    const cap=make("div","hkFoot");
    cap.append(make("span","",finished?"The parcel lift":(view===station?"At the bench":"Looking ahead")+" · "+labels[view]),
      ctl("Size",small?"800 × 480":"416 × 240",()=>{small=!small;paintDesk()},"quiet"),
      ctl("Print","PNG",()=>{const a=make("a");a.href=sheet.toDataURL();a.download="House-Key-"+pad(phase)+"-"+cursor+".png";a.click()},"quiet"));
    frame.append(cap,make("p","hkLine",say()));
    function link(title,fn,id){
      return ctl(id,title,()=>{popup.addEventListener("close",fn,{once:true});popup.close()},"quiet");
    }
    const below=make("div","hkTools");
    below.append(link("Object history",()=>openKeeps(),"Keeps"),link("Ways forward",()=>openGates(),"Ways"));
    if(!finished)below.append(ctl("Hint",guide?"Hide the clue":"Ask for a clue",()=>{guide=!guide;paintDesk()},"quiet"));
    frame.append(below);
    if(!interactive)frame.append(make("p","hkSoft","Historical view. Return to Live to move or handle an object."));
    if(guide&&tip){
      const c=tip.command;
      const help=c>=872?"Walk to "+rooms[plan.sites[c-872]].name+(tip.walk.length>1?" through "+rooms[tip.walk[0]].name:"")+".":c<845?"Pack the "+names[c-841].toLowerCase()+".":c<=848?"Set the "+names[c-845].toLowerCase()+" down at "+labels[station]+".":keyJobs[c-849]+".";
      const hint=make("div","hkClue");hint.id="hkClue";hint.dataset.cmd=c;hint.dataset.left=tip.left;
      hint.append(make("strong","",help),make("small","",tip.left+" ordinary passage and bench "+(tip.left===1?"action":"actions")+" left on a shortest route. Shortcuts excluded."));frame.append(hint);
    }
    if(finished){
      const end=read(349),lifts=Array.from({length:16},(_,d)=>read(346,d)),total=lifts.filter(Boolean).length;
      panel.append(make("div","hkHead","Lift register  /  "+total+" of 16"),make("h2","","The lower landings"));
      if(interactive&&r!==0){
        if(end>=0)panel.append(ctl("Home","Pull the cord · Warm Wall",()=>advance(855),"primary wide"));
        else panel.append(ctl("Home","Walk to the Warm Wall · "+(plan.path(r,0).length-1),()=>visit(0),"primary wide"));
      }
      panel.append(make("p","hkSoft","Chalk Quay takes the key alone. Mail a district letter or recover any two of its copper plates to connect another landing. Call the lift from home."));
      const list=make("div","hkLandings");panel.append(list);
      for(const [d,value] of lifts.entries()){
        const detail=value&1?"Home line":value&2?"Letter sent":value&4?"Copper pair":read(345,d)+" / 2 plates";
        const item=ctl("Ride"+d,"",()=>advance(856+d),"hkRide");
        item.append(make("b","",pad(d+1)),make("span","",districts[d]),make("small","",detail));
        item.disabled=!interactive||!yes(856+d);
        if(value)item.classList.add("hkOn");
        if(read(350)&(1<<d))item.classList.add("hkRidden");
        list.append(item);
      }
      return;
    }
    const tabs=make("div","hkSites");
    for(let s=0;s<4;s++){
      const b=ctl("Site"+s,labels[s],()=>{view=s;selected=-1;paintDesk()},"quiet");
      b.setAttribute("aria-pressed",String(view===s));if(s===station)b.classList.add("hkHere");
      tabs.append(edge(b,872+s));
    }
    panel.append(make("div","hkHead","Four benches  /  "+done.filter(Boolean).length+" of 6 jobs"),tabs);
    if(station!==view&&interactive){
      const len=plan.path(r,view).length-1;
      const b=ctl("Walk","Walk to "+labels[view]+" · "+len+(len===1?" passage":" passages"),()=>visit(view),"primary wide");
      b.disabled=len<=0||len+read(5)>20000;panel.append(edge(b,872+view));
    }
    panel.append(make("div","hkHead","Two tool loops  /  "+count+" in use"));
    const tray=make("div","hkTray");panel.append(tray);
    for(let i=0;i<4;i++){
      const dest=here(i),local=dest===view||dest===4,cmd=(dest===4?845:841)+i;
      const action=dest===4?"Set down":!local?"Locate":count===2?"Roll full":"Pack";
      const b=ctl("Item"+i,"",()=>{
        if(!local){view=dest;selected=i;paintDesk()}else advance(cmd);
      },"hkSlot");
      b.disabled=local&&(!interactive||view!==station||!yes(cmd));
      b.append(make("span","",names[i]),make("small","",labels[dest]),make("b","",action));
      b.classList.toggle("hkSelected",selected===i);tray.append(edge(b,cmd));
    }
    const jobs=[[1,[0]],[0,[0]],[1,[1]],[2,[0,1,3]],[3,[1,2]],[0,[1]]];
    const goods=[["Hard wax"],["Soft wax"],["Brass blank"],["Impression","Smoked brass","Blue glass"],["Traced brass","Ward file"],["Cut key"]];
    const tasks=make("div","hkJobs");
    panel.append(make("div","hkHead","Work at this bench"),tasks);
    jobs.forEach(([s,need],j)=>{
      if(s!==view)return;
      const c=849+j,ok=api.key_try(v,s,c)>=0;
      const work=ctl("Job"+j,"",()=>advance(c),ok&&station===view?"primary":"control");
      work.disabled=!interactive||!yes(c)||s!==station;
      work.append(make("strong","",(done[j]?"✓  ":"")+keyJobs[j]));
      if(!done[j]){
        const req=make("small");
        need.forEach((i,k)=>{
          const good=ready(i)&&goods[j][k]===names[i];
          req.append(make("span",good?"hkReady":"",(k?"  ·  ":"")+(good?"✓ ":"")+goods[j][k]));
        });
        work.append(req);
      }
      tasks.append(edge(work,c));
    });
    panel.append(make("p","hkSoft","Work with things in the roll or on this bench. You can set a piece down, leave and come back for it."));
  }
  paintDesk();
}
