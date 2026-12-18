/* A sentence in the second volume. No new state on the tape. A reader
 * builds a prefix once, in order, even when asked for the last page first. */
function watchNotes(get,name){
  const used=new Map(),subjects=new Map(),lastHere=new Map(),history=[],openings=new Map();
  let previous=null,lastMeeting=-1;
  const num=n=>["no","one","two","three","four","five","six","seven","eight","nine"][n]||String(n);
  const unit=(n,u)=>num(n)+" "+u+(n===1?"":"s");
  function write(i){
    const v=k=>get(i,k),minute=v(0),here=v(2),cat=v(4),goal=v(5),job=v(6),
      wet=v(7),guess=v(8),doors=v(10),season=v(15),met=here===cat,before=lastHere.get(here);
    const where=name(here),there=name(goal),old=name(v(1)),steps=unit(doors,"door");
    let best,grade=-Infinity;
    function offer(kind,weight,templates){
      const gap=i-(subjects.get(kind)??-100);
      for(let j=0;j<templates.length;j++){
        const key=kind+"/"+j,age=i-(used.get(key)??-1000);
        const line=templates[j],start=line.split(" ",2).join(" ");
        const seen=i-(openings.get(start)??-1000);
        // A rare coincidence wins outright. Routine business benefits
        // from variety and recedes after three successive mentions.
        let salt=Math.imul(i+37,0x9e3779b1)^Math.imul(here+91,0x85ebca6b)^Math.imul(191*j+kind.length,0xc2b2ae35);
        salt=Math.imul(salt^(salt>>>16),0x7feb352d);
        const score=weight+((salt^(salt>>>15))&31)-Math.max(0,6-gap)*6-
          Math.max(0,56-age)*3-Math.max(0,10-seen)*6;
        if(score>grade){best={kind,key,start,line};grade=score}
      }
    }
    if(i===0)offer("first",500,["I nearly put the old date. The first page is such an awkward place to start again."]);
    if(job===7)offer("print",340,[
      "All the way to "+where+" I was trying to guess what you’d seen in it.",
      "I held the picture over the room and moved it till the door fitted. For a second I had hold of both days.",
      "The print of your thumb came all this way in my pocket. There’s a good deal more of "+where+" than I got into the picture.",
      "I’m standing where I stood for the photograph. Can you get the two of me to come together?",
      "You picked this one. I tried the view from a foot to the left, just in case you’d missed something."
    ]);
    if(previous&&previous.season!==season)offer("season",240,[[
      "I washed last winter out of my coat. It came to a very small heap of grit in the bottom of the basin.",
      "I missed the first day of summer. I was downstairs, where the year comes through a pipe.",
      "The air has that sharp edge to it again. I can put both hands in my pockets and call it sensible.",
      "Winter. A good day to learn the building by the warm side of each wall."
    ][season%4]]);
    if(i===5843)offer("end",900,["There are four rings on the table. One for each year. I keep putting the cup in the same place."]);
    if(before&&before.i<i-3){
      const days=Math.floor((minute-before.minute)/1440),age=unit(days,"day");
      if(days>0){
        const difference=Math.abs(wet-before.wet);
        offer("return",days>90?89:65,[
          "It’s been "+age+" since I stopped at "+where+". My feet made the last turn by themselves.",
          "I’ve come back to "+where+" after "+age+". There was a moment at the door when I expected to find the woman who left.",
          "The last time I rested here was "+age+" ago. I put a little space between the two dates for all the places in between.",
          "There’s a line in my book about "+where+". I’ve had "+age+" to think of a better one."
        ]);
        if(difference>20)offer("oldWater",92,[
          "The water at "+where+" is "+unit(difference,"millimetre")+(wet>before.wet?" higher":" lower")+" than it was at my last stop here. I’ve gone back and checked the date.",
          "In my old hand, "+before.wet+" mm. In the hand I write with today, "+wet+" mm. I left a space for tomorrow.",
          "Last time it was "+before.wet+" mm here. What a long way a little black mark can travel in "+age+"."
        ]);
        if(before.met&&!met)offer("oldCat",85,[
          "The last time I stopped at "+where+" he was here too. I went in sideways to leave him room.",
          "We were both here "+age+" ago. Today I’ve got "+where+" to myself. I miss having to look where I put my feet."
        ]);
      }
    }
    if(job===2)offer("brace",125,[
      "The bit I’m proud of at "+where+" is the bit you can’t see. The joint’s round the back.",
      "That ought to hold. I asked the beam to take my weight before I asked it to take anybody else’s.",
      "I kept a little curl of the wood. There’s a whole room in the smell of it.",
      "I ought to put the date on the brace at "+where+". If it outlasts me, I’d like somebody to know by how much.",
      "The first nail bent. It’s gone in the pocket with the rest of the alphabet.",
      "I put the brace where I’d want to find it if I came down here in the dark.",
      "There’s a white line across my palm. The timber at "+where+" has a line in exactly the same place."
    ]);
    if(job===3)offer("line",111,[
      "The line’s up at "+where+". A few wet things hanging in a row make a place look occupied.",
      "I’ve strung the line at the height of my own chin. Somebody taller is going to have words with me.",
      "A pair of stockings will reach twice as far as you think if you hang them full of water.",
      "There. All my smalls on public exhibition. I hope you’re enjoying yourself.",
      "If I turn my back on the washing I can hear a little rain at "+where+".",
      "I’ve left a space on the line. A coat your size might just fit.",
      "On the way through "+where+" you’ll have to duck. I put the line up before I thought of the door."
    ]);
    if(job===6)offer("pot",142,[
      "The soil under my nail is the only bit of "+where+" that will come away with me.",
      "I had my pencil up against the pot. You can’t see a plant growing until you try to draw it.",
      "I turned the pot a little. Let it have a look at the room for a change.",
      "I was talking to the earth again. It does me good to get to the end of a sentence.",
      "A little water in the palm makes a very good sky. I held it there a minute before I tipped it in.",
      "I find I say good morning to the pot whatever the time of day. Just in case it’s been asleep.",
      "I’ve had both hands in the soil. I opened the book with my elbows to keep this page clean."
    ]);
    if(job===5)offer("rest",113,[
      "The best part of lying down at "+where+" is hearing the place carry on without me.",
      "There’s a muscle in my cheek that only lets go when I take both boots off.",
      "I gave myself an hour to do absolutely nothing. Spent the first half looking for somewhere to do it.",
      "For a minute I was dreaming in the handwriting of somebody who’d been here before.",
      "I tried keeping my place in a dream with a finger. Woke with it in my ear.",
      "I’ve let the time go by. There’s quite a lot of it when you lie still.",
      "My knees went on climbing for a good five minutes after I lay down."
    ]);
    if(met){
      if(lastMeeting>=0&&i-lastMeeting>8)offer("reunion",142,[
        "We’ve come to the same place after "+num(i-lastMeeting)+" watches. He looked behind me to see what I’d brought.",
        "Here he is. I’d got as far as promising him the whole bed if he came back.",
        "I was halfway through telling him all the places I’d been when he put a paw on my mouth."
      ]);
      if(previous?.met)offer("company",110,[
        "Still the two of us. I give him the first go at the warm patch.",
        "He was there at the last stop too. I’m beginning to think I’m on his rounds.",
        "I’ve started saying we again. He appears to have no objection.",
        "When he shuts his eyes I can feel the weight of him thinking about sleep."
      ]);
      offer("cat",112,[
        "There’s a hair across this page. He’s put his name to "+where+" before I could.",
        "I put my hand out and he ducked under it. We’ve agreed that it’s his idea when I stroke him.",
        "His whiskers went forward when I spoke to you. I tried it twice.",
        "He’s here. I’ve had to put my foot down at an angle I can’t keep up for long.",
        "He sat with his back to me. That’s a very expensive compliment round here.",
        "I wish I knew what he calls "+where+". I tried saying it the way he does. We both jumped.",
        "We’re sharing the bit of "+where+" nearest the door. Neither of us will say who got here first.",
        "If I lift my heel he puts the end of his tail under it. We could be here for hours."
      ]);
    }
    if(!met&&previous?.met)offer("apart",98,[
      "We’ve gone our separate ways. I put a foot out for a little furry step that wasn’t there.",
      "I still have my hand down at the height of his head. I could put it to better use.",
      "There’s a clean patch on my knee the shape of a paw. I’ll have company as far as that lasts.",
      "I nearly asked him which way. He’s taken his answer with him."
    ]);
    if(v(18))offer("new",95,[
      "A clean page for "+where+". I’ll put the name in lightly till I know if it fits.",
      "I stood on the sill of "+where+" for a moment. There was still time to imagine the inside.",
      "The first mark I made here was a small black heel going in. I left the other one pointing out.",
      "I have a new address to put in the book. The ink ran straight through to yesterday.",
      "I had to turn the book sideways to fit in "+where+". It’s quite a small room on the map.",
      "Another place to practise coming home to. I tried saying "+where+" under my breath.",
      "I’ve given "+where+" a page of its own. I like to leave room for a change of mind."
    ]);
    if(Math.abs(wet-guess)>24)offer(wet>guess?"wetter":"drier",80,wet>guess?[
      "I had "+guess+" mm down for "+where+". Remind me to take my own advice with my boots on.",
      "Look how far the water comes up past my pencil mark. I’ll write the next guess a little higher.",
      "I got the water wrong by "+unit(wet-guess,"millimetre")+". It’s a very exact sort of ignorance.",
      "The depth at "+where+" is "+wet+" mm. You can put that in ink if you’re quicker than the water.",
      "I’ve drawn a little line where I expected the water to be. You’ll have to look for it underneath."
    ]:[
      "I rolled my trousers up too far. All the way through "+where+" I had cold knees.",
      "I’d allowed for "+guess+" mm of water. There’s a nice broad strip of wall I hadn’t bargained for.",
      "My reckoning was high by "+unit(guess-wet,"millimetre")+". I’ve given the difference back to the river.",
      "I had the water higher in my head. It takes a while for a room to dry out in there."
    ]);
    if(doors)offer("path",61,[
      "From "+old+" to "+where+" by way of "+steps+". I can do the whole walk now with one finger.",
      "I said the name of each place as I left it. At "+where+" I still had "+old+" in my mouth.",
      "I counted "+steps+" between stops. It takes longer to open them in your head.",
      "I tried to keep the rhythm of my feet the same all the way from "+old+". The last turn spoilt it.",
      "The dust from "+old+" comes off in a different colour here.",
      "It took "+steps+" to "+where+". I could have gone on. There’s a bit of me still going.",
      "I wrote "+old+" at the top and "+where+" at the bottom. All that walking took up half an inch."
    ]);
    if(goal!==here)offer("goal",65,[
      "I had "+there+" in mind when I started. It’s still there, a little farther on.",
      "Remind me I’m going to "+there+". I keep stopping to see what sort of place I’m leaving.",
      "I’m as far as "+where+". If you get to "+there+" before I do, save me a seat.",
      "There’s a line in the book from here to "+there+". I can feel my legs arguing with it.",
      "I thought I’d be at "+there+" by now. It looked quite close when I had the page folded."
    ]);
    offer("room",49,[
      "There’s something about "+where+" that makes me lower my voice.",
      "I’ve been trying to remember what I came here for. I can remember very well what I wore.",
      "You could put a bed here if you didn’t mind the door opening against your toes.",
      "I can tell which way I’m facing at "+where+" with my eyes shut. Try it.",
      "How much of "+where+" can you see? I’ll stand aside for a moment.",
      "If I put my ear to the floor here I can hear the pipes a little before I feel them.",
      "I took a long time putting the date on this one. I liked the sound of the pencil.",
      "Somebody ought to keep a list of the rooms you miss while you’re in them.",
      "I was all set to leave "+where+". Then I thought I might as well see how the light went.",
      "I can’t give you a very good account of this bit. I was thinking about dinner."
    ]);
    lastHere.set(here,{i,wet,met,minute});if(met)lastMeeting=i;
    previous={met,season};used.set(best.key,i);subjects.set(best.kind,i);openings.set(best.start,i);
    history.push(best.line);
  }
  return i=>{
    if(!Number.isInteger(i)||i<0||i>=5844||get(i,0)<0)return "";
    while(history.length<=i)write(history.length);
    return history[i];
  };
}
