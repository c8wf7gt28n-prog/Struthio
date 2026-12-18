/* A read-only index of the gates at the selected turn. The two small
 * optimizers search successful ordinary actions, keeping a predecessor
 * for each reached state. They never play or recall the player's tape. */
const waysAhead=(()=>{
  function shortest(start,finish,expand){
    const list=[start],from=new Map([[start,null]]);
    for(const state of list){
      if(finish(state)){
        const path=[];let p=state;
        while(from.get(p)){const [parent,c]=from.get(p);path.push(c);p=parent}
        return path.reverse();
      }
      expand(state,(n,c)=>{if(!from.has(n)){list.push(n);from.set(n,[state,c])}});
    }
    return null;
  }
  function opening(){
    // Bits 0..10 are the state needed for the two physical doors.
    // Stop at the shutter request. Making her decision is outside the plan.
    return shortest((read(2)&2047)*16+read(0),p=>!(p&15)&&(p>>4&1024),(p,visit)=>{
      const r=p&15,b=p>>4;
      const gain=(bit,c=531)=>{if(!(b&bit))visit(p|bit<<4,c)};
      if(r===1)gain(1,526);
      if(!r&&b&1)gain(2);
      if(r===10&&b&2)gain(4,529);
      if(r===9)gain(8);
      if(r===15&&(b&12)===12)gain(16);
      if(r===3)gain(32,522);
      if(r===13)gain(64);
      if(r===5)gain(128);
      if(r===6&&(b&224)===224)gain(256);
      if(r===7){if(b&512)gain(1024,542);else gain(512,536)}
      for(const to of adj[r])if(to<16&&!farGate(r,to,b))visit((p&~15)+to,to);
    });
  }
  function bridges(){
    // A piece is in the coat iff taken at its source and still absent
    // from its socket. Crossings matter to the later dial, never to fit.
    return shortest(read(58)+(read(59)<<3)+(read(60)<<7)+(read(64)<<11),
      n=>!(n&7)&&(n>>11)===15,(n,visit)=>{
      const bay=n&7,taken=n>>3&15,fitted=n>>7&15,running=n>>11;
      if(!bay){for(let i=1;i<=4;i++)visit(n+i,586+i);return}
      const bit=1<<(bay-1),part=wingTargets.indexOf(bay);
      if(!(taken&bit))visit(n|bit<<3,591);
      else if(!(fitted&bit)){if(taken&(1<<part))visit(n|bit<<7,592+part)}
      else if(!(running&bit))visit(n|bit<<11,596);
      visit(n-bay,597);
    });
  }
  // Distances for distinct pickup orders. A ticket is collectible at
  // either mouth of its chute. The plate beside it has only one address.
  function pickup(d,mail,deep){
    const goals=[],memo=new Map(),start=read(0);
    for(let i=0;i<3;i++){
      const x=streetSite(d,i);
      if(mail?!read(41,3*d+i):!(read(31,x)&1))
        goals.push(mail&&deep?[x,read(42,3*d+i)]:[x]);
    }
    const dist=(a,b)=>{
      if(!memo.has(a)){
        const row=new Int16Array(2048).fill(-1),q=[a];row[a]=0;
        for(const u of q)for(const v of adj[u])if(row[v]<0&&(deep||v<512)){
          row[v]=row[u]+1;q.push(v);
        }
        memo.set(a,row);
      }
      const n=memo.get(a)[b];return n<0?Infinity:n;
    };
    let best=null;
    function next(r,left,moves,stops){
      if(best&&moves>=best.moves)return;
      if(!left.length){best={moves,stops};return}
      left.forEach((sites,k)=>{
        if(left.length>1&&mail&&sites===desks)return;
        for(const to of sites)next(to,left.filter((_,i)=>i!==k),moves+dist(r,to),[...stops,to]);
      });
    }
    const desks=deep?[streetDesk(d),depot(d)]:[streetDesk(d)];
    if(mail&&!read(45,d))goals.push(desks);
    next(start,goals,0,[]);
    if(best&&best.stops.length)best.firstLeg=[start,...shortest(start,x=>x===best.stops[0],(x,visit)=>{
      for(const v of adj[x])if(deep||v<512)visit(v,v);
    })];
    return best;
  }
  return {opening,bridges,pickup};
})();

function openGates(start){
  if(!api||popup.open||f(2048)||read(154)>0)return;
  const r=read(0),turn=read(4),live=turn===read(5)&&tab!=="past",home=f(4096);
  const beat=read(51),adr=read(57),sail=read(67),seat=read(81),life=read(120);
  const note=(k,s,done)=>({k,s,done:!!done}),chosen=key=>chapters.find(x=>x.key===key);
  const name=i=>rooms[i].code+" · "+rooms[i].name;
  const bits=n=>(n>>>0).toString(2).split("1").length-1;
  const node=(tag,cl,...items)=>{const e=make(tag,cl);e.append(...items);return e};
  const chapters=[];
  const add=(key,title,badge,draw,done=false)=>chapters.push({key,title,badge,draw,done});
  const box=make("div","wayBox");box.id="wayBox";
  const valid=()=>popup.open&&box.isConnected&&turn===read(4)&&!f(2048)&&!read(154);
  const menu=make("div","wayMenu"),detail=make("section","wayDetail");
  const compact=make("select","control");compact.id="waySection";compact.setAttribute("aria-label","Choose a path");
  const open=fn=>{if(valid()){popup.addEventListener("close",fn,{once:true});popup.close()}};
  const address=i=>i===r?"Here":rooms[i].code;
  const stampLine=make("div","wayStamp");
  stampLine.append(make("span","",live?"Live · "+rooms[r].code:"History · Turn "+turn),make("span","",stamp(read(3))));
  let firstLeg=null,target=-1,advice="",metric="",alternative=null;
  const focus=(where,hint,extra="")=>{target=where;advice=hint;metric=extra};
  const line=s=>detail.append(make("p","wayText",s));
  function checks(...rows){
    const tray=make("div","wayRows");
    for(const {k,s,done} of rows)tray.append(node("div","wayRow"+(done?" complete":""),
      make("span","wayDot",done?"✓":"○"),make("div","",k),make("small","",s)));
    detail.append(tray);
  }
  function reveal(label,answer){
    const more=make("details","wayHint");
    more.append(make("summary","",label),make("p","",answer));detail.append(more);
  }
  function jump(caption,fn){alternative={caption,fn}}
  function story(){
    if(typeof nightLens!=="undefined")nightLens=false;
    select("scene");
  }
  function finish(){
    const padder=make("div","wayNow");
    padder.append(make("small","wayCap",metric||(target>=0?name(target):"Field note")),make("p","",advice));
    const paths=make("div","wayLinks");
    if(live){
      if(read(5)>=20000)paths.append(make("small","","The journal is full. Export this story from Saves."));
      else if(target>=0&&target!==r){
        const path=firstLeg||route(r,target),next=path[1];
        if(next>=512&&surfacePost()){
          paths.append(button("Enable lower routes",()=>open(()=>setPostDepth(true)),"control"));
        }else if(next!==undefined&&yes(walking(next))){
          const label="Step to "+rooms[next].code;
          const walk=button(label,()=>open(()=>{
            if(turn!==read(4)||read(0)!==r||!yes(walking(next)))return;
            story();go(walking(next));
          }),"primary");
          walk.id="wayStep";walk.dataset.to=next;
          paths.append(walk,make("small","",path.length-1+(path.length===2?" passage":" passages")+" to "+rooms[target].code));
        }else if(!path.length)paths.append(make("small","","No ordinary walking route yet."));
      }
      if(alternative)paths.append(button(alternative.caption,()=>open(alternative.fn),"control"));
      const back=button("Room",()=>open(story),"control");back.id="wayRoom";paths.append(back);
    }else paths.append(make("small","","Read-only · Return to Live before moving."));
    if(typeof openKeeps==="function")paths.append(button("Belongings",()=>open(()=>openKeeps()),"quiet"));
    padder.append(paths);detail.append(padder);
  }
  const planTitle=(n,what)=>n+" "+(n===1?"action":"actions")+" to "+what;
  if(!home){
    add("start","The shutter",bits(read(2)&2047)+" / 11",()=>{
      const path=waysAhead.opening();
      const met=f(16),near=f(256);
      if(f(1024)){
        line("The switches are behind her. The way home is open.");
        checks(note("Bring the release back",address(0),!r));
      }else if(near){
        line("The last stair is open. Reading any one inscription is enough.");
        checks(note("Read a switch plate",address(7),f(512)),note("Decide what to do about the exit",address(7),false));
      }else{
        line(met?"The projector needs three things. Kas can find them in any order.":"There are two jobs before the lift can move. Kas can collect the fuse while the floor is wet.");
        if(!met)checks(note("Trace the pipe at the Manifold",address(1),f(1)),
          note("Copy the stamp under the bench",f(1)?address(0):"After the wheel",f(2)),
          note("Clear the drains",f(2)?address(10):"Needs stamp",f(4)),
          note("Collect a porcelain fuse",address(9),f(8)),
          note("Fit the fuse in the dry lift",f(4)&&f(8)?address(15):"Needs both",met));
        checks(note("Learn the signal",address(3),f(32)),
          note("Find the archive record",met?address(5):"Beyond lift",f(128)),
          note("Recover the inspection lens",met?address(13):"Beyond lift",f(64)),
          note("Use the projector",f(32)&&f(64)&&f(128)?address(6):"Needs all three",near));
      }
      if(!path||!path.length){focus(0,"She has a question for you. Answer it here, in Room.");return}
      const stop=path.findIndex(c=>c>=512),place=stop<0?0:stop?path[stop-1]:r;
      const clues={1:"Follow the painted band back to its wheel.",0:"Look beneath the bench for the stamp.",10:"Match the mark on the cuff.",9:"Check the drawer for one unbroken wire.",15:"Find the two empty clips.",3:"Send the signal for waiting.",5:"Check the drawer with her number.",13:"Look in the velvet.",6:"Fit the lens and use the signal.",7:f(512)?"Turn back with Kas.":"Read one inscription on the exit."};
      const hint=stop<0?"Take the release home.":clues[place];
      focus(place,rooms[place].name+" · "+hint,planTitle(path.length,"her question"));
      reveal("Show a shortest route to the next task",
        (path.slice(0,stop<0?path.length:stop).map(i=>rooms[i].name).join(" → ")||"Stay here")+
        ". "+(({526:"Close wheel 4.",529:"Open H3.",522:"Knock three times."})[path[stop]]||hint));
      line("The count uses ordinary passages and successful actions. It stops before her choice and leaves out optional detours.");
    });
  }
  add("bell","Night Bell",read(15)?"Answered":read(13)+" / 5",()=>{
    line("She works on the bell in minutes you spend away. Turning a camera costs time without helping her sew.");
    const m=read(16),marks=[15,60,180,360,480];
    checks(...marks.map((n,i)=>note(milestones[i+1],duration(n),m>=n)),note("Answer the bell",read(15)?"Heard":"At the glass",read(15)));
    focus(-1,read(15)?"Her signal still works across the room.":m<480?duration(marks[read(13)]-m)+" of work until the next mark. Story waits and errands can use some of your time away.":"Her signal is ready. Listen for its rhythm.");
    jump("Bell",()=>select("bell"));
  },read(15));
  if(home){
    if(!beat||beat<12)add("six","Six Minutes",beat+" / 12",()=>{
      const n=6-read(54),h=read(52);
      line(beat?sixTitles[beat]+" · At the Warm Wall":"The chair has moved. Kas can start here without collecting any letters.");
      checks(note("Check the chair",address(0),beat>0),note("Draw the circles",beat===2?n+" min left":"Chalk",beat>1),
        note("Give her time",beat===2?read(54)+" / 6 min":"At home",beat>2));
      if(beat>=3)checks(note("Hold the slip to the lamp",address(0),beat>=4),
        note("Read three groups",beat>4?"3 / 3":h+" / 3",beat>4));
      if(beat>=5)checks(note("Follow the spoon to the door",address(0),beat>=9));
      if(beat>=9)checks(note("Wait or knock",beat===9?n+" min or a knock":"Answered",beat>9));
      if(beat===4)reveal("Count the next group","Tap "+String(read(53))[h]+" times using one group button.");
      const action=beat===4?"Use the paper’s nick to find the first group.":beat===2?"Give Kas "+n+" more minutes away at home.":beat===9?"Either knock softly or stay away for "+n+" more minutes.":sixActions[(beat<2?beat:beat===3?2:beat+1)];
      focus(0,action+(r===0&&read(1)?" Return to the first room view.":""));
    });
    if(beat>=12&&adr<12)add("bridges","The Second Address",bits(read(64))+" / 4",()=>{
      if(adr<4){
        line("The bridge is hidden underneath a familiar place. Return to the Warm Wall and face the room.");
        checks(note("Tea for two","Complete",true),note("Lift the cup",address(0),adr>=1),
          note("Peel back the paper",address(0),adr>=2),note("Open the door",address(0),adr>=3));
        focus(0,addressVerb[adr]+".");return;
      }
      if(adr===4){
        const p=waysAhead.bridges(),cmd=p[0];
        line("Each machine takes one part from another wing. Empty its own drawer first. A wrong fit leaves the part in her coat.");
        checks(...wings.slice(1).map((w,i)=>{
          const m=1<<i,visited=String(read(61)).includes(String(i+1));
          return note(w,read(64)&m?"Running":read(60)&m?"Fitted":read(59)&m?"Missing part":visited?"Drawer full":"Unseen",read(64)&m);
        }));
        reveal("Show one efficient move",cmd===591?"Take the "+implements8[read(58)-1].toLowerCase()+".":addressVerb[cmd-583]+".");
        focus(0,"The count begins inside the Warm Wall. Keep the ticket with the order of your first crossings.",planTitle(p.length,"the clock"));return;
      }
      if(adr===5){
        line("The clock uses your own first crossings. A wrong note resets the bells. The four machines stay running.");
        checks(note("Running machines","4 / 4",true),note("Clock bolts",read(62)+" / 4",false));
        reveal("Show the next bell",wings[+String(read(61))[3-read(62)]]+".");
        focus(0,"Read the ticket backwards, one bell at a time.");return;
      }
      if(adr<10){
        line("The last bolt has slid back.");
        focus(0,adr===6?"Approach the ticket window.":adr===7?"Give away the only key or press it into wax. Either choice lets the story continue.":"Return home to hear what happens next.");return;
      }
      checks(note("Pick up the envelope",address(read(65)),read(66)),note("Open it at home",address(0),false));
      focus(read(66)?0:read(65),read(66)?"The letter goes home unopened.":"Check your side of the first bridge you crossed.");
    });
    if(adr>=12&&sail<11)add("ferry","The Night Ferry",bits(read(71))+" / 3",()=>{
      const where=sail<3?0:read(78);
      if(sail<5){
        line("The letter leads to a fare. Take it to the water.");
        checks(note("Read the envelope","At home",true),note("Take the fare",address(0),sail>=2),note("Reach the landing",sail>=3?address(where):"With the fare",sail>=3));
        focus(where,ferryVerb(608+sail)+".");return;
      }
      if(sail===5){
        line("Use the second camera at each marked landing and listen. The tide changes every fifteen minutes.");
        checks(...[4,11,15].map((p,i)=>note(land(p),read(71)&(1<<i)?"Heard":p===read(68)?"At berth":"Unheard",read(71)&(1<<i))),
          note("Open the register",read(71)===7?"Landing 08":"Needs all three",false));
        focus(where,read(71)===7?"Take all three clues to landing 08.":"A shut channel may open on the next tide. Plot a course on the chart.");
        if(where===r)jump("Tide chart",()=>chart(9));return;
      }
      if(sail===6){
        line("Each clue rules out one half of the remaining doors.");
        checks(note("All three clues","Heard",true),note("Doors ruled out",bits(read(73))+" / 8",false));
        reveal("Read all three clues together","Try cabin "+(read(72)+1)+".");
        focus(where,"Compare the cabin drawing with the three clues in her coat.");return;
      }
      focus(where,sail===7?"Welcome Ten.":sail===8?"Punch the fare or give her the wheel. Both choices continue the story.":sail===10&&read(75)<10?"Leave Ten "+(10-read(75))+" more minutes alone at the rail.":"Make landfall.");
    });
    if(sail>=11)add("table","The Fourth Place",placeCount(),()=>{
      if(seat<4){
        line("The invitation follows either ferry ending.");
        const atBoat=!seat&&sail>=12&&read(78)===r;
        focus(atBoat?r:0,seat?tableVerbs[seat]+".":"Accept the invitation at home"+(sail>=12?" or aboard the ferry.":"."));return;
      }
      line("The first bridge and the way the door opened decide the seating. A wrong place leaves the object in your hand.");
      const held=seat===4?read(82):0;
      checks(...tableThings.map((n,i)=>note(n,read(83)&(1<<i)?"Laid":held===i+1?"Held":"On the bed",read(83)&(1<<i))));
      if(held){
        const spot=[0,1,2,3].find(i=>read(84,i)===held-1);
        reveal("Find the place for this object",tablePeople[held-1]+" · "+tableVerbs[8+spot]+".");
      }
      focus(0,seat===4?(tableFull()?"Pull up the last chair.":held?"Tap the right place for the item she’s holding.":"Choose one of the objects on the bed."):seat===5?"Finish this memory and return to the table.":seat===6?"Take the last chair.":seat===7?"Choose between a knock and drawing the wool.":seat===9&&read(86)<3?"Allow "+(3-read(86))+" more minutes of quiet at the table.":seat<10?"Answer from your side.":seat<12?"Return to the table.":"The meal is over. A double knock at home calls them back.");
    },seat>=12);
  }
  if(home){
    const remaining=(d,mail)=>[0,1,2].filter(k=>mail?!read(41,3*d+k):!(read(31,streetSite(d,k))&1));
    const all=Array.from({length:16},(_,d)=>d);
    const origin=districtOf(r);
    const dials=read(40),plates=read(11);
    let district=origin,deep=!surfacePost();
    const districtPage=mail=>{
      const done=d=>mail?read(45,d):!remaining(d,false).length;
      const d=district;
      const selectDistrict=make("select","control");selectDistrict.id="wayDistrict";selectDistrict.setAttribute("aria-label","District");
      all.forEach(n=>selectDistrict.add(new Option(pad(n+1)+" · "+districts[n]+" · "+(done(n)?"Done":(3-remaining(n,mail).length)+" / 3"),n)));
      selectDistrict.value=String(d);selectDistrict.onchange=()=>{district=+selectDistrict.value;show(mail?"post":"roof")};
      detail.append(selectDistrict);
      if(mail){
        line("Each ticket can be reached from either end of its chute. Dial its holes at either desk. A wrong count resets the dial alone.");
        if(r<512){
          const label=make("label","waySwitch"),toggle=make("input");
          toggle.id="wayDeep";toggle.type="checkbox";toggle.checked=deep;
          toggle.onchange=()=>{deep=toggle.checked;show("post")};
          label.append(toggle,make("span","","Consider both street and lower routes"));detail.append(label);
        }
      }else line("The copper plates sit beside the street chutes. Picking up a ticket leaves the plate in place.");
      checks(...[0,1,2].map(k=>{
        const id=streetSite(d,k),got=mail?read(41,3*d+k):read(31,id)&1;
        return note(mail?decks[k]+" ticket":"Plate "+(k+1),got?"Collected":address(id)+(mail?" / "+address(read(42,3*d+k)):""),got);
      }));
      if(mail){
        checks(note("Dial catches",done(d)?"3 / 3":read(44,d)+" / 3",done(d)),note("Corners for the lock",Math.min(dials,4)+" / 4",dials>=4),note("Door sign",read(46)?signs[read(46)-1]:"At home",read(46)),note("Last envelope",read(48)?"Opened":dials+" / 16 letters",read(48)));
        if(!remaining(d,true).length&&!done(d)){
          const slip=orderFor(d).map(k=>read(41,3*d+k));
          reveal("Read the slip","Dial "+slip.join(" · ")+". Next count "+slip[read(44,d)]+".");
        }
        jump("Night Post",()=>postTab(dials>=4&&!read(46)||dials===16&&!read(48)));
      }
      if(done(d)){
        if(mail&&dials>=4&&!read(46)){focus(0,"Four envelope corners are enough to fit the lock. Choose a sign at home.");return}
        if(mail&&dials===16){focus(0,read(48)?"All seventeen envelopes have been opened.":"Open the last envelope at her door.");return}
        if(!mail&&plates===48){focus(0,f(262144)?"She can turn the crank again whenever she likes.":"The roof is ready. Take all 48 plates back to her bench.");return}
        const another=all.find(n=>!done(n));
        focus(-1,"This district is complete. Try "+districts[another]+" next.");return;
      }
      const plan=waysAhead.pickup(d,mail,deep);
      firstLeg=plan.firstLeg;
      const dest=plan.stops[0],pick=remaining(d,mail).length>0;
      const action=pick?mail?"Take the ticket.":"Lift the copper plate.":"Dial the slip in order.";
      focus(dest,name(dest)+" · "+action,plan.moves+" ordinary "+(plan.moves===1?"passage":"passages")+" for this district");
      reveal("Show the shortest stop order",plan.stops.map(n=>rooms[n].code).join(" → ")+". Count includes walking to each remaining pickup"+(mail?" and the desk":"")+". Lifts between solved districts are excluded.");
    };
    add("post","Night Post",dials+" / 16",()=>districtPage(true),read(48));
    add("roof","Copper roof",plates+" / 48",()=>districtPage(false),f(262144));
    const pool=read(104);
    add("pool","The Deep End",Math.min(pool,4)+" / 4",()=>{
      line("Use Windows in the Lower Reservoir, then a Cutaway to move the fittings.");
      checks(note("Check the left shoe",address(4),pool>0),note("Preserve the wheel settings","Print",!!read(105,4)),note("Open the drain",pool===6?"Refilled":pool>1?"Empty":"Full",pool>=2&&pool<6));
      if(pool>=2)checks(note("Stool in the centre","Outline",read(93,4)===1),note("Chalk on the floor","Cross",read(94,4)));
      if(pool>=3)checks(note("Light on the stool",read(106)===4?"In place":read(106)<0?"In coat":rooms[read(106)].code,read(106)===4),note("Ceiling light","Shaded setting",read(96,4)===1));
      focus(4,["Check the fourth window.","Take a print of the wheels, then turn the brass valve.","Line up the stool and chalk. Kneel at the outline.","Bring the lamp to the stool and shade the ceiling. Reach through the glass.","The passage is open. Filling the bath will seal it.","The passage stays open while the bath is dry.","Open the drain again to uncover the passage."][pool]);
    },pool>=4);
    add("hours","The Hours Between",life?"Open":"Ready",()=>{
      line("Her visitors, the orchard and the survey share a clock. They can advance in parallel.");
      checks(note("Open Hours","At street level",life),note("Unfold the survey","After Hours",read(230)),note("Start the night rounds","After survey",read(280)));
      if(!life){focus(0,"Start Hours at the bench or choose Hours beneath a street room.");return}
      checks(note("The Second Cup",read(165)+" / 8 traces",read(165)===8),note("Open the folded paper",address(140),read(140)&1),
        note("Plant the first pip",address(140),read(129,140)),note("Light and water",read(149)?"Harvested":"Salt Orchard",read(149)));
      const noteText=read(150)===4?"She has asked for a little time. Let her choose what to do at home.":!read(129,140)?"Look for the folded paper in Salt Orchard 01.":"Fill the pan, feed the wick, then light the tree and watch for a moth.";
      focus(read(150)===4?0:140,read(149)?"New trees can grow in the other districts. Eight comes to the Warm Wall.":noteText);
      if(read(280)&&read(281))jump("Replay",()=>openRounds());
    });
    if(life)add("cup","The Second Cup",read(165)+" / 8",()=>{
      const phase=read(150),left=read(159),known=read(166),past=read(156);
      line(visitsTitle()+" · "+(past?past===1?"One visit":past+" visits":"The chipped cup is drying on the table.")+" Eight follows the same clock even when Kas is away.");
      checks(note("Traces remembered",read(165)+" / 8",read(165)===8),
        note("Familiar greeting",read(158)>=2?"Learnt":read(158)?"Once":"Unheard",read(158)>=2));
      if(known)line(cupTraces.filter((_,i)=>known&(1<<i)).join(" · "));
      const actions=[
        "Eight comes to the Warm Wall in "+duration(left)+". You can wait for her at home.",
        "Eight will wait at the door for another "+duration(left)+".",
        "The tea goes cold in "+duration(left)+". Sit with her or give them time alone.",
        "Check what Eight left near the table. Another visit can replace the trace.",
        "Kas has asked for a few minutes of her own. Come home to answer.",
        "Come back when Kas is ready.",
        "Answer with a greeting. She can learn a rhythm she’s heard before.",
        "Hand back the chipped cup. There will be another visit."
      ];
      focus(0,actions[phase],"Warm Wall · Hours");
    },read(165)===8);
    if(life)add("mouse","The Tin Mouse",bits(Math.max(0,read(205)))+" / 16",()=>{
      const h=read(180),on=read(201),key=read(205)===65535;
      line("Each first reply that makes it home lights one district. There is a second mechanism after the last light.");
      checks(note("Give Kas her own time",h===2?"Paused":h?"Active":"In Hours",h===1),
        note("Wind the tin mouse",on?"Wound":"In Hours",on),
        note("Dispatch replies",bits(Math.max(0,read(205)))+" / 16 stars",key));
      if(key)checks(note("Brass teeth",read(220)+" / 3",read(220)===3),note("Last light","A choice",read(222)));
      if(key&&r<512&&live&&read(201))jump("The seventeenth light",()=>openCuts());
      let noteText=!h?"Open Hours and give her time of her own.":h===2?"Resume her hourly walks in Hours.":!on?"Wind the mouse in Hours.":"Give them time away. The mouse moves on eligible hourly walks.";
      if(r>=512)noteText="Return to street level to use the hourly walks.";
      else if(read(144)>=0)noteText="Let her finish the current repair or cancel it in Hours.";
      else if(read(280)===1&&read(282))noteText="Pause the night rounds to give the mouse its hourly walks again.";
      else if(h&&read(181)>=read(198))noteText="Her hourly journal is full. Export this story before starting another.";
      else if(r===read(78)||!r&&([2,9].includes(beat)||seat===9&&read(86)<3||read(150)===4))noteText="Step away from the ferry or finish the waiting scene at home first.";
      if(key)noteText=read(222)?"The lock remembers her answer.":"The order comes from your own deliveries. Examine the three brass teeth.";
      focus(r>=512?0:-1,noteText);
    },read(222)>0);
  }
  function show(key){
    const page=chosen(key)||chapters[0];
    compact.value=page.key;
    for(const b of menu.children)b.setAttribute("aria-pressed",String(b.dataset.key===page.key));
    detail.replaceChildren();detail.dataset.key=page.key;firstLeg=null;target=-1;advice=metric="";alternative=null;
    detail.append(make("div","wayOver",page.badge),make("h2","",page.title));
    page.draw();finish();
    popup.scrollTop=0;
  }
  modal("Ways forward");popup.className="ways";
  for(const x of chapters){
    const b=button("",()=>show(x.key),"wayPick");b.dataset.key=x.key;
    b.id="way-"+x.key;
    b.append(make("i","",x.done?"✓":"·"),make("span","",x.title),make("small","",x.badge));menu.append(b);
    compact.add(new Option(x.title+" · "+x.badge,x.key));
  }
  compact.onchange=()=>show(compact.value);
  box.append(menu,detail);body.append(stampLine,compact,box);
  const active=life&&!r&&read(150)&&read(99)===13?"cup":read(280)&&read(282)?"hours":r>=16?"post":r===4&&read(99)?"pool":read(99)===13?"hours":seat>=12?"post":["six","bridges","ferry","table"].find(chosen);
  show(chosen(start)?start:home?active:"start");
}
