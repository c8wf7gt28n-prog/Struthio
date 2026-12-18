/* A postcard is dated by its original watch. Words about earlier marks refer
 * only to the glass as it was at that watch. Adding a print to an old plate
 * must never put a new sentence in an old letter. */
const ycSeasons=["Spring","Summer","Autumn","Winter"];
const ycTitles=["Return address","Both sides of a leaf","The room behind you","Sleeve length",
  "A year in the post","One loose thread","The other negative","A thumb of light",
  "Small instructions","High water","An extra place","The handwriting lesson",
  "The paper garden","What the glass costs","The last blank","Here, on the sill"];
function yrCardTitle(q){return ycTitles[q]||""}
/* Reconstruct the correspondence in order, stopping at the exposure. A
 * thumbprint can enter a letter only after it enters a recorded watch.
 * The album and Panel Press both call this routine. No session state. */
function yrLetter(q,i){
  if(!Number.isInteger(q)||q<0||q>15||!Number.isInteger(i)||i<0||
     read(430)!==1||q>=read(433)||read(435,q)!==i)return [];
  const at=(t,k)=>api.year_step(t,k);
  if(at(i,15)!==q)return [];
  const past=[],last=new Map(),phrases=new Map(),subjects=new Map();
  const terms=s=>s.toLowerCase().match(/[a-z0-9]+(?:[’'][a-z]+)?/g)||[];
  function pairs(s){
    const w=terms(s),out=new Set();
    for(let t=1;t<w.length;t++)out.add(w[t-1]+" "+w[t]);
    return out;
  }
  const count=n=>["no","one","two","three","four","five","six","seven","eight","nine"][n]||String(n);
  const mm=n=>!n?"zero":(n<10?count(n):n)+" millimetre"+(n===1?"":"s");
  let from=0,letter=[];
  for(let k=0;k<=q;k++){
    const t=read(435,k);
    if(t<from||t>i||at(t,15)!==k)return [];
    const v=j=>at(t,j),r=v(2),cat=v(4),activity=v(6),water=v(7),guess=v(8),n=v(10);
    if(!rooms[r]||!rooms[cat]||!rooms[v(1)])return [];
    const here=placeName(r),there=placeName(v(1)),together=cat===r,mask=v(16);
    const doors=count(n)+" door"+(n===1?"":"s");
    // A remembered return requires the room, the earlier mark AND the
    // stopped watch. Passing through a room on the way never qualifies.
    for(let j=from;j<=t;j++){
      const addr=at(j,2);
      if(j<t)last.set(addr,j);
      if(at(j,6)!==7)continue;
      const seen=at(j,16);
      for(const a of past)if(a.r===addr&&a.back<0&&(seen&(1<<a.k)))a.back=j;
    }
    const previous=last.get(r),days=previous==null?0:Math.floor((v(0)-at(previous,0))/1440);
    const oldWater=previous==null?-1:at(previous,7);
    const prior=past.filter(a=>mask&(1<<a.k));
    const signed=prior.length;
    // Give a particular return more weight if the water changed, Kas
    // was away a long time, or the two photographs are a year apart.
    // A reference used once has to earn a second mention.
    let back=null,rank=-Infinity;
    for(const a of prior)if(a.back>=0&&a.r!==r){
      const score=Math.min(45,Math.abs(a.water-at(a.back,7)))+
        Math.min(25,Math.floor((a.back-a.t)/8))+(k-a.k===4?22:0)+
        (a.back>=from?32:0)-a.uses*96;
      if(score>rank){rank=score;back=a}
    }
    const options=[];
    const offer=(ok,subject,weight,s,old=null)=>{if(ok)options.push({subject,weight,s,old})};
    let lead,close;
    switch(k){
    case 0:
      lead="I’ve addressed this to Outside. I gave it a capital O. That gives the place every appearance of having a post office.";
      offer(together,"cat",21,"At "+here+" the cat sat on the gum. I expect you’ll get quite a bit of him in the post.");
      offer(activity===2,"hands",24,"I put up a brace at "+here+". The two clean patches on the glass are where I held it with my wrists.");
      offer(n>0,"walk",12,"I carried the plate through "+doors+" to "+here+", tucked inside my coat like a very stiff letter of introduction.");
      offer(true,"hands",10,"I wrote it at "+here+". There’s a little furrow under the O where I had to go round again.");
      close="See the arrow in the corner? If this gets through, would you put your thumb just there? I’ve left the glass clean.";
      break;
    case 1:
      lead="There’s a leaf in with the photograph. I put it between the plates to stop them clicking.";
      offer(n>1,"walk",24,"From "+there+" to "+here+" I went through "+doors+". For once I could hear the little suck each one makes as it shuts.");
      offer(water>0,"water",18,"I fished it out of the water at "+here+". It took a while to get my finger under it. It kept going down with my finger.");
      offer(true,"hands",12,"I found it caught in my cuff at "+here+". It’s made a very good print of itself on the lining.");
      close="The pale side of the leaf matches my wrist. On the other, every vein stands up. Which side comes out facing you?";
      break;
    case 2:
      lead="I tried to photograph the room behind you. I got two excellent views of "+here+", one the right way round and one backwards.";
      offer(together,"cat",22,"The cat had a good look at both, then sat down between them. I’d been counting on him to settle the matter.");
      offer(activity===3,"work",26,"The line I put up to dry things on runs clean through both rooms. I could hang up a sheet here and take it down over there.");
      offer(water>0,"water",16,"The water gave nothing away. The ring where a drop fell was just as round in either room.");
      offer(true,"hands",12,"I set my hand against the second one and tried to write my name. I got as far as the long leg of the K.");
      close="What I’d hoped for was the back of your head. A parting, perhaps. Something you’d need two mirrors to see for yourself.";
      break;
    case 3:
      lead="I took my coat off at "+here+" and spread it over my knees. The sleeve I polish the glass with is a good hand longer than the other.";
      offer(guess>water+24,"water",21,"I’d rolled up both trouser legs for "+mm(guess)+" of water. "+(water?"Found "+mm(water)+".":"The floor was dry.")+" I must have looked a treat.");
      offer(water>guess+24,"water",21,"I’d reckoned on "+mm(guess)+". The water came up higher. For a while I had one wet sleeve and two wet feet.");
      offer(together,"cat",17,"I was going to turn up the hem. By the time I’d threaded the needle the cat had got most of himself up there.");
      offer(true,"hands",13,"I’ve put a tack in it with white cotton so I can tell how much further it goes.");
      close="If we ever go out together, take me by the short sleeve. I’d like to feel you do it.";
      break;
    case 4:
      lead="A year in the post. I’ve made myself a little rubber stamp at "+here+". It says RECEIVED. I tried it on the heel of my hand.";
      if(back)offer(true,"return",36,"I went back to "+back.name+" after the glass was marked. I thought I might find the other half of the post office there.",back);
      offer(signed>0,"print",23,"I’ve got "+count(signed)+" marked "+(signed===1?"plate":"plates")+" now. I held my thumb against the first print. The nail came out just over the edge.");
      offer(!signed,"quiet",24,"The corner I left you is still clean. I leave one on the kitchen table now too. I quite like having somewhere I mustn’t put things.");
      close="The ink washes out. A mercy. I’ve been stamping things all afternoon.";
      break;
    case 5:
      lead="A thread from my cuff caught at "+here+". For half a step I thought somebody had taken hold of me.";
      offer(together,"cat",22,"I looked down. The cat was there, of course, with all four paws accounted for.");
      offer(n>1,"walk",17,"I’d been through "+doors+" since "+there+". I’d held every one of them open a moment out of habit.");
      offer(true,"hands",12,"I turned round so quickly I got a second turn of cotton round my wrist.");
      close="I stood there quite a long time, leaning away just enough to keep the pull on my arm. Then I backed up and did the whole thing again.";
      break;
    case 6:
      lead="Here’s the negative of "+here+". Find the darkest spot. That’s where the lamp was.";
      offer(!water,"water",19,"The floor was dry when I sat down to print it. Even so, in the tray the room went under so slowly I caught myself holding my breath.");
      offer(n>0,"walk",16,"I’d been longing for a little decent light all the way from "+there+". On the glass it’s the size and colour of a dead fly.");
      offer(together,"cat",18,"I held the plate over the cat to see what he’d make of it. He put an experimental tooth to the corner.");
      offer(true,"hands",12,"I held it up to the lamp again to see if I could put the light back. I got a good look at my own eye.");
      close="Under the lamp would be the place to hide, then. I nearly wrote to tell you where to look for me. I see I have.";
      break;
    case 7:
      lead="I’ve been putting my thumb over "+here+" on the map. The room goes dark. When I lift it I get a thumb of light.";
      if(back)offer(true,"return",30,"I tried it with "+back.name+" too, the one I went back to after the glass was marked. I could cover the whole of that walk with my hand.",back);
      offer(signed>0,"print",24,"Sometimes I sit with my thumb on one of the prints. I keep expecting the glass to give a little under the two of us.");
      offer(!signed,"quiet",21,"I used to hold the first plate up to the lamp each night to see if there was a print. I can do it by touch now.");
      close="Would you leave me in the dark for a little while? I’d like to find out what I do.";
      break;
    case 8:
      lead="If this one breaks, keep the piece with the name on it. It says "+here+". Put a bit of tape over the sharp end.";
      offer(activity===2,"work",24,"I’ve been putting a brace in. While I was working out where it ought to go, I held up the roof with my head.");
      offer(days>1,"time",21,"It’s "+days+" days since I last stopped here. I had to say the name twice before it sounded like a place again.");
      offer(together,"cat",16,"The cat’s been helping me pack it. I had to undo the string twice to let his foot out.");
      offer(true,"hands",11,"I’ve run my finger round the edges. You can do that here and be quite safe if you know which way to go.");
      close="I should hate for you to have a scar I couldn’t ask you about. I’ve got one on my chin I’m dying for somebody to ask me about.";
      break;
    case 9:
      lead="I wrote the depth at "+here+" on my leg. "+(water?"“"+String(water)+" mm.”":"A big round zero.")+" The ink tickled.";
      offer(oldWater>=0&&Math.abs(oldWater-water)>24,"return",28,"Last time I stopped here it was "+mm(oldWater)+". I put that in too, a little way "+(oldWater>water?"up":"down")+".");
      offer(Math.abs(guess-water)>24,"water",23,"I put in the depth I’d expected, "+mm(guess)+", and drew a little ladder between the two.");
      offer(true,"hands",12,"I left a space underneath for the date. I had to bend double to read what I’d written.");
      close="I’d quite forgotten the little mole below my knee. I’ve no idea how old it is. I sat there with the pen all ready, pleased to have found something I couldn’t date.";
      break;
    case 10:
      lead="I took this at "+here+". I’ve been meaning to tell you about your place at the table.";
      offer(together,"cat",22,"The cat turned up. He has a way of sitting with his back to me that makes a perfectly decent second chair seem terribly far away.");
      offer(n>0,"walk",15,"I was coming from "+there+", rehearsing what I’d say if I found you there. I got as far as “Mind the leg.”");
      offer(true,"quiet",15,"When I eat I move my elbow in a little. If you’d asked me which hand you ate with, I could have told you.");
      close="I used to wipe round a circle the size of a cup. I’ve put an onion there in a saucer of water. By the time this reaches you it ought to have roots.";
      break;
    case 11:
      lead="I tried writing your name on the glass at "+here+". I was halfway down the first letter before I remembered I didn’t know it.";
      offer(together,"cat",19,"The cat sneezed. I had to breathe on the glass again. This time I got as far as the two little arms.");
      offer(water>0,"water",18,"I dipped a finger in the water and finished it. One long stroke down, then two short ones out from the middle.");
      offer(true,"hands",13,"I could still see the stroke when I closed my eyes. I put in the two little arms with my eyes shut.");
      close="A perfectly good K. I can’t think why that should have made me so angry. I’ve rubbed it out. I’ve signed this one on the paper.";
      break;
    case 12:
      lead="I folded an old notice from "+here+" into a trough for the onion. The first green thing that came up was a piece of printing. It said “Please retain.”";
      offer(activity===2,"work",22,"I cut a brace today. A shaving from the end of it props up the wet fold.");
      offer(together,"cat",18,"The cat took a seat beside me. I suspect he’d have kept the saucer and made other arrangements for the onion.");
      offer(true,"hands",14,"I put the notice on the sill, with a saucer underneath to catch whatever else might come out of it.");
      close="This morning a real shoot came through the P. If you turn the whole thing round, by teatime it’s leaning towards the window again.";
      break;
    case 13:
      lead="There’s a picture of "+here+" in the box. I could have used that piece of glass to mend the gap in the window.";
      if(back)offer(true,"return",26,"I’ve looked at the print of "+back.name+" more often since I went back there. You’d think the room itself would have done me for a while.",back);
      offer(days>1,"time",22,"I went "+days+" days between stops here. I can still see the spot where I stood the time before, just outside the picture.");
      offer(together,"cat",17,"I held it in the gap to see if it would fit. The cat and I had a good long look at the room in the sky.");
      offer(true,"quiet",12,"I tried it in the gap. For a minute there were two ways into the room, one of them a long way up.");
      close="It’s getting expensive to keep a day. I’ve cut a piece of cardboard to size. I’ll have to listen for the rain.";
      break;
    case 14:
      lead="I found the last blank behind this view of "+here+". I nearly slipped it back.";
      offer(signed>0,"print",23,"I’ve laid the marked glass on the floor. "+(signed===1?"Just one print. I know every turn in it.":"I can get from one picture to the next in a single step."));
      offer(!signed,"quiet",21,"I held it up to the light. All these years I’ve been looking for a mark. The blank one’s got the best picture of me.");
      close="I thought if I ever found the way out I’d go through with what I stood up in. This morning I caught myself measuring the onion for a box.";
      break;
    case 15:
      lead="I brought "+here+" home on a piece of glass. I’ve put it on the sill. There’s just room beside the onion.";
      if(back)offer(true,"return",30,"When I went back to "+back.name+" I knew where to put my feet. I’d like to be able to say that about the way back from you.",back);
      offer(together,"cat",18,"The cat came too. I can hear him washing on the other chair. I’d know that sound from the far end of the building.");
      offer(true,"quiet",14,"I’m sitting here in my coat with a cup of tea going cold. It’s a good coat. I’d like somewhere to hang it when I come back.");
      close="I’ve written Outside again. I’ve made one small alteration to the arrow. There’s a head on both ends now.";
      break;
    }
    // Score complete alternatives. Nearby subjects and repeated phrases
    // cost more than distant echoes. Nothing is spliced between sentences.
    let winner,high=-Infinity;
    for(const a of options){
      const age=k-(subjects.get(a.subject)??-16);
      let score=a.weight- (age<4?(4-age)*4:0);
      let echo=0;
      for(const phrase of pairs(a.s)){
        const gap=k-(phrases.get(phrase)??-16);
        if(gap<=5)echo+=6-gap;
      }
      score-=Math.min(16,echo);
      if(score>high){high=score;winner=a}
    }
    if(winner.old)winner.old.uses++;
    letter=[lead,winner.s,close,"Kas"];
    subjects.set(winner.subject,k);
    for(const phrase of pairs(letter.join(" ")))phrases.set(phrase,k);
    past.push({k,t,r,water,name:here,back:-1,uses:0});
    last.set(r,t);from=t+1;
  }
  return letter;
}
/* Botanical postmark cut to the season. The oval ink mark is illustrative.
 * No biometric information is captured or used. */
function ycSeal(season,marked){
  const c=make("canvas","ycSeal");c.width=c.height=240;c.setAttribute("aria-hidden","true");
  const g=c.getContext("2d");g.translate(120,120);g.rotate(-.22);g.strokeStyle=g.fillStyle=marked?"#9a4329":"#506449";g.lineWidth=3;
  const ellipse=(x,y,w,h,a=0)=>{g.beginPath();g.ellipse(x,y,w,h,a,0,Math.PI*2);g.stroke()};
  const line=(x,y,u,v)=>{g.beginPath();g.moveTo(x,y);g.lineTo(u,v);g.stroke()};
  ellipse(0,0,108,108);ellipse(0,0,101,101);ellipse(0,0,74,74);
  g.textAlign="center";g.textBaseline="middle";g.font="bold 18px monospace";
  const words=marked?"PRINT RECEIVED":"A E T H E L G A R D";
  for(let j=0;j<words.length;j++){
    g.save();g.rotate((j-(words.length-1)/2)*.15);g.fillText(words[j],0,-87);g.restore();
  }
  g.font="bold 16px monospace";g.fillText("0 9   K",0,87);
  if(marked){
    g.save();g.rotate(.48);
    for(let j=0;j<9;j++){
      const w=6+5.5*j,h=9+6*j;
      g.beginPath();
      for(let t=-3;t<=3.04;t+=.046){
        const x=w*Math.cos(t)+6*Math.sin(2*t),y=h*Math.sin(t)-j/2;
        if(t===-3)g.moveTo(x,y);else g.lineTo(x,y);
      }
      g.stroke();
    }
    g.restore();
  }else if(!season){
    line(0,49,0,-13);for(let j=0;j<2;j++)ellipse(j?-17:17,8+14*j,9,21,j?-.95:.95);
    for(let j=0;j<5;j++){g.save();g.translate(0,-27);g.rotate(2*Math.PI*j/5);ellipse(0,-13,7,12);g.restore()}
  }else if(season===1){
    ellipse(0,0,26,26);ellipse(0,0,21,21);
    for(let j=0;j<20;j++){line(0,-32,0,j%2?-56:-44);g.rotate(Math.PI/10)}
  }else if(season===2){
    g.rotate(.55);line(0,60,0,-43);g.beginPath();g.moveTo(0,43);g.bezierCurveTo(-52,27,-27,-28,0,-55);g.bezierCurveTo(27,-28,52,27,0,43);g.stroke();
    for(let j=0;j<4;j++)for(const k of [-1,1])line(0,j*15-12,k*(16+(j===1||j===2?9:0)),j*15-30);
  }else{
    for(let j=0;j<6;j++){line(0,0,0,-56);line(0,-30,12,-43);line(0,-30,-12,-43);g.rotate(Math.PI/3)}
  }
  return c;
}
function yrCards(host,card,onMark,onReplay,live){
  host.replaceChildren();
  if(read(430)!==1)return;
  const n=read(433),mask=read(434),cursor=read(4);
  const q=Number.isInteger(card)&&card>=0&&card<n?card:n-1;
  const el=(p,t,c,s,id)=>{const x=make(t,c,s);if(id)x.id=id;p.append(x);return x};
  const album=el(host,"section","ycAlbum","","ycAlbum");
  const fresh=()=>album.isConnected&&read(430)===1&&read(4)===cursor&&read(433)===n&&read(434)===mask;
  function key(p,id,s,fn,cls="control"){
    const b=button(s,()=>{if(fresh())fn()},cls);b.id="yc"+id;p.append(b);return b;
  }
  const bar=el(album,"div","ycTop");
  el(bar,"span","","Aethelgard  /  Glass post");
  const count=el(bar,"span","",n+" of 16 received");
  count.setAttribute("aria-live","polite");
  const nav=el(album,"div","ycNav");
  const seasonEnd=j=>365*Math.floor(j/4)+[91,182,274,j===15?366:365][j%4];
  for(let year=0;year<4;year++){
    const group=el(nav,"div","ycGroup");
    el(group,"span","ycYear","Year "+(year+1));
    for(let j=year*4;j<year*4+4;j++){
      const active=j<n,marked=!!(mask&(1<<j));
      const btn=key(group,"Slot"+j,pad(j+1),()=>{
        yrCards(host,j,onMark,onReplay,live);
        $("ycSlot"+j)?.focus({preventScroll:true});
      },"ycSlot");
      btn.title=ycSeasons[j%4]+" · Year "+(year+1)+(active?" · "+yrCardTitle(j)+(marked?" · Marked":""):" · Day "+seasonEnd(j));
      btn.disabled=!active;btn.setAttribute("aria-pressed",String(q===j));btn.setAttribute("aria-label",btn.title);
      if(marked)btn.classList.add("ycMarked");
    }
  }
  if(!n){
    const empty=el(album,"div","ycEmpty");
    empty.append(ycSeal(0,false));
    el(empty,"h2","","The first blank");
    el(empty,"p","","“I’ve wrapped it up in the sleeve of an old shirt. It ought to have a picture on it by the end of spring.”");
    el(empty,"small","","First card on day 91  /  "+Math.max(0,91-read(432))+(read(432)===90?" day left":" days left"));
    return;
  }
  const i=read(435,q),v=k=>api.year_step(i,k),where=v(2),letter=yrLetter(q,i);
  if(i<0||!letter.length)return;
  const title=yrCardTitle(q),season=ycSeasons[q%4]+"  /  Year "+(1+Math.floor(q/4)),plate=pad(q+1)+" of 16";
  const marked=!!(mask&(1<<q)),name=rooms[where].code+"  ·  "+placeName(where);
  const leaf=el(album,"div","ycLeaf"),left=el(leaf,"div","ycImage"),right=el(leaf,"div","ycScript");
  const rim=el(left,"div","ycRim");
  el(rim,"small","","Glass   "+pad(q+1));el(rim,"small","",season);
  const sheet=el(left,"canvas","ycPhoto","","ycPlate");sheet.width=800;sheet.height=480;
  sheet.setAttribute("role","img");
  const lower=el(left,"div","ycRim");el(lower,"small","",name);const direction=el(lower,"small","");
  const post=el(right,"div","ycPost"),seal=ycSeal(q%4,marked);
  const heading=el(post,"div","");el(heading,"small","","Day "+(1+(i>>2))+"  /  "+time(v(0)));el(heading,"h2","",title);
  post.append(seal);
  for(const s of letter)el(right,"p","",s);
  const tools=el(album,"div","ycTools"),row=el(tools,"div","ycRow"),markbox=el(tools,"div","ycMarkbox");
  let cam=0;
  function project(){
    const ptr=api.year_frame(i,0,cam),ctx=sheet.getContext("2d",{alpha:false}),ink=ctx.createImageData(800,480);
    if(ptr){paint(ptr,ink);ctx.putImageData(ink,0,0)}
    else{ctx.fillStyle="#10130f";ctx.fillRect(0,0,800,480)}
    direction.textContent=["NE","SE","SW","NW"][cam];sheet.setAttribute("aria-label",name+" · "+direction.textContent);
    api.frame(activeMode);
  }
  project();
  key(row,"Turn","Turn view",()=>{cam=(cam+1)%4;project()});
  key(row,"Replay","Replay visit",()=>onReplay(i));
  key(row,"PNG","Save PNG",()=>{
    const paper=make("canvas");paper.width=1600;paper.height=800;
    const g=paper.getContext("2d"),ink="#212723",rust="#854024",body="#eee6cd",grey="#4d5846";
    const rect=(x,y,w,h,color)=>{g.fillStyle=color;g.fillRect(x,y,w,h)};
    function write(s,x,y,font,col=ink,max=750,align="left"){
      g.font=font;g.fillStyle=col;g.textAlign=align;g.fillText(s,x,y,max);
    }
    const mono="22px Mono,monospace";
    rect(0,0,1600,800,body);
    rect(18,18,1564,2,grey);rect(18,780,1564,2,grey);rect(18,18,2,764,grey);rect(1580,18,2,764,grey);
    rect(904,47,2,700,"#b5a784");
    write("AETHELGARD   /   GLASS POST",62,79,mono,rust);
    write(plate.toUpperCase(),862,79,mono,rust,230,"right");
    rect(57,119,810,490,ink);g.drawImage(sheet,62,124);
    write(name,62,658,"34px Georgia,serif",ink,700);
    write(direction.textContent,862,658,mono,grey,100,"right");
    write(season.toUpperCase(),62,727,mono,grey);
    write("Day "+(1+(i>>2))+"  /  "+time(v(0)),862,727,mono,grey,413,"right");
    write("TO THE OTHER SIDE",952,90,mono,rust,378);
    write(title.toUpperCase(),950,166,"54px Poster,sans-serif",ink,392);
    g.drawImage(seal,1350,39,202,202);
    rect(952,232,580,2,"#b5a784");
    let size=32,lines=[];
    do{
      lines=[];g.font=size+"px Georgia,serif";
      for(const paragraph of letter.slice(0,-1)){
        let line="";
        for(const part of paragraph.split(" ")){
          const s=line?line+" "+part:part;
          if(line&&g.measureText(s).width>573){lines.push(line);line=part}else line=s;
        }
        lines.push(line,"");
      }
      if((lines.length-(letter.length-1)*.52)*size*1.28<=400)break;
      size--;
    }while(size>17);
    let y=283;
    for(const line of lines){
      if(line)write(line,952,y,size+"px Georgia,serif",ink,577);
      y+=size*(line?1.28:.59);
    }
    write(letter.at(-1),952,725,"italic 48px Georgia,serif");
    write(marked?"PRINT RECEIVED":"09-K",1531,725,mono,rust,340,"right");
    const a=make("a");a.href=paper.toDataURL();a.download="Glass-Post-"+pad(q+1)+"-"+rooms[where].code+"-"+direction.textContent+".png";a.click();
  },"quiet");
  function explain(){
    markbox.replaceChildren();
    if(marked){el(markbox,"small","ycMarkedNote","Thumbprint kept  ·  "+rooms[where].code);return}
    if(!live){el(markbox,"small","","Recall  /  Return to Live to mark this card.");return}
    key(markbox,"Mark","Leave a thumbprint",()=>{
      markbox.replaceChildren();
      el(markbox,"small","",read(432)>=1461?"The book is full. Your mark stays on this card permanently.":"This permanent mark encourages Kas to return to "+placeName(where)+".");
      key(markbox,"Confirm","Mark it",()=>onMark(q),"primary").focus({preventScroll:true});
      key(markbox,"Cancel","Cancel",explain,"quiet");
    },"primary");
  }
  explain();
  const foot=el(album,"div","ycNote");
  el(foot,"small","",n<16?"Next delivery   /   "+ycSeasons[n%4]+" · Day "+seasonEnd(n):"All four years are here.");
  el(foot,"small","","A thumbprint is an ink symbol. No fingerprint is collected.");
}
