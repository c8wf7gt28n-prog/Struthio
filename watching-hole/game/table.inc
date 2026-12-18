/* The Fourth Place. Room 10 has never held an object. The first two
 * chapters determine the seating. Then we record only what was handled.
 * 0..3 scene, 4..6 held, 7..10 laid, 11..12 quiet, 13..15 calls home. */
#define TABLE_LOG 10
static unsigned setting(const wh_world *w){return w->state[TABLE_LOG].object_bits;}
static int sitting(const wh_world *w){return setting(w)&15;}
static int in_hand(const wh_world *w){return (setting(w)>>4)&7;}
static int laid(const wh_world *w){return (setting(w)>>7)&15;}
static int table_quiet(const wh_world *w){return (setting(w)>>11)&3;}
static int calls_home(const wh_world *w){return (setting(w)>>13)&7;}
static void lay(unsigned n){set(TABLE_LOG,WH_F_OBJECT_BITS,(int)n);}
static int seat_for(const wh_world *w,int j){
    if(j<0||j>3||sitting(w)<4)return -1;
    const int first=trail(w)/1000-1,step=((sheet(w)>>9)&3)==1?1:3;
    const int around[]={0,1,3,2};
    return (first+step*around[j]+4)&3;
}
static int supper(const wh_world *w){return voyage(w)&1;}
static int table_picture(const wh_world *w){
    switch(sitting(w)){
    case 1:return supper(w)?273:274;
    case 2:return 275;
    case 3:return 276;
    case 5:return 276+in_hand(w);
    case 6:return 281;
    case 7:return 282;
    case 8:return 283;
    case 9:return 284;
    case 10:return 285;
    case 11:return 286;
    case 12:case 13:
        if(calls_home(w)>0){
            const int pictures[]={287,288,281,287,288,285,286,287};
            return pictures[calls_home(w)];
        }
        return 287;
    default:return -1;
    }
}
static int table_read(const wh_world *w,int k,int id){
    switch(k){
    case 81:return sitting(w);
    case 82:return in_hand(w);
    case 83:return laid(w);
    case 84:return seat_for(w,id);
    case 85:return table_picture(w);
    case 86:return table_quiet(w);
    case 87:return calls_home(w);
    default:return -1;
    }
}
static int table_allowed(int cmd,int r){
    int s=sitting(&live),held_item=in_hand(&live);
    if(!bit(HOME)||voyage(&live)<11)return 0;
    if(cmd==INVITE)return !s&&(prior_rules||!r||(voyage(&live)>=12&&aboard(&live)));
    if(r)return 0;
    if(cmd==PLANK)return s==1;
    if(cmd==LOOK_GLASS)return s==2;
    if(cmd==SET_TABLE)return s==3||s==5;
    if(cmd>=PICK&&cmd<SEAT)return s==4 && held_item!=cmd-PICK+1 && !(laid(&live)&(1<<(cmd-PICK)));
    if(cmd>=SEAT&&cmd<SIT)return s==4 && held_item && !(laid(&live)&(1<<seat_for(&live,cmd-SEAT)));
    if(cmd==SIT)return (s==4 && laid(&live)==15)||s==6;
    if(cmd==TAP_GLASS || cmd==LEAVE_DARK)return s==7;
    if(cmd==ANSWER)return s==8 || (s==9 && table_quiet(&live)==3);
    return cmd==RETURN_TABLE && (s==10||s==11);
}
static const char *table_memory(const wh_world *w){
    switch(in_hand(w)){
    case 1:
        if(FLAGS(w)&KEPT)return "The night you drew the cloth I sang into this bit of wool. Eight sings me the next verse. I didn't know there was one.";
        if(FLAGS(w)&SAW)return "That night there was a pin of light on the blanket. When I moved my knee it followed. See the little star? I sewed it where the light stopped.";
        return "'Who folded my blanket?' Eight puts a finger through the scorch. 'You used to suck this corner. You'd wear a good one through in a week.'";
    case 2:
        if(adr(w)&1)return "Eight holds up the spoon. In the bowl I can see her key turning in the lock. I close my hand round the copy in my pocket. It's turning too.";
        return "Eight lays her key in the bowl of the spoon. 'I came back for this.' I push the key towards her. 'No, you fool.' She takes the spoon.";
    case 3:return supper(w)?
        "Ten floats her boat in the gravy. A jet of brown comes up through the punch hole. 'Every time,' she says. 'I shall write to the company.'":
        "A boat made out of a timetable. Ten creases it with her nail. 'The ticket burnt for ages. Did you know you can read right through a flame?'";
    case 4:
        if(FLAGS(w)&BELL_ANSWER)return "Same screw, same bit of lining. You answered me on this once. I unhook the screw. Put your mouth to your end when you're ready. I'll hold mine still.";
        if((w->state[LOCK_BITS].object_bits&3)==3)return "I take the sign off my lock and wind the thread round it. The lettering shows through. If I want the room to myself I only have to turn it over.";
        if(letter_count(w))return "I unwind a length of string from the letters. I'd put your name on the cup if I knew it. A ring will have to do. You can put your finger through.";
        return "I pull a thread from my lining and tie it round the screw. At the other end, something takes up the slack. There. Your cup.";
    }
    return "";
}
static const char *after_supper(const wh_world *w){
    switch(calls_home(w)){
    case 0:return sitting(w)==12?
        "I leave the blanket open so the pipe can warm the inside. Before bed I darn the burnt corner in blue. I leave a gap in the stitches for your thumb.":
        "I leave the blanket open so the pipe can warm the inside. There's a bit of cold in the middle, just the size of a hand. I fold it in.";
    case 1:return (FLAGS(w)&ROOF)?
        "I've got the crank set just right. Rain on the roof, a dry patch under the chimney wide enough for two. Come and sit.":
        "Up on the roof it rains for nine seconds every time Ten goes under the bridge. She's gone round twice for me.";
    case 2:return "We've been arguing about you all evening. When you leave the room, which of us gets small?";
    case 3:return ((sheet(w)>>9)&3)==1?
        "Eight makes me do up my coat all the way to the neck. 'There,' she says. 'You missed the very same button.'":
        "I teach Eight how to darn. She sits with her hands in her lap for six minutes. 'I know,' she says. 'I liked watching you.'";
    case 4:return "I tried your end of the cup. I heard rain a good minute before the first drop hit my hand. Is it always so early where you are?";
    case 5:return supper(w)?
        "Ten's given the boat a second coat of paint. A blue so dark I have to take her word for it. She says to come back at noon.":
        "Three short blasts from the river. Ten wants her breakfast in a bag. I put a hot potato in each of her gloves.";
    case 6:return "Shh. Eight talks in her sleep. Last night she gave me the address of a house where I once lost a tooth. I'm waiting for the bus number.";
    default:return "A hole in the blanket, a hole in the wall. I could mend either. I put the needle back.";
    }
}
static const char *table_line(const wh_world *w){
    static const char *const objects[]={
        "Four places. Four things on the bed. If you know whose they are, show me.",
        "The corner's stiff with soot. I used to sleep with it against my mouth.",
        "A dent in the handle where it caught under the door. She takes two sugars.",
        "A little boat. Whoever made it has put a chimney on the wheelhouse and pinched the end flat to keep the rain out.",
        "A cup on a string. I follow the thread with my fingers right up to the place where it goes through the wall."
    };
    switch(sitting(w)){
    case 1:return supper(w)?
        "Three spoons, three cups. I put the kettle down. A fourth cup rings in the cupboard. I take it out and it rings again in my hand.":
        "Ten pulls up under my window with a chair lashed to the roof. 'You said there'd be three of us.' She looks straight past me. 'I miscounted.'";
    case 2:return (adr(w)&1)?
        "We fetch a longer plank. Eight holds her end up while I kick the beds apart. 'How much room do you think they'll need for their knees?'":
        "Eight comes in backwards with a plank. 'Take the other end.' We lay it across both beds. She's already marked out four places.";
    case 3:return "Steam clouds the glass. Three of us lean in to write our names. A little patch clears at the height of a mouth. On your side.";
    case 4:return laid(w)==15?"Eight draws up the last chair. The seat sinks a little. She takes her hand off the back. It stays down.":objects[in_hand(w)];
    case 5:return table_memory(w);
    case 6:return (w->state[7].object_bits&16)?
        "'What did you want most, when you were at that door?' Ten asks. 'For somebody to miss me.' Eight moves her chair closer.":
        "I tell them about the day I nearly got out. How I'd got as far as putting my coat on. 'Where were you going?' says Ten. I point at your chair.";
    case 7:return (FLAGS(w)&SAW)?
        "I used to dress behind the door because of you. Tonight I want to know one thing. When I get this close, do you move back?":
        "I thought if I got out I'd be where you are. Then I tried to picture the walk from your chair to your door. I can't get past your knees.";
    case 8:return "Your knock comes through the wood under my elbow. Eight takes her feet off the spare chair. 'Sorry,' she says.";
    case 9:
        if(table_quiet(w)==3)return "Something stirs under the cloth. I put my ear to it. For once I'm the one who gets to hear somebody fall asleep.";
        if(table_quiet(w)==2)return "A spoon slips off the plank. I put out a foot to stop it rattling. Two other feet are there already.";
        if(table_quiet(w)==1)return "A chair creaks. I take my weight off mine. It goes on creaking.";
        return "Three taps. Wait. I draw the wool over the glass. 'Shall I leave a light on for you?' I turn the lamp to face the floor.";
    case 10:return "I lift your cup. There's a wet ring underneath. I keep my hand over it till Eight finds a pencil. We get most of the way round before it dries.";
    case 11:return "I wake with my head on the table. Somebody's folded the blanket round my shoulders. The burnt corner is sticking through to your side.";
    case 12:case 13:return after_supper(w);
    default:return "";
    }
}
const char *table_note(void){return table_line(current());}
static const char *table_wait(int minutes){
    int n=table_quiet(&live)+minutes;
    lay((setting(&live)&~(3u<<11))|((unsigned)(n<3?n:3)<<11));
    return table_line(&live);
}
static const char *call_home(void){
    unsigned n=calls_home(&live)%7+1;
    lay((setting(&live)&~(7u<<13))|(n<<13));
    return after_supper(&live);
}
static const char *table_act(int cmd){
    unsigned bits=setting(&live);
    int s=sitting(&live),item=in_hand(&live);
    elapsed(cmd==INVITE?7:1);
    if(cmd==INVITE && live.kasandra.room)arrive(0);
    focus(0);
    if(cmd==INVITE)s=1;
    else if(cmd==PLANK)s=2;
    else if(cmd==LOOK_GLASS)s=3;
    else if(cmd==SET_TABLE){s=4;item=0;}
    else if(cmd<SIT){
        if(cmd<SEAT)item=cmd-PICK+1;
        else if(seat_for(&live,cmd-SEAT)!=item-1){
            static const char *const hints[]={
                "'That's mine.' I show them where I picked my name out of the hem. You can still read Kas if you stretch it.",
                "Eight holds her hand out under the table. Even in the dark I can see the space she's left between her fingers for the handle.",
                "Ten turns the boat round. 'I won't have her pointing upstream.'",
                "The string won't reach that far. I draw it taut against the glass."
            };
            return hints[item-1];
        }else{
            bits|=1u<<(6+item);
            s=5;
        }
    }else if(cmd==SIT)s=s==4?6:7;
    else if(cmd==TAP_GLASS)s=8;
    else if(cmd==LEAVE_DARK)s=9;
    else s+=2; /* Both replies and both homecomings advance in parallel. */
    lay((bits&~127u)|(unsigned)s|((unsigned)item<<4));
    return table_line(&live);
}
