/* The cutaway is a local camera. Rotating it never writes a turn. */
let nightLens=true,nightCamera=0;
// Whether a pointer is down, so the plan list can tell a press elsewhere from a key that moved the focus.
let pointerHeld=false;
document.addEventListener("pointerdown",()=>{pointerHeld=true},true);
document.addEventListener("pointerup",()=>setTimeout(()=>{pointerHeld=false}),true);
document.addEventListener("pointercancel",()=>{pointerHeld=false},true);
const nightChoices=["Her own route","Explore","Repairs","Find the cat","Go home"];
function nightView(){return tab==="scene"&&nightLens&&read(280)===1&&read(282)===1}
function beginRounds(past){
  confirmed(past?"Read four nights of Kas’s life?":"Start the night rounds?",()=>{
    if(accept(unpack(ferryTapes[1]))&&[712,752,761,802,806,...(past?[6784]:[])].every(c=>api.play(c)===1))resume();
    else problem("Couldn’t load the night rounds.");
  });
}
function dutyBar(r){
  if(read(280)!==1){
    if(yes(806))side.append(button("Start the night rounds",()=>go(806),"control wide"));
    return;
  }
  const years=read(430)===1,n=read(281),active=read(282),here=read(283),on=nightView(),pin=read(294);
  const box=make("div","nightBox"),row=make("div","worldBar wide");
  for(const [id,txt,fn] of [["Book",years?"Earlier rounds":"Replay",()=>openRounds()],["Map","Four floors",()=>openDistrict(r)],["Cat","The cat",()=>openPlace(here)]]){
    const b=button(txt,fn,id==="Book"&&n?"primary":"control");b.id="round"+id;b.disabled=id==="Book"&&!n;row.append(b);
  }
  if(tab==="scene"){
    if(on){
      const last=n>0&&api.round_step(n-1,17)===read(4);
      describe(districts[read(231,r)]+"  /  "+["Street",...decks][read(232,r)]+"  /  "+rooms[r].code,placeName(r),
        last?roundLine(n-1):text(api.line())||roomLife(r));
      const compass=["NE","SE","SW","NW"][nightCamera];
      $("viewText").replaceChildren(make("b","",compass),make("span","",years?"The Long Years":"The Night Rounds"));
      $("prev").disabled=$("nextView").disabled=false;
      $("screen").setAttribute("aria-label",placeName(r)+", "+compass+". "+roomLife(r));
      $("lenses").hidden=true;
    }
    const line=make("div","nightLine");
    line.append(make("span","",years?"The Long Years":active?"Night rounds":"Off duty"),make("span","",years?"Day "+read(432)+" · "+plural(read(433),"letter"):plural(n,"stop")+" · "+plural(read(291),"job")));
    box.append(line);
    if(active){
      const time=make("div","roundTimes");
      (years?["6 hours","1 day","7 days","30 days"]:["15 min","1 hour","6 hours","1 day"]).forEach((label,j)=>time.append(btn((years?892:814)+j,"+ "+label)));
      box.append(time);
      if(!yes(814))box.append(make("p","nightNote","Finish the current scene in Story view before she sets off."));
    }
  }
  box.append(row);
  if(on&&n&&!years){
    const bed=foundBeds(n).find(x=>x.together);
    if(bed){
      const b=button("The cat came back · "+rooms[bed.room].code,()=>openRounds(bed.work-3),"nightBed");
      b.id="nightBed";b.title="From making the bed to the cat’s return · stops "+(bed.work-2)+"–"+(bed.arrival+1);
      box.append(b);
    }
  }
  if(tab==="scene"){
    if(years&&read(431)>=5844)box.append(make("p","nightNote","All four years are in the album."));
    else if(!years&&n>=read(334))box.append(make("p","nightNote","The rounds book is full. All stops are available in Replay. Export this run from Saves."));
    else{
      if(active){
        const intent=read(284),job=read(285),name=pin>=0?pin:intent;
        const dest=make("div","nightAim"),pref=make("select");
        pref.setAttribute("aria-label","Suggest a plan");pref.id="nightPref";
        if(pin>=0)pref.add(new Option("Pinned room","-1"));
        nightChoices.forEach((v,k)=>pref.add(new Option(v,k)));
        pref.value=String(pin>=0?-1:read(293));
        // Arrow keys browse the plans without recording a turn for each one.
        // Enter, a click or leaving the list sets the plan, once, on the story it was drawn for.
        const initial=pref.value,drawnAt=read(5);let browsing=false;
        const commit=()=>{
          browsing=false;
          if(pref.isConnected&&read(5)===drawnAt&&pref.value!==initial&&+pref.value>=0)go(808+Number(pref.value));
        };
        pref.onkeydown=e=>{
          if(e.key==="Enter"){if(pref.value!==initial){e.preventDefault();commit()}return}
          if(e.altKey||!/^(Arrow(Up|Down|Left|Right)|Home|End|PageUp|PageDown)$/.test(e.key))return;
          browsing=true;
          // Where the arrows open a list instead (macOS), the value stays put and a choice made there counts at once.
          setTimeout(()=>{browsing=pref.value!==initial});
        };
        pref.onchange=()=>{if(!browsing)commit()};
        // After the focus has moved, so Tab lands where it was aimed. A list a redraw removed sets nothing.
        // A press on another control sets the plan as that press's click begins: the click keeps its
        // target through the redraw, so it still lands. Without a click, it sets the plan on release.
        pref.onblur=()=>{
          if(!browsing)return;
          if(!pointerHeld){setTimeout(commit);return}
          const early=()=>{document.removeEventListener("click",early,true);commit()};
          document.addEventListener("click",early,true);
          document.addEventListener("pointerup",()=>setTimeout(early),{capture:true,once:true});
        };
        dest.append(pref);
        if(name>=0){
          const b=button((pin>=0?"Pin":years?"Heading to":roundJobs[job])+" · "+rooms[name].code,()=>openPlace(name),"control");
          b.id="nightAim";b.title=placeName(name);dest.append(b);
        }else dest.append(make("small","",n?"Choosing a stop":"Advance time to set out"));
        box.append(dest);
        if(pin>=0)box.append(btn(813,"Remove pin","control wide"));
        const span=read(289);
        box.append(make("p","nightNote",years?plural(read(439),"place")+" · "+plural(read(438),"door")+" · "+plural(read(441),"meeting"):plural(read(290),"room")+" · "+(span>=10000?(span/10000).toFixed(2)+" km":(span/10).toFixed(1)+" m")+" · "+plural(read(292),"meeting")));
      }
      const tools=make("div","nightAim");
      if(active){
        const change=button(on?"Story view":"Night view",()=>{nightLens=!on;drawUI()},"control");change.id="nightToggle";tools.append(change);
      }
      tools.append(btn(807,active?"Pause rounds":"Resume rounds"));box.append(tools);
    }
  }
  side.append(box);
}
function nightReadings(r,panel,live,helpers){
  const {link,add,group,apply}=helpers,g=k=>read(k,r);
  const time=m=>m<0?"No trace":m===0?"Now":m<60?m+" min ago":m<1440?Math.floor(m/60)+" h ago":Math.floor(m/1440)+" d ago";
  const active=["Line","Bed","Lantern","Brace"].filter((_,i)=>g(308)&(1<<i));
  panel.append(make("p","nightSaying",roomLife(r)));
  const menu=group(panel);
  add(menu,"Four floors",()=>link(()=>openDistrict(r)),"Floors");
  if(live&&(read(430)===1?read(431)<5844:read(281)<read(334))){
    const pin=read(294)===r,cmd=pin?813:52096+r;
    add(menu,pin?"Remove pin":"Pin this room",()=>apply(cmd),"Pin","primary").disabled=!yes(cmd);
  }
  let i=read(281)-1;
  while(i>=0&&api.round_step(i,2)!==r)i--;
  if(i>=0)add(menu,"Last stop",()=>link(()=>openRounds(i)),"Replay");
  if(read(294)===r)panel.append(make("small","wellHint",read(282)?"Pinned for Kas. Advance time on rounds.":"Pinned for Kas when she resumes rounds."));
  if(active.length)panel.append(make("div","wellTag",active.join(" · ")+(g(332)>=0?(g(332)?" · Dry in "+g(332)+" min":" · Washing dry"):"")));
  const readings=make("details","nightLog"),summary=make("summary","","Room history and conditions");
  readings.append(summary);panel.append(readings);
  const stats=group(readings,"wellStats");
  for(const [n,v] of [["Kas",time(g(303))],["Cat",time(g(304))],["Work",time(g(330))],["Her stops",g(300)],["Cat stops",g(301)],["Her rating",g(309)],
    ["Comfort",g(314)],["Light",g(311)],["Noise",g(312)],["Humidity",g(313)+"%"],["Draught",g(316)],["Shelter",g(317)],["Wear",g(307)],["Mould risk",g(315)],["Dew point",(g(328)/10).toFixed(1)+" °C"],
    ["Sightline",g(323)+" m"],["Resonance",g(324)+" Hz"],["Dry time",g(329)+" min"],["Traffic",g(318)],["Exits¹",g(322)],["To stairs",(g(321)/10).toFixed(1)+" m"]]){
    const s=make("span");s.append(make("small","",n),make("strong","",v));stats.append(s);
  }
  readings.append(make("small","wellHint","Each stop is a quarter hour. Ratings use a 0–100 scale. Her rating can fall to −100. ¹ Independent escape paths."));
}
