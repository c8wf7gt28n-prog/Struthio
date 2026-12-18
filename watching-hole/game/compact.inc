/* The district post. A ticket is reachable at two ends of one chute.
 * Always write to its original slot. An old save, a walk underground and
 * a hand at the street end must never produce three copies of a letter. */
enum { STREET_TICKET=675, STREET_DIAL=676, STREET_HOME=679, STREET_LIFT=680 };
/* In district order, at 06, 22 and 31. Each ticket is the paper half
 * of the little story cut into the copper beside it (see echoes.h).
 * The playthrough checks the spoken count against the actual stamp. */
static const char *const street_lines[48]={
    /* Chalk Quay */
    "One hole. A line of chalk runs through it. I come away with a white spot on my glove.",
    "Three holes. The ferryman went over my fare in pencil. He owes me a crossing.",
    "Two holes. Put an ear to either one and you can hear the same oar creak.",
    /* Steam Court */
    "Two holes. Peg marks along the top. They hang the post out with the washing.",
    "Three holes. I blow across them. The dent in the door pops out.",
    "One hole. Somebody upstairs has pencilled in a much ruder verse.",
    /* Silt Exchange */
    "One hole. The card smells of syrup. I have to peel it off the back of a spoon.",
    "Three holes. A little crescent of peach skin has dried across the middle one.",
    "Two holes. Under 'Place settings' someone wrote 'Keep both.'",
    /* Whisper Vault */
    "One hole. I can just get the thin end of the horn through it. The clerk takes a breath.",
    "Three holes. A fleck of ink in the last one. I can make out the tail of a very small g.",
    "Two holes. Lamp oil makes the card clear. I can see the bones of my hand.",
    /* Salt Orchard */
    "One hole. On the back, in a child's hand, a recipe for snow.",
    "Three holes. There's a knot of black thread on the wrong side of the paper.",
    "Two holes. I have to lick the salt off to find the second.",
    /* Carbon Stacks */
    "Two holes. I lay a finger on one. A blue fingertip appears on the other.",
    "Three holes. Through the blue copy I can read the width of my door.",
    "One hole. A boiled sweet in a blue wrapper falls into my palm.",
    /* Mirror Ward */
    "Two holes. Someone's brought breakfast. Two perfect circles of toast.",
    "One hole. It fits over the little bed on the plan. I turn the card so she can see the window.",
    "One hole. A corner of blanket sticks through. I tuck it in.",
    /* Terminal Nine */
    "Two holes. The conductor's written 'Return when ready.' I check both sides for a date.",
    "Three holes. A puff of flour comes out of the punch. I sneeze into my sleeve.",
    "Three holes. The first three letters of my name are missing. I know the rest.",
    /* Brass Market */
    "Two holes. A needle threaded through each. Someone spent a whole minute on me.",
    "One hole. The market clock loses a second each time I put my thumb over it.",
    "One hole. A curl of orange peel, dry enough to light the stove.",
    /* Porcelain Kilns */
    "Two holes. The punch has left a sharp little lip. I file it down with my nail.",
    "Three holes. Hold the ticket round a cup and the date shows through.",
    "Two holes. White dust on my thumb. A hundred little half moons in the tray.",
    /* Weir Gardens */
    "One hole. A square of wet muslin patches it. I lift the curtain.",
    "Three holes. The last has a frilled edge. Someone cut that one by hand.",
    "Three holes. I thread the loose string through them. Now I can tie the shears shut.",
    /* Paper Mills */
    "One hole. I hold the card up. Light brings out the word 'Please' in an older hand.",
    "Three holes. A pencil line joins them. The long way round, past my door.",
    "One hole. The postmark is this morning. The ink is still wet enough to take my print.",
    /* Orchard of Keys */
    "One hole. A little brass ring worn thin on the side that faced the wind.",
    "Two holes. I rub the tag against the card. My room number comes up backwards.",
    "Two holes. I've spent years looking for a pocket with a good lining.",
    /* Glassworks */
    "Three holes. A glass bead rolls out. The workman has written 'Spare bubble' on the back.",
    "Two holes. Through one I can see the lamp. Through the other I can see myself looking up.",
    "Two holes. I put my thumb over one. The other goes dark. I take mine away first.",
    /* Bell Foundry */
    "One hole. A curl of brass catches on my cuff. I hear somebody telling me to stand still.",
    "Three holes. A long clean stretch of paper after them. Plenty of room to sleep.",
    "Three holes. A bit of rope comes up with the ticket. The end is warm.",
    /* Copper Roofs */
    "Two holes. I put the card against the roof. A drop on my nose, then one on my lip.",
    "One hole. Eleven years of weather reports on a card the size of my palm.",
    "One hole. Just wide enough to let a pea through. I try it. Someone downstairs applauds."
};
static int street_desk(int district){
    return district<0||district>=16 ? -1 : 16+31*district;
}
static int street_area(int room){
    int slot=plate_at(room);
    return slot<0 ? -1 : 3*((room-16)/31)+slot;
}
static int compact_read(const wh_world *w,int what,int id){
    (void)w;
    if(what==112){
        static const int offset[]={5,21,30};
        return id<0||id>=48 ? -1 : street_desk(id/3)+offset[id%3];
    }
    if(what==113)return street_area(id);
    if(what==114)return street_desk(id);
    return -1;
}
static int compact_allowed(int cmd,int r){
    if(!bit(HOME)||r>=512)return 0;
    if(cmd>=STREET_LIFT&&cmd<STREET_LIFT+16)
        return night_allowed(MAIL_LINE+cmd-STREET_LIFT,r);
    if(r<16)return 0;
    if(cmd==STREET_TICKET){
        int a=street_area(r);
        return a>=0 && night_allowed(TAKE_TICKET,night_site(a));
    }
    int d=(r-16)/31;
    if(r!=street_desk(d))return 0;
    if(cmd==STREET_HOME)return night_allowed(MAIL_HOME,EXCHANGE(d));
    return cmd>=STREET_DIAL&&cmd<STREET_DIAL+3&&night_allowed(SEND,EXCHANGE(d));
}
static const char *compact_act(int cmd){
    const int r=live.kasandra.room;
    elapsed(cmd>=STREET_HOME?12:1);
    if(cmd==STREET_TICKET){
        int a=street_area(r);
        night_act(TAKE_TICKET,night_site(a));
        return street_lines[a];
    }
    if(cmd>=STREET_LIFT){
        arrive(street_desk(cmd-STREET_LIFT));
        return "The cage stops level with the pavement. I have to lift the shutter a little to get my coat out.";
    }
    int d=(r-16)/31,desk=EXCHANGE(d);
    if(cmd==STREET_HOME)return night_act(MAIL_HOME,desk);
    const char *report=night_act(SEND+cmd-STREET_DIAL,desk);
    if(!night_solved(&live,d)&&!progress(&live,d))
        return "The wheel runs backwards. My thumb has left a grey oval on the first line of the slip.";
    return report;
}
