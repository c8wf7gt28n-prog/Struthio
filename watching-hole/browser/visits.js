/* The Second Cup. This is a reader of the room journal. Rewinding, opening
 * the panel and inspecting a trace never move the clock or teach a greeting. */
const cupTitles=["A cup turned down","A wet coat","Tea for two","What she left","The latch","The private interval","An eye in the gap","The chipped cup"];
const cupTraces=["Handprint","Spoon","Blue thread","Tea ring","Pear pips","Ticket stub","Mended cuff","Button"];
const cupActions=[
  "Wait for Eight","Let Eight in","Stay until the tea is cold","Examine the trace",
  "Give Kas the room","Knock on the shutter","Wait for Kas","Knock once",
  "Knock twice","Knock three times","Rest your palm on the glass","Return the cup"
];
const visitsVerb=c=>c>=740&&c<=751?cupActions[c-740]:"The Second Cup";
const visitsTitle=()=>cupTitles[read(150)]||"The Second Cup";
function visitsLine(){
  const p=read(150),last=read(20,read(4));
  if(last>=740&&last<=751&&text(api.line()))return text(api.line());
  if(p===0){
    if(read(158)>=2)return "The back of the spoon picks out your greeting on the pipe. She’s doing it without thinking.";
    if(read(152,8))return "Eight’s coat button goes tick, tick along the brass rail. Kas puts the kettle on.";
    if(read(152,3))return "Someone’s coming up the long way. I can hear her hand run down the chain.";
    return "One cup on the table. A second one upside down, drying. I kept the one with the chip.";
  }
  if(p===1)return read(46)===3?"Eight reads the sign. She turns her back on the door and waits, just in case.":"Eight holds her wet coat out at arm’s length. A dark little island forms between her boots.";
  if(p===2)return read(156)>1?"They go on talking as they clear the table. Eight has begun to leave her cup here overnight.":"Eight comes in with a question and an empty cup. By the time the water boils they’ve both forgotten the question.";
  if(p===3){
    if(!read(164))return "A button on the outside of the door. Eight waited a little while and went home. That handprint must be mine.";
    return "Eight’s gone. Kas holds her hand up against the print and spreads her fingers as far as they’ll go.";
  }
  if(p===4)return "Kas reaches up to the slats. “I’d like a few minutes to myself.”";
  if(p===5)return read(163)?"Silence. Both catches are across.":"A single white pinprick in the wood. Something passes behind it and it blinks.";
  if(p===6)return read(163)?"She leaves the chain on. “I had a reason for shutting it.”":"There’s a thin crescent of light in her eye. “Are you still there?”";
  return "There’s a third cup on the bench. She’s turned the chip away from the glass.";
}
function visitsPanel(){
  if(read(0)||!f(4096)||!read(120))return;
  const p=read(150),left=read(159),visits=read(156);
  const send=(c,label=visitsVerb(c),style="primary wide")=>{
    if(yes(c))side.append(btn(c,label,style));
  };
  const note=s=>side.append(make("p","layerHint",s));
  section("The Second Cup",p===5?"Private":visits?"Visit "+pad(visits):"Warm Wall");
  if(p===5){
    send(746,"Wait for Kas · "+duration(left));
    send(745,"Knock on the shutter","quiet wide");
    return;
  }
  if(p===0){
    send(740,"Wait for Eight · "+duration(left));
    if(!visits)note("You can leave the room. Her visit follows the same clock as the rest of the house.");
  }else if(p===1){
    send(741,"Let Eight in");
    note("She’ll wait at the door for "+duration(left)+".");
  }else if(p===2){
    send(742,"Sit together · "+duration(left));
  }else if(p===3){
    const trace=read(160);
    const traceButton=["Compare the two handprints","Find the spoon","Lift the thread from the hook","Follow the mark on the table","Unfold the paper","Look under the short leg","Turn back the cuff","Touch the button"];
    send(743,traceButton[trace]);
    send(740,"Wait for Eight to come back","quiet wide");
    if(visits>1)note(cupTraces[trace]+" · "+read(165)+" of 8 traces remembered.");
  }else if(p===4){
    note("“Will you let me close it for a little while?”");
    send(744);send(745,"Knock before she shuts it","quiet wide");
  }else if(p===6){
    const previous=read(157),series=read(158);
    if(series>=2)note(["","One small knock. She knows your hand.","Two taps. She’s learnt the length of the gap.","Three taps. She waits for the echo.","The palm of her hand is already there."][previous]);
    row(...[747,748,749].filter(yes).map(c=>btn(c,["One tap","Two taps","Three taps"][c-747])));
    send(750,"Rest your palm on the glass","quiet wide");
  }else if(p===7){
    send(751);
    if(read(167)>0)note("The shutter stayed closed for "+duration(read(167))+". The room kept that time to itself.");
  }
  visitKeepsakes();
}
// A page of notes, limited to objects discovered by this turn. Each entry
// stands alone. The last marginal note only makes sense with the full set.
function visitKeepsakes(){
  const bits=read(166),count=read(165);
  if(!bits||read(154))return;
  const drawer=make("details","muted"),label=make("summary","","What Eight left · "+count+" / 8");
  drawer.id="cupKeepsakes";
  label.style.cursor="pointer";
  label.style.padding="10px 0";
  drawer.append(label);
  const scraps=[
    "When it dried, I went over the edge of her hand with a pencil. If you know where to put your thumb you can still find it.",
    "In a house with only one spoon you can tell who’s had the first cup by the sound of the second.",
    "I wound it round a match. A coat that big would take a hundred thousand visits to come apart.",
    "I tried the bottom of every cup. The only one that fits is the one I keep for you.",
    "She knows a tree by the taste of its fruit. I could get to know the whole orchard without taking off my blindfold.",
    "I’d forgotten there was a time when you could buy a ticket for somewhere you’d never been.",
    "The needle came so close to me I could feel it take a little hair in with the wool.",
    "It belonged to my coat. She found it on the landing under seven layers of paint."
  ];
  for(let i=0;i<8;i++)if(bits&(1<<i)){
    const line=make("p","layerHint");
    line.append(make("strong","",cupTraces[i]+"  ·  "),document.createTextNode(scraps[i]));
    drawer.append(line);
  }
  if(count===8)drawer.append(make("p","goal","I asked her why she always leaves something here. “If I get lost,” she said, “I’ll still have to come back for it.”"));
  if(read(158)>=2){
    const signature=["","one tap","two taps","three taps","a palm against the glass"][read(157)];
    drawer.append(make("p","layerHint","Your greeting · "+signature+". Kas remembers it now."));
  }
  side.append(drawer);
}
