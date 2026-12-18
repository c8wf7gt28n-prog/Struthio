/* The Inner Life. Plates and the wire both read the selected native turn.
 * Opening the book, reading an object or playing the film costs no time. */
const ilStarts=["The Inner Life","A pipe could do that","Three photographs","The white lie","The other chair","From this side"];
const ilCommands=["The Inner Life","One tap","Two taps","Three taps","Leave the wire still"];
const ilNames=["A spool of red thread","Silver paper","A tram map","A tailor’s chalk","A spectacle lens","An empty matchbox"];
const ilNouns=["spool","silver paper","tram map","chalk","lens","matchbox"];
const ilFaces=["The model","The aperture","The last door","At work","Listening","At the glass"];
const ilTitles=["Clear the table","A piece of ground","The watercourses","The first streets","A city indoors","The aperture","The other chair"];
const ilMade=[
 "I need a table nobody eats at. I’ve been trying to draw this place. I keep running out of paper at the same wall.",
 "There’s the floor. I got down so low to look along it that my cheek took the pattern of the table.",
 "I made the water out of old silver. It stays where I put it. That took some getting used to.",
 "The first street curled up in the night. I put my cup on the post office.",
 "From here I can see both ends of every walk I’ve ever taken.",
 "I cut the hole at the height of my eyes. I had to stand on a book to get to the other side.",
 "I built a chair on the other side of the wall. I don’t know how long your legs are."
];
const ilFound=[
 "I wound it round my wrist on the way back. There’s a pale place on my skin where I counted wrong.",
 "I found a piece without a crease in it. My whole face fits if I close one eye.",
 "The paper goes soft along the folds. Whoever carried it used to change at the same stop every day.",
 "I turned my pocket inside out. The seam had been drawing a line round me.",
 "It makes the cracks in the tiles look wide enough to put a hand through.",
 "An empty matchbox. When you pull out the drawer the little room inside becomes twice as long."
];
const ilAfter=[
 "I haven’t tried the door yet. I’m thinking about what happens to the room behind me.",
 "I kept one hinge. The door can open the width of a finger. For now that’s as far outside as I want to be.",
 "I put the screws in from this side. I want to be here tomorrow. There’s a small chair I haven’t finished sanding."
];
function ilMoment(i){
  const v=k=>api.round_step(i,k),job=v(32),t=v(34);
  if(job===1)return ilFound[v(33)];
  if(job===2)return ilMade[t];
  if(job===3)return ilAfter[read(372)];
  if(job>=4)return ["I put a little tongue of tin under the drain. The stain is still there. I can live with the stain.",
    "The shelf is up. I measured it with the cat asleep and left room for a tail.",
    "The string runs under the door. I shall hear it if anybody comes back.",
    "I’ve turned the cards face down again. You must have had a life before this. Did you have to remember much?"][job-4];
  if(v(39)&2)return "I took the photographs off the table. One left a clean square in the dust.";
  if(v(39)&1)return v(35)>v(10)?"I rolled up both legs of my trousers on the stairs. I could have walked across in my socks.":"I came back the way I remembered. I could feel the water coming up the stitching.";
  return "";
}
function ilSample(i){
  confirmed("Open “"+ilStarts[i]+"”?",()=>{
    if(!accept(unpack(innerTapes[i])))return problem("Couldn’t read the workroom journal.");
    resume();popup.addEventListener("close",()=>ilOpen(),{once:true});
  });
}
function ilDoor(){
  const known=read(360)===1;
  if(!known&&(tab==="past"||!yes(880)))return;
  const waiting=known&&read(366)>0;
  const b=button(waiting?"Kas is asking · The wire":known?"The Inner Life · "+ilTitles[read(362)]:"The Inner Life",()=>{
    if(!known)go(880);
    if(read(360)===1)ilOpen();
  },(waiting?"primary":"control")+" wide");
  b.id="ilDoor";side.prepend(b);
}
function ilOpen(){
  if(popup.open||read(360)!==1)return;
  stopWatch();modal("The Inner Life");popup.className="inner";
  const host=make("div"),nav=make("div","ilNav"),band=make("div","ilTop");
  host.id="ilBody";body.append(nav,band,host);
  const live=tab!=="past"&&read(4)===read(5);
  const ok=()=>host.isConnected&&popup.open&&read(360)===1;
  let cursor=read(4),page=read(366)?1:0,mode=read(372)?(read(372)===1?53:54):read(362)===6?57:55;
  let small=false,idx=-1,timer=0,detail=0,answer="",address=read(0),angle=0;
  const where=r=>rooms[r].code+" · "+placeName(r);
  const el=(p,tag,cls,s)=>{const z=make(tag,cls,s);p.append(z);return z};
  const box=(p,cls)=>el(p,"div","il"+cls);
  const label=(p,s)=>el(p,"div","ilLabel",s),note=(p,s)=>el(p,"p","ilNote",s);
  const title=(p,s)=>el(p,"h2","ilTitle",s);
  const quote=(p,s)=>el(p,"p","ilQuote","“"+s.replaceAll("'","’")+"”");
  const buttonAt=(p,id,s,fn,cls="control")=>{
    const b=button(s,()=>{if(ok()&&read(4)===cursor)fn()},cls);b.id="il"+id;p.append(b);return b;
  };
  function pic(p,id,pointer,w,h,alt){
    const sheet=el(p,"canvas","ilArt");sheet.id="il"+id;sheet.width=w;sheet.height=h;
    sheet.setAttribute("role","img");sheet.setAttribute("aria-label",alt);
    const c=sheet.getContext("2d",{alpha:false}),buf=c.createImageData(w,h);
    if(pointer){paint(pointer,buf);c.putImageData(buf,0,0)}
    else{c.fillStyle="#22231f";c.fillRect(0,0,w,h)}
    return sheet;
  }
  function saveImage(p,c){
    buttonAt(p,"Print","PNG",()=>{const a=make("a");a.href=c.toDataURL();a.download="Inner-Life-"+cursor+"-"+mode+".png";a.click()},"quiet");
  }
  const pair=(p,a,b)=>{const row=box(p,"Pair");el(row,"span","",a);el(row,"b","",String(b));return row};
  const stop=()=>{clearTimeout(timer);timer=0};
  function switchTo(i){stop();page=i;show();popup.scrollTop=0}
  function locate(r){address=r;switchTo(2)}
  function signal(count){
    for(let j=0;j<count;j++){
      tone(520,.12,.31*j,.13,112,-.4);tone(967,.08,.31*j+.04,.035,270,.38);
    }
  }
  function act(c){
    if(!live||!yes(c)||read(4)!==cursor)return;
    stop();const stage=read(362),verdict=read(372),isReply=c>=881&&c<=884;
    if(isReply&&c<884)signal(c-880);
    go(c);
    if(!ok()){popup.close();return}
    cursor=read(4);address=read(0);idx=-1;
    answer=isReply?text(api.line()):"";
    if(!isReply){
      if(verdict!==read(372))mode=54;
      else if(stage!==read(362))mode=read(362)===6?57:52;
      else if(mode!==52&&mode!==53&&mode!==54)mode=55;
    }
    switchTo(read(366)||isReply?1:0);
  }
  function controls(p){
    if(!live){note(p,"Recall · Return to Live to answer or advance time.");return}
    if(read(430)===1){note(p,"Her earlier rounds end here. Continue her walks in The Long Years.");
      buttonAt(p,"LongYears","The Long Years",()=>{popup.close();popup.addEventListener("close",()=>openYears(),{once:true})});return}
    if(read(281)>=read(334)){note(p,"This round book is full. You can still read every recorded visit.");return}
    if(!yes(814)){
      if(!read(282)&&yes(807))buttonAt(p,"Resume","Resume Night Rounds",()=>act(807),"primary wide");
      else note(p,"Finish the visit or the work in progress before starting another round.");
      return;
    }
    label(p,"Pass time on rounds");
    const clock=box(p,"Clock");
    ["15 min","1 hour","6 hours","1 day"].forEach((s,i)=>{
      const b=buttonAt(clock,"Time"+i,s,()=>act(814+i),i===2?"primary":"control");
      b.disabled=!yes(814+i);
    });
    if(read(366))note(p,"Kas will put the test away after "+duration(read(377)*15)+" of rounds. Ordinary walks leave it open.");
    else if(!read(364))note(p,"Give her a few hours. She’ll take the streets she knows and bring things back here.");
  }
  function studio(){
    const stage=read(362),end=read(372),desk=read(363),heading=mode===54?(end===1?"One hinge":"From this side"):ilTitles[stage];
    const grid=box(host,"Grid"),left=box(grid,"Main"),right=box(grid,"Aside");
    const sheet=pic(left,"Plate",small?api.small_frame(mode):api.frame(mode),small?416:800,small?240:480,heading+" · "+ilFaces[mode-52]);
    const cameras=box(left,"Cameras");
    for(const id of [55,52,56,57,53,54]){
      if(id===53&&stage<6||id===54&&!end)continue;
      const b=buttonAt(cameras,"Cam"+id,ilFaces[id-52],()=>{mode=id;show()},"quiet");
      b.setAttribute("aria-pressed",String(mode===id));
    }
    const foot=box(left,"Foot");label(foot,"Plate "+pad(mode-51)+"  /  "+where(desk));
    buttonAt(foot,"Size",small?"800 × 480":"416 × 240",()=>{small=!small;show()},"quiet");saveImage(foot,sheet);
    label(right,"Workshop   /   "+pad(stage)+" of 06");
    title(right,heading);
    const progress=box(right,"Rule");
    for(let j=0;j<6;j++)el(progress,"span",stage>j?"set":"");
    quote(right,mode===54?ilAfter[end]:mode===56&&read(366)?"Let me ask you something this time.":mode===57&&stage===6?"I keep getting up to offer you my seat.":mode===57&&stage===5?"I moved my head to the left. The light inside the little room went out.":mode===52&&stage===6?"From this side of the model I can see right into my own room.":ilMade[stage]);
    if(end)buttonAt(right,"Post","A note under the seat",()=>switchTo(5),"primary wide");
    if(read(366))buttonAt(right,"GoWire","Answer Kas on the wire",()=>switchTo(1),"primary wide");
    const carry=read(379),goal=read(365),task=read(410);
    const whereNow=box(right,"Now");
    label(whereNow,"Kas now   /   "+rooms[read(0)].code);
    el(whereNow,"strong","",placeName(read(0)));
    if(carry>=0)note(whereNow,"Carrying "+ilNames[carry].toLowerCase()+" back to the table.");
    else if(goal>=0)note(whereNow,["","Searching for materials","Returning to the table","Checking the hinges","Moving the drain","Fitting a cat shelf","Tying a bell cord","Laying out three cards"][task]+" · "+placeName(goal));
    else note(whereNow,read(366)?"A test is waiting on the wire.":end?"She’s on her rounds again. The model stays behind.":"She’s making her usual rounds between trips to the worktable.");
    buttonAt(whereNow,"Here","Find her on the map",()=>locate(read(0)),"quiet wide");
    controls(right);
    if(read(364)){
      const news=box(left,"Dispatch");label(news,"Last page   /   "+stamp(read(3)));
      const last=read(417);
      note(news,last>0?ilMoment(last-1):text(api.line()));
      buttonAt(news,"SeeDays","Read her days",()=>switchTo(4),"quiet");
    }
  }
  function wire(){
    const q=read(366),grid=box(host,"Grid"),left=box(grid,"Main"),right=box(grid,"Aside");
    const seen=read(367);
    label(left,"Test   /   "+pad(seen)+"    ·    "+(q?"Waiting":"Wire still"));
    title(left,q===1?"An echo with a pulse":q===2?"Three photographs":q===3?"The wrong address":"The other end");
    if(q>1){
      const wanted=read(375),falseClaim=[0,1,2].map(i=>read(374,i)).find(r=>r!==read(400,wanted));
      quote(left,q===2?"I’ve put the photographs in a different order. Where did I find the "+ilNouns[wanted]+"?":
        "I’m sure I found the "+ilNouns[wanted]+" at "+placeName(falseClaim)+". Which of these do you remember?");
      const photos=box(left,"Photos");
      for(let j=0;j<3;j++){
        const r=read(374,j),piece=read(420,j),b=buttonAt(photos,"Reply"+(j+1),"",()=>act(881+j),"ilCard");
        b.disabled=!live||!yes(881+j);
        const pick=read(403,piece)-1;
        pic(b,"Photo"+j,api.round_frame(pick,0,j),800,480,where(r));
        el(b,"strong","",pad(j+1)+"   "+rooms[r].code);
        el(b,"span","",placeName(r));
      }
      note(left,"Touch a photograph to send its number in taps. You can look through Materials or Her days before you answer.");
      if(live)buttonAt(left,"Silence","Leave the wire still",()=>act(884),"quiet");
    }else{
      pic(left,"Listener",api.frame(q?56:57),800,480,"Kas on the other side of the wire");
      if(q){
        const n=read(376);
        quote(left,"I’ll go first. Give it back exactly the way you heard it.");
        const test=box(left,"Rhythm");el(test,"b","","●   ".repeat(n).trim());
        buttonAt(test,"Listen","Hear the knocks",()=>{
          try{if(!ctx)$("audio").click();if(ctx){ctx.resume();signal(n)}}catch(e){problem("Sound unavailable. Count the marks instead.")}
        },"quiet");
        const knocks=box(left,"Clock");
        for(let j=1;j<=4;j++){
          const a=buttonAt(knocks,j===4?"Silence":"Reply"+j,["","One tap","Two taps","Three taps","Silence"][j],()=>act(880+j));
          a.disabled=!live||!yes(880+j);
        }
      }else{
        const last=read(20,read(4)),just=last>=881&&last<=884;
        quote(left,answer||(just?text(api.line()):["I used to think a pipe could answer me. I’m trying to think of something a pipe couldn’t possibly know.",
          "I put a little mark in the margin. I didn’t say what it meant.","I put two sets of pencil marks down. What I remember and what came back.","No answer. I drew a line all the way across the page so I wouldn’t keep coming back to fill it in."][read(416)]));
      }
    }
    label(right,"Her working theories");
    const ideas=["An echo","A clock","A passing visitor","A witness who remembers"];
    const words=["Perhaps I’m hearing my own hand come back through the wall.","I should try it a minute earlier tomorrow.","Someone stops here on the way to somewhere else.","I wonder who keeps the things that I forget."];
    for(let j=0;j<4;j++){
      const x=read(373,j)/100;
      pair(right,ideas[j],x.toFixed(2)+"%");const bar=box(right,"Bar");
      el(bar,"span",j===read(371)?"top":"").style.width=x+"%";
    }
    quote(right,words[read(371)]);
    pair(right,"Remembered · Missed · Quiet",[read(368),read(369),read(370)].join("   /   "));
    note(right,"These weights describe Kas’s beliefs. A matching rhythm could be an echo. Remembering a room takes more.");
    controls(right);
  }
  function things(){
    const order=[0,1,2,3,4,5].filter(j=>read(402,j)>0).sort((a,b)=>read(403,a)-read(403,b));
    const grid=box(host,"Grid"),left=box(grid,"Main"),right=box(grid,"Aside");
    label(right,"Custody   /   "+order.length+" pieces found");title(right,"What she kept");
    if(!order.includes(detail))detail=order.at(-1);
    for(const j of order){
      const b=buttonAt(right,"Thing"+j,"",()=>{detail=j;angle=0;show()},"ilStrip");
      b.setAttribute("aria-pressed",String(j===detail));
      el(b,"b","",ilNames[j]);el(b,"small","",rooms[read(400,j)].code+"   →   "+(read(402,j)===1?"Coat":"Model"));
    }
    if(!order.length){
      pic(left,"Empty",api.frame(52),800,480,"The bare worktable");
      note(right,"The table is clear. Look again after she’s been out.");controls(right);return;
    }
    const r=read(400,detail),at=read(403,detail)-1,on=read(404,detail);
    const photo=pic(left,"Find",api.round_frame(at,0,angle),800,480,where(r));
    const foot=box(left,"Foot");label(foot,where(r));buttonAt(foot,"Angle","Turn view",()=>{angle=(angle+1)%4;show()},"quiet");saveImage(foot,photo);
    quote(left,ilFound[detail]);
    label(right,"Specimen   /   "+String(read(408,detail)).padStart(4,"0"));
    pair(right,"Found",stamp(read(409,detail)));pair(right,"Now",where(read(401,detail)));
    if(on)pair(right,"Installed",stamp(api.round_step(on-1,0)));
    pair(right,"Rounds carried",read(406,detail));pair(right,"Wear",read(405,detail)+" / 100");
    pair(right,"Value to Kas",read(407,detail)+" / 100");
    buttonAt(right,"Locate","Open the original address",()=>locate(r),"control wide");
    buttonAt(right,"Witness","Replay the find",()=>{idx=at;switchTo(4)},"quiet wide");
  }
  let includeMiss=false;
  function days(){
    const events=[],v=api.round_step;
    for(let i=read(418);i<read(281);i++){
      if(v(i,32)||v(i,39)&2||(includeMiss&&v(i,39)&1))events.push(i);
    }
    const grid=box(host,"Grid"),left=box(grid,"Main"),right=box(grid,"Aside");
    label(right,read(364)+" stops   /   "+read(389)+" rooms");
    title(right,"Her days");
    const only=buttonAt(right,"Corrections",includeMiss?"Hide changed waterlines":"Include "+read(415)+" changed waterlines",()=>{
      stop();includeMiss=!includeMiss;show();
    },"quiet wide");
    only.setAttribute("aria-pressed",String(includeMiss));
    if(!events.length){
      pic(left,"Empty",api.frame(55),800,480,"Kas at the table");
      note(right,"No entries yet. On her rounds she records finds, work on the model and measurements that surprised her.");controls(right);return;
    }
    if(!events.includes(idx))idx=events.at(-1);
    const names=i=>["Changed waterline","Found the "+ilNouns[v(i,33)],ilTitles[v(i,34)],"The last door","The tin drain","The cat shelf","The bell cord","A new experiment"][v(i,32)]||"";
    const desc=i=>v(i,39)&2?"The unanswered test":names(i);
    const a=events.indexOf(idx),job=v(idx,32),r=v(idx,2),type=job===2?(v(idx,34)===6?57:52):job===3?54:job===7?56:0;
    const stage=v(idx,34);
    const sheet=pic(left,"Still",type?api.inner_frame(idx,type):api.round_frame(idx,0,0),800,480,desc(idx));
    const foot=box(left,"Foot");label(foot,stamp(v(idx,0))+"   /   "+where(r));saveImage(foot,sheet);
    quote(left,ilMoment(idx));
    if(job===1||job===2)pair(left,ilNames[v(idx,33)],"Model   "+stage+" / 6");
    if(v(idx,39)&1)pair(left,"Expected "+v(idx,38)+" mm","Measured "+v(idx,10)+" mm");
    const row=box(left,"Cameras");
    function change(n){stop();idx=events[n];show()}
    buttonAt(row,"Prev","Earlier",()=>change(a-1)).disabled=!a;
    const run=()=>{
      if(!ok()||page!==4)return stop();
      if(a===events.length-1){stop();show();return}
      idx=events[a+1];show();
    };
    buttonAt(row,"Play",timer?"Pause":"Play",()=>{
      if(timer){stop();show();return}
      if(a===events.length-1)idx=events[0];
      timer=-1;show();
    },"primary");
    buttonAt(row,"Next","Later",()=>change(a+1)).disabled=a===events.length-1;
    buttonAt(row,"Room","See the address",()=>locate(r),"quiet");
    const list=box(right,"List");
    // Window long runs around the selected event. The scrubber spans the full journal.
    const skip=el(right,"input","scrub");skip.type="range";skip.id="ilScrub";skip.min=0;skip.max=events.length-1;skip.value=a;
    skip.setAttribute("aria-label","Entry in Kas’s journal");skip.onchange=()=>change(+skip.value);
    const low=Math.min(Math.max(0,a-13),Math.max(0,events.length-27));
    for(let j=low;j<Math.min(low+27,events.length);j++){
      const i=events[j],b=buttonAt(list,"Day"+i,"",()=>change(j),"ilStrip");
      b.setAttribute("aria-pressed",String(a===j));
      el(b,"b","",desc(i));el(b,"small","",stamp(v(i,0))+"  ·  "+rooms[v(i,2)].code);
      if(a===j)list.scrollTop=Math.max(0,b.offsetTop-list.offsetTop-110);
    }
    pair(right,"Selected event",(a+1)+" / "+events.length);
    for(let j=0;j<3;j++)if(read(412+j)>=0){
      const dest=read(412+j);
      buttonAt(right,"Fixture"+j,["Drain","Cat shelf","Bell cord"][j]+" · "+where(dest),()=>locate(dest),"quiet wide");
    }
    if(timer){clearTimeout(timer);timer=setTimeout(run,2450)}
  }
  // This is the letter at the selected turn. Nothing here scans the future.
  function postscript(){
    const end=read(372);
    if(!end){switchTo(0);return}
    const grid=box(host,"Grid"),left=box(grid,"Main"),right=box(grid,"Aside");
    const page=el(left,"article","ilPaper");page.id="ilLetter";
    const first=[0,1,2,3,4,5].sort((a,b)=>read(403,a)-read(403,b))[0];
    const found=read(400,first),desk=read(363);
    let l=read(418);
    while(l<read(281)&&api.round_step(l,32)!==3)l++;
    const date=stamp(api.round_step(l,0));
    const chapter=[
      ["For the person on the other side",where(desk)+"    /    "+date],
      ["I’ve done something very foolish."],
      ["I made the little room where I work. Then I thought I ought to put the table in. And on the table, of course, I had to make the little room where I work."],
      ["I had to stop at the third table. My hands are much too big."],
      ["The first thing I brought here was the "+ilNouns[first]+". I picked it up at "+placeName(found)+". At the time it seemed quite possible I’d be going away, and I remember thinking how silly it was to carry it all that distance."],
      [end===1?"Some of the things I put down in one place, you remembered in another. Once, I tried telling you the wrong address. I wanted to know if you were only repeating me.":"I left the wire on the floor beside the door. You can hear a great many answers with one ear against a floor. It’s very hard to tell which ones are yours."],
      ["Suppose I’m only as far across as the paper. Suppose what looks like a way out is where the paper ends."],
      [end===1?"I took the handle off and put it in my pocket. I’ve saved one hinge. When I want to know if there’s a wind out there I can open the door a little.":"I fastened the door from this side. Tomorrow I can change my mind. That was the part I wanted. Tomorrow."],
      ["Before I put the roofs back on, I looked in through your window."],
      ["You have a terrible view of me. I’ve moved your chair."],
      ["Kas"]
    ];
    chapter.forEach(([s,d],i)=>{el(page,i?"p":"h2","",s);if(d)el(page,"small","",d)});
    pic(right,"LetterPrint",api.frame(53),800,480,"Her chair for you");
    label(right,"A note under the seat");
    note(right,"She folded the paper twice and put the legs of the little chair on top.");
    buttonAt(right,"SaveLetter","Keep the letter",()=>{
      const url=URL.createObjectURL(new Blob([chapter.map(parts=>parts.join("\n")).join("\n\n")+"\n"],{type:"text/plain;charset=utf-8"}));
      const link=make("a");link.href=url;link.download="From-Kas-"+cursor+".txt";link.click();setTimeout(()=>URL.revokeObjectURL(url),1000);
    },"primary wide");
    buttonAt(right,"Seal","Study the door",()=>{mode=54;switchTo(0)},"control wide");
    buttonAt(right,"Seat","Back to the workroom",()=>switchTo(0),"quiet wide");
  }
  function show(){
    if(!ok())return stop();
    nav.replaceChildren();host.replaceChildren();band.replaceChildren();
    const tabs=["Workroom","The wire"+(read(366)?" ●":""),"Her map","Materials","Her days"];
    tabs.forEach((s,j)=>{
      const b=buttonAt(nav,["Table","Wire","Atlas","Objects","Days"][j],s,()=>switchTo(j),"quiet");
      b.setAttribute("aria-pressed",String(page===j));
    });
    label(band,(live?"Live":"Recall")+"   /   "+stamp(read(3)));
    label(band,"Kas   /   "+where(read(0)));
    [studio,wire,()=>ilMap(host,address),things,days,postscript][page]();
    api.frame(activeMode);
  }
  const keys=e=>{
    if(!ok()||e.repeat||e.metaKey||e.ctrlKey||e.altKey||e.target.matches("select,input"))return;
    if(page===1&&read(366)&&/^[123]$/.test(e.key)){e.preventDefault();act(880+Number(e.key))}
  };
  popup.addEventListener("keydown",keys);
  popup.addEventListener("close",()=>{stop();popup.removeEventListener("keydown",keys)},{once:true});
  show();
}
