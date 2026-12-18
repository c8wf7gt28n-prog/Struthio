/* The writing on the narrow roll. A letter belongs to the journey that
   carried it. The question freezes on departure, the reply at the needle.
   Never look ahead for a delivery or consult the present player's clock. */
const tinPages=(()=>{
  // Eight writes first. Three consecutive exchanges per district can be
  // interleaved in any order. The third line is Kas's private notebook.
  const rounds=[
    [ // Chalk Quay
      ["The fare","If there are two of me at the crossing again, which one will you take home?","The one who’s cold. I’ll come back with a coat for the other.","I put a hole on either side of the fold. They touch when I shut the letter."],
      ["One coat","Suppose we’re both cold?","Then we’ll all go in backwards with our arms round one another. I’ll do the buttons with my teeth.","I had to stand up and try it. I can just get my teeth to the top button."],
      ["A third sleeve","I’ve let a little cloth into the back. Can you see where?","Yes. In the chalk dust there’s a little wedge of clean black where our shoulders ought to meet.","I ran the needle down the back of my coat. For a moment I thought I’d got hold of somebody else’s sleeve."]
    ],
    [ // Steam Court
      ["Best linen","There’s a name sewn inside your collar. Shall I unpick it before the wash?","Leave the K. It scratches the back of my neck and sometimes that’s how I know in the morning.","I felt for the little leg sticking out of my K before I answered her."],
      ["Washday","The little leg’s come off the K. Will a bit of my blue do?","A long piece, please. I want a little of it hanging out where I can see it.","I threaded the needle out of habit. Had to pull it all out again to write."],
      ["A good length","I’ve enough blue left to do my name. Letters or figures?","Letters. Numbers come out in the wash here. There are thirty empty beds with a little white square apiece.","I worked her name in the margin. I can keep a nice straight line if I go slowly."]
    ],
    [ // Silt Exchange
      ["The plot","They’ve given me a garden the size of a double bed. What shall I put in first?","The two dents for our heads. I’d like to lie there and see how much sun we get.","I measured the width of a pillow in little holes. It came to considerably more than I’d expected."],
      ["The sunny side","Which side do you sleep on out of doors?","Whichever side the sun comes up on. I can put a warm foot in your bed before you wake.","I put the sun down twice. Eight can try it both ways round."],
      ["Early potatoes","I’ve put potatoes in your side. Can you manage with half of mine?","Easily. I used to manage with the little strip against the wall that nobody likes.","I put a curl in the edge of the paper for my side of the bed."]
    ],
    [ // Whisper Vault
      ["The second voice","When you said Kasandra back to me, did you feel my throat move?","Yes. I thought it was something I’d swallowed. I was trying to work it down with tea.","I said my name into the back of my hand. The needle moved in time with my jaw."],
      ["One at a time","Could we try it again, one of us with her mouth shut?","I’ve just tried. Whoever it was at the far end had a mouthful of pins.","I took the needle out from between my teeth. There was quite a good case against me."],
      ["A little cough","How will I know when it’s my turn to speak?","I’ll cough. You say the first thing you see. I hope to goodness it’s me.","I went to clear my throat and waited. You get a lot of room to think in a letter."]
    ],
    [ // Salt Orchard
      ["On her list","My aunt wants to know what you had for dinner. Shall I put you down as family?","Please. Tell her I ate the skin as well. I’ve always wanted someone to ask me that.","I tried out the shape of the word aunt. It takes scarcely any paper."],
      ["A parcel","She’s sent two little parcels of salt. Why’s yours tied up in my old hair ribbon?","She thinks I’ve got your hair as well. I hope you can spare it. Mine’s an awful trouble.","I pulled one of my own hairs out of the roll. It seemed best to send it along for comparison."],
      ["Sunday","She wants both of us on Sunday. Do we tell her?","Let her set three places. If there’s only one of us when we get there we’ll take the other dinner home.","I pricked a little lid over the spare plate so it would keep warm."]
    ],
    [ // Carbon Stacks
      ["The blue copy","I’ve found the order for you. There’s a space for faults. What shall I put?","Won’t keep still. Sometimes goes a whole day without doing anything she was sent for.","I had a good deal of fun filling in the faults. There’s room on the back for more."],
      ["Returns","Stores say they’ll take you back if I’ve kept the paper. Have I?","The bed was short on one side. You folded it up and put it under the leg.","I left a good thick end to my reply. It might be useful if the bed starts rocking."],
      ["A receipt","You’ll be glad to hear I’ve scrubbed the floor. What do I do with this bit of wet blue pulp?","Make a little ball of it. Push it in the keyhole when you want to be alone.","I wet my thumb and rubbed a corner off the paper. It goes quite hard if you roll it long enough."]
    ],
    [ // Mirror Ward
      ["Behind the silver","Did the woman in the little bed move when you took your hand away?","Her knees went up under the wool. I sat there with my hand in my pocket till she settled.","I worked with the paper on my knee. The little rise and fall in the line is my breathing."],
      ["Visiting hours","Do you think she knows when you’re looking?","I don’t know. I know when somebody’s looking at me. I keep catching myself arranging my face.","I’d been smiling the whole time I was putting the holes in. My mouth ached when I let it go."],
      ["The favour","Shall we stick a little piece of paper over her glass?","Give it to her with the paste. She might like a look at us now and then.","I made a little flap in the paper. If Eight holds it right up to her eye I can shut it from this side."]
    ],
    [ // Terminal Nine
      ["The passenger","Ada can get the word OUTSIDE to stay on the ticket if she leaves your name off. Shall I buy it?","Buy it. Put it in the empty seat and watch what gets off.","I caught the point in my cuff. I had to sit like that a minute before I could pull it free."],
      ["At the barrier","The seat came back with a warm patch in it. Do we try a coat next?","Mine. There’s a loose halfpenny in the lining. Feel for it when it comes back.","I made the holes for my coat quite far apart. I’d like to be able to get my arms out."],
      ["The lining","I’ve got your halfpenny. The coat’s gone. Are you still coming?","I want to. Some days I’d go in my shirtsleeves. Today I want somebody to be here when you get back.","I put a stop after today. Then I spent a long time trying to move it along a little."]
    ],
    [ // Brass Market
      ["Left hand","I’ve got the brass hand holding one end of the blanket. What do I do with my free hand?","Put it out. I’ll come and put mine in it when I’m through here.","I laid my hand on the paper and went round the edge. I had to leave most of the thumb out."],
      ["The little finger","Why’s your little finger short by just as much as the brass one?","I used it for a pattern when I drew my hand for you. I wanted the fingers to come out nice.","I got right to the edge again. It’s an awkward length for a hand, this paper."],
      ["A little oil","The brass hand held on to me this morning. Shall I oil it?","Leave it till tonight. It’s a long shift at that end of the blanket.","I had to prise my own fingers off the needle. I’d quite forgotten I could let go."]
    ],
    [ // Porcelain Kilns
      ["The gap","Bert’s made us a very handsome tooth. Who gets to wear it first?","You. I can whistle through the gap and I’m nearly at the end of a tune.","I whistled a little of it into the mouse. It has an excellent chest for the low notes."],
      ["Fitting day","It fits. Do you want to know what happened when I bit down?","I know. I’ve got the mark on the side of my tongue. Try a bit of something sweet.","I held the needle up to the tooth mark. I could fit the eye in sideways."],
      ["Two sugars","Did you get the sugar?","Only the crunch. Next time let it sit a minute before you swallow.","I’ve got a taste in my mouth now. I’d like another go at that experiment without knowing what she’s eating."]
    ],
    [ // Weir Gardens
      ["By the roots","If I floated a bit of myself down to the gardens, would it grow?","Try a curl. If it takes we can sit in the shade of you next summer.","I drew her with branches. She looks rather grand with a bird over one ear."],
      ["One green shoot","I’ve got a leaf. Where do you think the roots come out?","Under my pillow if last night was anything to go by. I woke with a mouthful of earth.","I held a piece of paper up to my lips. There was a lovely little print of the inside of my mouth."],
      ["A cutting","Flo wants a piece to take home. Where shall she cut?","Take the bit that keeps waking up an hour before the bell. She can have all of it.","I got the point through on the very first go. There are parts of me I’d be glad to lose."]
    ],
    [ // Paper Mills
      ["The clean sheet","Do you ever find the whole of tomorrow written on the back of a clean sheet?","I found myself coming up the steps with a basin. I stayed at the bottom till the water went cold.","I wrote this with my eyes shut. I wanted to get there before the paper did."],
      ["The bottom step","What happened to the woman on the stairs?","She put the basin down and sat beside it. You could see the seat of her skirt getting wet.","I pricked the outline of a step. I’d like to leave her somewhere dry to sit."],
      ["The next sheet","She’s been sitting there a long time. Can you write her a way off the paper?","I’ve left the bottom edge loose. If she gets down and knocks, give her something of mine to wear.","I tore the little strip free with my teeth. I’m glad I didn’t put my name on it."]
    ],
    [ // Orchard of Keys
      ["The bell on the door","If I use the key you won’t hear me come in. Would you like that?","Try knocking first. I like the bit between the noise and my hand getting to the catch.","I missed the paper with the first tap. I tried it twice more on the tin lid."],
      ["In the interval","What do you do in that bit?","Sometimes I imagine it’s a stranger. I get to think up a whole new answer to who I am.","I had to turn the paper over. There’s a surprising amount to say on the subject of a stranger."],
      ["A caller","Who are you today, then?","I’m the woman who lives here. I’ve been trying that one out for some time.","I put my name in very small letters underneath. It spoils the effect a bit, I think."]
    ],
    [ // Glassworks
      ["The small room","I’ve found the seam between our rooms in the glass. Shall I ask Kit to open it?","Give me time to sweep first. I don’t know how much of what’s under my bed is holding yours up.","I blew the little bits of paper off my knee. There ought to be something for her to sweep up at the other end."],
      ["A draught","I’ve got a cold draught coming up through the boards. What have you moved?","My foot. I’ve put it back. If you’ll lend me a stocking I can keep it there a bit longer.","I made the holes in the shape of my heel. A little diagram saves a lot of explaining."],
      ["Through the seam","Can you see the end of a stocking yet?","There’s a little red toe just coming through. I’m going to take hold. Give it a pull when you’re ready.","I put a hole where the darn ought to be. I like to think of her finger coming through it."]
    ],
    [ // Bell Foundry
      ["The spare minute","I’ve a minute of my own before the bell. What would you do with it?","I’d spend the whole of it getting my feet into a comfortable position and ask for another.","I took my time about the last hole. I wanted her to have a good long look at that minute."],
      ["Overtime","They’ve allowed us another minute. What shall I write on the time sheet?","Two women in attendance upon a pair of feet. Very difficult case.","I signed for both of us. Eight’s name is particularly easy with a pin."],
      ["No witnesses","They want to know who was keeping watch while our hands were full. Any idea?","Something on the dry side of the glass. I think it has to put me down to do its washing.","I turned my head very slowly. I was almost quick enough to catch you at it."]
    ],
    [ // Copper Roofs
      ["Jo’s pencil line","Would you step over the line if you knew you could keep going afterwards?","I’d want to know if I could turn round and see you. I’d want to try that first.","I ran the pin along the line. There’s a slight tremble where I tried to get across."],
      ["A good view","Suppose you could see me but I couldn’t see you?","I’d be on the other side of the glass then. I’d be the one doing it.","There was a little face looking back at me out of the tin. I put my hand over it."],
      ["An opening","If you ever got that far, what would you do with the glass?","Breathe on it. Write my name backwards. I’ve had such a long time to learn how.","I put the last letter in first and worked my way back to the K."]
    ]
  ];
  // Once the district has its own history, the two start sending small
  // practical questions. A second strip carries news from the actual stop.
  // Each new beat here follows the first three letters in that district.
  // The question can refer to an earlier reply because those three rolls
  // have already come home, even when years separate their journeys.
  const laterStill=[
    ["Two heads","I tried our coat on a hook. Have you ever seen the shadow it makes?","It gives us one head. I hope you’ll take the early shift. I’m very poor at thinking before tea.","I put our heads side by side at the bottom of the letter. She can cut one out if she likes."],
    ["The wash list","I’ve done my name in blue. Should I put it on the sheets as well?","On one corner only. I want to be able to turn your name over when I tuck you in.","A bit of old thread came out of the fold. It was still holding the shape of an E."],
    ["Harvest","We’ve room for one more row if we sleep on our sides. Shall I put in some peas?","Try beans. We can lie very close together and tell each other what’s coming up behind our backs.","I put a straight line of holes across the top. I remembered to leave room at either end for feet."],
    ["In confidence","Why did you take your hand away from your mouth just before you said my name?","I wanted you to feel the little bit of air go by. It’s all I’ve got that gets through on its own.","I blew across the holes. You can get a little whistle out of a row of them if you try."],
    ["The good china","My aunt wants to know which of us broke the third plate. Shall I own up?","Tell her I did it getting up to make room. Tell her it’s the first thing I’ve ever broken at a relative’s house.","I made quite a wide crack with my pin. It’s a pleasure to have something to own up to."],
    ["Behind a closed door","There’s a little eye in the blue plug. What shall I stick over it?","A drawing of an eye, looking in the other direction. See how long it stays.","I thought of you. I wonder what I’d do with a decent look at your face."],
    ["Her own way","She’s got the paper and the paste. What do you think she did with them?","A little blind, I hope. With a cord just long enough to reach from bed.","I threaded a hair through two holes for the cord. It’s scarcely thick enough to see."],
    ["A lost passenger","They’ve found the coat. There’s somebody in it, asleep. Do I wake her up?","Only if we’ve got somewhere for her to go. Is there still a bench on the platform?","I put a long pause after the first sentence. I wish we had a spare bed."],
    ["A penny a day","Tess has sent a bill for the hand. Do we have to pay for the days we hold on to each other?","Those go on the other side of the ledger. I think we might be quite well off.","I made a line down the middle of the paper and put a good deal of work on our side."],
    ["A blind taste","Eyes shut. What are you getting now?","A very clean taste. A bit of a sting at the end. Eight, are you brushing our tooth?","I ran my tongue slowly along the inside of my cheek. I’d like to keep the taste a bit longer."],
    ["In season","Flo’s got up early three days running. What shall I give her for taking that off our hands?","A little of what we see when we sleep late. She can have the field with the horse in it.","I’ve given the horse a long rein. It ought to be able to get to the gate."],
    ["The hem","She came in at tea. How much do I let your skirt down for her?","All the way. There was so little room on that page for her to grow.","I stood the paper on its end to get an idea of her height. I’m amazed she managed to get both knees in."],
    ["The householder","I liked your answer so much I’ve put it on the door. Shall I put my name underneath?","Put it alongside. You’ll need to move the bell across a bit.","I left quite a distance between the names. I can’t remember how big the bell is."],
    ["The pull","Did you feel me give the stocking a tug?","Yes. I had to take a little step in the middle of doing something else. You must try it when I’m dancing.","I tried to put in the steps for a dance I know. There’s a bit where we both have to let go."],
    ["On the rota","Do you think the one behind the glass would take a turn at the bell?","Possibly. Let them have the last minute. I’d like to know what makes them put their hand out to stop it.","I tried to remember the first time you touched the glass. There’s such a lot of you missing before that."],
    ["At the far edge","What if the glass stayed clear when you breathed on it?","I’d rub my sleeve across it and try again. You’d see the sleeve go by, wouldn’t you?","I drew a patch on the elbow. She’ll know it’s me if she sees that."]
  ];
  const outgoing=[
    ["A sailor","Eight thinks the tail would make a fine little anchor. We disagree on whether a mouse can swim."],
    ["In the wash","I can imagine her putting a dry bit of cloth over the roll. There’s a good deal of steam that way."],
    ["Bottom drawers","I know what I’d put in if I were sending a mouse towards the silt. A pair of little shovels."],
    ["Mind the horn","I hope she’s muffled the wheels. Even a little sound can come out of the vault big enough to frighten you."],
    ["White feet","The salt comes off on everything. I’d like a set of little white prints to follow back."],
    ["A second copy","I wonder if she kept the blue copy of this one. It would be nice to have something to check against."],
    ["The other mouse","One mouse setting out. I wonder how many there’ll be when it gets to the silver."],
    ["A single fare","I’d like to see them try to take a fare off a mouse. I’d pay good money for that."],
    ["Brass and tin","I hope nobody tries to weigh it. It’s very sensitive about the size of its middle."],
    ["Best behaviour","Eight once made me promise to keep the mouse clear of anything that can break. I agreed about the china."],
    ["An introduction","I keep imagining the faces on the other mice when they see it coming through the garden."],
    ["On the roll","A little piece of paper going back in the direction it came from. I wonder if it remembers being wet."],
    ["Among the keys","If the key ever comes out of its back that’s the very last place I’d want to have to look for it."],
    ["Into the light","I like the idea of a little bit of tin going in amongst all that glass."],
    ["A small bell","If you tap the lid with the end of a nail it makes a little note the size of a pea."],
    ["High places","I asked Eight if she’d put anything in to stop it slipping. She showed me the bottoms of its feet."]
  ];
  const late=[
    ["Mark on the wall","How big am I in the place where you are?","About the length of my little finger, if I hold this up to the light.","I put my little finger on the roll. I could cover up both of us."],
    ["A lodging","Where does the mouse sleep when it stays the night?","Under the round part of its tail. There’s room for a small friend if they get on.","I tried drawing two curled up together. One of them would have to go in backwards."],
    ["First thing","What would you like me to say to you when I come in?","You left the kettle on. I’d like to have been gone just long enough for that.","There’s a brown mark on this strip. I put it where the bottom of a kettle would go."],
    ["After dark","Have you left a light on somewhere? I keep seeing a little shine under the door.","It might be the end of this needle. Did it go out when I closed my fist?","I opened and shut my fist a few times for good measure."],
    ["On account","Would you mind terribly if I borrowed your name for a day?","Wear the short one. I’m saving the other for an occasion.","I left the name off the bottom of this one. She might want to have a go at it herself."],
    ["The spare place","Do we need a chair for the one who watches?","I expect there is one on the other side. I’d like to hear it scrape when they get up.","I ran the needle lightly along the grain of the paper. You’d have to be very close to hear me."],
    ["Lost property","Have you missed a handkerchief with nothing on it?","I’ve lost dozens of those. Hold it to your face and see if your nose fits.","I tried mine on a corner of the roll. I can get a surprisingly good likeness from the side."],
    ["The winding key","Could it run all the way out of here if I wound it tight enough?","I’d be afraid it would get out and go on trying to find my feet.","I put a mark where the mouse ought to turn back. I wonder whether anyone ever did that for me."],
    ["Going on","What do you do with the hours I don’t see you?","I spend some of them getting up the courage to tell you about the others.","There was room for a much longer reply than the one I sent."],
    ["A bone to pick","Somebody’s been eating my pencil. Any thoughts?","You keep it behind your ear. Have a look at the teeth marks before you go round accusing people.","I took the pencil out of my mouth to write a very firm answer."],
    ["Next of kin","What shall I say if they ask how I know you?","Say you’ve seen me first thing in the morning and you came back the next day.","I’ve put a mark beside that bit about coming back."],
    ["The sound of it","Would I recognise you in the dark?","I’ve got a knock in my left boot. You’ll hear me if I go up and down a bit.","I kept time with my heel. I had to do the last few holes standing up."],
    ["Small print","Can you make out what it used to say on the tin?","I’ve got the words KEEP IN A DRY PLACE. I think the mouse has had a very difficult life.","I wanted to know how much of the writing went round underneath. The mouse has a ticklish belly."],
    ["The good scissors","Do you remember offering to cut my hair?","I’ve got a much steadier hand these days. Hold the paper up and see for yourself.","I did rather well until the last inch. We could always turn it up at the ends."],
    ["A decent wage","What do you suppose we ought to pay a mouse?","A day off. We could take it somewhere it’s always going past.","I drew a pair of pockets. We could carry it between us."],
    ["Lent light","What colour is the light where you are?","I held it in my mouth till I could think of the word. It came out the colour of tea.","I put my tongue to the paper. I hope it’s dry by the time Eight gets it."],
    ["A way in","If the person at the glass got in, where would you put them?","On the stool with the short leg. Let them do a little of the balancing.","I gave the stool a good long shadow. Somebody with legs like that ought to be able to reach the floor."],
    ["The keyhole","If a hole lets the light through, what does a whole page let through?","A woman in very small instalments. Have you got my ear yet?","I put the last bit of the curl in with the eye of the needle."],
    ["One for the house","Who puts the house to bed when we’ve both gone to sleep?","I expect it’s grateful for a chance to put its feet up and do as it pleases.","I let it choose the last word. It took a while."],
    ["A little space","Would you like a longer piece of paper?","Yes. I want to be able to stop in the middle of a sentence and leave you there for a while.","I left enough room between two holes for Eight to put a thumb."],
    ["The last thing","What would you take if they gave us a minute to pack?","The bit of wood with our heights on it. I want to know if we grow on the way.","I stood up very straight for the mark. I’m willing to start small."],
    ["A useful accident","Shall I mend the hole in your pocket?","Leave it. It’s how I get to the pocket of the coat underneath.","I found a very old crumb in there. It has survived a good many washings."],
    ["On the turn","I thought I heard you at the door. Did you change your mind?","I do sometimes. I like standing there while you still think you’ve got the room to yourself.","I put my hand over that last bit for a while. I wonder who else has done that."],
    ["Night work","Do you think there’s somebody on duty inside the lamp?","There’s a little black figure in there with its sleeves rolled up. I think it’s me.","When I held the roll over the light I could see the grain of my own skin."]
  ];
  const traveller={
    wind:[
      ["The first turn","Eight’s made a mouse out of the tea tin. She’s rolled up a question very tight and put it where the tea went."],
      ["A little tension","I wonder if Eight still counts the turns out loud. She loses her place whenever I join in."],
      ["Posting time","I can almost hear her tapping the roll against the table to get the edges straight."],
      ["A head start","Eight gets the whole of the outward journey to think of a better question."],
      ["A fresh roll","I like to think of the little white edge of paper going round and round under her thumb."],
      ["Spring cleaning","There’ll be a nice clean patch on the table where she’s wound it up again."]
    ],
    inSight:[
      ["Foot to foot","Our feet came to a stop together. I can see the very end of her question sticking out."],
      ["The carrier","There’s a tiny weight against the side of my boot. I’m trying to guess what she’s put in it."],
      ["Underfoot","The end of its tail is resting across my instep. I shall have to lift it to take a step."],
      ["Little ears","I put my finger between its ears. They’re quite warm from the spring."]
    ],
    arrive:[
      ["By the skirting","There’s a little click when it gets where it’s going. I always want to say come in."],
      ["At anchor","I think of it putting its four little feet down and waiting for a pair to turn up."],
      ["The last turn","I know that short hard sound. It’s the last tooth catching."],
      ["A quiet spot","It’s gone very quiet. Somewhere in the house there’s a question with my name on it."]
    ],
    crossing:[
      ["Other way","I lifted my foot to let it pass. There was a small warm smell of tea."],
      ["Right of way","We both went to the same side of the passage. I gave way. I’m quicker at changing my mind."],
      ["One door","We took the same door in opposite directions. I saw my eye go by on its polished back."],
      ["Nearly","It went through between my feet. I felt the tip of the tail catch on a lace."]
    ],
    out:[
      ["Four feet","I’ve taken to listening with the sole of my foot. I can feel a little unevenness in the beat."],
      ["Still coming","A question gets a little shorter every time it has to go round a sharp corner."],
      ["The chase","I’ve been trying to walk at the speed of a mouse. It takes a great deal of concentration."],
      ["An ear to the pipe","Tin on stone. I keep thinking somebody’s tapping the ash out of a pipe."],
      ["A little errand","I wonder if it’s long enough since she wrote it for her to have changed her mind."],
      ["Bounds","I bet it’s seen the undersides of doors I’ve only ever seen shut."],
      ["Down low","All the rough edges of this place are down at mouse height."],
      ["Turnings","I’m getting better at telling the little sound of wheels apart from the sound of water."],
      ["The paper inside","By now the curl in her writing must go all the way round."],
      ["A smell of leaves","I hope it never loses the smell of tea. There’s only so much comfort you can get out of warm tin."]
    ],
    wait:[
      ["Unopened","There’s a question waiting for me. For a little longer it can be absolutely anything."],
      ["On the way","I’m practising an answer. If she’s asked me something else I’ll have to start again."],
      ["In its own time","One good thing about a tin mouse. There’s no need to leave it anything to eat."],
      ["One more minute","I’m glad she can’t see how long I spend getting ready to read a letter."],
      ["Little clock","It must feel like a very long wait if you count it in ticks."],
      ["Quiet feet","I’ve got so used to the sound I can hear where it’s gone quiet."],
      ["The needle case","I keep checking the little fold of felt to make sure the needle’s still there."],
      ["No hurry","I like the idea of something staying exactly where I can find it."],
      ["On hold","There’s a woman at one end of the letter with a good deal more patience than I have."],
      ["The space between","Sometimes the house feels just the right size to keep two people apart."]
    ],
    back:[
      ["Too late","I’d like to put in another word. I’m sending it after the mouse on foot."],
      ["Small change","I hope she turns it the right way up. There’s only a hole or two between yes and no."],
      ["Headed home","I can put my hand flat on the floor and imagine the little weight coming off it."],
      ["In the post","I wonder how much of me she can tell from the pressure of a pin."],
      ["The wrong end","One day I’ll hide in there and give her a fright when she goes to shake the paper out."],
      ["Out of my hands","I keep thinking of extra things I ought to have put down in the margin."],
      ["Inside out","When she sees the little burrs round the holes she’ll know which way I was facing."],
      ["Waiting for a reader","I hope she’s got a good light. Some of those holes were very small."],
      ["One at a time","I wonder which bit of me will get to her first when she pulls the roll out."],
      ["A passenger","A little air from the room where I wrote it is going all the way home."]
    ],
    wet:[
      ["High water","I keep picturing a dry little roll in the middle of all that wet."],
      ["Tin boat","I wonder how much water it takes to float a mouse. I wish I’d thought to ask Eight."],
      ["A little rust","I’ve a piece of oily cloth in my pocket. I’ll do the hinges next time."],
      ["Under the lid","The lid fits so well you can hardly find the join with a fingernail. I hope that’s enough."],
      ["The long way","When the water’s high I find myself looking at the rails and trying to think like a mouse."],
      ["Half on land","I’ve been thinking about making it a little pair of paddles."]
    ],
    home:[
      ["At her end","She’ll be unrolling it against the curl. I do the same thing at this end."],
      ["Open now","I wonder where she puts her thumb to keep the paper flat while she reads."],
      ["The shape of it","If she holds the paper against her face she’ll have a little of my writing on her cheek."],
      ["In safe hands","I’ve been counting how long it would take to read my answer twice."],
      ["At last","There’s a piece of me in her hand now. I can get on with the rest of my day."],
      ["Back at the table","I hope she takes her time. It’s a long way to go to be read in a minute."]
    ],
    star:[
      ["The first star","I’d thought a hole was where you took a piece away. Eight put a light behind mine."],
      ["One more","I like to think of her turning the paper till she finds a dark bit to put me in."],
      ["Our ceiling","I’ve begun to think of that ceiling as a place I might go."],
      ["A little further","We’re making a map of a country nobody’s had a chance to get lost in yet."],
      ["The night shift","All that little journey, to put a bit of daylight in the dark."],
      ["No ladder","It’s a lovely way of getting something up to the ceiling."],
      ["The next light","I wonder what the people upstairs think when the floor gets warm under their feet."],
      ["Halfway up","There’s a whole half of a sky in our room now. I’d like to know who gets the other half."],
      ["By lamplight","I’m getting used to the idea that the night can have things in it."],
      ["A point of light","I remember how my finger went cold when the needle came out the other side."],
      ["A new neighbour","I’m trying to remember which stars would be near enough to call on each other."],
      ["An upstairs room","I want to know if it’s possible to have a draught up there. I’d like to see one of them wink."],
      ["The dark between","We’ll have to keep a little of the dark. I’d hate to have to sleep with the lamp in my eyes."],
      ["Two to go","I’ve saved an especially fine needle for the last two."],
      ["One place left","There’s one place left. I feel rather shy of filling it."],
      ["A sky indoors","There’s a whole sky above the bed. All that time I spent trying to get out, and the first thing I wanted was to lie down here and look up."]
    ]
  };
  const still=[
    ["The day off","It’s a great luxury having a question in my head and knowing I can leave it there all day."],
    ["After the noise","I’d forgotten how many small sounds of my own the mouse has been covering up."],
    ["No address","This is the bit of the day I can go anywhere I fancy. I’m having some difficulty choosing."],
    ["Off the clock","I hope Eight’s left the lid open. A mouse ought to get a bit of air on its day off."],
    ["Just the house","There’s a tick in the wall. I can hear it properly now the little feet have stopped."],
    ["A spare needle","I can put the pin back to work on my hem for a bit."],
    ["Unwound","I’ll tell her when I see her. It’ll be a change to hear what I sound like."],
    ["Between letters","I’ve been composing a very long letter to keep for myself."],
    ["Away from the lamp","I shut my eyes hard. A few of the stars are still there."],
    ["A free hand","I’ve got a little dent in my finger where the needle goes. I’d like to see how long it takes to come out."],
    ["Still life","I like to think of the mouse sitting on the table with the cups. All three of them smelling of tea."],
    ["A whole night","I used to lie awake counting the rivets above the bed. I think I’ll count the dark bits between the stars."],
    ["Room to spare","One day I’ll ask her if any of those questions were things she wanted me to ask her."],
    ["If I close my eyes","I can arrange the stars in any order I like inside my head."],
    ["Too quiet","The noise I took for little feet was the loose end of my own bootlace."],
    ["The long rest","I wonder if the little spring knows what to do with itself when it’s all let out."],
    ["No post","I nearly said something aloud then. I’ve got used to having someone handy to say it to."],
    ["Little wheels","I like the thought of all those teeth fitting together and nothing moving."],
    ["A thought","I wonder if the mouse is as pleased to have the weight off its feet as I am."],
    ["Twenty questions","I thought I’d get a head start and write a few answers. All I can think of is perhaps."],
    ["A quiet ear","The house makes a noise of its own when you give it the chance."],
    ["A clean patch","I think Eight’s the only woman I know who’d think to give a clockwork thing a holiday."],
    ["Off duty","Even the sky gets to go out every now and then."],
    ["A little silence","I’ll be quite glad to hear that little rattle again."]
  ];
  function read(i,engine,letter){
    const none=letter?{question:"",answer:""}:["",""];
    if(!engine||!Number.isInteger(i)||i<0)return none;
    const at=(j,k)=>engine.episode(j,k),get=k=>at(i,k);
    if(get(74)<0)return none;
    const start=get(85),d=get(81),reply=get(86),phase=get(76),f=get(78);
    if(start<0||start>i||!rounds[d])return none;
    const prior=at(start,91);
    if(prior<0)return none;
    const strip=rounds[d][prior]||(prior===3?laterStill[d]:late[(d*7+prior-4)%late.length]);
    const answered=reply>=start&&reply<=i;
    if(letter){
      const question=strip[1];
      if(!answered)return {question,answer:""};
      let answer=strip[2];
      if(prior>=4){
        const news=at(reply,101)>=6?" Sorry I took so long.":at(reply,83)>=2?" Mind the wet corner.":at(reply,50)<25?" I’m half asleep.":at(reply,28)?" It’s dark here.":"";
        if(answer.length+news.length<=156)answer+=news;
      }
      return {question,answer};
    }
    const trip=get(82),age=i-start,turn=get(101);
    function pick(a){return a[(age+trip*7+3*d)%a.length]}
    if(f&8||get(4)===10){
      let line=strip[3];
      if(prior>=4){
        if(get(50)<22)line+=" I’m ready for bed.";
        else if(get(83)>=2)line+=" I wrote it on my knee to keep it dry.";
        else if(turn>=7)line+=" I made the mouse wait a long time for that.";
      }
      return [strip[0],line];
    }
    if(f&32){
      let stars=0;for(let mask=get(79)&65535;mask;mask&=mask-1)stars++;
      return traveller.star[stars-1];
    }
    if(f&16)return pick(traveller.home);
    if(f&128)return ["Return to sender","I like to think of her opening it and finding her own voice inside."];
    if(phase===3){
      // A full turn of the spring leaves exactly a day of unhurried pages.
      const [heading,base]=still[((trip%2?5:7)*age+trip*11)%still.length];
      const first=get(103);
      if(first>=0&&first<i&&age%24===11){
        const page=rounds[d][0][0];
        return ["Another look","I opened the book at “"+page+"”. I can hear her voice just as clearly as I could on the day I wrote it."];
      }
      if(age%24===18&&get(4)===0)return ["A long sleep","I left the whole business of waking up to the house. It was very decent about it."];
      return [heading,base];
    }
    if(phase===4)return ["Called back","I know the sound of that quick turn. Eight’s going to get her question back."];
    if(f&512)return pick(traveller.crossing);
    if(f&1){
      if(trip===1)return traveller.wind[0];
      if(prior===0)return outgoing[d];
      if(prior===1&&get(103)>=0){
        const page=rounds[d][0][0];
        return ["A second question","I’ve been turning back to “"+page+"” to see just what I told her the first time."];
      }
      if(get(94)&&trip%3===0)return ["The short spring","Eight says it’s counting doors now. I wish I could be as sure as she is about the short way home."];
      return traveller.wind[1+((trip-1)%5)];
    }
    if(f&1024)return pick(traveller.inSight);
    if(f&4)return pick(traveller.arrive);
    if(phase===1){
      if(get(4)===0)return ["A little longer","It can wait till I’ve had my sleep. My handwriting’s bad enough when I’m wide awake."];
      if(get(6)===10&&get(25)===2)return ["Very close","I should be able to hear the last wheel going round if I put my ear to the next door."];
      if(turn===6)return ["Six hours","I could have walked a long way in the time it’s spent with its little nose touching the same piece of stone."];
      if(turn>6&&turn%6===0)return ["Running late","If it’s been thinking up questions of its own all this time I shall need a much longer piece of paper."];
      return pick(traveller.wait);
    }
    if(f&256){
      if(get(90)<20)return ["A poor forecast","I’d have laid good money on that bit staying dry. I hope the lid’s on tight."];
      return pick(traveller.wet);
    }
    return pick(phase===2?traveller.back:traveller.out);
  }
  return read;
})();
function mouseLetter(i,engine=api){return tinPages(i,engine,true)}
function mouseTitle(i,engine=api){return tinPages(i,engine,false)[0]}
function mouseLine(i,engine=api){return tinPages(i,engine,false)[1]}
