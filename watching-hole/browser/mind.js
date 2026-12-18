/* The balance reads only the visible decision records. Every adjustment
   exists on this page alone. In particular no trial calls play or recall. */
function openMind(requested){
  if(!api||popup.open||f(2048)||read(154)||!read(180))return;
  const count=read(181),end=read(4);
  if(count<1)return;
  let at=Number.isInteger(requested)?Math.max(0,Math.min(count-1,requested)):count-1;
  const value=(k,i=at)=>api.episode(i,k);
  if(value(0)<0)return;

  const id=(el,key)=>{el.id="md"+key;return el};
  const group=(cls,...kids)=>{const el=make("div","md"+cls);el.append(...kids);return el};
  const label=(el,name)=>{el.setAttribute("aria-label",name);return el};
  const key=(s,fn,a,cls="control")=>label(button(s,fn,cls),a||s);
  const pos=(k,r)=>{const x=label(id(make("input"),k),r);x.type="range";return x};
  const valid=()=>popup.open&&desk.isConnected&&read(4)===end&&!f(2048)&&!read(154)&&read(181)===count;
  const shade=["Clear","Drizzle","Rain","Squall"],stone=["dry","damp","wet","soaked"];
  const places=n=>n<0?"—":read(30,n)<1?"An unopened door":rooms[n].name;
  const terms=["Purpose","Body","Company","Curiosity","Foresight","Habit","Travel","Invitation"];
  const task=["Sleep","Mend","Explore","Study","Tea","Garden","Chime","Walk","Shelter","Listen","Tin mouse"];
  const motives=["The work itself","Her need for rest and safety","The pull of company","A chance to learn","What she expected next","Her past experience","The easier route","Your request"];
  const amount=x=>(x/10).toString().replace("-","−");
  const entry=x=>x>0?"+"+amount(x):amount(x);
  const bucket=n=>n<=4?n:n<=8?5:n<=12?6:n<=24?7:8;
  const intervals=["","hour 1","hour 2","hour 3","hour 4","hours 5–8","hours 9–12","hours 13–24","hour 25 onward"];
  let pair,weights,canFlip,mode=0,trail=[];
  modal("The balance");popup.classList.add("mind");
  const back=key("‹",()=>seek(at-1),"Previous decision"),
    next=key("›",()=>seek(at+1),"Next decision"),
    jumps=id(key("Closest call",closest),"Closest"),
    close=id(key("Footsteps",()=>{if(valid()){popup.addEventListener("close",()=>openFootsteps(at),{once:true});popup.close()}}),"Back"),
    where=id(make("span"),"When"),counter=id(make("span"),"Count"),
    timeBar=pos("Time","Recorded decision");
  timeBar.min="0";timeBar.max=String(count-1);timeBar.disabled=count===1;
  timeBar.oninput=()=>seek(+timeBar.value);
  const atTime=group("Details",counter,where);
  const tools=group("Tools",back,group("When",atTime,timeBar),next,jumps,close);
  const left=group("Plate"),right=group("Ledger"),desk=group("Desk",left,right);
  body.append(tools,desk);

  // A hand balance. Scores are exact tenths, tilt is a bounded illustration.
  const scale=group("Balance");
  const names=[0,1].map(j=>{
    const heading=make("h2"),location=make("span"),over=make("small","",j?"Other course":"Her choice");
    const el=group("Option",over,heading,location);
    return {el,heading,location,over};
  });
  const brass=id(make("canvas"),"Scale");
  brass.width=1080;brass.height=312;brass.setAttribute("aria-hidden","true");
  const verdict=id(make("div","mdVerdict"),"Verdict");verdict.setAttribute("aria-live","polite");
  const lens=make("div","mdReason");
  scale.append(group("Choices",...names.map(n=>n.el)),brass,verdict);
  const caption=id(make("div","mdLine"),"Line");
  const report=group("Report",caption,lens);
  left.append(scale,report);

  // Same starting point for every trial. A coefficient of ten is 100%.
  // Keep integer arithmetic even for negative terms so a tie stays a tie.
  const reset=id(key("Restore",()=>trial(Array(8).fill(10))),"Reset");
  const flip=id(key("Tip the balance",()=>trial(canFlip),null,"primary"),"Flip");
  const lead=make("h2","","What would it take?");
  const changed=make("span","mdTrial","");
  const intro=make("div","mdIntro");
  const pocket=group("Pocket");
  const tally=make("span");
  const peek=id(key("See scales",()=>scale.scrollIntoView({block:"center"}),"Return to the balance","quiet"),"Peek");
  pocket.append(tally,peek);
  const rows=group("Rows",pocket);
  const prefix=group("Terms",make("span","","Weight"),make("span","","A"),make("span","","B"));
  rows.append(prefix);
  const knobs=terms.map((name,k)=>{
    const slider=pos("Weight"+k,name+" weight");
    slider.min=0;slider.max=20;slider.step=1;
    const pct=make("span","mdPct");
    const ticks=group("Track",slider);
    const numbers=[0,1].map(j=>id(make("span","mdNumber"),(j?"B":"A")+k));
    const word=make("label","",name);word.htmlFor=slider.id;
    const row=group("Term",word,ticks,pct,...numbers);
    rows.append(row);
    slider.oninput=()=>{weights[k]=+slider.value;trial(weights)};
    return {row,word,ticks,pct,slider,numbers};
  });
  const sums=[id(make("strong"),"TotalA"),id(make("strong"),"TotalB")];
  const total=group("Terms mdSum",make("span","","Total"),...sums);
  rows.append(total);
  const testHint=id(make("div","mdHelp"),"Hint");
  const meaning=make("details","mdExplain"),detail=make("div");
  meaning.append(make("summary","","Where the numbers come from"),detail);
  right.append(group("Heading",lead,changed),intro,rows,group("TrialKeys",flip,reset),testHint,meaning);

  // Compare past predictions made in the same district and weather, or
  // in the same part of an absence. Earlier readings alone enter each chart.
  const forecast=group("Forecast");
  const rain=id(key("Wet stone",()=>forecastView(0)),"Rain");
  const returning=id(key("Your return",()=>forecastView(1)),"Return");
  const score=id(make("strong"),"Chance"),condition=make("span"),cause=make("span");
  const evidence=group("Evidence",score,group("TraceTitle",condition,cause));
  const graphic=id(make("canvas"),"Trace");graphic.width=960;graphic.height=124;
  graphic.setAttribute("role","img");
  const traceInfo=make("span"),traceJump=id(key("Earlier",()=>seek(trail.at(-2)),"Previous matching forecast","quiet"),"Earlier");
  const formula=id(make("div","mdFormula"),"Formula");
  forecast.append(group("Tabs",rain,returning),evidence,graphic,group("TraceInfo",traceInfo,traceJump),formula);
  left.append(forecast);

  function closest(){
    if(!valid())return;
    let opt=-1,margin=Infinity;
    for(let n=0;n<count;n++){
      const i=(at+1+n)%count;
      if(value(7,i)<0)continue;
      const diff=value(9,i)-value(10,i);
      if(diff<margin){opt=i;margin=diff}
    }
    if(opt>=0)seek(opt);
  }

  // A one-notch change costs exactly 10 percentage points. In the direction
  // favouring B its gain is |A-B|. Every knob has ten useful notches from
  // centre, so descending marginal gain gives the fewest notches to B > A.
  function reversal(){
    if(!pair)return null;
    const p=Array(8).fill(10);
    let gap=10*(value(9)-value(10));
    const factors=terms.map((name,k)=>({k,delta:value(30+k)-value(40+k)}));
    factors.sort((x,y)=>Math.abs(y.delta)-Math.abs(x.delta));
    for(const {k,delta} of factors){
      if(!delta)continue;
      const steps=Math.min(10,1+Math.floor(gap/Math.abs(delta)));
      p[k]-=Math.sign(delta)*steps;
      gap-=steps*Math.abs(delta);
      if(gap<0)return p;
    }
    return null;
  }
  function trial(w){
    if(!w||!valid())return;
    weights=w.slice();
    const altered=w.some(x=>x!==10),scores=[0,0];
    knobs.forEach(({row,slider,pct,numbers},k)=>{
      slider.value=w[k];
      pct.textContent=w[k]*10+"%";
      slider.setAttribute("aria-valuetext",pct.textContent);
      row.classList.toggle("mdMoved",w[k]!==10);
      for(const j of [0,1]){
        const v=(j&&!pair?0:value(30+10*j+k))*w[k];
        scores[j]+=v;
        numbers[j].textContent=j&&!pair?"—":entry(v);
        numbers[j].classList.toggle("mdZero",v===0);
      }
    });
    reset.disabled=!altered;
    changed.textContent=altered?"What if":"As recorded";
    changed.classList.toggle("mdMoved",altered);
    for(const j of [0,1]){
      sums[j].textContent=j&&!pair?"—":amount(scores[j]);
      names[j].el.classList.toggle("mdLead",pair?scores[j]>scores[1-j]:j===0);
    }
    const diff=scores[0]-scores[1],n=Math.abs(diff);
    const verdictText=!pair?"One course open":!diff?"Level on points":
      (diff>0?"A":"B")+" leads by "+amount(n)+(n===10?" point":" points");
    tally.textContent=pair?"A "+amount(scores[0])+"  ·  B "+amount(scores[1]):"A "+amount(scores[0]);
    verdict.textContent=(altered?"Trial  ·  ":"")+verdictText;
    if(!pair)testHint.textContent="Kas had one recorded option here. Try a different hour.";
    else if(!canFlip)testHint.textContent="With these two choices, changing weights can at most bring them level.";
    else{
      const shifts=canFlip.reduce((n,x)=>n+Math.abs(x-10),0);
      testHint.textContent="The smallest reversal takes "+shifts+(shifts===1?" step":" steps")+" of 10 percentage points from the original weights.";
    }
    drawScale(scores);
  }
  function drawScale(scores){
    const ctx=brass.getContext("2d"),ink="#28261e",copper="#a43c16",edge="#968762";
    ctx.save();ctx.clearRect(0,0,1080,312);ctx.scale(2,2);
    ctx.lineJoin="round";ctx.lineCap="round";
    const line=(points,width=1,color=ink,fill=false)=>{
      ctx.beginPath();for(const [x,y] of points)ctx.lineTo(x,y);
      ctx.lineWidth=width;ctx.strokeStyle=color;ctx.stroke();
      if(fill){ctx.fillStyle=color;ctx.fill()}
    };
    const dot=(x,y,r,color=ink)=>{
      ctx.beginPath();ctx.arc(x,y,r,0,2*Math.PI);ctx.fillStyle=color;ctx.fill();
    };
    const delta=pair?scores[0]-scores[1]:0,d=22*Math.tanh(delta/300);
    // Engraved base, needle and cross beam.
    for(let i=0;i<7;i++)line([[241+i*3,142-i*2],[299-i*3,142-i*2]],1.3,ink);
    line([[259,130],[266,66],[274,66],[281,130]],2);
    line([[270,130],[270,57]],2);
    for(let t=-10;t<=10;t++){
      const a=t*.073;
      const radial=n=>[270+n*Math.sin(a),59-n*Math.cos(a)];
      line([radial(t%5?46:41),radial(50)],t%5?1:2,t?edge:copper);
    }
    const tilt=-d/32;
    line([[270,59],[270+54*Math.sin(tilt),59-54*Math.cos(tilt)]],2,copper);
    line([[135,59+d],[270,52],[405,59-d],[270,66],[135,59+d]],1,ink,true);
    dot(270,59,12);dot(270,59,7,"#e4d8bd");dot(270,59,4,copper);
    for(let j=0;j<2;j++){
      const x=135+j*270,y=59+(j?-d:d),color=pair&&scores[j]>scores[1-j]?copper:ink;
      dot(x,y,5);dot(x,y,2,"#e4d8bd");
      line([[x-94,y+57],[x,y],[x+94,y+57]],1,edge);
      // Paper behind the figures interrupts the two fine suspension lines.
      const s=j&&!pair?"—":amount(scores[j]);
      ctx.font="42px Poster, sans-serif";ctx.textAlign="center";
      ctx.strokeStyle="#e4d8bd";ctx.lineWidth=7;ctx.strokeText(s,x,y+49,156);
      ctx.fillStyle=color;ctx.fillText(s,x,y+49,156);
      line([[x-101,y+57],[x+101,y+57],[x+80,y+63],[x-80,y+63],[x-101,y+57]],1,color,true);
      line([[x-63,y+67],[x+63,y+67]],2,color);
    }
    ctx.restore();
  }
  function forecastView(type){
    if(!valid())return;
    mode=type;
    [rain,returning].forEach((b,j)=>b.setAttribute("aria-pressed",String(j===type)));
    const district=districtOf(value(3)),sky=value(23),slot=bucket(value(57));
    const field=type?24:15,yes=value(type?55:53),no=value(type?56:54);
    score.textContent=value(field)+"%";
    condition.textContent=type?"Return during "+intervals[slot]:"Wet floor · "+districts[district]+" · "+shade[sky];
    cause.textContent=type?"If you were still away at the start of this interval.":"She found "+stone[value(14)]+" stone at "+places(value(3))+".";
    const counts=type?yes+(yes===1?" return":" returns")+" · "+no+" still away":yes+" wet · "+no+" dry";
    formula.replaceChildren(make("strong","","⌊100 × ("+yes+" + 1) / ("+(yes+no)+" + 2)⌋ = "+value(field)+"%"),make("span","",counts+" in memory. "+(type?"Only earlier completed absences count.":"She counts wet or soaked as wet.")));
    trail=[];
    let term=-1;
    for(let i=at;i>=0&&trail.length<32;i--){
      if(type){
        if(bucket(value(57,i))!==slot)continue;
        const stop=value(1,i)-60*value(57,i);
        if(stop===term)continue;
        term=stop;
      }else if(districtOf(value(3,i))!==district||value(23,i)!==sky)continue;
      trail.push(i);
    }
    trail.reverse();
    traceJump.disabled=trail.length<2;
    traceInfo.textContent=trail.length===1?"First matching forecast":"Last "+trail.length+" matching forecasts";
    const data=trail.map(n=>value(field,n));
    const ctx=graphic.getContext("2d");
    ctx.clearRect(0,0,960,124);ctx.save();ctx.scale(2,2);
    ctx.font="11px Mono,monospace";ctx.fillStyle="#b4b1a3";
    for(const v of [0,50,100]){
      const y=54-v*.46;
      ctx.fillText(v+"%",0,y+4);
      ctx.fillStyle="#4d5045";ctx.fillRect(43,y,430,1);ctx.fillStyle="#b4b1a3";
    }
    const marks=data.map((p,j)=>[466-(data.length-1-j)*Math.min(108,412/(data.length-1||1)),54-p*.46]);
    ctx.beginPath();for(const [x,y] of marks)ctx.lineTo(x,y);
    ctx.strokeStyle="#efe4ca";ctx.lineWidth=1.6;ctx.stroke();
    marks.forEach(([x,y],j)=>{
      const last=j===marks.length-1;
      ctx.beginPath();ctx.arc(x,y,last?5:3,0,2*Math.PI);
      ctx.fillStyle=last?"#fa8856":"#efe4ca";ctx.fill();
    });
    ctx.restore();
    graphic.setAttribute("aria-label",traceInfo.textContent+" in order, "+data.join("%, ")+"%");
  }
  function explain(){
    const sentence=[
      "How useful the work itself is at this address.",
      "Energy, rest and immediate safety. Stamina went from "+value(50)+" to "+value(11)+".",
      "Eight, solitude and the shutter. Loneliness went from "+value(51)+" to "+value(12)+".",
      "What she stands to learn. Curiosity went from "+value(52)+" to "+value(13)+".",
      "What might happen next, including your return.",
      "The rewards she remembers and how recently she did this.",
      "The cost of a route depends on distance, tiredness and the chance of wet stone.",
      "The effect of your request or priority."
    ];
    detail.replaceChildren(...sentence.map((s,k)=>{
      const div=make("div");div.append(make("b","",terms[k]+"  "),document.createTextNode(s));return div;
    }));
    for(let j=0;j<(pair?2:1);j++){
      detail.append(make("div","",(j?"B":"A")+" · "+value(58+j)+" travel cost · "+value(60+j)+"% wet at destination · learned reward "+value(62+j)));
    }
    detail.append(make("div","","Both forecasts start with one count for each outcome. Kas divides the positive count by the total and rounds the percentage down. She reduces old counts to keep learning."));
  }
  function seek(i){
    if(!valid()||!Number.isInteger(i)||i<0||i>=count||value(0,i)<0)return;
    at=i;
    pair=value(7)>=0;
    counter.textContent="Decision "+(at+1)+" / "+count;
    where.textContent=stamp(value(1));
    timeBar.value=String(at);
    timeBar.setAttribute("aria-valuetext",counter.textContent+" · "+where.textContent);
    back.disabled=!at;next.disabled=at===count-1;
    for(let j=0;j<2;j++){
      const n=names[j],k=value(6+2*j);
      n.over.textContent=j?"B  /  Alternative":"A  /  Her choice";
      n.heading.textContent=j&&!pair?"—":task[k];
      n.location.textContent=places(value(5+2*j));
    }
    const lines=lifeLine(at);
    caption.textContent=lines?"“"+lines+"”":lifeTask(at);
    let best=0;
    for(let k=1;k<8;k++)if(value(30+k)-value(40+k)>value(30+best)-value(40+best))best=k;
    const advantage=value(30+best)-value(40+best);
    const first=value(6)===value(8)?"the first destination":(["sleep","mending","exploration","study","tea","gardening","the chime","walking","shelter","listening","answering Eight"])[value(6)];
    lens.textContent=(value(4)===7?"She walked toward "+places(value(5))+". ":"")+
      (!pair?"She had one recorded course here.":advantage>0?motives[best]+" gave "+first+" the biggest advantage, "+advantage+" "+(advantage===1?"point.":"points."):"Both courses scored the same.");
    canFlip=reversal();flip.disabled=!canFlip;
    lead.textContent=pair?"What would it take?":"One course";
    intro.textContent=pair?"Change the weight of a reason for both options. This trial compares only these two and leaves her history intact.":"Here are the reasons behind this decision.";
    knobs.forEach(({slider})=>slider.disabled=!pair);
    trial(Array(8).fill(10));explain();forecastView(mode);
  }
  seek(at);popup.scrollTop=0;
  if(document.fonts)document.fonts.ready.then(()=>{if(valid())trial(weights)});
}
