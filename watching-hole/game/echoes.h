#ifndef WH_ECHOES_H
#define WH_ECHOES_H

/* Copper plates indexed by district (R01 = 0) and find (0..2).
 * Each inscription stands on its own. Keep the district order in sync with the atlas. */
static const char *const echoes[16][3] = {
    { /* R01  Chalk Quay */
        "The ferry rubbed a white stripe along the quay. You could count the passengers by the height of it.",
        "Ferryman's book. One passenger, K-09. Fare paid in chalk. Crossed out so hard the next six pages tore.",
        "I kept the chalk against the wall as I walked. For six steps I could hear water on both sides of me."
    },
    { /* R02  Steam Court */
        "At noon the laundry pipes used to play four notes. A woman upstairs would sing the fifth.",
        "Pipe survey. The fifth note persists with all four feeds shut. We traced it to a dent in the washroom door.",
        "I sang the laundry song. For the last word of the second verse I put in a rude one. A woman upstairs laughed."
    },
    { /* R03  Silt Exchange */
        "Lost property. One tin of peaches, still sealed. One spoon. A second spoon further down in the mud.",
        "We split the peaches down the seam. He always took the half with the rough little cup where the stone had been.",
        "I washed both spoons. I took both back to camp. It was a long time before I could eat a whole peach."
    },
    { /* R04  Whisper Vault */
        "Instructions for the night clerk. Put your ear to the thin end of the horn. Write down only what she says twice.",
        "Eleven pages of the same word in the clerk's book. By the last page it takes a lens to read it. Enough.",
        "I unscrewed the thin end of the horn. It made a very good funnel for filling my lamp."
    },
    { /* R05  Salt Orchard */
        "White branches grew along the leaks. When we were small we could tell which pipes were sick by the taste.",
        "Repair order. Leave the smallest leak alone. Someone has tied a black thread around its branch.",
        "I tied that thread yesterday so I could find my way back. I had to dig an inch into the salt to get it out."
    },
    { /* R06  Carbon Stacks */
        "The typist kept a sheet of blue carbon under every page. Even her shopping lists went downstairs in duplicate.",
        "Order for one door bolt, inside fitting. The top copy says DENIED. The blue one has a greasy thumbprint and a receipt.",
        "The bolt came wrapped in a shopping list. Soap. Onions. Something sweet for the girl who sleeps by the pipe."
    },
    { /* R07  Mirror Ward */
        "Bed nine complained the mirror kept her awake. The porter turned it to the wall. Bed nine slept through breakfast.",
        "A woman scratched a plan of the ward into the silver. There's my bed. There's the back of this mirror.",
        "I drew a little bed in the silver and put a woman in it. In the morning somebody had drawn the covers up."
    },
    { /* R08  Terminal Nine */
        "The ticket machine asks for a destination. Leave the line blank and it prints the place you miss most.",
        "My ticket says KITCHEN. There is a thumbprint in flour on the back where the conductor would punch it.",
        "She's called me in to supper twice. I'm waiting here by the kitchen door till she gets cross enough to use my name."
    },
    { /* R09  Brass Market */
        "Rates cut into the scale pan. A minute of daylight buys two needles. An hour buys the shutter off the stall.",
        "A hook on the end of the second hand has caught a thread of black wool. I look down at my cuff.",
        "I picked the wool free. The hand went round once. For a minute the market smelled of hot brass and oranges."
    },
    { /* R10  Porcelain Kilns */
        "Kiln three fired a hundred cups. All of them have the same chip in the lip. The mold is perfect.",
        "On the underside of each cup, in pencil, a different date. The one on my bench is tomorrow's.",
        "I took a file to one chipped cup. In the morning I ran my thumb round a hundred smooth rims."
    },
    { /* R11  Weir Gardens */
        "Garden log. We raised the weir a handspan. A row of drowned windows opened under the water.",
        "The curtains move when the pumps run. In the third window a pair of shears hangs from a string.",
        "I cut the string. Somewhere in the garden a blind fell shut. The shears are still in my hand."
    },
    { /* R12  Paper Mills */
        "Dry the pulp on the wire screens. Hold it up to a lamp before you write. Some of the old ink comes back.",
        "Under my map of the drains I can read a letter asking for a room with a door that locks from the inside.",
        "I copied the return address onto my map. To deliver a reply I'd have to walk this morning backwards."
    },
    { /* R13  Orchard of Keys */
        "The locksmith hung each key on the branch nearest the door it opened. In winter the bare trees rang like cutlery.",
        "One branch bends all the way to the floor. Every key on it carries a little tag stamped B5-02.",
        "I took the lock out of my door and put it in my pocket. Let them keep the keys."
    },
    { /* R14  Glassworks */
        "Inspection glass, batch 09-K. A small bubble survives each casting. Rejects go straight back into the furnace.",
        "Inside the bubble, under a lens, I can make out the lamp above my bench. The lamp is lit.",
        "I breathed on the glass. The mist cleared in a little circle where a thumb on the far side warmed it."
    },
    { /* R15  Bell Foundry */
        "We cast the night bell from the old speaking tubes. The first time we struck it everybody heard their mother's voice.",
        "Three strokes mean wait. In the margin of the score someone has pencilled in a rest that lasts until morning.",
        "All night I felt a steady pull on the rope. Just before dawn whoever had the other end let go."
    },
    { /* R16  Copper Roofs */
        "The roofers left one sheet of copper loose. Even in the lowest berths you could hear the rain on it.",
        "Maintenance log. Clear skies for eleven years. The tenants downstairs keep sending up their thanks for the rain.",
        "I found a tin of dried peas and a little crank by the loose sheet. Tonight I'll make it rain for as long as I like."
    }
};

#endif
