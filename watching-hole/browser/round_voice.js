// Night Rounds. Only the last part (roomLife) reads a room's current
// condition. Diary entries take their weather, company and work from
// the chosen step and its predecessors, even with the book open at noon.
const roundJobs=["Walk","Hang a line","Make a bed","Light a lantern","Fit a brace",
                 "Rest","Sit with cat","Collect washing","Take shelter","Finish at home"];
const {roundLine,roomLife}=(()=>{
  const room=r=>Number.isInteger(r)&&r>=0&&r<rooms.length;
  const choose=(seed,lines)=>lines[seed%lines.length];
  const ago=m=>m===15?"a quarter of an hour":m===30?"half an hour":m===45?"three quarters of an hour":
    m===60?"an hour":m===1440?"a day":m%1440===0?m/1440+" days":m%60===0?m/60+" hours":m+" minutes";
  const articles=terrainNames.map(t=>t==="oak boards"?"oak":t);
  const jobs={
    1:[
      ["I measured out the line with both arms wide.","I’ve hung the line just high enough to walk under with my chin tucked in."],
      ["I tied one end of the line to my wrist to keep it out of trouble.","I got my wrist out of the knot and the first shirt up in its place."],
      ["I laid the pegs out in pairs like little shoes.","The washing’s up and there’s a pair of pegs left over for my cuffs."],
      ["I stood on tiptoe to find two places that would take a hook.","I can reach the new line if I stand on the thick part of my soles."],
      ["I put my weight on the first hook and waited for the wall to complain.","The line took the weight of the washing with rather better grace than it took mine."],
      ["I picked out a length of cord without a single join in it.","There’s a whole washing flapping from one good piece of cord."]
    ],
    2:[
      ["I measured the bed from the back of my head to the end of a pointed toe.","I left an inch beyond my toes for growing in the night."],
      ["I turned the sheet about till the darn was where my knees would go.","The bed’s made and the soft side of the darn is up."],
      ["I put a pillow at each end to see which way I’d rather sleep.","I’ve left the pillows as they are so the next person can choose."],
      ["I got the first two corners of the sheet to stay put with my elbows.","That’s all four corners tucked in and both elbows accounted for."],
      ["I knelt on the mattress to find the spring with the loud voice.","The bed’s made up and there’s a little pad of wool to keep the spring quiet."],
      ["I unfolded the blanket with the long edge towards the door.","I’ve turned a corner of the blanket down in case somebody comes in with both hands full."]
    ],
    3:[
      ["I trimmed a thread off the wick and saved it in the fold of my sleeve.","The lantern’s alight and there’s enough wick left to mend my sleeve."],
      ["I polished half the glass so I’d have something to compare with the other half.","The lantern’s burning and I can see which half of the glass I missed."],
      ["I made a little cave round the wick with my hands.","I took my hands away one finger at a time till the light filled the room."],
      ["I tried the lantern in two places before I settled on the hook.","The flame’s steady there and I can see the way out."],
      ["I tried to get a match out without rattling the box.","The lantern caught and I shook the box to see how many tries I had left."],
      ["I polished the reflector till the end of my nose came into view.","The light came on and I had to put my nose a good deal further back."]
    ],
    4:[
      ["I felt along the seam for the bit of wind that whistles.","I fitted the brace over the whistle and left the draught very little room to sing."],
      ["I held a thread up to see which way to set the brace.","I’ve driven the brace home and the thread hangs a good deal straighter."],
      ["I cut the wedge a little proud of the mark.","I tapped the brace in with my heel and shaved the extra wood off flush."],
      ["I tucked my skirt into my belt to keep the draught out of it.","The brace is in and I can let my skirt down again."],
      ["I put my ear to the joint to find which side needed shoring up.","The brace is in and the thin voice in the joint has lost its top note."],
      ["I pencilled a line across both halves of the gap.","The brace holds my two halves of a pencil line together."]
    ],
    7:[
      ["I started with the little things from the line.","I’ve folded the last shirt round the little things to keep them together."],
      ["I began at the end with the longest sleeves.","The washing’s in and I’ve got two empty sleeves hanging over my arm."],
      ["I put my basket under the line for anything I might drop.","I took in the last of the washing and found a stocking in the basket."],
      ["I counted the pegs as I took them down.","I’ve got all the washing in and far too many pegs in my mouth."]
    ]
  };
  // The sixteen familiar rooms tend to be lit in fairly quick succession.
  // Give each light something specific to reveal, whichever route Kas took.
  const lamps=[
    ["I sat on my bench with an unlit lantern between my boots and a match ready under my thumb.","I lit it down low. For once I could see the underside of my own bed."],
    ["I held the lantern up between the wheels to see how many I could get in the light.","All four wheels threw shadows. There are eight ways of turning the water on now."],
    ["I tied the lantern to a rung just above the stripe that cuts the chalk name in two.","I lit the wick and the bottom half of the name came out much plainer than the top."],
    ["I took the glass off the lantern very quietly beside the listening door.","I could hear the little click when I put the glass back over the flame. I hope it sounded like a knock."],
    ["I set the lantern level with the upper zero on the gauge.","The lower zero came up in the light like a small round mouth."],
    ["I stood the lantern on the narrow edge of a drawer and held it there with my chin.","When the light came on I could see a little fringe of paper hairs round each label."],
    ["I tried to find a seat where the new light would be behind my shoulder.","I lit the lamp and my shadow sat down in the row in front."],
    ["I made a place for a lamp beside the cables that turn back at the door.","My light came back from the black disc before I could get my hand out of the way."],
    ["I hooked the lantern over the place where the brass rail forks.","I’ve lit both ways at once. I stood a minute making up my mind which hand to use."],
    ["I brushed the porcelain dust out of the lantern with the corner of my cuff.","The first thing I saw by the new light was a little white line on my sleeve."],
    ["I had to put the lantern on the far side of the winch to leave room for the handle.","There’s light enough now to see the tooth the ratchet catches on."],
    ["I looked for a bit of blank paper on the wall of the cage to hang the lantern against.","I’ve given a whole street of little houses a sunset of their own."],
    ["I put my toe under the short leg of the chair to steady myself while I filled the lamp.","I’ve got a light over the table and a shadow with its elbow in my favourite dent."],
    ["I held the lamp over the worn places in the velvet to get the dust out of the glass.","There’s a circle of light on the bench just where a lens ought to go."],
    ["I took the lamp up one step at a time to find where the stair began to ring hollow.","The light’s on and the underside of the rail shines like a second one."],
    ["I found a spot beside the socket where the lantern would leave both my hands free for the ladder.","I’ve lit the way up to the hatch. The square of light looks much smaller now."]
  ];
  const resting=[
    "I let my heels out of my boots for a little air.",
    "I stopped long enough for my heart to forget what a hurry my feet were in.",
    "I took a quarter of an hour to do up one lace. It’s a beautiful bow.",
    "I leant against the wall till I could feel my shoulders coming down.",
    "I sat with my hands open to see what they’d been holding on to.",
    "I gave the foot with the blister the whole weight of the other one for a change.",
    "I shut my eyes and let the room go on without me for a bit.",
    "I made a pillow of my sleeve with my arm still in it.",
    "I’ve been sitting very quietly with one knee under my chin.",
    "I rested the book on my knees and read back as far as the last place I could remember.",
    "I took my time getting the little stone out of my shoe.",
    "I said I’d get up when I’d counted to ten and did the counting in breaths."
  ];
  const company=[
    "I sat sideways so the cat could look me over without being obliged to say anything.",
    "I showed the cat the backs of my hands and kept the busy sides out of sight.",
    "I sat down with just enough room between us for another very thin cat.",
    "I folded my legs under me to see if I could get as small as my visitor.",
    "I sat with the cat and blinked once, very slowly, to show I had time.",
    "I asked the cat for directions and pretended to be quite satisfied with the answer.",
    "I put my coat round my knees and left a little way in at the side.",
    "I tried to curl my fingers quite out of sight the way a cat puts away its feet.",
    "I kept my hands in my lap and let the cat have the larger half of the silence.",
    "I unrolled a little of my wool and let the end lie between the two of us.",
    "I sat down at the cat’s level. There’s a good deal under the furniture I hadn’t allowed for.",
    "I read the last few lines of my book aloud and left out anything unkind about cats."
  ];
  const together=[
    "I looked up from my sums to find the cat had come to the same answer.",
    "A pair of eyes at knee height. I had the good sense to keep still.",
    "I held the edge of my coat out for the cat to smell.",
    "I almost said good morning to the cat before I’d thought what time it was.",
    "I left the cat the whole width of the doorway.",
    "I’ve met a cat with very definite views about whose room this is.",
    "I spoke very softly in case the cat was only here for a bit of peace.",
    "The cat’s here. I put both hands behind my back in case I was tempted.",
    "I made a small bow to the only other person on four feet.",
    "I drew whiskers on the margin to show I had company."
  ];
  const shelter=[
    "I tucked my bag well up under my coat and found a little shelter.",
    "I stayed under cover and wrote with my book pressed to my chest.",
    "I took shelter in the smallest space my shoulders would fit into.",
    "I found a place to wait it out with both feet off the floor.",
    "I made myself small in the lee of the wall.",
    "I’ve got my back against something solid and my collar up to my ears."
  ];
  const atHome=[
    "I’m home. I put my boots side by side facing out, ready for the next round.",
    "I’ve come back to my bench and a dent the exact size of my elbow.",
    "I hung my coat up by the bench and stood a minute in the shape I leave behind.",
    "I’ve finished my round and the book’s back where I can reach it in bed.",
    "I turned the page down on the way home. It’s a comfort to see my own lamp again.",
    "I’m back at the wall with a pocketful of things I meant to put away."
  ];

  // A small thing from each district, in atlas order. The room itself is
  // known at the time, even on a first crossing into a new district.
  const streetSmell=["tar","starch","river reeds","honey","brine","smoke","soap","grease",
    "oranges","cloves","mint","paste","hot iron","wax","tallow","tea"];
  const sign=["gull","cloud","pike","shell","leaf","sun","moon","star",
    "pear","molar","rose","hare","fox","swan","fist","wren"];
  const sound=["oars","boilers","chains","horns","rakes","carts","wheels","trains",
    "scales","cups","sluices","presses","keys","tongs","bells","gutters"];
  // A sleep can outlast a page turn. Each row is a tiny scene in three
  // beats. A further beat requires another observed quarter hour together.
  // She never assumes the cat will stay, even for the next sentence.
  const naps=[
    ["The cat’s asleep. I turned my pencil round and wrote in the air.",
     "It’s lovely to be able to put a whole sentence across the room.",
     "I wrote the word outside as far as I could reach and had to finish it on my knee."],
    ["I’ve left a finger on the floor where the cat can find it.",
     "There’s a warmth on the nail now, exactly as if I’d dipped it into tea.",
     "If I lay my cheek down here we’ll be almost the same height."],
    ["That white bit under the chin comes and goes.",
     "I began counting at the top of a breath. Six small ones and a long one.",
     "It’s the pause at the end I can’t manage. I always want the next breath a little too soon."],
    ["What must a mouse look like to someone who sleeps with both feet up by his ears?",
     "I’ve drawn one the size of a nice loaf.",
     "I had the two of them the wrong way round on the page. The mouse was dreaming the cat."],
    ["I’ve put my keys in my stocking so I can move about without spoiling anybody’s sleep.",
     "There are several things I should have thought of before I stood up.",
     "I can show you the shape of the key to the linen cupboard on the sole of my foot."],
    ["I folded my coat under me and listened to the cat sleeping.",
     "There’s a stitch going in the back of my coat. I can pick it up from this side.",
     "The thread just reached. One more inch of me and I’d have had to start another length."],
    ["No one has ever told me how much of a cat’s business goes on behind closed eyes.",
     "Both ears are attending to something a long way off.",
     "I’d give a week’s wages to be able to send my ears out and stay here myself."],
    ["I held the noisy page down with my thumb while the cat slept.",
     "I’ve read down to my thumb about nine times.",
     "It says turn over. Whoever wrote that had the use of both hands."],
    ["The whiskers on this side are bent flat against the floor.",
     "I’ve tried drawing a straight line through the points where they turn up.",
     "You could lay a flight of stairs against it. I’ve drawn myself coming down."],
    ["I’m trying to remember whether I had a cat when I was small.",
     "There was a blue bowl with a ship in the bottom. I’m almost sure of the ship.",
     "Perhaps it was my bowl. I can see the ship quite clearly now through a little milk."],
    ["One paw’s hanging loose. The rest of the cat has gone home for the evening.",
     "I waited for the paw to catch up.",
     "There’s a very small claw out. I suppose somebody has to stay up and mind the place."],
    ["I tried to keep my breathing in time with the sleeping cat.",
     "We’re getting through the available air at a tremendous rate.",
     "I opened my mouth for a good long draught of my own."],
    ["It’s the first time in a while I’ve wanted to sing a person to sleep who’s quite sound asleep already.",
     "I’ve got the tune if I can get my mouth round the first word.",
     "It’s hush. All these years I’ve been singing the rest to find out what came at the beginning."],
    ["I set a button on its edge beside the sleeping cat.",
     "The button went round in a rather fine circle and fell over.",
     "This floor runs towards us. If I drop all the buttons off my coat I can collect them here."],
    ["I can see a pulse working just inside the ear.",
     "I moved my head a fraction and lost it.",
     "Back again. That’s how little I’d have to move to lose sight of somebody breathing."],
    ["I’d like to tell Eight how little room a sound sleeper takes.",
     "I’ve marked off a length of wool to show her.",
     "She’ll ask which of us had the wool and which of us had the sleep."],
    ["There’s an art to getting a hand out from under a sleeping chin.",
     "I’ve recovered two fingers. The little one is going to be difficult.",
     "I could leave the hand here till morning if I knew what to do with the rest of the arm."],
    ["I held my face in both hands and watched the cat sleep.",
     "A mark on the glass comes level with the nose if I sit up straight.",
     "I tried to find a mark that might be level with mine from where you sit."],
    ["The tail’s rolled up tight at the end like the handle of a good umbrella.",
     "I was thinking of all the things we might have left in a cloakroom somewhere.",
     "Two coats, a parcel, one wet umbrella. I’d know which ticket was mine if I saw it."],
    ["I wanted to ask you something about the cat.",
     "When you put the glass down is it still possible to hear us?",
     "I tried it from this end. With my eyes shut I could have sworn the sound was inside my coat."],
    ["I can see little grains of grit the cat brought in between his toes.",
     "One of them shines every time I move my head.",
     "I took it up on the end of my pencil. There was just enough to put a star over the date."],
    ["The cat’s put his face away in his elbow.",
     "I had a try at it. My nose gets there all right.",
     "I’m afraid if I want any peace I shall have to go on shutting doors."],
    ["I lowered my book an inch at a time until the spine touched the floor.",
     "I’ve got it open like a tent beside the sleeper.",
     "There’s a smell of wood under the pages. How long does a book go on being a tree?"],
    ["I know the cat’s asleep because I can see my face in neither eye.",
     "I’ve been moving about a bit to see where else it might turn up.",
     "It’s in the end of the brass key. I’m bending over a very small bed."]
  ];
  const relief=[
    "I didn’t call after the cat. I wanted to see what it would do with a choice.",
    "I sat on alone. My hand stayed cupped for quite a while.",
    "There’s a whisker lying in the fold of my skirt. I’ll keep it in the book.",
    "When the tail went out of sight I let the rest of my breath go.",
    "Up and away, without even the pretence of having an appointment.",
    "I gave the cat a good start before I so much as looked at the door.",
    "Off he goes. I can blow my nose now.",
    "I said goodbye at the usual volume and startled myself.",
    "Someone’s gone out with the end of my wool. I shall have to be patient.",
    "There was a cat beside me just now. I’ve put my hand where the heat is.",
    "All that time we had together and I never did get round to introductions.",
    "I sat up and shook out my skirt. A fine snow of hair came down.",
    "I can open the book right out again. I find I prefer having to make room.",
    "The cat can leave a place in the middle of a sentence. I’ve always had to wait for a full stop.",
    "I shall know that walk if I ever see it from the far end.",
    "He took the shortest way out. I’d have had to go round by the door."
  ];
  const easy=[
    "The cat tipped his chin up to let me see a place that wanted scratching.",
    "We’ve got as far as noses. I hadn’t expected the cold.",
    "I put the string away and found I’d attached myself to a cat.",
    "With one finger I made a parting right down the middle of his head.",
    "The cat’s been looking up my sleeve. I wish I’d thought to put something in there.",
    "We exchanged a long look over the top of my knees.",
    "I got a little way into the fur before my hand went quite out of sight.",
    "A rough tongue took the taste of the day off one of my knuckles.",
    "I read a bit of the book aloud. He blinked at the right places.",
    "I held out a crooked finger. There’s a very small space now between the end of it and a nose.",
    "I’m close enough to see the little gaps between the whiskers.",
    "I showed the cat where I’d written about us and waited for the page to be approved.",
    "I left a knee free for the cat in case we were on those terms.",
    "I think the cat knows the sound of my coat coming off by now.",
    "I tried a little purr myself and was glad there were only the two of us to hear it.",
    "He turned his head so that I’d know which side I’d missed.",
    "I offered to teach him to write his name. That would settle the question of what it was.",
    "There’s a thread from my cuff on the point of an ear.",
    "I find I’m telling this cat things I haven’t quite decided whether to tell you.",
    "I let him inspect the patch on my knee. We both know how the hole got there.",
    "He’s got the whole length of me to choose from and he’s settled on the buckle.",
    "For a moment we had the same idea about which way my hand was going.",
    "A cheek against my shin and I’ve signed for a parcel I’ll never be able to wrap up.",
    "I put two fingers in the crook of his neck. The motor went on at once."
  ];
  const shadow=[
    "I left the cat a good hiding place and took my eyes off it.",
    "I looked the other way until I heard the small feet settle.",
    "I let my hands hang empty where he could see both of them.",
    "If you look steadily at a patch of wall you can keep a cat company almost in secret.",
    "I edged away from the door. Anybody ought to be able to leave.",
    "The cat’s keeping well back. I pretended to have an urgent bit of sewing."
  ];
  const river=[
    ["My heels are leaving two commas at a time.","The dust has come up in little rolls under my soles.",
     "The floor showed me the patch on my boot.","Water has got in by a stitch.",
     "I could see a seam of dark between the sole and the upper.","The damp took a picture of my heel.",
     "I walked round a perfect print of my own foot.","I could have signed the floor with a fingertip.",
     "I left a trace of grit in the glaze.","The damp has picked out every nail in my boots.",
     "The wet shone like the skin on a jug of milk.","I had to bend down to be sure what was shining.",
     "A hair lay in the wet in the shape of a question.","The threads in my laces have begun to swell."],
    ["I sent a little wave ahead of each boot.","The ripples got to the wall well ahead of me.",
     "I gave the water time to settle before I looked down.","The cold came in above the welt.",
     "A pair of bubbles went by in close company.","The water was running in the seams of the floor.",
     "Each step threw a fan of little drops against the next.","I could see a wake curling off my heel.",
     "I stepped sideways out of a little ring of water.","The splash found a way under my cuff.",
     "I walked till the shadows came apart.","There’s the sound of a cup being filled every time I lift a foot.",
     "My foot came down where my face had been.","The water ran clear again behind me."],
    ["I held the book level with my chin.","I kept one hand on the wall and felt for the next foothold.",
     "I could feel the water pushing back.","The water made a deep V in front of me.",
     "I felt for the edge with the toe of my boot.","I hauled my skirts up into a knot.",
     "The pull came from the side this time.","I had to watch for the step under the water.",
     "A cold band went tight round my ankles.","I stopped to let the water go ahead.",
     "It’s easier if I walk like the men who pole the ferry.","I stood still to get my balance back."]
  ];

  // An occurrence number, never the order in which the reader opened
  // pages. Reconstruct only the current and preceding 96-stop blocks.
  // A stride coprime to the deck exhausts a run before reusing a line.
  function issue(list,rank,salt=0){
    const n=list.length;
    let step=n>4?5:n-1;
    function gcd(a,b){return b?gcd(b,a%b):a}
    while(gcd(n,step)>1)step--;
    return list[(rank*step+salt)%n];
  }
  function depth(w){return w>=105?2:w>=12?1:w?0:-1}
  function line(i){
    if(read(280)!==1||!Number.isInteger(i)||i<0||i>=read(281))return "";
    const at=(n,k)=>api.round_step(n,k),v=k=>at(i,k);
    if(api.round_step(i,32)>0&&typeof ilMoment==="function")return ilMoment(i);
    const from=v(1),r=v(2),cat=v(4),goal=v(5),act=v(6),flags=v(16),water=v(10);
    const here=placeName(r),there=placeName(from),d=read(231,r),z=read(232,r);
    const floor=articles[read(248,r)],street=districts[d],now=v(0),last=v(20);
    const seed=(Math.imul(i+19,1103515245)^(r*97+Math.floor(now/60)))>>>0;
    const pick=lines=>choose(seed>>>5,lines);
    const same=cat===r,met=(flags&4)&&same,track=!!(flags&256);
    const crossed=!!(flags&512),moved=from!==r,justBefore=i>0&&at(i-1,0)===now-15;
    const past=last>=0&&last<i&&at(last,2)===r;
    const realReturn=past&&moved&&now>at(last,0);
    const extra=(s,t)=>t&&s.length+t.length<240&&(s+t).split(/[.?!]/).length<=4?s+" "+t:s;

    const block=Math.max(0,Math.floor(i/96)-1),low=block*96;
    function ordinal(test,end=i){
      let n=block*37;
      for(let j=low;j<end;j++)if(test(j))n++;
      return n;
    }
    const matching=(j,k)=>at(j,6)===k;
    function order(k){return ordinal(j=>matching(j,k))}
    const near=j=>at(j,2)===at(j,4);
    const sleepy=j=>near(j)&&at(j,18)===1&&(matching(j,6)||matching(j,0));
    function sleepBeat(){
      // Walk backward across page boundaries only as far as the opening
      // of this three-beat scene. Never import a later change of mood.
      let begin=i;
      while(begin>0&&i-begin<95&&at(begin-1,2)===r&&at(begin-1,0)===at(begin,0)-15&&sleepy(begin-1))begin--;
      // If a run reaches the lookback limit, use a self-contained
      // opening, never a sequel to a line outside the window.
      const beat=i-begin===95?0:(i-begin)%3,start=i-beat;
      let n=Math.max(0,Math.floor(start/96)-1)*37,run=0;
      for(let j=Math.max(0,Math.floor(start/96)-1)*96;j<start;j++){
        if(!sleepy(j)){run=0;continue}
        if(j&&at(j-1,2)!==at(j,2)||j&&at(j,0)!==at(j-1,0)+15)run=0;
        if(run++%3===0)n++;
      }
      return issue(naps,n)[beat];
    }

    // Threads on the page. A later visit may refer to an earlier task at
    // this address but never to an improvement recorded after this step.
    function memory(){
      const gap=ago(now-at(last,0)),was=at(last,10),old=at(last,6);
      if((at(last,16)&16)&&jobs[old]){
        return ({
          1:"I came back to the line I put up "+gap+" ago and had a look at my knots.",
          2:"It’s "+gap+" since I made the bed at "+here+" and I’m still thinking about lying down.",
          3:"I’ve come back to the place where I lit a lantern "+gap+" ago.",
          4:"I went straight to the joint I braced "+gap+" ago and ran a finger along the edge.",
          7:"I remembered taking in the washing here "+gap+" ago, the weight of it against my hip."
        })[old];
      }
      if(at(last,4)===r&&!same)return pick([
        "I came back to "+here+" and looked at the spot where the cat was "+gap+" ago.",
        "I made the same little noise I made when the cat was here. This time I got to hear the end of it.",
        "It was "+gap+" ago that I had company here. I looked down before I took another step."
      ]);
      if(!water&&was)return pick([
        "When I passed through "+here+" there was water on the floor. I could have come back in my slippers.",
        "It’s taken less than "+ago(now-at(last,0)+15)+" for the wet to leave the "+floor+" at "+here+".",
        "All dry now at "+here+". I tried to put a foot where I’d made a splash "+gap+" ago."
      ]);
      if(water&&!was)return pick([
        "I could have sat on the floor at "+here+" when I was here "+gap+" ago. I’d get a wet skirt now.",
        "It was dry at "+here+" last time. I put the tip of my shoe in first.",
        "I remember the sound my heels made on dry "+floor+" here. The water’s changed the tune."
      ]);
      if(Math.abs(water-was)>=10)return "There’s "+Math.abs(water-was)+" mm "+(water>was?"more":"less")+" water at "+here+" than there was "+gap+" ago.";
      if(at(last,1)!==from&&at(last,1)!==r)return pick([
        "I hardly knew "+here+" from this side. Last time I came in from "+placeName(at(last,1))+".",
        "I came into "+here+" a different way and found my old way in by turning round.",
        "The way I drew "+here+" last time I’d have to hold the book sideways to come in from "+there+"."
      ]);
      return pick([
        "I’ve come back to "+here+" after "+gap+". I like to think of the room going on quietly between the two marks.",
        "It’s "+gap+" since I put "+here+" in my book. I’ve left room below it for a third line.",
        "I found the way into "+here+" without taking my hand out of my pocket.",
        "I had to go back "+gap+" in my book to find my last stop at "+here+".",
        "I knew the feel of the "+floor+" at "+here+" before I got both feet over the sill.",
        "Back at "+here+". I think the journey here takes rather longer in one direction than the other.",
        "I put a second little ring round "+here+" and joined it up with my earlier one.",
        "I nearly walked past "+here+" with my mind on the last time I came through."
      ]);
    }

    function weather(){
      if(water){
        const level=depth(water);
        const count=ordinal(j=>matching(j,0)&&!near(j)&&depth(at(j,10))===level);
        if(realReturn&&at(last,10)!==water&&seed%3===0)return "";
        return issue(river[level],count,3*level);
      }
      if(v(8)>=75)return issue(["I counted the next few steps one at a time.","My knees have started holding separate opinions.",
        "My heels have got very heavy.","I’d give a great deal for a chair with a back to it.",
        "I kept an eye out for a good place to sit.","I had the taste of a penny in my mouth."],order(0));
      if(v(27)<18)return "I kept a hand out ahead of my nose in the dim light.";
      if(v(27)>72)return "I could see every stitch in my sleeve.";
      if(v(28)>74)return "I tried to hum a note just high enough to get above the racket.";
      if(v(28)<18)return "I could hear the lining of my coat rubbing against my skirt.";
      if(v(26)>210)return "I undid the top two buttons of my coat.";
      if(v(26)<160)return "I pulled my cuffs down over my hands.";
      return pick([
        "The "+floor+" is dry enough to sit on.",
        "I could tell the "+floor+" by the sound of my heels.",
        "I tried a little tune to go with my footsteps.",
        "I could feel a hairpin working loose at the back of my neck.",
        "I turned my collar down and let the air at my neck.",
        "I listened for the "+sound[d]+" while I did up my coat."
      ]);
    }

    function walk(){
      if(!moved)return pick([
        "I stood at "+here+" and gave the next bit of the journey some thought.",
        "I had my foot up to go and found I still wanted a look round "+here+".",
        "I’m still at "+here+". I folded my map so I could keep one thumb on the spot."
      ]);
      if(flags&64)return pick([
        "There’s my bench. I knew I was getting close when I started thinking about taking off my shoes.",
        "I came home by way of "+there+" with the last few steps already in my feet.",
        "I know just where to duck my head on the way home from "+there+"."
      ]);
      if(read(232,from)!==z){
        const down=read(232,from)<z;
        if(justBefore&&(at(i-1,16)&32)&&at(i-1,1)!==r)return (down?[
          "", "", "I went on down into the pump room with the post still overhead.",
          "I let myself down to the sleeping floor on the tips of my toes."
        ]:[
          "I got my first arm out at "+here+" and hauled the rest of me up after it.",
          "I came up through the post office counter as though somebody had sent for me.",
          "I stopped at "+here+" with the beds below my feet.",""
        ])[z]||"I changed my grip on the ladder at "+here+".";
        return pick(down?[
          "I went down into "+here+" backwards. I like to keep the place I’ve just left in sight a little longer.",
          "I counted rungs all the way down from "+there+" and lost the number when my foot found the floor.",
          "I came down to "+here+" with my book buttoned inside my coat.",
          "I let myself down from "+there+" until there was a whole ceiling between me and the things up there."
        ]:[
          "I came up into "+here+" and stood a moment with one hand still round the rung.",
          "My head got to "+here+" a good while before the rest of me.",
          "I climbed out of "+there+" with my pencil between my teeth.",
          "I looked back down at "+there+" through the space where my boots had been."
        ]);
      }
      if(read(231,from)!==d)return pick([
        "I traded the sound of the "+sound[read(231,from)]+" for the smell of "+streetSmell[d]+".",
        "I could still hear the "+sound[read(231,from)]+" when I got to "+here+".",
        "I had to go right to the edge of the page to fit in the turn from "+there+" to "+here+".",
        "I put my finger on "+here+" and traced the long way round "+street+".",
        "I came into "+street+" with one of the old tunes for the "+sound[d]+" going round in my head.",
        "I caught the smell of "+streetSmell[d]+" right on the boundary of "+street+".",
        "I knew I was in "+street+" by the smell of "+streetSmell[d]+" before I found the name.",
        "I crossed into "+street+" and put a little "+sign[d]+" in my book for the border.",
        "I’ve gone from "+districts[read(231,from)]+" to "+street+" in the space between two entries.",
        "I stopped at "+here+" to listen for the "+sound[d]+" of "+street+".",
        "I’ve folded the map over at "+there+" so I can have the whole of "+street+" on my knee."
      ]);
      if(realReturn&&(seed%3||at(last,10)!==water))return memory();
      if(justBefore&&at(i-1,1)===r)return "I turned round at "+there+" and walked my own way back to "+here+".";
      if(room(goal)&&goal!==r&&seed%5===0)return pick([
        "I’m making for "+placeName(goal)+". I got as far as "+here+" before I had to unfold the map.",
        "I mouthed the name "+placeName(goal)+" all the way from "+there+" to "+here+".",
        "I’m one door further on towards "+placeName(goal)+", with "+there+" at my back.",
        "I drew a line from "+here+" to "+placeName(goal)+" and tried to imagine walking it straight."
      ]);
      if(flags&1)return issue([
        "I’ve put "+here+" in the book in my very best hand.",
        "I tried out the name "+here+" in a whisper before I said it out loud.",
        "I took a little rubbing of the first patch of "+floor+" inside "+here+".",
        "I left a thumb’s width of paper for "+here+" and had to write round the bend in it.",
        "I went backwards through the door at "+here+" to get a good look at the way out.",
        "I had to get my pencil out to fit "+here+" in between the other places on my map.",
        "I know what lies on this side of "+there+" now.",
        "I put the name "+here+" on a clean line and drew a little "+sign[d]+" beside it.",
        "I walked into "+here+" with one shoulder up by my ear in case the door swung back.",
        "I can get from "+there+" to "+here+" without lifting my pencil off the map."
      ],ordinal(j=>matching(j,0)&&(at(j,16)&1)));
      return pick([
        "I came through "+here+" with the smell of "+streetSmell[d]+" caught in my collar.",
        "I paced out the bit between "+there+" and "+here+" with my longest stride.",
        "I tried to walk the length of "+here+" without making my keys jingle.",
        "I walked on from "+there+" with my hand in the pocket that holds my pencil.",
        "I was thinking about supper when I found myself at "+here+".",
        "I crossed the "+floor+" at "+here+" on the very edges of my shoes.",
        "I went on to "+here+" humming through the gap in my teeth.",
        "I let the door at "+there+" shut very slowly behind me.",
        "I made a crease down the middle of my page to mark the turn at "+here+".",
        "I came to "+here+" with the whole of "+there+" still in my head.",
        "I walked into "+here+" trying to keep the same time with both feet.",
        "I carried the book open all the way to "+here+" so the ink could dry."
      ]);
    }

    function project(){
      const done=!!(flags&16),progress=Math.max(1,done?v(23):v(22));
      if(act===3&&r<16)return lamps[r][done?1:0];
      // A work order gets one pair, selected at the start of the job.
      const start=Math.max(0,i+1-progress),page=Math.max(0,Math.floor(start/96)-1);
      let job=page*37;
      for(let j=page*96;j<start;j++)if(matching(j,act)&&at(j,22)===1)job++;
      const pair=issue(jobs[act],job);
      if(!done&&progress>1){
        if(act===2)return issue([
          "I smoothed the middle of the bed with the flat of my hand.",
          "I went round to the other side of the bed to get the length right.",
          "I lay down across the bed for a moment in the interests of a proper trial.",
          "I took the sheet between my teeth so I could have both hands free.",
          "I pressed out the creases with the sleeve of my coat.",
          "I got halfway round the bed and decided to give the pillow another shake."
        ],job,1);
        if(act===4)return issue([
          "I held the brace with one knee while I felt in my pocket for the screws.",
          "I gave the brace a trial tap and waited for the sound to die away.",
          "I had to put my shoulder to the brace to get the end in.",
          "I made a small alteration with the point of my knife.",
          "I kept the brace in place with my forehead and hoped nobody would come in.",
          "I put my cheek to the gap to see how much wind was still getting through."
        ],job,1);
      }
      if(act===7&&done&&past&&at(last,6)===1&&(at(last,16)&16)){
        return "I took in the washing I hung at "+here+" "+ago(now-at(last,0))+" ago.";
      }
      return pair[done?1:0];
    }
    function catLine(){
      if(v(18)===1)return sleepBeat();
      if(v(18)===2)return issue(shadow,ordinal(j=>near(j)&&at(j,18)===2));
      if(met&&past&&at(last,4)===r){
        return "I’ve met the cat here again. It’s "+ago(now-at(last,0))+" since we last shared "+here+".";
      }
      if(v(9)>=55)return issue(easy,ordinal(j=>near(j)&&at(j,9)>=55&&at(j,18)!==1&&at(j,18)!==2));
      return issue(met?together:company,ordinal(j=>near(j)&&at(j,9)<55&&!!(at(j,16)&4)===!!met));
    }

    // A shared bed has its own small sequence. Derive every line from what
    // Kas could see then. A later visit by the cat is for the reader alone.
    if(same&&act===2){
      if(v(22)===1)return pick([
        "I measured from the tip of a nose to the last hair of a tail. Then I added a hand’s breadth in case of dreams.",
        "I put a folded coat on the floor for the cat and went looking for two boards the same length.",
        "The bed can go under the hook. That leaves enough room at the foot for a small person with a tail."
      ]);
      if(v(22)===2)return pick([
        "I tried the slats with the flat of my hand. One of them has the same note as a spoon in a cup.",
        "There’s an eye on me from the floor. I told it I was doing the best I could with the wood I had.",
        "I worked the blanket into a hollow with both fists. I remember someone doing that for me."
      ]);
      if(flags&16)return pick([
        "The bed’s finished. I put my name on the underside where only someone very small could read it.",
        "I’ve made up the bed. There’s a little dip in the middle already.",
        "I left one corner turned back. It’s the nearest I can get to saying you can stay."
      ]);
    }
    if(same&&act===6&&justBefore&&at(i-1,6)===2&&(at(i-1,16)&16)&&at(i-1,2)===r)
      return v(18)===1?"I want to ask you something. When you put the glass down, does the cat go on sleeping?":
        "I stayed to see if the bed would do. I know how it feels to be watched trying to make up your mind.";
    if(!same&&justBefore&&at(i-1,2)===r&&at(i-1,4)===r&&at(i-1,6)===6&&v(6)===8)
      return issue(relief,ordinal(j=>j>0&&matching(j,8)&&matching(j-1,6)&&near(j-1)&&!near(j)));
    let s;
    if(jobs[act])s=project();
    else if(act===5)s=issue(resting,order(5));
    else if(act===8)s=issue(shelter,order(8));
    else if(act===9)s=pick(atHome);
    else if(crossed)return pick([
      "I passed the cat in the doorway. I went on to "+here+" and left a tail going the other way.",
      "I had to turn sideways on the way out of "+there+" to let the cat go in.",
      "The cat and I changed places. I’d have liked to know what was wrong with the one I was going to.",
      "I got a whisker across the ankle as the cat went by towards "+there+"."
    ]);
    else if(same){
      const note=catLine();
      if(moved)return extra(note,pick([
        "I found him at "+here+".","I marked "+here+" with a paw.",
        "Both of us at "+here+" for the moment.","So this is where he comes."]));
      // Give a sentence room to stand alone. A place, a definite
      // duration, or a change of light can anchor a new encounter.
      if(v(18)===1&&justBefore&&sleepy(i-1)&&at(i-1,2)===r)return note;
      if(met&&past&&at(last,4)!==r&&now-at(last,0)>45)return extra(note,"I was on my own here "+ago(now-at(last,0))+" ago.");
      if(met&&justBefore&&at(i-1,2)===r&&!near(i-1)){
        const arrivals=ordinal(j=>j>0&&near(j)&&!near(j-1)&&at(j,2)===at(j-1,2));
        return extra(note,issue([
          "He’s come back to "+here+".","I had the door in view this time.",
          "We’re both at "+here+" again.","So much for my theory about being left alone.",
          "I moved my bag over.","I quite like being the one who waits.",
          "I had to put the second name back in the register.","I’ve shifted my coat along a little."
        ],arrivals));
      }
      if(justBefore&&near(i-1)&&at(i-1,2)===r&&Math.abs(v(27)-at(i-1,27))>14)
        return extra(note,v(27)>at(i-1,27)?"The light’s coming up at "+here+".":"The light’s going at "+here+".");
      return extra(note,choose((seed>>>10)+i,[
        "I let the book fall shut.","I drew a tail round the name of "+here+".",
        "I’m getting quite fond of "+here+".","I’ve put a fold in this page for "+here+".",
        "I kept my place in the book with one finger.","Two occupants, I wrote under "+here+".",
        "I made myself comfortable at "+here+".","We’ve got "+here+" to ourselves.",
        "I ought to put a little chair here for next time.","I’d almost forgotten I was on duty at "+here+".",
        "I tucked the pencil behind my ear.","I’m keeping this corner of "+here+"."
      ]));
    }
    else s=walk();

    if(same)return extra(s,met?"I’ve company at "+here+". A cat.":choose(i+r,[
      "The cat kept me company at "+here+".",
      "I could have drawn that tail with my eyes shut.",
      "A small witness, for once.",
      "I’m sharing this page with a cat.",
      "I kept one eye on the cat and one on the door."
    ]));
    if(justBefore&&at(i-1,4)===at(i-1,2)&&!same)
      return extra(s,"I had to put a little space between the two of us in the book.");
    if(track&&(!justBefore||!(at(i-1,16)&256)||seed%4===0))return extra(s,pick([
      "There’s a paw print in the middle of my way.",
      "I put the end of my thumb against one of the little prints.",
      "I found four toes marked on the "+floor+".",
      "I could just make out the marks of the cat’s feet.",
      "I found a little trail of paws at "+here+"."
    ]));
    if(flags&128)return extra(s,"I’ve taken the little brass pin out of "+here+".");
    if(jobs[act]){
      if(!(flags&16))return s;
      if(act===3&&r<16)return s;
      return extra(s,choose(seed>>>11,[
        "I put a tick beside "+here+".",
        "I’ve signed for the work with a little "+sign[d]+".",
        "I wiped my hands on my skirt before I wrote down the name of the place.",
        "That’s "+here+" seen to.",
        "I’d like to come back and see who makes use of it."
      ]));
    }
    if(act===9)return s;
    if(moved&&justBefore&&at(i-1,6)===5&&v(8)<60)return extra(s,"I felt the good of that rest at "+there+".");
    if(act===5||act===8||!moved)return extra(s,choose(i+r,[
      "I could tell I was at "+here+" with my eyes shut.",
      "I wrote "+here+" quite slowly across the page.",
      "I sat thinking of the "+sound[d]+" in "+street+".",
      "I could smell "+streetSmell[d]+" on the inside of my sleeve.",
      "I gave myself time to sketch the floor at "+here+"."
    ]));
    return extra(s,weather());
  }

  // This is the room's page at the current history cursor. Tracks can be
  // observed on the plan even if nobody has made a round here in person.
  const ways={1:"the north",2:"the east",4:"the south",8:"the west",16:"above",32:"below"};
  function life(r){
    if(read(280)!==1||!room(r))return "";
    const f=k=>read(k,r),me=f(300),paws=f(301),fixture=f(308),made=f(302);
    const here=placeName(r),cat=read(283)===r,at=read(0)===r;
    const dir=ways[f(305)],trail=ways[f(306)],floor=articles[f(248)];
    const pick=lines=>choose(r+me+3*paws,lines);
    let first;
    if(made===7&&!(fixture&1))first="I took the washing in at "+here+" and left the air to dry itself.";
    else if((fixture&6)===6)first="I’ve made a bed here and lit a lantern to find it by.";
    else if((fixture&10)===10)first="I’ve put a brace against the draught and made a bed on the quiet side of it.";
    else if((fixture&12)===12)first="I fitted a brace here and gave the lantern a better chance of keeping still.";
    else if(fixture&1)first=f(332)>0?"I’ve still got washing out at "+here+".":"My washing at "+here+" is ready to come in.";
    else if(fixture&2)first=pick([
      "I made the bed at "+here+" long enough for my feet and a little over.",
      "There’s a bed of my own making at "+here+".",
      "I can put a mark beside "+here+" for a place to lay my head."
    ]);
    else if(fixture&4)first=pick([
      "I’ve put a lantern up at "+here+".",
      "I gave "+here+" a little light of its own.",
      "I know the light at "+here+" because I lit it."
    ]);
    else if(fixture&8)first=pick([
      "I’ve braced the gap at "+here+" against the wind.",
      "There’s a brace here with the mark of my pencil on it.",
      "I put my shoulder to the draught here and left a brace to take my place."
    ]);
    else if(me&&dir)first="I came to "+here+" from "+dir+" on my last round through here.";
    else if(me)first=at?"I’m at "+here+" with my book open on my knee.":"I’ve left my mark at "+here+".";
    else if(at)first="I’m at "+here+" but I’ve yet to enter it in the book of rounds.";
    else if(paws)first="The cat got "+here+" into my book before I did.";
    else first=pick([
      "I’ve left a clear line in the book for "+here+".",
      "I’ve yet to come this way on my rounds.",
      "There’s room in my book for a first call at "+here+".",
      "I have the name "+here+" down on paper and no footsteps beside it yet.",
      "I’ve no marks to put against "+here+" yet."
    ]);
    let end;
    if(cat&&at)end="I’ve got the cat for company.";
    else if(cat)end=read(299)===1?"I’ve a little curl on the plan where the cat is sleeping.":"I can put a finger on the cat’s place on the plan.";
    else if(paws&&me&&f(303)===f(304))end="I had company on my last stop here, down at ankle height.";
    else if(paws&&trail)end="I can trace the little feet in from "+trail+".";
    else if(paws)end="I’ve put a small paw in the margin.";
    else if(made&&f(330)>0)end="I did the last bit of work "+ago(f(330))+" ago.";
    else if(me&&f(307)>=65)end="I’d know my share of the wear on the "+floor+".";
    else if(me&&f(303)>0)end="My last stop here on rounds was "+ago(f(303))+" ago.";
    else if(f(316)>65)end="I’d like to stop that draught with a piece of wood.";
    else if(f(311)<24)end="I’d want a good light on the "+floor+".";
    else if(f(317)>=70)end="I’ve a mind to try it for shelter.";
    else if(f(313)>76)end="I’d keep my clean linen well out of the damp.";
    else end=pick([
      "I wonder what the cat would make of the "+floor+".",
      "I could mark the page with a bit of "+localColour(f(231))+" thread.",
      "I’d like to try the sound of my boots on the "+floor+".",
      "I’ve room for a little drawing of the "+sign[f(231)]+" beside it."
    ]);
    return first+" "+end;
  }
  function localColour(d){
    return ["navy","cream","brown","mauve","lilac","black","silver","red",
            "gold","white","green","blue","grey","honey","bronze","rust"][d];
  }
  return {roundLine:line,roomLife:life};
})();
