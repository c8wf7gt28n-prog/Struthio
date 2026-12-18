/* The coat lining. Current status comes from the selected world. Only links
 * to memories are reconstructed from accepted commands, up to that cursor.
 * No sidecar inventory, no temporarily seeking the world to build the index. */
function keepsLedger(){
  if(!api||f(2048)||read(154))return [];
  const end=read(4),events=new Map(),objects=[],house=read(340)===1;
  const coil=read(16),bell=read(13),addr=read(57),voyage=read(67),meal=read(81),beat=read(51);
  const note=(id,label,t,step=-1)=>{
    if(!events.has(id))events.set(id,new Map());
    events.get(id).set(label,{label,t,step});
  };
  const spot=r=>rooms[r].code+" · "+rooms[r].name;
  const add=(id,name,kind,state,where,story,icon,group)=>{
    const history=[...(events.get(id)?.values()||[])].sort((a,b)=>a.t-b.t||a.step-b.step);
    objects.push({id,name,kind,state,where,story,icon,group,history,last:history.at(-1)?.t||0});
  };
  const acts={526:["tag","Flood"],529:["tag","Drained"],541:["roof","Turned"],
    542:["shutter","Taken home"],569:["last","Read"],571:["slip","Chalked"],572:["slip","Read"],
    576:["spoon","Taken"],577:["blanket","Stitched"],581:["spoon","Shared"],
    583:["key","Found"],585:["key","Unlocked"],586:["card","Issued"],603:["key","Given"],604:["key","Copied in wax"],
    606:["note","Collected"],607:["note","Opened"],609:["fare","Found"],610:["key","Wheelhouse"],
    640:["fare","Boarded"],641:["fare","Punched"],642:["fare","Left with Ten"],
    700:["shoe","Unlaced"],701:["shoe","Drained"],702:["shoe","Marked"],703:["shoe","Opened"],
    722:["pips","Found"],726:["fruit","Picked"],727:["fruit","Shared"],761:["mouse","Wound"],
    766:["star","Turned"],767:["star","Turned"]};
  let wing=0,hand=-1,latestLamp=0,lettersSeen=0,bridgeMask=0,bellSeen=0,paperPending=false,teeth=0;
  for(let t=1;t<=end;t++){
    const c=read(20,t),r=read(21,t);
    if(acts[c])note(...acts[c],t);
    if(c===571)paperPending=true;
    if(isAway(c)&&(bellSeen<bell||paperPending)){
      // A long absence can cover several stages of the same object.
      let stage=0;
      for(let i=0;i<48;i++){
        const k=api.away_event(t,i,0);
        if(k<0)break;
        if(k>0&&k<=5)bellSeen=stage=k;
        if(k===8){paperPending=false;note("slip","Found",t)}
      }
      if(stage)note("thread",milestones[stage],t);
    }
    if(c===522&&bellSeen===5&&read(15)&&!events.get("thread")?.has("Answered"))note("thread","Answered",t);
    if(c===531){
      if(r===0&&(read(24,t)&2))note("tag","Copied",t);
      if(r===5)note("file","Opened",t);
      if(r===6)note("lens","Fitted",t);
      if(r===9)note("fuse","Taken",t);
      if(r===12)note("photo","Found",t);
      if(r===13)note("lens","Taken",t);
      if(r===15)note("fuse","Fitted",t);
      if(r>=16&&r<512)note("plate"+r,"Lifted",t);
    }
    if(c===522&&r===3&&!events.has("signal"))note("signal","Heard",t);
    if(c===544||c===675){
      const area=c===544?Math.floor((r-512)/32):read(113,r);
      note("ticket"+area,c===544?"Below":"Street",t);
    }
    if(((c>=545&&c<=547)||(c>=676&&c<=678))&&(read(24,t)&8)){
      const d=districtOf(r);
      note("letter"+d,"Delivered",t);
      lettersSeen++;
      if(lettersSeen<=4)note("lock","Corner "+lettersSeen,t);
      if(lettersSeen===16)note("last","Received",t);
      for(let k=0;k<3;k++)note("ticket"+(3*d+k),"Dialled",t);
    }
    if(c>=548&&c<=550)note("lock",events.get("lock")?.has("Fitted")?"Sign changed":"Fitted",t);
    if(c>=587&&c<=590){
      wing=c-586;
      if(!(bridgeMask&1<<wing))note("card",wings[wing],t);
      bridgeMask|=1<<wing;
    }
    if(c===591)note("part"+(wing-1),"Taken",t);
    if(c>=592&&c<=595&&wingTargets[c-592]===wing)note("part"+(c-592),"Fitted",t);
    if(c===596)note("part"+wingTargets.indexOf(wing),"Working",t);
    if(c===648)hand=-1;
    if(c>=649&&c<=652){hand=c-649;note(["blanket","spoon","boat","cup"][hand],"Held",t)}
    if(c>=653&&c<=656&&hand===read(84,c-653))note(["blanket","spoon","boat","cup"][hand],"Laid",t);
    if(c===669||c===709)latestLamp=t;
    if(c===670||c===671)note("print"+r,c===670?"Pressed":"Exchanged",t);
    if(c===717||c===718)note("pan"+r,c===717?"Placed":"Filled",t);
    if(c===723){
      note("tree"+r,"Planted",t);
      if(r===140)note("pips","Planted",t);
    }
    if(c===724)note("tree"+r,"Wick",t);
    if(c===725)note("tree"+r,"Moth",t);
    if(c===726)note("tree"+r,"Picked",t);
    if(c===728)note("tree"+r,"Pruned",t);
    if(c>=786&&c<=801&&teeth<read(220)&&c-786===read(225,teeth))note("star","Tooth "+(++teeth),t);
    if(house&&c>=841&&c<=848)note("house"+((c-841)%4),c<845?"Packed":"Set down",t);
    if(house&&c>=849&&c<=854)note(c<=850?"house0":"house1",["Softened","Pressed","Smoked","Traced","Cut","Fitted"][c-849],t);
  }
  if(latestLamp)note("lamp",read(106)<0?"Retrieved":"Set down",latestLamp);
  const main="First rooms",cross="Four bridges",post="Night Post",tools="Workshop",plate="Copper plates",life="Hours";
  const here="With Kas",installed="In place",out="Passed on",known="In her notes",stock="Set aside";
  const painted=f(262144),count=read(11);
  if(house){
    // Wax and brass progress independently up to the projector.
    const stage=read(341),wax=stage>=5?2:stage%3,brass=stage<3?0:stage<6?1:stage-4;
    const names=[["Hard wax","Soft wax","Wax impression"][wax],["Brass blank","Smoked brass","Traced brass","Cut key","House key"][brass],"Ward file","Blue glass"];
    const guidance=[
      wax===0?"Hold the paper side over the kettle in the Borrowed Kitchen.":wax===1?"Press the soft face against the lift lock behind the blanket at the Warm Wall.":stage<6?"Four hills and a valley. Take the impression to the Observation Theater so Kas can trace it.":"The four hills are still there. Kas has already scratched their outline through the soot.",
      ["Turn the blank through the flame in the Borrowed Kitchen. The soot will take a line.","At the Observation Theater, put the blue glass over the projector. Trace the impression onto the black side of the brass.","Take the file and the brass to the Service Hatch. Stop at the last scratch.","An ordinary weight. There’s a lift behind the blanket at the Warm Wall.","The key stays in the lift at the Warm Wall. A district opens on its first delivery or two copper plates. The first stop is always open."][brass],
      stage<7?"Keep the teeth away from the wool. The vice at the Service Hatch will hold the brass while Kas files.":"There’s a trace of brass between the teeth. The cutting is done.",
      stage<6?"It fits over the projector in the Observation Theater. Leave it there to make space for the wax and brass.":"Kas has traced the outline. Through the glass the little burns on her fingers disappear."
    ];
    for(let i=0;i<4;i++){
      const id="house"+i,site=read(342,i),fixed=i===1&&stage===8;
      note(id,"Listed",read(347));
      add(id,names[i],fixed?installed:site===4?here:stock,fixed?"Fitted":site===4?"In the roll":"On the bench",
        site===4?"Tool roll · "+read(354)+" / 2":spot(read(352,site)),guidance[i],["wax",brass<3?"blank":"key","file","glass"][i],"House Key");
    }
  }
  add("thread",bell?"Night Bell":"Needle and thread",here,read(15)?"Answered":bell===5?"Ready":coil?"In progress":"Sewing kit",
    bell?"Her coat · "+milestones[bell]:"Coat lining",
    read(15)?"She can call through the glass now. Three knocks answered the bell.":bell===5?"She’s waiting on the other end of the thread. Try answering with three knocks.":coil?
    coil+" of 480 minutes worked. Kas sews in the time you leave her.":"Three metres of thread. Give Kas some time alone and she’ll find a use for it.","thread",main);
  if(f(2))add("tag","Pipe stamp",known,f(4)?"Drain open":"Copied","H3 · Inside cuff",f(4)?"The drain took the water. The lift brake let go.":"She copied the number from the collar under her bench. Compare the wheels at the sluice.","tag",main);
  if(f(8))add("fuse","Fuse 09",f(16)?installed:here,f(16)?"Fitted":"In pocket",f(16)?spot(15):"Coat lining",
    f(16)?"The fuse sits between two brass clips. The lift has power.":f(4)?"Porcelain, unbroken. Look for a pair of empty clips.":"The wire is good. The brake still needs a dry line.","fuse",main);
  if(f(128))add("file","Archive file",known,"Read",spot(5),"A drawer marked 09. The transcript in Coat keeps the file close, even when the drawer is miles away.","paper",main);
  if(f(32))add("signal","Three knocks",known,"Learned",spot(3),"Three dots on her cuff. This means wait. She needs the rhythm to stop a moving picture.","tag",main);
  if(f(64))add("lens","Cracked lens",f(256)?installed:here,f(256)?"Fitted":"In velvet",f(256)?spot(6):"Inside pocket",f(256)?
    "The picture stops on the third tap. The last stair opened.":"The scratches read 09-K. Find the record that goes with the number and listen for a signal.","lens",main);
  if(f(32768))add("photo","Half photograph",known,"Found",spot(12),"It slipped from under a phone. She remembers the voice on the other end.","paper",main);
  if(f(1024))add("shutter","Shutter release",f(4096)?installed:here,f(4096)?"Fitted":"Carried",f(4096)?spot(0):"From the false exit",f(4096)?
    "The latch is on her side. She can close the glass herself.":"She wants to fit it above the bench at home.","key",main);
  const placeIds=["blanket","spoon","boat","cup"],icons=["cloth","spoon","boat","cup"];
  for(let i=0;i<4;i++){
    const id=placeIds[i];
    if(meal<4){
      if(i===0)add(id,tableThings[i],stock,beat>=7?"Stitched":"Folded","Warm Wall · Bedding",beat>=7?"A cross marks the corner where the wool wore through.":"A burnt corner, always the same one. She knows which way she folded it.","cloth",main);
      if(i===1&&beat>=5)add(id,tableThings[i],beat>=11?out:beat===5?stock:here,beat>=11?"Shared":beat===5?"At the sill":"In the wool",
        beat>=11?"Between neighbors":beat===5?spot(0):"Blanket pocket",beat>=11?"The bowl passed through the gap. She remembers the hand on the other end.":"A trace of sugar. The wool has worn thin in exactly this shape.","spoon","Six Minutes");
      continue;
    }
    const seated=!!(read(83)&(1<<i)),held=!seated&&read(82)===i+1;
    const corner=tableVerbs[8+[0,1,2,3].findIndex(j=>read(84,j)===i)];
    add(id,tableThings[i],seated?installed:held?here:stock,seated?"Laid":held?"In hand":"Waiting",seated?tablePeople[i]+" · "+corner:held?"Kas’s hand":"Warm Wall · Plank",
      seated?"This place is set. The object stays with its owner while Kas remembers.":[
        "Stretch the hem and look for a name among the stitches.","There’s a gap between two fingers where the handle fits.",
        "Folded from a timetable. Someone will know which way the water runs.","There’s only so much string. Pull it towards the glass."
      ][i],icons[i],"Supper");
  }
  if(beat>=3)add("slip","Chalk slip",known,beat>=5?"Answered":beat===3?"Folded":"In the light",spot(0),beat>=4?
    "Nick to the left. The groups read "+String(read(53)).split("").join(" · ")+".":"Chalk on both faces. Try holding the strip up to the lamp.","tag","Six Minutes");
  if(addr){
    const copied=addr>=9&&addr%2===1,returned=voyage>=3&&!copied;
    add("key",addr<7?"Brass key":"Eight’s brass key",returned||copied&&voyage>=3?known:copied||addr<8?here:out,
      returned?"Sent back":copied?voyage>=3?"Spare cast":"Wax impression":addr>=8?"Given away":"In pocket",
      voyage>=3?copied?"Copper Roofs · Wheelhouse":"Chalk Quay · Saucer":copied?"Wax copy":addr>=8?"With Eight":"Inside pocket",
      voyage>=3?copied?"The spare opened the wheelhouse at Copper Roofs.":"Eight sent the key round by water. It came back on a saucer.":copied?
      "A print of each side in soft wax. A man at the terminus can cast a second key.":addr>=8?"Eight took the only key.":addr>=3?"It opened the stairs under her bed. She kept it in her coat.":addr===2?"There’s a keyhole where the pollen ought to be.":"The saucer was still warm. Look for a break in the wallpaper.","key",cross);
    if(addr>=4)add("card","Clock ticket",addr>=6?known:here,addr>=6?"Clock open":read(61)?"Punched":"Blank","First crossings",
      (read(61)?String(read(61)).split("").map(i=>wings[i]).join(" → ")+". ":"")+(addr===5?"Read the holes backwards and ring the bells in that order.":"The clock punches each first crossing once."),"tag",cross);
    for(let i=0;i<4;i++)if(read(59)&1<<i){
      const target=wingTargets[i],fitted=!!(read(60)&1<<(target-1)),ran=!!(read(64)&1<<(target-1));
      add("part"+i,implements8[i],fitted?installed:here,ran?"Working":fitted?"Fitted":"In pocket",fitted?wings[target]:"Taken from "+wings[i+1],
        fitted?ran?["The line holds the split bough together.","The headlamp makes a white spot in the tunnel.","Her kitchen is on the film.","The sheets lift when the rollers turn."][i]:
        "It fits. The machine still needs a hand to start it.":["Soft enough to tie two halves without cutting into either one.","A smoke-blackened rim and a little arrow. This lens is round and whole.","A row of holes runs along each edge.","A square end, still clean of oil."][i],
        ["thread","round","reel","key"][i],cross);
    }
    if(read(66))add("note","Eight’s envelope",addr>=12?known:here,addr>=12?"Opened":"Sealed","From "+spot(read(65)),addr>=12?
      "She kept her promise and opened it at the Warm Wall.":"Take it back to her bench. The writing on the flap is clear about that.","letter",cross);
  }
  if(voyage>=2){
    const punched=[9,11,13].includes(voyage),burnt=[12,14].includes(voyage)||voyage===10&&read(75)===10;
    add("fare","Ferry fare",burnt?out:punched?known:voyage===10?out:here,burnt?"Burnt":punched?"Punched":voyage===10?"With Ten":"Unspent",
      burnt?"Wheelhouse stove":punched?"Ticket stub":voyage===10?"Wheelhouse":"Inside her boot",
      burnt?"She left Ten at the wheel. Only the paint on the door is still wet.":punched?"The letters on the stub spell REPLACE.":"Passenger Ten. The space for a destination has Kas’s name in it.","tag","Night Ferry");
  }
  if(f(4096)){
    const letters=read(40);
    for(let a=0;a<48;a++){
      const d=Math.floor(a/3),r=read(112,a),holes=read(41,a),sent=read(45,d);
      if(read(31,r)&1)add("plate"+r,"Copper · "+rooms[r].code,painted?installed:here,painted?"Over the bench":"Collected",spot(r),text(api.record_text(r)),"plate",plate);
      if(holes){
        const dialled=sent||orderFor(d).indexOf(a%3)<read(44,d);
        add("ticket"+a,districts[d]+" · "+decks[a%3],sent?known:here,sent?"Delivered":dialled?"Dialled":"In pocket",
          rooms[r].code+"  /  "+rooms[read(42,a)].code,holes+(holes===1?" hole. ":" holes. ")+"One ticket, two ends of the chute. "+
          (sent?"The letter is in the book.":dialled?"This catch is up.":"Follow the order on the district slip."),"tag",post);
      }
      if(a%3===0&&sent)add("letter"+d,"Letter · "+districts[d],known,"In the book","Night Post · "+pad(d+1),"This district’s mail lift now runs to the Warm Wall.","letter",post);
    }
    if(count===48)add("roof","Rain crank",painted?installed:stock,painted?"Turning":"Ready",spot(0),"All forty-eight copper plates are accounted for. The crank works from the bench.","plate",plate);
    if(letters)add("lock","Brass corners",read(46)?installed:here,read(46)?signs[read(46)-1]:Math.min(4,letters)+" / 4",read(46)?spot(0):"From the letters",
      read(46)?"The sign can change again. All four corners stay in the lock.":letters>=4?"Fit the four corners at home and choose a sign.":"Four of these will make a keyhole.","key",post);
    if(letters===16)add("last","Seventeenth envelope",read(48)?known:here,read(48)?"Signed":"Sealed",read(48)?spot(0):"Inside pocket",read(48)?
      "She turned over the time sheet and wrote down how she likes her tea.":"Open this one at home, with a lock on the door.","letter",post);
  }
  const lamp=read(106);
  add("lamp","Tin lamp",lamp<0?here:installed,lamp<0?"Carried":read(107,lamp)?"Job marked":"On stool",lamp<0?"With Kas":spot(lamp),
    lamp<0?"Use a cutaway to leave it where she needs light.":"The lamp stays here until she lifts it or reels in the cord. A spare ceiling bulb can light another room.","light",tools);
  if(read(104))add("shoe","Folded bus ticket",installed,"In the toe",spot(4),"The left shoe is a little smaller. The folded ticket fills the space.","tag",tools);
  for(let r=0;r<512;r++){
    const proof=read(105,r);
    const pan=read(127,r);
    if(pan)add("pan"+r,"Water pan · "+rooms[r].code,installed,["","Filling","Half full","Full"][pan],spot(r),
      pan===1?"She dropped a button in the pan. Rain and condensation will cover it. In a damp room she can wring out her coat.":read(135,r)?"A cotton wick takes water up to the roots.":"There’s enough for a cotton wick if she plants here.","cup","Orchard");
    if(proof)add("print"+r,"Rubbing · "+rooms[r].code,known,proof===2?"Changed":"Matches",spot(r),
      "Stool, chalk, shade and three circuit settings. "+(proof===2?"Exchange them with the print to restore the old arrangement.":"Moving a fitting will leave a difference to compare."),"paper",tools);
  }
  if(read(120)){
    const traceNotes=[
      "A wet palm where she set down the kettle. Four fingers point to your end of the table.",
      "Standing upright in the sugar. Eight says it means rain.",
      "Off the hook and wound round a match. A piece of the coat she wore on the first day.",
      "A little road in the stain, going all the way round the table and home.",
      "Two black pips in a twist of paper. One in case the other won’t take.",
      "A square of ferry ticket under the short leg of the stool. Both elbows fit on the table now.",
      "One new stitch. She must have made it while Kas was still in the sleeve.",
      "Fastened on the outside of the door. Now Kas knows which side Eight stood on."
    ];
    for(let i=0;i<8;i++)if(read(166)&(1<<i)){
      const fresh=read(150)===3&&read(160)===i;
      add("trace"+i,"Eight’s visit · "+cupTraces[i],known,fresh?"Left behind":"Remembered",spot(0),
        fresh?"Eight has gone. Look closely at what she left at the Warm Wall.":traceNotes[i],
        ["paper","spoon","thread","cup","seed","tag","cloth","round"][i],"The Second Cup");
    }
    if(read(140)&1)add("pips","Pear pips",read(140)&2?installed:here,read(140)&2?"Planted":"Collected",spot(140),
      (read(140)&128)?"Each circuit has space for one tree. The first harvest lets her start the others.":"The first seeds belong in the salt bed.","seed",life);
    if(read(149))add("fruit","Harvest",read(142)?here:out,read(142)+" left","Picked · "+read(149),"Shared with Eight · "+(read(149)-read(142))+". Bring a pear to the Warm Wall when she visits.","seed",life);
    for(let d=0;d<16;d++){
      const r=read(173,d);
      if(r>=0)add("tree"+r,"Pear tree · "+districts[d],installed,read(137,r)?"Gathered":read(133,r)?"Ripe":read(136,r)?"Pollinated":read(135,r)?"Wick fitted":"Planted",spot(r),
        read(137,r)?"Prune the tips for a new crop.":read(133,r)?"Try a quarter turn.":!read(135,r)?read(127,r)>=2?"There’s enough water for a wick.":"A pan of water will feed the wick.":!read(136,r)?"Try a lamp near the blossom. Light draws moths.":"The fruit is setting. Give the tree a little time.","seed",life);
    }
    if(read(191)>0)add("chime","Wind chime",installed,read(191)===6?"Hung":read(191)+" / 6",spot(read(190)),read(191)===6?
      "Her walks give the old keys their tune. Open the chime from Hours.":"Kas has chosen a vent. Every piece needs its own hour.","key",life);
  }
  if(read(201)===1){
    add("mouse","Tin mouse",installed,["Outward","Waiting","Returning","Home","Recalled"][read(203)],spot(read(202)),read(206)+" replies home. The first from each district lights a star.","mouse",life);
    if(read(205)===65535)add("star","Three-cut key",read(222)?installed:here,read(222)?"Turned":read(220)+" / 3",read(222)?spot(read(223)):"Sixteen stars",
      read(222)?["","The last hole points into Kas’s sleeve.","She offered the glass a thumbprint.","Kas chose to keep this little piece of night."][read(222)]:read(220)===3?"All three teeth are up. Who gets the last light?":"Each tooth follows a first delivery. A wrong cut leaves the good teeth where they are.","key",life);
  }
  if(read(280)===1){
    for(let i=0;i<read(281);i++){
      if(!(api.round_step(i,16)&16))continue;
      const r=api.round_step(i,2),job=api.round_step(i,6);
      note("job"+r+"-"+(job===7?1:job),job===7?"Collected":"Made",api.round_step(i,17),i);
    }
    for(let r=0;r<2048;r++){
      const mask=read(308,r);
      for(let j=0;j<4;j++)if(mask&1<<j){
        const item=["Drying line","Bed","Lantern","Brace"][j],time=read(332,r);
        add("job"+r+"-"+(j+1),item+" · "+rooms[r].code,installed,j?"Fitted":time?"Drying":"Dry",rooms[r].code+" · "+placeName(r),
          [time?"About "+time+" minutes of drying left.":"The washing can come in.","A warm place to lie down. A cat can make use of it too.","Light from this lantern reaches through the doorway.","The room lets in less of a draught now."][j],
          ["thread","cloth","light","key"][j],"Night rounds");
      }
    }
  }
  return objects.sort((a,b)=>b.last-a.last);
}
function openKeeps(){
  if(!api||popup.open||f(2048)||read(154))return;
  const items=keepsLedger(),turn=read(4),where=rooms[read(0)].code;
  const pane=(cls,...kids)=>{const x=make("div","ke"+cls);x.append(...kids);return x};
  const label=(x,id,name)=>{x.id="keep"+id;if(name)x.setAttribute("aria-label",name);return x};
  const paths={
    key:"M11 21a8 8 0 1 1 9-1L40 40l-4 4-4-4-3 3-3-3 3-3-3-3-4 4-3-3 4-4-8-9zM11 13a2 2 0 1 1 4 0a2 2 0 1 1-4 0",
    fuse:"M6 30l12 12 24-24L30 6zM10 26l12 12M26 10l12 12M16 32l6-6-3-4 7 2-2-6 4 2 4-4M4 36l8 8M36 4l8 8",
    tag:"M5 12h38v8a4 4 0 0 0 0 8v8H5v-8a4 4 0 0 0 0-8zM15 13v4m0 5v4m0 5v4M23 20h13M23 24h8M23 28h10",
    lens:"M39 24a15 15 0 1 1-30 0a15 15 0 1 1 30 0M21 10l2 10-6 2 10 7-2 9M23 20l8 2 5-6M15 15l-3 6",
    round:"M39 24a15 15 0 1 1-30 0a15 15 0 1 1 30 0M15 23q0-7 7-8M20 7l4-4 4 4M24 3v5M26 34q6 0 7-7",
    reel:"M42 24a18 18 0 1 1-36 0a18 18 0 1 1 36 0M21 14a3 3 0 1 0 6 0a3 3 0 1 0-6 0M21 34a3 3 0 1 0 6 0a3 3 0 1 0-6 0M11 24a3 3 0 1 0 6 0a3 3 0 1 0-6 0M31 24a3 3 0 1 0 6 0a3 3 0 1 0-6 0M24 42h19",
    paper:"M10 5h20l8 9v29H10zM30 5v9h8M16 20h14M16 26h16M16 32h9",
    plate:"M7 8h34v32H7zM12 13h1M35 13h1M12 35h1M35 35h1M15 22l9-5 9 5-9 7zM24 17v12",
    letter:"M5 11h38v26H5zM5 12l19 15 19-15M5 36l14-13M43 36L29 23",
    spoon:"M21 15Q30-2 39 8t-6 15q-5 2-9 0L10 41q-5 4-6-3l17-18zM25 17l8-8",
    boat:"M4 24l20 7 20-7-10 13H14zM24 31V6L11 21l13-1 13 1L24 6M7 42h34",
    cloth:"M7 13h33v23H7a5 5 0 0 1 0-10h28M7 13v13M10 31h29M20 16l6 6M20 22l6-6M33 13v13",
    cup:"M7 13h26v11a13 13 0 0 1-26 0zM33 15q17 0 0 12M5 41h31M14 5l2 4M22 5l2 4",
    thread:"M10 10h24v5H10zM10 33h24v5H10zM14 15v18M30 15v18M14 21l16-5M14 27l16-5M14 33l16-5M30 27q15-5 11 12",
    mouse:"M11 32Q-1 35 6 20Q9 12 4 9M11 32q0-16 16-11l13 5 4 7H11M27 21q-8-14 6-9l-1 10M35 28h1M17 21l-2-6M11 15q-4-6 2-5 3-6 6 1z",
    light:"M13 14h22l-3 5v15l3 4H13l3-4V19zM15 19h18M15 34h18M18 14q6-18 12 0M21 30l3-8 3 8zM8 21l-5-2M8 29l-5 2M40 21l5-2M40 29l5 2",
    wax:"M8 15l28-5 6 7-3 18-29 5-5-7zM8 15l6 7 28-5M14 22l-4 18M19 30l4-5 3 4 4-6 3 4 3-5",
    blank:"M6 16L17 5l10 2 2 10 14 14-10 10L19 27l-10-2zM15 17a3 3 0 1 1 6-6 3 3 0 1 1-6 6M26 23l11 11",
    file:"M4 36l10-9 7 7-10 10-7-1zM15 28l4-4-2-2L35 4l9 9-18 18-2-2-4 4M22 19l12 2M27 14l12 2M32 9l8 1M20 23l10 2",
    glass:"M9 8h30v32H9zM13 12h22v24H13zM17 22l6-6M19 28l9-9M26 32l5-5",
    seed:"M24 15C9 5 10 20 8 25c-8 18 27 25 31 10 4-13-5-17-7-19q-4-3-8-1M24 15q0-9-6-11M25 13q0-10 14-8-5 9-14 8M13 27l-1 4"
  };
  function drawing(item){
    const ns="http://www.w3.org/2000/svg",svg=document.createElementNS(ns,"svg"),path=document.createElementNS(ns,"path");
    svg.setAttribute("viewBox","0 0 48 48");svg.setAttribute("aria-hidden","true");path.setAttribute("d",paths[item.icon]);svg.append(path);return svg;
  }
  modal("The coat lining");popup.className="keeps";
  const count=label(make("span"),"Count"),search=label(make("input"),"Search","Find an object, room or use");
  search.type="search";search.placeholder="Object, room or use";
  const filter=(id,caption,field)=>{
    const sel=label(make("select"),id,caption);sel.add(new Option(caption,""));
    const keys=[...new Set(items.map(a=>a[field]))].sort();
    for(const k of keys)sel.add(new Option(k+" · "+items.filter(a=>a[field]===k).length,k));
    return sel;
  };
  const status=filter("Status","All states","kind"),chapter=filter("Chapter","All chapters","group");
  const head=pane("Head",make("span","",where+"  /  "+(tab==="past"?"Recall":"Live")+" "+turn),count);
  const list=label(pane("List"),"List"),detail=label(pane("Detail"),"Detail");
  const foot=pane("Foot",make("span","",stamp(read(3))));
  const root=pane("Root",head,pane("Tools",search,status,chapter),pane("Grid",list,detail),foot);
  count.setAttribute("aria-live","polite");detail.setAttribute("aria-live","polite");
  body.append(root);
  const leave=fn=>{
    if(!popup.open||!root.isConnected||read(4)!==turn||f(2048)||read(154))return;
    popup.addEventListener("close",()=>{if(read(4)===turn&&!f(2048)&&!read(154))fn()},{once:true});popup.close();
  };
  if(typeof openGates==="function")foot.append(button("Ways forward",()=>leave(()=>openGates()),"quiet"));
  let selected="";
  function chooseItem(a,b){
    const prev=list.querySelector('[aria-pressed="true"]');
    if(prev)prev.setAttribute("aria-pressed","false");
    b.setAttribute("aria-pressed","true");selected=a.id;detail.dataset.item=selected;
    const title=pane("Title",pane("Glyph",drawing(a)),pane("Name",make("small","",a.group),make("h2","",a.name)));
    const facts=pane("Facts",make("b","",a.kind),make("span","",a.state));
    const trace=pane("Trace");
    for(const {label,t,step} of a.history){
      const memory=button("",()=>leave(()=>{
        if(step>=0)openRounds(step);
        else {tab="past";mapPast=pastBell=false;seek(t)}
      }),"keMemory");
      memory.dataset.turn=t;
      if(step>=0)memory.dataset.step=step;
      memory.append(make("span","",label),make("b","",step>=0?"Stop "+(step+1):"Turn "+t),icon("next"));
      trace.append(memory);
    }
    detail.replaceChildren(title,facts,make("div","keWhere",a.where),make("p","",a.story),trace);
    detail.scrollTop=0;
  }
  function render(){
    const q=search.value.trim().toLowerCase().split(/\s+/);
    const rows=items.filter(a=>(!status.value||a.kind===status.value)&&(!chapter.value||a.group===chapter.value)&&
      q.every(s=>[a.name,a.where,a.kind,a.state,a.group,a.story].join(" ").toLowerCase().includes(s)));
    count.textContent=rows.length+" / "+items.length+" records";
    list.replaceChildren();list.scrollTop=0;
    if(!rows.length){
      delete detail.dataset.item;
      detail.replaceChildren(make("p","","Nothing here matches that search."),button("Show all",()=>{
        status.value=chapter.value=search.value="";render();search.focus();
      },"control"));
      return;
    }
    const active=rows.find(a=>a.id===selected)||rows[0];
    for(const a of rows){
      const b=button("",()=>chooseItem(a,b),"keItem");b.dataset.item=a.id;b.setAttribute("aria-pressed","false");
      b.append(drawing(a),pane("ItemText",make("b","",a.name),make("small","",a.state)));
      list.append(b);
      if(a===active)chooseItem(a,b);
    }
    const el=list.querySelector('[aria-pressed="true"]');
    if(el.offsetTop+el.offsetHeight>list.clientHeight)list.scrollTop=el.offsetTop;
  }
  status.onchange=chapter.onchange=search.oninput=render;
  render();popup.scrollTop=0;
}
