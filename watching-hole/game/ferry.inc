/* The Night Ferry. A dynamic second way to reach 16 existing rooms.
 * Store only journalled integers. Derive all water gates from the selected
 * minute, not the browser or a random stream. No v6 turn writes these words. */
#define LOG_FERRY 1
#define LOG_PORTS 5
enum { BERTH_SHIFT=4, SOUND_SHIFT=9, GUESS_SHIFT=12, QUIET_SHIFT=20 };
static unsigned sailing(const wh_world *w){return w->state[LOG_FERRY].object_bits;}
static int voyage(const wh_world *w){return sailing(w)&15;}
static int dock(const wh_world *w){return (sailing(w)>>BERTH_SHIFT)&31;}
static int wharf(int pier){return pier>0 && pier<=16?39+(pier-1)*31:-1;}
static int aboard(const wh_world *w){return wharf(dock(w))==w->kasandra.room;}
static int mooring(int room){
    return room>=39 && room<512 && (room-39)%31==0?1+(room-39)/31:0;
}
static int witness(int p){return p==4?1:p==11?2:p==15?4:0;}
static int heard_at(const wh_world *w){return (sailing(w)>>SOUND_SHIFT)&7;}
static int hush(const wh_world *w){return (sailing(w)>>QUIET_SHIFT)&15;}
static int sea(const wh_world *w){return (w->minute/15)&1;}
/* 0 low only, 1 high only, 2 both. East and south passages, by
 * origin. The same lock is used on a return journey. */
static int water_gate(const wh_world *w,int a,int b){
    static const uint8_t east[]={2,1,0,2,0,1,2,0,1,2,0,2};
    static const uint8_t south[]={0,2,1,2,1,0,2,0,2,1,0,1};
    if(a<1||b<1||a>16||b>16)return -1;
    if(b<a){int t=a;a=b;b=t;}
    int code;
    if(b==a+4)code=south[a-1];
    else if(b==a+1 && a%4)code=east[(a-1)/4*3+(a-1)%4];
    else return -1;
    return code==2 || sea(w)==code;
}
/* The old first crossing selects one of four bunks. The way Eight got
 * her key and the first meeting at the door fix which end faces the bow.
 * Only the projections actually heard by Kas are exposed in readout 72. */
static int berth_code(const wh_world *w){
    int first=trail(w)/1000;
    return first?(((first-1)<<1) | ((adr(w)^((sheet(w)>>9)&1))&1)):0;
}
static int port_image(int p,int detail){
    return (p<=8?241:257)+(p-1)%8+8*detail;
}
static int ferry_plate(const wh_world *w){
    int r=w->kasandra.room,v=w->state[r].view,s=voyage(w),pair=adr(w)&1;
    if(!r&&!v){
        if(s==1)return 229+pair;
        if(s==2)return 231;
        if(s==11)return 239;
    }
    if(!v&&aboard(w)){
        switch(s){
        case 3:return 232;
        case 4:return 233+pair;
        case 6:return -1;
        case 7:return 235;
        case 8:return 236;
        case 9:return 237;
        case 10:return hush(w)==10?238:236;
        case 12:return 240;
        }
    }
    int p=mooring(r);
    return p?port_image(p,v):-1;
}
static int ferry_read(const wh_world *w,int k,int id){
    switch(k){
    case 67:return voyage(w);
    case 68:return dock(w);
    case 69:return w->state[LOG_PORTS].object_bits;
    case 70:return sea(w);
    case 71:return heard_at(w);
    case 72:{
        int n=heard_at(w);
        return berth_code(w)&(((n&1)<<2)|(n&2)|((n&4)>>2));
    }
    case 73:return (sailing(w)>>GUESS_SHIFT)&255;
    case 74:return ferry_plate(w);
    case 75:return hush(w);
    case 76:return 15-w->minute%15;
    case 77:return water_gate(w,id/100,id%100);
    case 78:return wharf(dock(w));
    case 79:return mooring(w->kasandra.room);
    case 80:return witness(dock(w));
    }
    return -1;
}
static int ferry_allowed(int cmd,int r){
    int s=voyage(&live);
    if((adr(&live)&15)<12||!bit(HOME)||bit(CLOSED))return 0;
    if(s<=2)return !r && cmd==NIGHT_FERRY+s;
    if(s==11)return !r && cmd==SAIL_AGAIN;
    if(!aboard(&live))return 0;
    if(s==3)return cmd==WHEEL;
    if(s==4)return cmd==CAST_OFF;
    if(s==5||s>=13){
        if(cmd>=SAIL && cmd<TURN_TIDE)return water_gate(&live,dock(&live),cmd-SAIL+1)==1;
        if(cmd==TURN_TIDE)return 1;
        if(s>=13)return 0;
        if(cmd==LISTEN_PIER)return live.state[r].view==1 && (witness(dock(&live))&~heard_at(&live));
        return cmd==REGISTER && dock(&live)==8 && heard_at(&live)==7;
    }
    if(s==6)return cmd>=CABIN && cmd<BOARD_TEN &&
       !(sailing(&live)&(1u<<(GUESS_SHIFT+cmd-CABIN)));
    if(s==7)return cmd==BOARD_TEN;
    if(s==8)return cmd==PUNCH_FARE||cmd==PRIVACY;
    if(s==9||s==10)return cmd==FINISH_FERRY && (s==9||hush(&live)==10);
    return s==12 && cmd==SAIL_AGAIN;
}
static const char *ferry_sound(const wh_world *w){
    int code=berth_code(w);
    switch(dock(w)){
    case 4:return code&4?
        "The upper horn coughs. 'Upper deck. Mind your head on that beam. I've left a bit of mine on it.' I put my ear back to hear her laugh.":
        "'Lower deck,' she says. 'I can tell who's on the stairs by the way they come down.' A pause. 'Go back up. I'll do you.'";
    case 11:return code&2?
        "Her handkerchief's caught in the starboard gate. White thread on white cotton. I spread it over my black sleeve and out comes a daisy.":
        "I fish a handkerchief out of the port gate. There's a daisy sewn in the corner. On the back, where I leave a knot, she's made a second daisy.";
    case 15:return code&1?
        "Two blows close together. The rope runs to the stern. 'The screw turns under my bunk. Put your teeth together and you can hear it.' I can.":
        "One blow. The rope goes forward to the bow. 'In a swell the bed goes up first,' she says. 'I come along a bit later.'";
    default:return "";
    }
}
static const char *ferry_line(const wh_world *w){
    int pair=adr(w)&1, p=dock(w),s=voyage(w);
    switch(s){
    case 1:return pair?
        "Eight wakes me. 'Come and see who's getting off.' A boat draws up to a third-floor window. A woman steps out in her nightdress.":
        "I put the cup against the wall to hear Eight and get a sleeve full of cold tea. A voice I don't know says, 'One passenger left.'";
    case 2:return pair?
        "Eight tips my boot upside down. Out falls a ticket for the night ferry. Passenger Ten. Where the destination ought to be, my name.":
        "A ticket folded into the toe of my boot. Passenger Ten. The punch went straight through the leather. I've had a wet sock all day.";
    case 3:return pair?
        "The spare key fits the wheelhouse at Copper Roofs. Eight has brought two sandwiches. Without asking, she cuts each one into thirds.":
        "I go down to Chalk Quay alone. A saucer slides from side to side on the boatman's seat. Eight has sent the key round by water.";
    case 4:return pair?
        "Eight smooths the chart. 'A horn at the Vault, a scrap of cloth at the Weir, a rope at the Foundry. Mind the tide. It turns every quarter hour.'":
        "The wheel is warm. A note in Eight's hand. 'Listen at the Vault, the Weir and the Foundry. Tide turns every quarter hour. Eat something.'";
    case 5:
        if(w->state[w->kasandra.room].view && (witness(p)&heard_at(w)))return ferry_sound(w);
        if(w->state[w->kasandra.room].view)return "";
        if(p==8 && heard_at(w)==7)return "I can see the platform through her shoes. There's still a line for Ten in the register. All I need to get her aboard is the cabin number.";
        if(p==8)return "Terminal Nine. A suitcase stands upright in the rain. Three blanks beside the passenger's name. Deck, side, end.";
        return "";
    case 6:return "Eight brass numbers. I run a finger along the doors. Halfway down the row somebody puts a finger against the wood from inside and keeps pace.";
    case 7:return pair?
        "'She's got your eyes,' Eight says. 'Yours,' I say. The woman on the platform cups a hand to her ear. 'I've got very good hearing as well.'":
        "She lifts her case. Underneath, a dry patch of stone. A weed has grown round all four corners. 'I was beginning to think I'd have to unpack.'";
    case 8:return pair?
        "Eight hands her a third of a sandwich. 'If you punch that, what happens to you?' I tell Ten about the drawer. She puts the sandwich down. 'Give me ten minutes.'":
        "'Who gets off when I get on?' I tell her about Eight. Ten lays her palm across the jaws of the punch. 'Could I have ten minutes to think?'";
    case 9:return "The stub says REPLACE. I cover the first two letters with my thumb. PLACE. 'Very good,' says Ten. 'Now take your thumb off.'";
    case 10:
        if(hush(w)==10)return "When I come back the ticket's curling up in the stove. She's painted 10 on the wheelhouse door. A run of white paint joins the zero to the deck.";
        return (FLAGS(w)&SAW)?
            "I walk the length of the boat without looking round. I know how far you can see through a hole that size. Give her the whole ten minutes.":
            "I leave her the wheel and go aft. Halfway there I catch sight of her in the brass compass cover. I go back and hang my coat over it.";
    case 11:return pair?
        "Three cups on a plank across the two beds. Ten takes the middle. Long after the light goes out I can feel her counting us with her toes.":
        "Eight brings a third cup. We eat our supper with our knees touching. When the light goes out I count the spoons again by the feel of the handles.";
    case 12:return pair?
        "I ask Ten when she'll be home. 'I am home.' She leans out of the wheelhouse. 'Where do you two want dropping?'":
        "I ask Ten when she'll be home. 'I am home.' She leans out of the wheelhouse. 'Which window's yours?'";
    case 13:case 14:
        if(w->state[w->kasandra.room].view && (witness(p)&heard_at(w)))return ferry_sound(w);
        if(p==8 && !w->state[w->kasandra.room].view)return s==13?"Ten brings the cups back in a string bag. I hear them knock together well before I see her. There are four today.":"Ten rings the bell twice for home. There isn't a house in sight. She opens the wheelhouse door with her elbow.";
        return "";
    default:return "";
    }
}
const char *ferry_note(void){return ferry_line(current());}
static void ferry_record(unsigned bits){set(LOG_FERRY,WH_F_OBJECT_BITS,(int)bits);}
static const char *night_watch(int minutes){
    int n=hush(&live)+minutes;
    if(n>10)n=10;
    ferry_record((sailing(&live)&~(15u<<QUIET_SHIFT))|((unsigned)n<<QUIET_SHIFT));
    return n==10?ferry_line(&live):"I stay at the rail. Behind me, the sound of paper being folded. A pause. The edge of a nail drawn hard along the crease.";
}
static void tie_up(int p){
    arrive(wharf(p));
    set(LOG_PORTS,WH_F_OBJECT_BITS,live.state[LOG_PORTS].object_bits|(1u<<(p-1)));
}
static const char *ferry_act(int cmd){
    unsigned bits=sailing(&live);
    int s=voyage(&live);
    int p=dock(&live);
    const char *line9=NULL;
    if(cmd>=SAIL && cmd<TURN_TIDE){
        elapsed(15);
        p=cmd-SAIL+1;
        tie_up(p); /* Ordinary arrivals use the caption of the actual pier. */
    }else if(cmd==TURN_TIDE){
        elapsed(15-live.minute%15);
        line9=sea(&live)?"High tide. The water runs up the steps and waits on the landing.":"Low tide. The wall has grown a foot of black lace.";
    }else{
        elapsed(cmd==PIER||cmd==FINISH_FERRY||cmd==SAIL_AGAIN?7:1);
        if(cmd<=CAST_OFF){
            s++;
            if(cmd==PIER){p=(adr(&live)&1)?16:1;tie_up(p);}
        }else if(cmd==LISTEN_PIER){
            bits|=(unsigned)witness(p)<<SOUND_SHIFT;
            line9=ferry_sound(&live);
        }else if(cmd==REGISTER)s=6;
        else if(cmd>=CABIN && cmd<BOARD_TEN){
            if(cmd-CABIN==berth_code(&live))s=7;
            else{
                bits|=1u<<(GUESS_SHIFT+cmd-CABIN);
                /* A missed door tells us about a previous occupant. Never
                 * disclose an unheard clue or reuse the right cabin. */
                static const char *const empty_cabins[]={
                    "The number flips over. A freshly pressed collar hangs on a nail at the height of a man's neck. Nobody here. Try another door.",
                    "Empty. Somebody's pinned a train ticket to the pillow. I turn the number over.",
                    "No one. Two wet socks hang from the pipe, one small enough to tuck inside the other. I turn the number over.",
                    "The bed's made up. There's a penny under the sheet where a tooth ought to be. Wrong cabin.",
                    "I turn the number over. The only thing still breathing in here is a concertina.",
                    "No one here. A ring of keys rolls across the floor as we tip. I wait for it to come back before I turn the number over.",
                    "An empty bunk. The clock is wound and the alarm is set for the middle of the crossing.",
                    "Wrong door. Someone's written the first half of a shopping list on the wall. Milk, bread, a ladder."
                };
                line9=empty_cabins[cmd-CABIN];
            }
        }else if(cmd==BOARD_TEN)s=8;
        else if(cmd==PUNCH_FARE)s=9;
        else if(cmd==PRIVACY)s=10;
        else if(cmd==FINISH_FERRY){s+=2;if(s==11)arrive(0);}
        else if(cmd==SAIL_AGAIN){s+=2;if(!aboard(&live))tie_up(p);}
    }
    if(cmd!=LISTEN_PIER && cmd!=TURN_TIDE)focus(0);
    ferry_record((bits&~511u)|((unsigned)p<<BERTH_SHIFT)|(unsigned)s);
    return line9?line9:ferry_line(&live);
}
