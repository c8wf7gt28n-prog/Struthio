// The survey can be read from a long way off. Kas can wonder about a
// detail on the sheet without claiming to have stopped there herself.
const terrainNames=["flagstone","brick","concrete","iron grating","oak boards","tile","brass plate","slate"];
const useNames=["landing","passage","store","workshop","pump house","office","counter","sorting room","lookout","kitchen","washroom","bedroom","common room","power room","archive","yard"];

const {placeName,placeVoice}=(()=>{
  // In the order of observations.csv, before the district rotation.
  // In each row the landmark, emblem and pier already have their own names.
  const streets=[
    // Chalk Quay
    "Chalk Line|Half Fare|Whistling Wharf|Short Chain|Pass Wall|Bootlace Walk|White Fingers|The Spinning Tin|Four Passes|Last Hook|Sailor’s Cuff|Tally Stripe|Dock Vent|Hot Screw|Hook Under Glass|Cargo Rails|Blue Thread|The Speaking Drain|Tipping Tray|The Bell Rope|Jammed Vane|Oil Dock|Old Number|Inch Stair|Hook Almanac|Moth Light|Bolt Head|Helping Hand|Lame Cart|Tin Envelope|The Missing Handle",
    // Steam Court
    "Soot Bar|Broken Permits|Boiler Seam|Swallow Pier|Permit Course|The Laced Wrench|Soot Prints|Tin Portrait|Four Channels|Cold Wrench|Buttonhole|Last Week’s Count|Night Laundry|Scalding Dial|The Pledge Office|Gauge Rails|Deep Lining|The Open Grate|Permit Scales|Wrench Pull|Soot Fan|Dial Pool|Blind Lock|Bare Heel|Boiler Manual|Black Wings|Pinned Plans|Bottled Rain|Permit Wagon|Hot Press|Soot Door",
    // Silt Exchange
    "Mud Bank|Seal Fragments|River Whistle|Scoop Chain|Clay Course|Boot Cut|Clean Finger|Pike’s Nest|Four Seals|Weigher’s Reach|Dredger’s Sleeve|White Measure|Rattling Box|Copper Sting|Sinking Quay|Twin Ruts|Mud Coat|Voice Below|Seal Pan|Scoop Cord|Silt Blades|Inverted Scales|Old Clay Box|River Weighhouse|Daily Weights|Clay Moth|Scoop Plans|Mud Fall|Seal Cart|Two Moulds|Vanishing Latch",
    // Whisper Vault
    "Felt Line|Broken Record|Whistle Stop|Borrowed Breath|Wax Mortar|Quiet Sole|Hush Wall|Tin Hand|Four Voices|Blind Listening|Listener’s Cuff|Recording Strip|Cylinder Vent|Hot Tubes|Fork Case|Sliding Choir|Wax Pocket|Understudy Drain|The Shell Record|Cough Cord|Felt Fan|Liquid Echo|Sealed Number|Silent Circuit|Duet Book|Three Horns|Tuning Diagram|Lifted Fork|Recording Cart|Warm Wax|Felt Curtain",
    // Salt Orchard
    "Salt Border|Shattered Cakes|Brine Seam|Raker’s Chain|Cake Wall|Snow Pier|Salt Finger|Spinning Orchard|Split Stream|Last Trough|Brine Cuff|Harvest Line|Salt Draught|Salt Burn|The Salt Tree|Moving Beds|Raker’s Coat|Sunken Voice|Cake Tray|Harvest Bell|White Fan|Oil Trough|Crusted Lock|Salt Steps|Orchard Diary|Salt Wings|Rake Drawing|Falling Crystals|Harvest Cart|Twin Seeds|Salt Gate",
    // Carbon Stacks
    "Coal Boundary|Token Gap|Breathing Chute|Shovel Chain|Shift Wall|Coal Track|Black Hand|Token Tin|Four Shifts|The Typist’s Sun|Pit Sleeve|Shift Tally|Token Vent|Hot Chutes|Shovel Case|Running Chutes|The City Below|Coal Throat|Pay Tray|Pit Bell|Coal Fan|Black Pool|Pay Box|Double Round|Loading Record|Kettle House|Shovel Sketch|Coal Shower|Shift Cart|Token Press|Charcoal Door",
    // Mirror Ward
    "Silver Bar|Shattered Shade|Mirror Seam|Polisher’s Chain|Glass Mortar|Loose Silver|Silver Touch|Hand Mirror|Quartered Glass|Dark End|Polisher’s Sleeve|Silver Tally|Rattle Vent|Hot Glass|Velvet Case|Passing Mirrors|Porter’s Coat|Lower Voice|Shard Tray|Polisher’s Bell|Moon Bed|Oil Mirror|Numbered Glass|Second Circuit|Mirror Diary|Silver Moth|Silver Studs|Twin Streets|Glass Cart|Sheet Silver|Lost Reflection",
    // Terminal Nine
    "The Penny Star|Split Returns|Signal Whistle|Punch Chain|Ticket Wall|Platform Lace|Rust Prints|The Saved Seat|Four Returns|Last Signal|Conductor’s Cuff|Fare Count|Ticket Draught|Hot Signal|Punch Case|Moving Lights|The Last Train|Signal Drain|Ticket Tray|Station Bell|Rust Fan|Oil Signal|Old Ticket Office|Bare Platform|Signal Book|Rust Wings|Punch Pattern|Red Snow|Baggage Cart|Ticket Press|False Platform",
    // Brass Market
    "Brass Line|Broken Change|Market Whistle|Short Measure|Coin Wall|Grocer’s Boot|Brass Fingers|Spinning Change|Penny Grate|Last Stall|Grocer’s Sleeve|Two Pears|Loose Change|Hot Brass|Pawn Window|Travelling Stalls|Coin Lining|The Market Drain|Birthday Pier|Closing Bell|Brass Fan|Oil Market|Cash Box|Market Circuit|Stall Register|Golden Moth|Market Plans|Penny’s Edge|Grocer’s Cart|Two Mints|Blind Stall",
    // Porcelain Kilns
    "Clay Stripe|Broken Teeth|Kiln Draught|Brush Chain|The Tooth Wall|Potter’s Lace|Porcelain Finger|The Drying Faces|Four Teeth|Fire Door End|Glazer’s Cuff|Kiln Tally|Rattling Teeth|Red Screw|Brush Case|Sliding Doors|Clay Elbows|Furnace Drain|Tooth Tray|Kiln Bell|Clay Fan|Fire Pool|Spare Tooth|Kiln Circuit|Firing Book|Porcelain Wings|Brush Pattern|Clay Shower|Tooth Cart|Milk Harbour|Clay Door",
    // Weir Gardens
    "Green Border|Scattered Seed|The Travelling Rose|Pruner’s Chain|Seed Wall|Garden Track|Green Fingers|Seed Tin|Four Packets|White Rose Pier|Gardener’s Sleeve|Seed Count|Seed Draught|Hot Gate|Knife Case|Travelling Weir|Seed Pocket|Speaking Well|Root Ladder|Pruning Bell|Green Fan|Gate Pool|Seed Box|Barefoot Walk|Garden Calendar|Green Moth|Knife Sketch|Green Rain|Seed Cart|Tin Nursery|Drawn Gate",
    // Paper Mills
    "Pulp Border|Torn Notes|Drying Draught|Paper Chain|Letter Wall|Printer’s Boot|Pulp Prints|Spinning Notes|Four Letters|Last Frame|Printer’s Cuff|Paper Tally|Letter Vent|The Printer’s Hare|Paper Pledge|Drying Rails|Letter Coat|Miller’s Drain|Note Tray|Paper Bell|The Ink Pier|Oil Frame|Letter Lock|Pulp Circuit|Daily Frames|Paper Moth|Knife Diagram|Pulp Fall|Paper Cart|Palm Press|Unwritten Door",
    // Orchard of Keys
    "Interlocking Boughs|Split Keys|Lock Whistle|File Chain|Key Mortar|Locksmith’s Lace|Iron Fingers|Key Tin|Four Keys|Wind Ring|File Grip|Key Count|Rattle Box|Hot Locks|File Case|Moving Locks|Key Pocket|Lock Drain|Key Tray|Locksmith’s Bell|Iron Fan|Oil Locks|Keyless Box|Iron Heel|The Fox’s Key|Iron Wings|File Drawing|Falling Filings|Key Cart|Key Press|Blind Keyhole",
    // Glassworks
    "Glass Border|Broken Beads|Oven Whistle|Blower’s Chain|Swan Pool|Blower’s Boot|Glass Fingers|Bead Tin|Four Beads|Last Oven|Blower’s Cuff|Bubble Pier|Bead Vent|Hot Beads|Blowpipe Case|Oven Rails|Bead Pocket|Oven Drain|Bead Tray|Blower’s Bell|Room for Two|Glass in Oil|Bead Box|Glass Heel|Oven Calendar|Glass Wings|Blowpipe Print|Glass Shower|Bead Cart|Two Sizes|Glass Door",
    // Bell Foundry
    "Under the Bell|Split Weights|Foundry Whistle|Mallet Chain|Weight Wall|Founder’s Boot|Sand Prints|Tuning Tin|Four Weights|Last Bell|Founder’s Sleeve|Bell Tally|Foundry Draught|Bell Burn|Mallet Case|The Opening Fist|Heavy Coat|Lower Bell|Tuning Tray|Absent Bell|Sand Fan|Oil Bells|Bellmouth Pier|Sand Circuit|Casting Book|Sand Moth|Mallet Print|Sand Fall|Weight Cart|Twin Castings|Sand Door",
    // Copper Roofs
    "Green Line|Broken Nails|Drowned Star Pier|Roofer’s Chain|Nail Wall|Roofer’s Boot|Copper Fingers|Nail Tin|Four Nails|Last Gutter|Roofer’s Sleeve|Drinking Bird|Nail Vent|Hot Gutter|Iron Case|Gutter Rails|Nail Pocket|Singing Drain|Nail Tray|Roof Bell|Copper Fan|Oil Gutter|Nail Box|Rooftop Circuit|Rain Ledger|Copper Moth|Wren’s Tea|Copper Rain|Nail Cart|Folded Copper|Painted Hatch"
  ].map(row=>row.split("|"));
  const pattern=r=>(r-16+11*Math.floor((r-16)/31))%31;
  const valid=r=>Number.isInteger(r)&&r>=0&&r<rooms.length;
  function name(r){
    if(!valid(r))return "";
    return r<16||r>=512 ? rooms[r].name : streets[Math.floor((r-16)/31)][pattern(r)];
  }

  const home=[
    "Here’s my bench, exactly the length of me if I draw one knee up. I wish they’d put the little bump in the blanket on the map. That’s where my foot goes.",
    "Four wheels. I can keep track of three with my fingers and the fourth with my nose, provided nobody makes me laugh.",
    "That pale stripe goes straight through a name. I’d like to know the bottom half of it before I start guessing who it is.",
    "I’d put the rim of the tumbler against the door. Do you suppose somebody on the other side would put out a hand for a drink?",
    "Somebody’s given the ladder two beginnings. I’d like a second zero myself, about halfway through a bad day.",
    "I think the moth between those links must have folded itself up very carefully. I’d have left an elbow out.",
    "I’d choose the seat that lets me see the next seat best. I want to know which way the audience is looking.",
    "The cables go out in pairs and turn round together. I keep trying to draw the bit of the world they go round.",
    "There’s a place where you have to change hands on the rail. I wonder if anybody’s ever gone on holding on with both.",
    "There’s a black line where the copper clip kisses the china. I’d put a little paper between them to see which one writes.",
    "That hollow in the winch is the size of somebody else’s hand. I could have a good guess at the length of their fingers.",
    "They’ve papered the cage with streets. I’d like to ride up with my cheek against a bend in the river.",
    "I’d have to sit very still to keep the short leg of that chair on my toe. Quite a good way of learning to listen.",
    "I like the little round bald places in the velvet. You could put the lenses back in the dark.",
    "Why polish the underside of a handrail? I can think of one very small person who’d be glad of the view.",
    "I keep trying to draw the top of the ladder. My pencil goes right through the square of light and comes out on my thumb."
  ];
  // The landmarks, emblems and piers form small groups of three. Read
  // down a column for one district or across a row to follow the ferry.
  const landmark=[
    "I wonder how far a piece of my ticket can go on its own. I’d like it to get there first and save me a place.",
    "I’d know that fold anywhere. You can tuck a whole clean shirt into it and still have room for the collar.",
    "If I paid to have the river weighed, would they let me keep the bit that sticks to the pan?",
    "I’d leave a little breath in the receiver for the next person. It’s a long way to say hello on an empty chest.",
    "I’d have to open the little door in that salt tree with my sleeve. Just think what a wet thumb would do.",
    "I only want enough coal for one kettle. I wonder what the lever wants with the beat of my heart.",
    "A curl of silver the width of my face. I’d put it back a little crooked just to see which eye comes loose.",
    "I’d let the conductor punch my cuff if I could keep the little round bit of me that gets on the train.",
    "A penny on its edge ought to buy a very narrow wish. Mine would be a crack in a door.",
    "I’d put the face with my gap in it near the fire. I know just where the cold gets in.",
    "I’d like to see where the first root got a hold on the gate. It’s managed the rest of the climb beautifully.",
    "There’s room to put my hand against somebody else’s with only a sheet between. I wonder which way the writing would come out.",
    "I quite like the thought of the wind outside, trying one key after another with its hands full.",
    "I reckon I could get two chairs into a bubble if we both breathed in to make room for the table.",
    "I’d have to sit very still under that bell. I’ve always wanted to know what a flame sounds like eating.",
    "I wonder how many dips of that beak would fill a bucket. It would make a lovely slow clock."
  ];
  const emblem=[
    "I’d know my button by the end of blue thread. What on earth is a gull planning to fasten?",
    "I’d keep the cloud in its bottle till washday and give it a good shake over the rinsing tub.",
    "That pike has the right idea. I’d move the white stone about for hours before I chose where to put my bed.",
    "I wonder how much of the sea you can fit on a cylinder before you have to go on recording in the shell.",
    "Two seeds would do. I could have an orchard in each pocket and walk about between the rows.",
    "I could have a sunrise at my desk every time I bent down to sharpen a pencil. What a sensible use for a marble.",
    "If that’s the pin that holds the moon up I’d keep it well away from the pillow.",
    "I’d spend the first half of my minute finding a star and the second half letting it have a look at me.",
    "I know a place for the pips. One day there might be a whole tree that knows how I like my pears cut.",
    "I’d be quite pleased to have my tooth back. I’d be better pleased to know what it was doing on the saucer.",
    "I’d leave the rose a thread of my sleeve. It could use a handrail for the last bit of the bridge.",
    "I could forgive the hare for eating the end of my loaf if it would leave me the end of the sentence.",
    "I can see how the fox manages the key. I can’t see how he manages to look so unconcerned about his tail.",
    "If I had two beads I’d offer the second one to the swan in the water. I expect they get mixed up at dinner.",
    "I’d turn the nut very slowly. I want to see what the brass fist has been keeping for me.",
    "At a rivet a cup, I could have a good stout roof by the time that wren’s had enough tea."
  ];
  const pier=[
    "An inch of water for every stair. I wonder how tall you’d have to be to rest your chin in that life belt.",
    "I’d like to put a mark on the dial for the size of a swallow. Then we could measure the street in mouthfuls.",
    "I’d put a penny on the high side of the quay and keep the rest in my pocket till it came level.",
    "I’d have a word with the third horn in private. I’ve a question about the other two.",
    "I think the salt knows more about that leaf than the tree does. It’s taken the trouble to copy every vein.",
    "Two left gloves. If somebody would lend me their left hand we could carry that hot shovel between us.",
    "If I stood well back from the water, would the woman on the busy side of the street still be able to see me?",
    "The boat’s got a seat and the suitcase has gone on ahead. I wonder who’s going to carry whom at the other end.",
    "I’d like to pay with the penny that’s exactly my age. We could compare the wear round our edges first.",
    "I’d know my cup in a harbour full of them. There’s a little nick where the inside of my finger goes.",
    "I’d let the white roses comb the wake out behind me. What a lovely smooth way to arrive.",
    "I wonder if I could get a boat home by writing the address underneath it, where the water could read it.",
    "If the branches can lock themselves together I don’t see why I couldn’t let them out again with my little finger.",
    "I’d like to go for a turn in the upside down boat. I could look straight up at the bottom of the harbour.",
    "I’d leave the ropes alone and let the water ring the bells. It ought to know when the boat’s due.",
    "I’d trust the weather vane under the water. It’s got a good many more stars to steer by."
  ];

  // The same people and objects recur in the atlas on the way down.
  const local=[
    ["ferryman","gull","navy","oars","button","Eda","tar","ferry","chalk dust","cargo hooks","boat hook","dock passes"],
    ["stoker","cloud","cream","boilers","stopper","Kit","starch","laundry","soot","pressure dials","pipe wrench","steam permits"],
    ["dredger","pike","brown","chains","pebble","Jo","reeds","dredge","river mud","weighing pans","sample scoop","clay seals"],
    ["listener","shell","mauve","horns","needle","Clem","honey","vault","felt lint","listening tubes","tuning fork","wax cylinders"],
    ["raker","leaf","lilac","rakes","seed","Max","brine","orchard","salt","brine troughs","raking fork","salt cakes"],
    ["typist","sun","black","carts","marble","May","smoke","coal yard","coal dust","loading chutes","coal shovel","shift tokens"],
    ["porter","moon","silver","wheels","pin","Rue","soap","ward","silver leaf","black mirrors","polishing pad","mirror shards"],
    ["conductor","star","red","trains","coin","Oren","grease","terminus","rust","signal lamps","ticket punch","return tickets"],
    ["grocer","pear","gold","scales","pip","Vi","oranges","market","brass dust","folding stalls","balance scale","copper coins"],
    ["potter","molar","white","cups","tooth","Anne","cloves","kiln","white clay","fire doors","glazing brush","porcelain teeth"],
    ["gardener","rose","green","sluices","thorn","Lou","mint","weir","green slime","spill gates","pruning knife","seed packets"],
    ["printer","hare","blue","presses","crumb","Tess","paste","mill","wet pulp","drying frames","paper knife","folded notes"],
    ["locksmith","fox","grey","keys","key","Ren","iron","forge","iron filings","hanging locks","round file","blank keys"],
    ["blower","swan","honey","tongs","bead","Otto","wax","furnace","glass dust","annealing ovens","blowpipe","glass beads"],
    ["founder","fist","bronze","bells","nut","Ivo","tallow","foundry","casting sand","suspended bells","mallet","tuning weights"],
    ["roofer","wren","rust","gutters","rivet","Eve","tea","roof shed","copper oxide","rain gutters","soldering iron","copper nails"]
  ];
  const street=[
    "I wonder which side of the line I’m meant to stand on. I’d need a bit of @residue to mark the good side.",
    "If I pieced the broken @tokens together, I could try them against the shape of that gap.",
    "I’d run two fingers up behind the @fixtures and see if I could change the tune.",
    "I think I could make the @tool reach the bench if I borrowed one link from the chain at the other end.",
    "I’d sooner have the old @tokens in the wall than a plaque with the builder’s name. You can tell what the job cost.",
    "I do hope whoever mended the @tool has a spare lace for the walk home.",
    "There ought to be a ring exactly the width of the clean place in the @residue. I wonder who’s got it.",
    "That’s my hand on the lid. I’d know the way my thumb goes round the @tool anywhere.",
    "If those four @tokens stay in the grate I can draw the river with four islands in it.",
    "I’d want a good long piece of string tied to my waist before I went past the last of the @fixtures.",
    "I do like that sleeve on the @tool. Just the place to wipe your nose when you’ve got both hands full.",
    "I wonder how many coats of paint I’d have to take off to find the very first count of @tokens.",
    "A whole box of @tokens to tell you which way the wind blows. I’d have thought one would do.",
    "I’d recognise the hot screw by the clean ring round it. I wonder how long it takes to burn off the @residue.",
    "I wonder what they’d give me for the @tool if I brought along the case as well.",
    "Suppose I put my foot on that brake and let the @fixtures get a little way ahead of me.",
    "I’d sew a second pocket inside the first. That way you could go on losing @tokens for years.",
    "I’d like to ask the voice under the drain to give the @tool a little push. Just enough to say yes.",
    "I can almost feel the weight of those @tokens from the little dents round the tray.",
    "If I pulled the cord very gently, could I get the @tool to clear its throat?",
    "I wonder if I could tell which way the fan went round from the streaks of @residue on the wall.",
    "I’d be quite glad to see the underside of the @fixtures without having to stand on my head.",
    "My old number on a box of @tokens. I wonder how much of my room they managed to get inside.",
    "Two turns round the @fixtures in bare feet. I’d like to know where the shoes went.",
    "I’d turn the pages backwards till I got to the day they put the @fixtures in.",
    "I’d love a pair of wings that colour. I’d have to keep quite still against the @residue.",
    "I think the bolt was put there specially to hold the drawing of the @tool.",
    "If I handed the @tool up through the grate, what would come down in exchange?",
    "A whole cart of @tokens and only three wheels. I’d have to walk alongside and be the fourth.",
    "Two sizes of @tokens. I’d like to see if the little ones grow as they cool.",
    "I’d draw the handle back in with @residue, a little lower this time."
  ];
  // Each entry names its object as well as responding to the detail or
  // reverse view. The room title is stable when deck layouts rotate.
  const below={
    "Stair Post":"I’d knit the rest of the ladder a @colour sleeve. You need your hands rather more on the way down.",
    "Parcel Run":"I wonder if there’s a little @emblem on the wheels, or if the grease remembers what shape to make.",
    "Gum Room":"If I could fish the @tip out of the paste I’d have enough glue to put all those notices back up.",
    "Late Box":"I’d like to put a letter in that upright bag and see if the night @job comes home inside it.",
    "Foreign Desk":"I’d have a terrible job drawing a frontier through the @station. Where do you put the customs man?",
    "Seal Forge":"I’d wear a wax @emblem in my lapel till somebody took the trouble to open me.",
    "Returns":"I think there’s room inside the smallest @station for a still smaller parcel. I’d start by folding the stamp.",
    "First Delivery":"I’d like @first to sign for my breakfast a day early. I could go to sleep knowing exactly what was in it.",
    "Long Window":"I’d breathe round that little @emblem on the pane and leave it a clear patch to look through.",
    "Address Mill":"I wonder how much paper it takes to write the whole of the @job’s name, including the curl at the end.",
    "Lost Mail":"All those stamps with @first on the back. I’d have to lick somebody’s name to send a letter.",
    "Hearing Booth":"I’m trying to imagine saying something into a tube that tastes of @scent. It would come out quite differently.",
    "East Counter":"I could send my thumb to the @station overnight. The difficulty would be getting it to write back.",
    "Extra Weight":"I wonder how crooked you have to bend the spoon before it weighs as much as a @tip.",
    "Safe Keeping":"I think I’d put my hand through the wire and see who’s on the other end of that @colour cuff.",
    "Night Train":"I’m glad @first put a cushion on the seat. It’s a long way to go with your back to the ceiling.",
    "Dead Letters":"I wonder how old the @job will be when the reply to that school letter comes.",
    "Copy Office":"I’d like a pen that could do my share of the writing for the weight of a @tip.",
    "Letter Bath":"I’d strain the ink through my handkerchief before it got to the @station. There might be a word in it for me.",
    "Itineraries":"Twice round the @station and home to a chair. I could wind a whole holiday on a cotton reel.",
    "Remittances":"Six minutes payable to @first. I’d ask for mine in small change, to spend on the way home.",
    "Blank Stock":"I wonder if I’d know how to write @first backwards by the end of the first bale.",
    "Hand Sort":"I’d go round to the back of that house and stand very flat behind the last @colour doll.",
    "Stamp Clock":"A day called @first. I hope there’s a long afternoon in it. I’d be sorry to miss it for a nap.",
    "Open Sack":"I’d let the @tip stay in the seam. It must have taken ages to sew round it.",
    "Writing Room":"I could write a whole letter without looking round if I knew who smelled of @scent on the other side.",
    "Route Table":"I’m so little on this table that a @tip will do for the light above my bed.",
    "Registered Mail":"I wonder what’s worth two locks and a rip in the @job’s best coat. I’d start with the loose page.",
    "Window Seat":"I could fit the @station inside the ring from my cup. I’d have to be very careful where I put it down.",
    "Penny Post":"A penny for a breath of @scent. I wonder what comes out if you put your mouth to the slot and blow back.",
    "Changing Hands":"I’d like to try on the glove with the @tip in its thumb. I might recognise the shape of the hand.",
    "Last Collection":"I’d send @first a card just narrow enough to slip through the crack under that shutter.",

    "Valve Stair":"I’d like to put my wrist beside the painted one and see how far up my sleeve the name @first would go.",
    "Deep Intake":"I could keep time to the pump by following the little jumps that @tip makes.",
    "Crust Gauge":"I wonder if I could read the second dial in a spoon. I’d look for the @emblem first.",
    "Surge Tank":"I’d put a pencil against the top of the tower and let it draw the way to the @station.",
    "Blind Elbow":"I wonder how many bolts @first listened to before putting a cross beside the best one.",
    "Priming Room":"I’d leave the @tip in the spare jug. You could tell which one was empty by the rattle.",
    "Test Channel":"I’d put a scrap of paper in the cabin and ask the @station for a receipt for one passenger.",
    "Sump Well":"I’d give a good deal to know how the @job got down after hanging the stool up there.",
    "Bypass":"I’d follow the smell of @scent to the new pipe. It’s the one place still in need of a name.",
    "Cooling Fan":"I could use the @colour tie to tell which half of a turn to listen to.",
    "Handwheel":"I wonder how the @job gets through washday with a pair of socks on every other spoke.",
    "Standpipe":"I’d put the zero at the bottom of my own bed. Then if the @tip began to float I’d know when to get up.",
    "Flood Store":"I’d like to send the little canvas raft to @first without unfolding it. The name’s already on the front.",
    "Chain Drive":"I reckon I could empty the @station by turning that chain the other way. A teaspoon at a time.",
    "Clarifier":"I wonder how @first managed to write a whole name from underneath the tank. My arm would be tired by the K.",
    "Sounding Line":"I’d be glad of a second hair on that reel. A @tip is a lot to hang on one.",
    "Cold Jacket":"I’d put my hands in the @job’s pockets and see how far along the pipe I could feel the heat.",
    "Runoff":"I’d ask @first to paint the warning on the other side as well. It’s a bit late once you’re through.",
    "Safety Float":"I’d draw a little @emblem on the cork so the bottle could go across with the others.",
    "Boiler Feed":"I’d like to know if the picture of the @station steams up at the same time as the shaving mirror.",
    "Relief Pipe":"I think I could persuade @first to let the whistle have one little note. I’d put the wool straight back.",
    "Drip House":"I wonder what the @job puts on to go to work while both boots are busy.",
    "Low Pressure":"I’d like to know which end of @first disappears first when the balloon lets out its breath.",
    "Bucket Lift":"I’d put my hand out of that @colour door to let the other buckets know I was at home.",
    "Mixing Vat":"Yesterday’s @station on a saucer. I’d keep the skin off today’s as well and see where the edges fit.",
    "Tide Clock":"I wonder how long the little @job under the dial has been waiting for the minute hand to turn into a boat.",
    "Wash Tunnel":"I’d count the @colour tiles along the curve and work out how much of the tunnel I could reach to clean.",
    "Test Tap":"I wonder which cup the @job keeps for visitors. The one on the longest string, I hope.",
    "Oil Trap":"I’d lower a @tip through the film of oil on a thread and see what colour it came back.",
    "Piston Bed":"I can picture the @job taking that cap off the piston at the end of the shift and patting it into shape.",
    "Return Pipe":"I could make that painted @emblem go round and round till I had a whole row of them on my boots.",
    "Last Filter":"I’d let @first know about the @tip in the filter. There’s just time to catch it in a cup.",

    "Bed Stair":"I’d set my boots by the @job’s slippers. Whoever gets up first can choose which to wear.",
    "Early Call":"I wonder whether the @job wakes up to the bell or the sound of a stocking trying to ring.",
    "Milk Door":"I’d have to take the @tip out of the bottle to get the milk in. That’s a clever way of counting the deliveries.",
    "Quilt House":"I’d unpick one stitch beside the @station. It would be nice to leave a way out of the quilt.",
    "Last Supper":"One @tip on a dinner plate. I hope that’s how they mark the place for the second helping.",
    "Blue Hour":"I’d like to know how long it takes the light to cross the first letter of @first. Then I could time a little sleep.",
    "Family Silver":"I’d turn the pillow over on my side of the mirror and see if @first got the cool side too.",
    "End Window":"I’d roll the blind up halfway. I think the @station would look lovely with summer at one end and snow at the other.",
    "Darning Chair":"I’m trying to work out how long I’d have to grow my hair to knot the name @first under a chair.",
    "Bedside Cord":"If I pulled the little @emblem twice, would somebody know to bring two cups?",
    "Sleeper Car":"I’d open that bag just far enough to put a clean handkerchief in for @first.",
    "Evening Class":"I’d copy the @job’s signature with the mirror in front of me. That way I could watch someone else learn to write.",
    "Guest Room":"One uncovered chair with a cushion that smells of @scent. I wonder how long they expect the visitor to stay.",
    "Shoe Rack":"I’d put the smallest pair of @colour shoes inside the biggest. It must be a long walk on those little soles.",
    "Letter Home":"I could find my way to @first by turning the portrait over. I’d want to read the letter first.",
    "Spare Cot":"If I had to wake @first at six I’d speak to the collar first, very quietly.",
    "Stocking Line":"I wonder how the @job gets a pay slip off the line without leaving half a week on the peg.",
    "Attic Light":"I’d leave the lamp on long enough to trace the @emblem on the ceiling, in case it was needed in the dark.",
    "Breakfast":"I could tell @first which cup the @job uses just by the size of the ring round that name.",
    "Linen Room":"I’d empty a little of the @residue out of the pillow. I like to be able to hear myself think.",
    "Sunday Best":"I think I’d leave the @colour carnation under the glass. There’s a whole Sunday pressed in there with it.",
    "Quiet Hours":"I’d let the @job’s key hang between the curtains. You’d hear it turn before you saw anybody come in.",
    "Soft Corner":"Six minutes to sew a pocket into a bedspread. I wonder how long @first spent choosing what to put in it.",
    "Understudy":"I could draw the @station with my eyes shut if I learnt to spell @first in dots.",
    "Night Bath":"I’d sit at the far end of the tub and try to float a matchbox past the @job’s knees.",
    "Single Bed":"I’d leave the @job the flat half of the pillow and take the side that smells of @scent.",
    "Storage Loft":"I wonder if @first knows what’s locked in the little trunk. There’s enough noise in it to fill the other eleven.",
    "Spare Face":"I’d put my chin under the brim of that hat and see what sort of a mouth @first has left me.",
    "Dressmaker":"I’d try on the @colour dress with the pins still in it if I could keep very still while they drew the hem.",
    "Waking Room":"I’d go round behind the cage to find out how a carved @emblem can make a noise like the @sounds.",
    "Watch Lamp":"I’d like a little light like the one over that bed. I could have dawn at the @station any time I liked.",
    "Goodnight":"I’d slide the @tip back over the word LAST. I’m quite willing to take another turn at the lamp."
  };

  const keys="job emblem colour sounds tip first scent station residue fixtures tool tokens".split(" ");
  function thought(r,d){
    if(r<16)return home[r];
    const site=(r-16)%31;
    let line;
    if(r>=512)line=below[rooms[r].name.slice(rooms[r].name.indexOf(" ")+1)];
    else if(site===1)return landmark[d];
    else if(site===16)return emblem[d];
    else if(site===23)return pier[d];
    else line=street[pattern(r)];
    return line.replace(/@([a-z]+)/g,(_,key)=>local[d][keys.indexOf(key)]);
  }

  // Read the ruler on the selected sheet. A forecast is only a forecast,
  // and the old line is only as old as the survey itself.
  function underfoot(r){
    const g=k=>read(k,r),down=g(236),mm=g(241),mark=g(242),kind=g(243);
    const floor=terrainNames[g(248)],to=down<0?"the outfall":name(down);
    const pick=lines=>lines[(r+g(238)+g(248))%lines.length];
    if(mm){
      if(mark-mm>=50)return pick([
        "That’s a long way down from the old line and there’s still "+mm+" mm over the "+floor+".",
        "I can see another "+(mark-mm)+" mm of wall on the scale. The floor’s still under.",
        "There’s a strip of wall "+(mark-mm)+" mm wide between the high mark and the water."
      ]);
      if(kind===3)return pick([
        "At "+mm+" mm I’d hold my book well clear of the water.",
        "I’d tie the loose end of my coat up. There’s "+mm+" mm of water over the "+floor+".",
        "I’d want a stick to find the "+floor+" under all that water. The gauge says "+mm+" mm.",
        "The water’s deep enough to send a little fleet towards "+to+"."
      ]);
      if(kind===2)return pick([
        "There’s water enough for a paper boat, bound for "+to+".",
        "I’d expect a good slap of water with each step on the "+floor+".",
        "That water would take the starch out of a trailing hem.",
        "If I spilt my ink in that water I could look for it at "+to+".",
        "I’d keep my sewing basket up off the "+floor+". The water stands "+mm+" mm deep.",
        "I wonder how much of the ceiling I’d see in "+mm+" mm of water.",
        "I’d lift my skirts a little at the door. The "+floor+" has disappeared under water.",
        "A string across the drain might catch me a present on its way to "+to+".",
        "My boots would come out cleaner than they went in. The water stands at "+mm+" mm.",
        "I’d like to float a candle stub over the "+floor+" and see how far the light gets.",
        "Would a cork make it all the way to "+to+" on this much water?",
        "I’d measure that water with my little brass ruler. There’s room on it for "+mm+" mm and a bit over."
      ]);
      return pick([
        "Just a film on the "+floor+". Enough to give a wet answer to a dry hand.",
        "A little damp underfoot. Even that much knows the way to "+to+".",
        "The gauge reads "+mm+" mm. Enough for a print of my sole.",
        "A thin wash over the "+floor+". I’d tuck my laces in.",
        "I’d put my book down on my lap. The "+floor+" is a little damp.",
        "That little trickle is on the first leg of a journey to "+to+".",
        "I wonder how many handkerchiefs it would take to mop up "+mm+" mm of water.",
        "A dab of damp on the "+floor+". I’d leave a warning for anybody in stockings.",
        "The damp would take the curl out of the map if I spread it on the floor.",
        "I could draw the way to "+to+" in that thin skin of water.",
        "There’s hardly enough water to wet a shoelace. The gauge can measure it just the same.",
        "I’d put a bit of blotting paper on the "+floor+" to take a print of the wet.",
        "I’d like to know how fast a drop could get to "+to+" with so little company.",
        "I’d hang the washing up high. Just a touch of damp on the "+floor+".",
        "Even a puddle "+mm+" mm deep gets a place on this map.",
        "One wet finger would take the measure of the water on the "+floor+"."
      ]);
    }
    if(mark>0)return pick([
      "Dry underfoot now. The high mark’s "+mark+" mm up the wall.",
      "The water’s gone off the "+floor+". I’d put a date against the old line.",
      "I’d leave that line alone. It says the water stood "+mark+" mm above a floor that’s dry again.",
      "The gauge is back at zero. I’d draw the old water in pencil."
    ]);
    if(g(250)>0)return pick([
      "Dry for the moment. The gauge expects water in an hour.",
      "I’d keep things up off the dry "+floor+". The hour ahead looks wet.",
      "Dry now. If the figures hold, there’ll be "+g(250)+" mm of water in an hour."
    ]);
    if(down<0)return "All the drains in the district lead to this one dry step.";
    if(g(247)>=80)return pick([
      "The floor’s dry and there’s a fine draught through the shaft. Good for airing sheets.",
      "A dry place to hang a shirt, if the wind from the ladder would let it stay put."
    ]);
    if(g(246)<12)return "Dry, by the gauge. I’d want a lamp to be sure of my footing.";
    if(g(246)>78)return "All that light on dry "+floor+". I could copy the map without a lamp.";
    if(g(245)>78)return pick([
      "A dry floor, and enough noise to make the "+floor+" dance.",
      "I’d have to shout to tell you it’s dry over the racket from "+name(g(257))+"."
    ]);
    if(g(244)>210)return "Warm air over dry "+floor+". I’d take my coat off.";
    if(g(245)<19)return pick([
      "Dry and quiet. I’d hear the first drop hit the "+floor+".",
      "I could put an ear to the dry "+floor+" and listen for "+name(g(257))+"."
    ]);
    if(g(240)===1)return "One way out for me and my wash water, if I ever get any. Straight to "+to+".";
    if(g(238)>8)return "I make it "+g(238)+" floors draining through this one, counting its own. Dry all the same.";
    return pick([
      "Dry underfoot. I’d send a marble towards "+to+" to try the slope.",
      "If I tipped out a cup on the dry "+floor+" it would run towards "+to+".",
      "I’d chalk a little arrow on the dry floor, pointing to "+to+".",
      "There’s a fall of "+(g(235)-read(235,down))+" cm to "+to+". I had to look it up. No water to tell me.",
      "Nothing on the gauge. I’d prick a hole in the map to show the drain to "+to+".",
      "I’d put the washstand on the side nearest "+to+". The floor’s dry enough for it now."
    ]);
  }
  return {placeName:name,placeVoice(r){
    if(!valid(r)||read(230)!==1)return "";
    return thought(r,read(231,r))+" "+underfoot(r);
  }};
})();
