/* Kas's notebook. The only inputs are the episode and older entries on
   the same tape. A page keeps its wording on reload, even if she has gone
   further since. Page order, real time and future events are irrelevant. */
const lifeLeaves=(()=>{
  // Each pair is a heading and one passage. Subgroups distinguish actual
  // outcomes, including the occasions on which nobody came for tea.
  const sleep=[
    ["Names in the lining","I slept with my face against my coat. There’s a name in the lining that comes off on my cheek."],
    ["Boots on","I let my eyes go first. My feet were still walking when I woke."],
    ["The other half","I’ve discovered a way to get the whole coat over me. It involves being quite a small person."],
    ["A little longer","I gave myself until the iron stopped ticking, then I found another piece of iron."],
    ["A room of my own","I dreamt I had a room upstairs. All I kept in it was a comb."],
    ["River bed","I lay on my good ear and let the blood go by in the other one."],
    ["Turned in","It took a while to get all the sharp bits of me facing the right way."],
    ["Five more minutes","I tried to stay awake long enough to enjoy going to sleep."],
    ["Under my head","I put my arm under my head. Waking up with an extra hand beside me gave me a fright."],
    ["The bargain","I promised my knees a little lie down if they’d stop singing, and kept my end of it."],
    ["A longer coat","I dreamt I unpicked the hem of my coat and let it down over the whole building."],
    ["One warm patch","I tucked my nose into the crook of my elbow. It smells of pennies in there."],
    ["Rent","I paid for my bed with a dent in the side of my face."],
    ["At the seam","I slept on a seam in the floor and woke with a very straight parting."],
    ["A loose tooth","I had that dream where you go to pull a tooth and a whole row of houses comes up with it."],
    ["No appointment","I had nowhere I had to be when I woke. I tried saying it aloud."],
    ["A small ocean","I shut my eyes. Every noise in the place found its way into a dream about the sea."],
    ["The right way up","I opened one eye, decided I much preferred the room sideways and shut it again."],
    ["Coming round","It took me a little while to get my name back. I tried a few others on."],
    ["Second hand","I slept on my wrist. For a while there was a little clock running in my jaw."]
  ];
  const mend=[
    ["Left-handed","I got the wool round the joint with my left hand. I’m getting to be two useful women."],
    ["The snug turn","I stopped turning the spanner just where my father would have said another quarter. I wonder whose father he was."],
    ["Three times round","I wound the thread round three times and tucked the end in with a thumbnail."],
    ["A sound gone missing","I packed the joint and listened for the drip. It took my ear a while to give it up."],
    ["Proof","I held a page against the repair to see what the water would write."],
    ["On loan","I borrowed a little wool from the inside of my cuff for the joint. One day this place will be wearing my coat."],
    ["Warm iron","I had to warm the jaws of the spanner under my arm before I could make them open."],
    ["Under the collar","I chased a drop round the collar with my finger and tightened up where it came out."],
    ["One for the book","I wrote my initials on the back of the joint. You’ll have to get down on your knees to find them."],
    ["Still life","I checked the new packing with my cheek against the pipe. I could feel each little knock of my heart."],
    ["The thumb test","I put my thumb over the join, counted to twenty and took it away very slowly."],
    ["Loose ends","I left the end of the wool long in case I have to undo the whole business with cold hands."],
    ["A bit of blue","I put a blue strand in the packing so I can tell my own work from the old stuff."],
    ["Tight quarters","I had to take the spanner apart to get it behind the pipe. Then I had to remember how a spanner goes."],
    ["The bill","I made out a bill for the work and put it down the back of the pipe."],
    ["Handwriting","My elbows are getting quite good at holding the pipe steady while I tie the knot."],
    ["One less","I snugged the nut down. For a second I could hear the other leaks much better."],
    ["The right tension","I sang a little through my teeth to keep from bearing down too hard on the spanner."]
  ];
  const explore=[
    ["New country","I stuck my head through first and waited for the rest of me to get brave."],
    ["Room for one","I took a step beyond the edge of my drawing. I’ll need another sheet."],
    ["First guest","I knocked before going in. It would be awful to be caught pretending nobody was in."],
    ["The way it opens","I tried the door both ways before I let go of it."],
    ["On the far side","I put a hand to the wall over here to see whether I could feel the warmth of the hand I’d had on the other side."],
    ["A new smell","I can put a name to nearly every smell in this house. This one will have to go without for a bit."],
    ["Good manners","I said good morning as I stepped through. I have no idea what time they keep in here."],
    ["The first mark","I drew the door on my cuff in case I lost the way back to it."],
    ["How to get home","I came in backwards so I’d recognise the way out."],
    ["Left foot first","I let my foot find out how far down the floor was before I committed myself."],
    ["A new neighbour","I put my ear to the frame, heard a small scrape and discovered my own nose on the latch."],
    ["Through","I had my elbow over my eyes when I came through. I lowered it an inch at a time."],
    ["Pocket compass","I put a little grit in the pocket on the side I came in by."],
    ["The size of a voice","I tried saying my name in here and waited to see how much of it I got back."],
    ["The spare side","I turned my drawing over. It’s very nice to be the first person in a whole white country."],
    ["A thumb’s breadth","I held the opening between my finger and thumb at arm’s length. That’s how much I’ve added to the world."],
    ["To let","I tried to picture my bed in here, the way I always do when I find a new place."],
    ["The next square","I fitted the new room into my book by letting the hinges stick out over the edge."]
  ];
  const notes=[
    [
      ["High water","I drew a line where the stone changes colour. I’ll come back and put a date beside it."],
      ["A narrow river","I followed a trickle with the point of my pencil until the lead went soft."],
      ["Very small print","I wrote down which way the water wanted to go. A drop on the page tried to change my mind."],
      ["The tide table","I laid the paper on the stone and took a print of the tide."],
      ["On the slope","I can draw the tilt of the floor now, just from the way the wet travels."],
      ["A wet signature","I offered the water the corner of the page. It took quite a bit more."]
    ],[
      ["A census","I tried to count the moths. I kept losing my place when they changed their minds."],
      ["Fine dust","I’ve drawn a wing much too large. There’s a good deal to get in."],
      ["The little coat","I sketched the fur round a moth’s neck. I’d like the address of her tailor."],
      ["Taking dictation","I made a pencil dot every time a wing touched the wall."],
      ["A visitor in ink","I left a little rectangle blank on the page till the moth had finished with it."],
      ["Two shadows","I held my finger up beside a moth so I could get the scale right in my book."]
    ],[
      ["What the salt kept","I took a rubbing where the salt has grown over the writing."],
      ["A little winter","I drew the crystals in the margin. They do look like snow if I half shut my eyes."],
      ["Growth rings","I copied the little ridges in the crust, one bad winter after another."],
      ["Down to the iron","I’ve pressed a chip of scale between two pages with a note of which side faced the iron."],
      ["Edge of the sea","I drew the white rim as a coastline. We have some very good harbours."],
      ["A whole street","I drew one crystal close up and found I’d nearly drawn a house."]
    ],[
      ["One beat short","I put a dash in my book for each stroke of the motor. I had to go onto the next line."],
      ["The working part","I let the vibration draw its own picture by holding the pencil very lightly."],
      ["Keeping time","I took the time of the machinery against my pulse. I’ll have to do it again when I’m calmer."],
      ["A familiar cough","I’ve found a way of writing down the noise it makes before it catches."],
      ["For the mechanic","I copied the little shiver of the casing into my book. I hope somebody can read it."],
      ["The score","I filled a page with the sound of the bearings. It looks quite difficult to play."]
    ],[
      ["What I could hear","I began a list of the sounds left over when I held my breath."],
      ["Under my breath","I wrote down the smallest sound I could hear. It was the pencil."],
      ["Quiet enough","I can hear the paper pulling at the thread I used to sew the book together."],
      ["A long rest","I gave the quiet a line to itself. I wanted to give it a whole page."],
      ["Present","For once I could hear myself swallow. I made a mark where I was sitting."],
      ["The shape of quiet","I traced the little hollow my thumb had made in the cover of the book."]
    ],[
      ["Leaf by leaf","I traced a leaf without picking it. The tree and I both had to stand very still."],
      ["Keeping up","I’ve drawn the green in the margin, with room above it for growth."],
      ["Garden book","I took the measure of the new growth with a thread and sewed the thread into the book."],
      ["At the tip","I made a drawing of the very end, where the green folds in on itself."],
      ["Little hands","I put my thumbprint beside my drawing of a leaf. We’re related if you look closely."],
      ["The lean","I drew an arrow to show which way the plant was reaching."]
    ]
  ];
  const tea=[
    [
      ["Her place","I felt Eight’s knee touch mine under the table. We both let it stay."],
      ["A private joke","I made Eight laugh with her mouth full and spent the next ten minutes doing the washing."],
      ["The handles","I put both handles to the left and Eight turned mine round for me without looking."],
      ["Two sugars","I told Eight how I take my tea. She says I tell her every time because I’m so pleased to have a way."],
      ["The measuring spoon","Eight wanted to know how big a spoonful was. I showed her the spoon."],
      ["The visit","I asked Eight whether she could ever hear me moving about. She knew which foot I put down first."],
      ["Whose turn","I poured for Eight and she poured for me. We nearly broke both cups."],
      ["The first sip","I waited for Eight to blow on hers. She was waiting for me."],
      ["The saucer","Eight let me read the bottom of her cup. I told her I could see a very short walk to the sink."],
      ["An hour elsewhere","I asked Eight what she does when she’s by herself. She asked me the same thing and I changed the subject."],
      ["An inside voice","I told Eight something quite ordinary, very softly, so she’d have to come closer."],
      ["My name","Eight used my name to get past me. I stood in the way a little longer."],
      ["The short leg","I put my foot under the table to steady it and found Eight’s foot doing the work."],
      ["Tea leaves","I told Eight I could tell her fortune. She’s coming round for tea."],
      ["My good side","I moved over so Eight could have the warm bit. She moved over too."]
    ],[
      ["Two halves","I let Eight choose her half of the pear and then I wanted hers."],
      ["The best bit","I saved Eight the bit by the stalk. She ate the stalk as well."],
      ["Grit","I could hear the little grains of the pear between Eight’s teeth. We ate in complete silence to get the full effect."],
      ["The core","I cut round the star for Eight. Five little rooms furnished exactly alike."],
      ["Sticky fingers","I split the fruit with Eight and we left the door handle in a dreadful state."],
      ["A piece of string","I got the peel off in one long strip. Eight held the other end while we ate."],
      ["Our share","I divided the pear with a thread and Eight divided the pips with the tip of her tongue."],
      ["The evidence","I asked Eight to describe the taste so I could check it against mine. She said pear."],
      ["A balanced diet","I gave Eight half the pear and took half the blame for the spot on the table."]
    ],[
      ["Waiting room","I warmed the spare cup with both hands while I listened for Eight."],
      ["A late caller","I gave Eight until the tea was cold and then I warmed it up."],
      ["A rehearsal","I practised being surprised to see Eight."],
      ["Here if she wants it","I stood the cup where she’d see it if she came as far as the door."],
      ["The second cup","I kept turning the second cup round by the handle."],
      ["My half of the talk","I worked out what to say to Eight if she came. I hope she starts it properly."],
      ["Just in case","I found a good reason for having two cups out in case she asked."],
      ["A small mistake","I thought I heard Eight on the stairs. I’d been making the noise myself with my heel."],
      ["The right height","I sat where I could see under the door without having to look as if I was watching it."],
      ["Until then","I drew a little clock in the steam on the cup and moved the hands on myself."]
    ]
  ];
  const garden=[
    [
      ["A reservoir","I bedded the pan in a ring of grit to keep the first drop from scaring the second away."],
      ["For the roots","I set the pan out and turned the chipped side to the wall."],
      ["A little pond","I tested the pan for pinholes by wearing it over my face."],
      ["First things first","I put a pan under the drip. Even a tree ought to have its own cup."]
    ],[
      ["Upstream","I worked a cotton wick through the tap and watched the water go uphill."],
      ["A vein","I put a twist in the wick to stop the little threads making for the floor."],
      ["Two mouths","I gave one end of the wick to the water and tucked the other into the soil."],
      ["The first drink","I wet the wick between my lips to give the tree a start."]
    ],[
      ["Night light","I gave the tree a light. I keep imagining its surprise."],
      ["Open late","I turned the light on for the moths. Admission is a little dust from another flower."],
      ["A bit of day","I lit the bulb and held my hand where the leaves would be."],
      ["The little sun","I lit the bulb, then stood looking at the shadow of the pot for longer than was strictly necessary."]
    ],[
      ["The weight of it","I got the pear off with one turn and the whole branch rose a little."],
      ["Picked","I twisted the pear free and stood there smelling the place where the stalk came out."],
      ["An armful","I took the pear in both hands as if I’d been expecting something much bigger."],
      ["A bruise","I took the ripe pear and put it in the pocket furthest from the spanner."],
      ["The colour of butter","I picked the pear at the first hint of softness by the stem."],
      ["A funny shape","I brought the pear down to eye level. All those weeks of work and I’ve made a bottom."],
      ["The clean side","I polished one side of the pear on my coat so I could admire the difference."],
      ["A little give","When I put my hand under the pear the tree let go."]
    ],[
      ["A haircut","I took the spent tips off and tried to imagine where the next pear would hang."],
      ["A slanting cut","I trimmed the branches at an angle to give the rain a way off."],
      ["Tomorrow’s wood","I made each cut just above a bud and apologised for the noise."],
      ["The shape of spring","I clipped the old wood back as far as the green."],
      ["A second try","I pruned it back and put a small twig behind my ear."]
    ],[
      ["A good question","I planted a pip point up. I hope somebody in there knows which way to turn."],
      ["Nursery","I bedded the seed in clean earth and made a little hollow for the rain."],
      ["A family tree","I put the pip to bed and wrote its mother’s address on the pot."],
      ["An unmade bed","I pressed the soil over the pip very lightly in case it needed to breathe."],
      ["Another address","I put a little of the old soil round the pip for company."],
      ["A wish","I made a hole with my smallest finger and put the pip where my nail had been."]
    ],[
      ["My patient","I packed the drain beside the tree and gave the roots a little breathing room."],
      ["The water line","I mended the drain by the pot and listened for the change in the trickle."],
      ["Air for the roots","I used a bent pin to tease the last of the wool into the joint by the tree."],
      ["On my knees","I took three little stones out of the drain by the tree and mended the joint."]
    ],[
      ["The paper twist","I opened the paper over my palm and found a whole orchard waiting."],
      ["Three pips","I counted the pips with my finger. I can remember how the pear tasted."]
    ],[
      ["Dust","I saw a wing go white with pollen and held very still until it landed again."],
      ["A small fee","I watched the moth carry her little bag of flour from flower to flower."],
      ["The messenger","I got close enough to see the dust change hands between the moth and the tree."]
    ]
  ];
  const chime=[
    [],
    [["The draught","I found a place where the hair at the back of my neck lifts. I want to hear which way the air is going in here."]],
    [["A use for keys","I collected four loose keys, two with clover heads, two with rings. I’m going to let the air try them."]],
    [["Long enough","I measured the thread from my elbow to my thumb and bit it through. My teeth went on feeling the thread."]],
    [["The order of things","I tied the keys on. Clover, circle, clover, circle."]],
    [["The space between","I moved them a finger apart and blew. There’s one I can only hear at the very end of my breath."]],
    [["An open door","I hung the keys in the high vent and climbed down. For the first time I heard a door open without wanting to go through it."]]
  ];
  const walk=[
    ["Counting","I counted the rivets on my way through to #."],
    ["Half a map","I folded the map along the line I took to #."],
    ["Boot leather","I could hear one of my boots squeak all the way to #."],
    ["By touch","I ran a finger along the wall on the way to #. I could still feel the join in my fingertip afterwards."],
    ["Between doors","I let my arm swing as I went through to #. There was room for it."],
    ["On the way","I took the turn for # and put a cross against it in the margin."],
    ["No hurry","I let the lamp swing ahead of me into #."],
    ["The turn","I crossed into # with a song stuck halfway through the first verse."],
    ["Free hand","I got as far as # before I realised I was still holding my pencil."],
    ["Going by ear","I let the echo show me how far it was to #."],
    ["Out of step","I changed my stride going into # to hear if the steps behind me changed too."],
    ["The guide","I described the way to # under my breath, in case I ever get to show someone round."],
    ["A short stretch","I walked as far as # to see if I could get the crick out of my back."],
    ["The long shadow","I watched my shadow get to # first."],
    ["Boots","I put a little kick in my step just as I went into # and shook the grit out of my heel."],
    ["The last few feet","I took the last few steps into # with my eyes shut."],
    ["A corner of my own","I turned towards # before I’d looked at the signs."],
    ["The way through","I followed the join in the floor as far as #."],
    ["Backwards glance","I turned round as I stepped into # to see what I’d been walking away from."],
    ["Change of air","I caught the smell of # before I could see the door."],
    ["Measured mile","A man with longer legs could get to # in fewer steps. I wonder what he’d miss."],
    ["In confidence","All the way to # I was deciding which part of a dream I could safely tell Eight."],
    ["Grammar","The directions to # sound rather cross if you read them out loud."],
    ["A loose end","A thread from my pocket went all the way to # before I noticed I was unravelling."],
    ["Ways of arriving","There must be a dignified way to come into # with your hands full. Today I used my bottom."],
    ["Handwriting","My feet know the route to # as well as my hand knows the shape of the letter K."],
    ["Against the grain","On the way to # I ran a nail against the wall and brought away a curl of paint."],
    ["Delivery","I carried a mouthful of a tune to # and let it out there."],
    ["A second pair","Halfway to # I stopped to tie a lace. Whatever was walking behind me had a lace to tie too."],
    ["Old money","Just short of # I found a circle green as the mark a penny leaves in a wet palm."],
    ["Your side","I tried describing the way to # to someone starting on the other side of the glass. I couldn’t get them to the first step."],
    ["The open end","I put a finger in the book for the way back and kept it there all the way to #."],
    ["A fine point","I sharpened my pencil as I went. You could find your way to # by the shavings."],
    ["One apology","I said excuse me getting into # and found I’d addressed a very tall patch of my own shadow."],
    ["To the letter","There are places you can get to by saying the name. Getting to # took rather more doing."],
    ["In passing","I thought of something kind to say on the way to # and had to stop to write it down."],
    ["An experiment","I tried the last few steps to # without swinging my arms. It put a terrible air of importance on the errand."],
    ["A small economy","I went over the route to # as I walked it. That ought to count as twice."],
    ["At the threshold","The door to # takes the skin off a knuckle if you don’t get your hand out of the way."],
    ["Bad arithmetic","I tried to divide the walk to # into two equal parts. I got to the end before I’d found the middle."],
    ["Pocket map","My thumb wore a hole in the map on the way to #. There’s a very good view of my skirt through it."],
    ["Unsent","On the way to # I put together a letter in my head. By the time I got there I had the courage for the envelope."],
    ["A little latitude","For the last few yards I let my left foot choose the way to #."],
    ["A trick of speech","My mouth was still making the shape of the word goodbye when I got to #."],
    ["Back to front","The way to # came to me in reverse. I had to begin with the last thing I’d see."],
    ["The length of a wish","I made a wish on the first step towards # and was still making small improvements to it when I arrived."],
    ["A short cut","There’s hardly a gap between here and # on the map. I’ve a good mind to send my feet a copy."],
    ["Two passengers","A moth travelled on my sleeve as far as #. I took the corners very gently."]
  ];
  const shelter=[
    ["Higher ground","I took my feet somewhere they could dry out a little."],
    ["Out of it","I made for # while my boots still had a little purchase."],
    ["A narrow escape","I edged through to # with the book under my coat."],
    ["The hem","I gathered my coat up like a ball gown and stepped through to #."],
    ["The dry side","I picked my way over to #, one careful foot at a time."],
    ["Saving the paper","I held my book high above my head all the way to #."],
    ["A better footing","I put my weight on the rail and slipped across to #."],
    ["Wringing out","I got as far as # before I stopped to squeeze the ends of my hair."],
    ["My little boat","I came through to # with one shoe full of water."],
    ["Learning to swim","I went in search of drier stone. I’d sooner learn to swim on a day of my choosing."]
  ];
  const listen=[
    ["On my heels","I sat back on my heels and listened till I could tell the little noises apart."],
    ["Company","I put my ear against the wall. It’s quite a comfort to know how thick it is."],
    ["A brief concert","I gave the pipes my full attention. I hope they appreciated it."],
    ["The right ear","I shut one ear with a finger and turned slowly until I knew which way the sound was coming from."],
    ["A private matter","I let myself think about a particular thing and I shan’t be writing it down."],
    ["Nearly a word","I heard the first half of my name and waited for the rest."],
    ["Under the noise","I held my breath till I could hear the tiny crackle of the bones in my neck."],
    ["Attendance","I tried to work out how much of the noise would be left if I went away."],
    ["Sitting still","I sat on my hands until they stopped wanting to do something."],
    ["Company for one","I hummed as low as I could and felt my teeth join in."],
    ["A small precaution","I stopped and listened for the clink of anything I might be about to knock over."],
    ["Knuckle bones","I bent each finger in turn and waited for the little click."],
    ["Time off","I put my hands in my pockets and made a detailed study of the contents."],
    ["My own voice","I tried one word very quietly to see if I’d been thinking out loud."],
    ["A window","I gave myself a little time to think about what I’d put on a windowsill."],
    ["Keeping watch","I let my eyes close for a minute and kept watch with my ears."],
    ["Off duty","I let a whole thought go by without getting up to do anything about it."],
    ["The listener","I caught myself leaning towards the glass, waiting for a sound from your side."]
  ];

  // A characteristic of each of the sixteen interiors and sixteen
  // districts. Each pair keeps the physical detail through a return.
  const details=[
    ["The blanket has a scorched corner just the shape of my ear.","I keep catching my nail in the pale stitch in the blanket."],
    ["The brass wheel has four spokes the length of my hand.","I’ve rubbed a spoke bright where I stand thinking."],
    ["I could smell the pennies down in the grate.","I can make out a date on one of the pennies if I put my head down low."],
    ["Three dents in the plaster take my knuckles rather well.","There’s room for another dent where my little finger goes."],
    ["The cubicles have little numbers on the insides of the doors.","I wonder why they put the little numbers on the insides of the cubicle doors."],
    ["The card in the file for K is worn away along the top.","It must take years of looking up one name to wear the edge off a card."],
    ["The seats fold up if you take your weight off them.","I like the sigh the seats make when they let you go."],
    ["I could see the word EXIT in the polish on my shoe.","Even in my shoe the word points the wrong way."],
    ["There’s a little stretch of rail as soft as butter under my hand.","I could pick out the turn by that soft bit of brass with my eyes shut."],
    ["I can taste the porcelain dust right at the back of my tongue.","When I smile at the fuse box my teeth are a lovely white."],
    ["The wheel has one bad tooth, just like me.","I put my tongue in the gap in my teeth every time I see that wheel."],
    ["The lift map is as thin as an onion skin.","I could see the lines on my hand through the map."],
    ["The telephone smells faintly of somebody’s powder.","I wonder if she ever got the smell of this kitchen out of her hair."],
    ["A strip of velvet catches the glass filings.","Each little splinter in the velvet has a light of its own."],
    ["One step has a hollow the size of a heel.","Somebody else takes the stairs two at a time up to the hollow."],
    ["There’s a label on the chain asking me to pull gently.","I like the little label asking me to be gentle with the hatch."],
    ["You could write a whole letter with the chalk in my cuffs.","I can see how high the tide comes on the chalk by the colour of my knees."],
    ["I could smell the soap they used on the laundry.","The cloth on the rail has a stripe where the steam took the dye out."],
    ["I could see the print of a thumb in a little clay seal.","The thumb in the clay has a scar across it, a little bridge."],
    ["I could hear the air drawing in through the mouth of the horn.","What a set of lungs there must be at the far end of that horn."],
    ["There’s a branch of white salt as fine as the bones in a fish.","I like the way the salt grows round a thing and leaves the shape of it."],
    ["I got a line of soot in the fold of my wrist.","I wonder if a woman who reads palms could make anything of all this coal."],
    ["In the old silver I could see a strip of wall behind my head.","The silver has flaked away just where the back of my head ought to be."],
    ["There’s a drift of ticket punchings in the corner.","I’ve seen paper snow in the pictures, just like the bits they cut out of the tickets."],
    ["One of the scales has a little mirror in the bottom.","Look in the bottom of the pan and see just how much a face weighs."],
    ["The white clay here gets into every crease in my hands.","I have the hands of an old woman till I wash the clay off."],
    ["One of the spill gates has a little beard of roots.","I wonder what the gardener thinks of a gate that’s taken root."],
    ["I could see old ink coming up through a clean sheet.","Someone’s done a beautiful job of writing between the fibres."],
    ["There’s a fat key the shape of a tuning fork on one of the branches.","I’d like to see the lock that takes that big two-pronged key."],
    ["Each of the glass beads has a little blister of air in it.","All that breath in the glass beads, waiting to be let out."],
    ["I could smell hot metal in the casting sand.","The sand keeps the shape of the bells long after they’ve gone."],
    ["The little bird on the gutter has a beak full of copper nails.","I’d like to see the nest that copper bird is building."]
  ];

  const wetSurprise=[
    "I’d have sworn my feet were going to stay dry.",
    "I came so sure of dry stone I’d rolled my trousers down.",
    "I’ve put a cross against the little sun I drew in the book.",
    "I suppose I’ll have to change my mind about the floor in this part of the house.",
    "I was counting on a dry patch here and found it halfway up the wall."
  ];
  const drySurprise=[
    "I arrived with my trousers rolled up for nothing.",
    "I kept expecting the little suck of water under my heel.",
    "I’d drawn a pond here in the margin and had to rub it out.",
    "I’d been carrying my book high against my chest, expecting worse.",
    "The floor’s a good deal better than I’d allowed for."
  ];
  const waiting=[
    "About now I start listening for your hand on the glass.",
    "I keep expecting the little hitch in the light when you pick me up.",
    "I’ve caught myself getting ready to tell you about it.",
    "If I’ve guessed right, you’ll be along before I finish writing this.",
    "I think I know when to look up now."
  ];
  const timeAlone=[
    "I think you’ll be out for a while yet. I can take my time.",
    "I’ve got time to do it my way, if I’ve guessed your hours right.",
    "Usually the glass stays quiet a good while longer.",
    "I can almost tell how long I’ve got the place to myself."
  ];
  const recollect=[
    "I remember waking up here and taking a minute to find my feet.",
    "I can put my hand on the joint I mended here without looking.",
    "I remember how wide I thought this place was when I first came in.",
    "I remember stopping here to make a note.",
    "I remember sitting over a cup here.",
    "It comes back to me how I knelt here over the soil.",
    "My fingers remember the work I did on the chime here.",
    "I remember walking this stretch.",
    "I once came through here looking for somewhere dry.",
    "I remember stopping here just to listen.",
    "A little round of paper was still stuck to my thumb."
  ];
  const keepsakes=[
    "the spot where I slept",
    "the joint I packed with wool",
    "the way I got in",
    "the note I made",
    "the cup",
    "the pear pot",
    "the keys",
    "the turn I took",
    "the way out of the wet",
    "that minute I took for myself",
    "the letter I rolled up and put inside the mouse"
  ];
  const chimeHeard=[
    "The keys stirred above me when I breathed out.",
    "I felt for a key in my pocket and remembered where I’d put them.",
    "There’s a whole weather report in the space between two notes up there.",
    "I tipped my head back. The four little shadows fitted in one hand.",
    "Those four keys are the only ones I know that anybody can use.",
    "I tried to tell the circles from the clovers by ear."
  ];
  const route=[
    "I wanted somewhere to put my head down.",
    "I’d gone out to see to a pipe.",
    "I wanted a look at a place I hadn’t tried yet.",
    "I had a page in mind for my book.",
    "I was hoping to be home in time for Eight.",
    "I wanted to see how things stood with the garden.",
    "I’d gone out to work on the chime.",
    "I needed a little distance.",
    "I wanted somewhere to dry off.",
    "I wanted a little time to myself.",
    "I could hear a wheel going round on the spot."
  ];
  const alternative=[
    "I nearly lay down instead.",
    "I did think about taking the spanner out.",
    "I was sorely tempted by a door I’d never tried.",
    "The pencil could stay in my pocket a little longer.",
    "I thought about the second cup for quite a while.",
    "The garden would have to wait a little longer.",
    "I had the tune of a chime in mind, too.",
    "I’d nearly taken myself off for a walk.",
    "I gave some thought to getting out of the wet.",
    "I thought about sitting this one out.",
    "I nearly went after that ticking sound."
  ];
  // On the next circuit through a set of entries an old detail can have a
  // sequel. The place in the sequel is the actual setting of the earlier
  // passage, not the nearest room or a guessed district.
  const secondSleep=[
    "I slept on the other cheek this time. The name I got on my face at # had worn off by morning.",
    "I kicked my boots off to sleep. I remembered all the walking I’d done in my sleep at #.",
    "I made a tent out of my coat the way I did at #. It’s grown or I’ve shrunk.",
    "I gave up on timing my sleep by the ticking of iron. I remember how well that worked at #.",
    "I dreamt about the room upstairs again, the one I had at #. There was a long hair in the comb.",
    "I lay on the other ear and heard the river I’d heard at # going the other way.",
    "I curled into the shape I made at #. It’s surprising how much more room there is inside it.",
    "I managed to feel myself going to sleep this time. It’s like missing a stair.",
    "I put my arm where I’d be able to see it when I woke. I’d had enough surprises at #.",
    "I kept the promise I’d made my knees at # and gave them another little holiday.",
    "I had the dream about letting down my coat again. Someone on a lower floor was taking up the slack.",
    "I slept with a fistful of sleeve against my nose. I could smell the time I spent at #.",
    "I slept with my book under my cheek. I hope the printing comes off as easily as the dent I got at #.",
    "I found a smooth place to sleep this time. I’d had a line down the middle of my head at #.",
    "In the dream I had at # I pulled up the houses by their roots. This time one was loose again and I left it alone.",
    "I slept for as long as I liked. There’s a way of doing it I picked up at #.",
    "I dreamt about the sea again. I could see steps going down under it and a little rail to hang on to.",
    "I had a look at the room sideways, a pleasure I discovered at #. I fell asleep admiring it.",
    "I slept with my name on a slip of paper in my fist. I’d been a long time remembering it at #.",
    "I slept with my ear on my wrist, listening to the clock I discovered at #."
  ];
  // A third version is only available after two matching entries in the
  // same count window. The named place is the one in the second version.
  const thirdSleep=[
    "The name came off the lining again. I wrote it backwards on my hand to see who I’d been.",
    "Last night my boots went on without me. I spent the whole dream waiting at the door for the pair of them.",
    "I got the coat over me and tucked the ends in. Someone on the outside started doing up the buttons.",
    "I dreamt of a clock with a long hand, a short hand and a hand laid very gently over the face.",
    "The room upstairs is let. I had to stand in the doorway and ask a woman in my own clothes for the comb.",
    "I slept with an ear to the floor. The current took me almost as far as # before I woke.",
    "I unfolded very carefully. There was a dream caught in the bend of one knee and I wanted the end of it.",
    "At # I almost caught myself going to sleep. This time the last thing I saw was my own hand coming up to switch me off.",
    "I woke holding my own hand. I knew whose it was quite early on and went on holding it.",
    "My knees had the night to themselves. I dreamt of being carried up a long stair, feet first, talking to the man at the bottom.",
    "I was taking up the hem of that enormous coat when I found a narrow street sewn into the lining.",
    "The sleeve was over my face again. For a moment I had the address of # by smell alone.",
    "I woke with the book open against my cheek. I’d slept through the wettest bit without losing a drop of ink.",
    "When I woke I could see one red line coming out of my cuff and going all the way to the ends of my fingers.",
    "I dreamt I had a loose house again. A woman was in the doorway shaking a cloth, quite untroubled by the movement.",
    "There’s a pleasure in sleeping just past the time you promised yourself and then forgiving yourself at once.",
    "In my sleep I went all the way down the stairs under the sea. Someone had hung a towel over the last bit of rail.",
    "The room was sideways when I opened my eyes. I gave it time to put itself right.",
    "This morning I knew my name without opening my hand. I was frightened to look in case the paper said something else.",
    "I put a finger to my wrist when I woke. How can anything be so punctual with nobody to wind it?"
  ];
  const secondDoor=[
    "I went in shoulder first this time. The rest of me followed more readily than it did at #.",
    "I’ve come to the edge of another page. I opened a little flap in it and let the next room fold out.",
    "I knocked again before going in. I’ve decided that if anyone ever answers I’ll pretend I’ve come about the drains.",
    "I let the door close behind me and opened it again, just as I did at #.",
    "I felt both sides of the wall. Thinner than the one at #, if my hands are telling the truth.",
    "I’ve found a little of that smell I couldn’t name at #. It’s coming from the hinges.",
    "I said good evening to be on the safe side. I’d said good morning at # and felt a fool.",
    "I drew this doorway on the other cuff. I’m going to need more sleeves.",
    "I backed into the new room the way I did at #. I might start travelling like this.",
    "I tried the floor first with my foot, then with my whole weight. I’m glad I’ve got those in the right order.",
    "I held my nose well clear of the latch after what happened at #. It’s a more comfortable way of listening.",
    "I kept both eyes open all the way in. I wish you could have seen me manage it.",
    "I found a pinch of grit in the pocket I use for directions. I emptied both pockets and started over.",
    "I tried my name again. Down here I can hear quite a bit more of it than I could at #.",
    "I took a fresh sheet for this room. I liked it better when there was only the doorway on it.",
    "I measured the door between my fingers the way I did at #. I think I’ve found a longer room.",
    "I think the bed would go here too. I’ll have a whole street of bedrooms if I keep this up.",
    "I’ve left a margin wide enough for the door to swing either way."
  ];
  const secondTea=[
    "Someone had moved the chair a little. I brought it back to where our knees touched last time.",
    "Eight had the good sense to put her cup down before I told her the rest.",
    "I set my own handle the wrong way round just to see Eight put it right.",
    "I let Eight tell me how I take my tea. She did my voice rather well.",
    "Eight’s brought her own spoon. We laid one inside the other to settle the matter.",
    "Eight can tell my right foot from my left through two floors. I asked her if she could hear me dancing.",
    "We each poured our own cup this time. We were very careful and very bored.",
    "I blew on Eight’s tea and she blew on mine.",
    "I let Eight read my cup for a change. I could have told her it was my turn at the sink.",
    "I told Eight a little of what I do when she’s away. She was pleased to hear how much of it concerns her.",
    "I spoke very softly. Eight came closer before I’d even begun the good bit.",
    "I asked Eight to say my name the way she did the other day. She had to get up and squeeze past to do it.",
    "I found a bit of card to put under the leg of the table, so our feet could have the day off.",
    "I got the fortune right about tea. Eight said I might try something a bit more ambitious.",
    "Eight saved me a warm spot while I made the tea. She said she owed me one."
  ];
  const secondWait=[
    "I warmed the spare cup between my knees so I could have my hands free to let Eight in.",
    "I put a saucer on the cup to keep it warm a bit longer while I waited for Eight.",
    "If Eight ever catches me rehearsing my face at the door I’m going to have to leave town.",
    "I put the cup in the other window of light, a little nearer the door.",
    "I turned the handle back to the way she likes it. It’s a very long time between kettles.",
    "I’ve got as far as the second half of the conversation without any help from Eight.",
    "Two cups on the bench and I’ve forgotten my excuse. I hope she asks.",
    "I kept both feet off the floor and listened for Eight’s heel on the stair.",
    "I lay down to watch the gap under the door. I can always pretend to be asleep.",
    "I gave the clock in the steam an extra hand. It tells me when to stop waiting."
  ];

  function place(r){
    const n=rooms[r];
    if(!n)return "the next room";
    if(r<16)return "the "+n.name;
    const d=Math.floor((r-16)/31);
    return (d===0||d===1||d===7?"":"the ")+n.name.replace(/ \d+$/,"");
  }
  function district(r){return r<16?r:16+Math.floor((r-16)/31)}
  const wetWords=["dry","damp","wet","under water"];
  function entry(i,onlyTitle){
    if(!Number.isInteger(i)||i<0||i>0x7fffffff)return "";
    const at=(j,k)=>api.episode(j,k),field=k=>at(i,k);
    const kind=field(4),r=field(3),result=field(17);
    if(kind<0||r<0)return "";
    if(kind===9&&result>0){
      if(onlyTitle)return result===2?"Your place at the lamp":"Under the shade";
      const shared=["When I hold my thumb over the opening you can see the blood come and go. That’s the closest we’ve been.",
        "I left a pinhole open while I made the bed. Did the shadow of my hand get as far as you?",
        "You keep very still at the other end. Sometimes I wave a finger across the light just to have something to wave at."];
      const quiet=["Eight took the paper shade off the lamp. I heard the cloth of her sleeve go past my ear. The rest I’m keeping.",
        "I’ve had a whole hour I can’t show you. It fits in the palm of my hand.",
        "I sat on the warm side of the lamp. For once I left the pencil in my pocket."];
      return (result===2?shared:quiet)[(field(105)-1)%3];
    }
    if(kind===10||field(29)>=337)return onlyTitle?mouseTitle(i):mouseLine(i);
    const deck=[sleep,mend,explore,notes[result],tea[result],garden[result],chime[result],walk,shelter,listen][kind];
    if(!deck||!deck.length)return "";

    // Keep old entries exact even if the book has since been read backwards.
    // At most two 512-entry blocks are ever needed, including for a citation.
    const block=Math.max(0,(i>>9)-1);
    let count=0,echo=-1;
    for(let j=i-1;j>=block*512;j--){
      if(at(j,4)!==kind||at(j,17)!==result)continue;
      count++;
      if(count===deck.length)echo=j;
    }
    const rank=count+block*17;
    // Walking fills almost half a long diary. Take all 48 entries once
    // each before the order changes. These strides are units modulo 48.
    const index=rank%deck.length,pass=Math.floor(rank/deck.length);
    const slot=kind===7?(index*[1,19,11,29,43,7,37][pass%7]+17*pass)%deck.length:index;
    const pair=deck[slot];
    if(onlyTitle)return pair[0];
    const line=pair[1].replace("#",place(r));
    if(kind===6)return line;
    if(kind===0&&pass%4===2&&count>=deck.length*2&&echo>=0&&Math.max(0,(echo>>9)-1)===block){
      const prior=at(echo,3);
      return thirdSleep[index].replace("#",prior===r?"this very spot":place(prior));
    }
    if(echo>=0&&(Math.floor(rank/deck.length)&1)&&Math.max(0,(echo>>9)-1)===block){
      const echoes=kind===0?secondSleep:kind===2?secondDoor:
        kind===4?result===0?secondTea:result===2?secondWait:null:null;
      if(echoes){
        const prior=at(echo,3);
        return echoes[rank%deck.length].replace("#",prior===r?"this very spot":place(prior));
      }
    }

    // A second thought always has a cause. Preserve short, self-contained
    // moments, particularly at tea and on the first days in the orchard.
    const prev=field(16),first=field(20),visits=field(21),wet=field(14);
    const ago=t=>field(1)-at(t,1),home=field(64)&&field(5)===0;
    const spin=Math.imul(i+3,2654435761)^Math.imul(r+17,1597334677)^Math.imul(visits,733);
    const n=((spin^(spin>>>17))>>>0);
    const choose=list=>list[(n>>>5)%list.length];
    const thoughts=[],stops=line.split(/[.!?]/).length-1,fresh=rank<deck.length;
    const canAdd=s=>s&&s.length+line.length<220&&s.split(/[.!?]/).length-1+stops<=3;
    function add(s){if(canAdd(s))thoughts.push(s)}
    function recent(k,x,back=8){
      for(let j=i-1;j>=0&&j>=i-back;j--)if(at(j,k)===x)return true;
      return false;
    }
    if(home){
      const s=r?at(i-1,64)>0?"I’m coming as fast as I can.":"I heard you ask me home. I’m on my way.":
        "You asked me home and here I am.";
      if(canAdd(s)&&(!r||!recent(64,1,3)))return line+" "+s;
    }
    if(kind===4&&result===1){
      // A harvest is a memory, never proof of which pear was served.
      // The contents of her pocket can change between trips.
      for(let j=i-1;j>=0&&j>=i-96;j--)if(at(j,4)===5&&at(j,17)===3){
        const orchard=at(j,3);
        const s=orchard?"I told her about the tree at "+place(orchard)+".":
          "I felt a little rude eating it in front of the tree.";
        if(canAdd(s)&&stops===1)return line+" "+s;
        break;
      }
    }
    if(kind===4&&result===2&&prev>=0&&at(prev,4)===5&&at(prev,17)===3)
      return line+" I had something sweet to offer her this time.";
    if(field(57)<=4&&field(55)+field(56)>=3&&n%4<2&&stops===1){
      const s=field(24)>=65?choose(waiting):field(24)<=25?choose(timeAlone):"";
      if(canAdd(s))return line+" "+s;
    }
    if(kind===5&&field(37)>0&&result===7)
      return line+" I’m glad you asked me to look after the garden.";
    if(kind===5&&result===4&&prev>=0&&at(prev,4)===6&&at(prev,17)===6)
      return line+" I could hear the keys above me while I worked.";
    if(kind!==4&&r===field(19)&&field(18)===6&&n%5===0&&prev<i-1){
      const s=choose(chimeHeard);
      if(canAdd(s))return line+" "+s;
    }
    if(fresh&&(stops>1||kind===5||kind===4&&result!==2))return line;
    if(field(53)+field(54)>=2&&kind!==4&&kind!==8&&field(2)!==r){
      const s=field(15)<=30&&wet>=2?choose(wetSurprise):field(15)>=70&&wet<2?choose(drySurprise):"";
      if(canAdd(s))return line+" "+s;
    }

    // Cite the actual page for this address. The old title is retrieved
    // directly, without asking for another full entry or following a chain.
    if(prev>=0&&prev<i-1&&at(prev,3)===r){
      const before=at(prev,4),old=at(prev,14);
      if(before>=0&&before!==kind){
        if(before===4){
          if(at(prev,17)===1)add("Last time Eight and I divided a pear here, right in this spot.");
          else if(at(prev,17)===2)add("I thought of that time I sat here waiting for Eight.");
          else if(kind!==4)add("I remember the last time I sat here with Eight.");
        }else if(before===5){
          add(["I remember setting out the pan here.","I remember threading the wick here.",
               "This is where I lit a little sun for the moths.","I remember picking a pear here.",
               "I remember the sound of the cut when I pruned the tree here.",
               "I remember making a little hole in the earth for the pip here.",
               "I remember the soil getting under my nails here.","I found the pips just here.",
               "I remember the white dust on the moth that came to this tree."][at(prev,17)]);
        }else if(before===1&&wet<old){
          add("It’s drier than when I took the spanner to the joint here.");
        }else if(before===7&&district(at(prev,2))!==district(r)&&at(prev,2)!==field(2)){
          add("Last time I came through from "+place(at(prev,2))+".");
        }else if(before!==7)add(recollect[before]);
      }
      if(Math.abs(old-wet)>=2){
        const s=old>wet?"I remember having to lift my coat clear of the wet last time.":
          "Last time I came by, the stone here was "+wetWords[old]+".";
        add(s);
      }
      if(ago(prev)>=1440&&at(prev,26)!==field(26)){
        if(field(26)===0)add("The motor I remember hearing here has fallen quiet.");
        if(at(prev,26)===0&&field(26)===2)add("The motor was quiet when I was last here.");
      }
      if(before>=0&&n%3===0){
        const name=entry(prev,true),day=1+Math.floor(at(prev,1)/1440);
        if(name&&name!==pair[0]){
          if(before===1)add("I wrote about that joint under “"+name+"” in the book.");
          else if(before===0)add("I’ve got a page about sleeping here, “"+name+"”.");
          else if(before===6)add("I looked up “"+name+"” and found a little piece of thread in the fold.");
          else if(ago(prev)>=1440)add("On day "+day+" I wrote about this place under “"+name+"” in my book.");
          else add("I had a look at the page I wrote here, “"+name+"”.");
        }
      }
    }
    if(first>=0&&first<i-1&&first!==prev&&at(first,3)===r&&ago(first)>=1440&&visits%3===0){
      const then=at(first,4);
      if(then>=0&&![4,5,6].includes(then)){
        const day=1+Math.floor(at(first,1)/1440);
        add("There’s a line about "+keepsakes[then]+" here on the page for day "+day+".");
      }
    }
    if(kind===7){
      const target=field(5),task=field(6);
      if(task>=0&&(i<1||at(i-1,6)!==task))add(route[task]);
      if(target===0){
        add(choose(["I was making for home.","I could almost feel the heat of the wall on my back.",
          "I was counting the doors between me and my own bed.","I’d turned for home."]));
      }else if(target>=0&&district(target)!==district(r)){
        const distance=field(25)-1;
        if(distance===1)add("One more door to "+place(target)+".");
        else add(choose(["I was making for "+place(target)+".","I still had "+place(target)+" to get to.",
          "I was thinking about "+place(target)+".","I had a little business at "+place(target)+"."]));
      }
    }
    if(kind===4&&result===2&&field(51)>=65)add("I was hungry for somebody else’s voice.");
    if(kind===0&&field(50)<18)add(choose(["My legs had had a word with me.",
      "I’d begun to put my feet down very badly.","I hadn’t the strength to argue with my knees."]));
    if(kind===2&&field(52)>80)add(choose(["I’d been itching to try that door.",
      "I wanted to be the one to see it first.","I’ve been running short of things to name."]));
    if(field(8)>=0&&field(9)-field(10)<=4&&field(8)!==field(6)&&kind!==4)
      add(alternative[field(8)]);
    if(kind!==4&&kind!==5){
      const d=district(r);
      let last=-1;
      for(let j=i-1;j>=0&&j>=i-64;j--){
        const other=at(j,3);
        if(other>=0&&district(other)===d){last=j;break}
      }
      if(last<0||i-last>=4)add(details[d][last<0?0:1]);
      if(field(23)===3&&!recent(23,3,4))add(choose(["I could feel the squall in my back teeth.",
        "There was an almighty racket in the rain pipes.","I could hear the rain trying every seam in the roof."]));
      if(field(26)===1&&!recent(26,1))add("I could hear the motor clearing its throat.");
      if(field(26)===3&&!recent(26,3))add("I could count each turn as the motor wound down.");
    }
    if(field(57)>=24&&field(57)%24===0)add("I made a little mark for a whole day without your hand on the glass.");
    if(!thoughts.length||fresh&&n%5===0)return line;

    // A memory with a verifiable detail outranks a stock observation.
    // Repeated content words and consecutive sentences in the same
    // construction cost points. Only the selected page supplies the seed.
    const roots=s=>s.toLowerCase().match(/[a-z]{4,}/g)||[];
    const common=new Set(["that","this","when","here","with","have","there","where","what","from","into"]);
    const used=new Set(roots(line));
    let best=-Infinity,next="";
    for(let j=0;j<thoughts.length;j++){
      const s=thoughts[j];
      let score=(Math.imul(n^Math.imul(11+j,2246822519),1597334677)>>>27);
      if(/[“”]|day [0-9]/.test(s))score+=16;
      if(/last time|last here|when I|the first/.test(s))score+=7;
      if(line.slice(0,3)===s.slice(0,3))score-=6;
      for(const word of roots(s))if(used.has(word)&&!common.has(word))score-=13;
      if(score>best){next=s;best=score}
    }
    return best<0?line:line+" "+next;
  }
  return entry;
})();
function lifeTitle(i){return lifeLeaves(i,true)}
function lifeLine(i){return lifeLeaves(i,false)}
