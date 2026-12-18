/* The Second Address is nested under the Warm Wall. Its flags and the
 * route punched in Kas's card live in two unused, journalled object words.
 * No change to the fixed 2048-room layout or to earlier tape hashes. */
#define ADR_BOOK 4
#define ADR_TRACE 9
enum { BAY=4, TOOK=7, FITTED=11, RAN=15, STRUCK=19, POSTCARD=21 };
static unsigned adr(const wh_world *w){return w->state[ADR_BOOK].object_bits;}
static int trail(const wh_world *w){return (int)w->state[ADR_TRACE].object_bits;}
static int letterbox(const wh_world *w){
    static const int box[]={-1,1,5,13,8};
    int n=trail(w);
    while(n>9)n/=10;
    return box[n];
}
static int wing_view(unsigned b){
    int p=(b>>BAY)&7;
    if(!p)return 0;
    int flag=1<<(p-1);
    return ((b>>RAN)&flag)?3:((b>>FITTED)&flag)?2:((b>>TOOK)&flag)?1:0;
}
static int address_read(const wh_world *w,int k){
    unsigned b=adr(w);
    int s=b&15,p=(b>>BAY)&7;
    switch(k){
    case 57:return s;
    case 58:return p;
    case 59:return (b>>TOOK)&15;
    case 60:return (b>>FITTED)&15;
    case 61:return trail(w);
    case 62:return (b>>STRUCK)&3;
    case 63:
        if(w->kasandra.room || w->state[0].view || !s)return -1;
        if(s==4 && p)return 185+4*(p-1)+wing_view(b);
        if(s==5)return -1; /* live bridge diagram */
        return s<5?172+s:171+s;
    case 64:return (b>>RAN)&15;
    case 65:return letterbox(w);
    case 66:return (b>>POSTCARD)&1;
    }
    return -1;
}
/* Which location needs object i, counting from zero. */
static const unsigned mate[]={2,3,1,0};
static int in_coat(unsigned b,unsigned i){
    return (b&(1u<<(TOOK+i))) && !(b&(1u<<(FITTED+mate[i])));
}
static int address_allowed(int cmd,int r){
    if(beat(&live)!=12 || !bit(HOME) || bit(CLOSED))return 0;
    unsigned b=adr(&live);
    int s=b&15,p=(b>>BAY)&7;
    if(cmd==FIND_NOTE)return (s==10 || s==11) && !(b>>POSTCARD) && r==letterbox(&live);
    if(r)return 0;
    if(s<4)return cmd==SAUCER+s;
    if(s==4){
        if(!p)return cmd>=WING && cmd<POCKET_ITEM;
        if(cmd==HUB)return 1;
        int view=wing_view(b);
        if(cmd==POCKET_ITEM)return !view;
        if(cmd>=TRY_ITEM && cmd<RUN_MACHINE)return view==1 && in_coat(b,cmd-TRY_ITEM);
        return cmd==RUN_MACHINE && view==2;
    }
    if(s==5)return cmd>=CHIME && cmd<WINDOW;
    if(s==6)return cmd==WINDOW;
    if(s==7)return cmd==GIVE_KEY || cmd==COPY_KEY;
    if(s==8 || s==9)return cmd==GOODNIGHT;
    return (s==10 || s==11) && (b>>POSTCARD) && cmd==OPEN_NOTE;
}
static const char *wing_lines[4][4]={
    {"I hung my blouse up to dry on Tuesday. I can see it from here. It still has my arms in it. The wringer is missing its handle.",
     "Two knots in the clothesline, one level with my head and one a finger lower. Mum used to measure us against the door. My mark was the lower one till Easter.",
     "The square end of the crank fits the wringer. Gently now. There's a pulse in the handle and I'm trying to count.",
     "The sheets draw one long breath together. I feel for the arms in my blouse. Two warm sleeves, rubbing at the elbows."},
    {"The only dry seat in the house is mine. A tin knocks against the underside when I sit down. The projector's been running empty for years.",
     "A round lens in a biscuit tin. Smoke on the rim, a brass arrow to tell me which way's up. One last crumb stuck to the glass.",
     "The teeth catch. My kitchen, on the very first frame. Whoever took this stood on a chair to get the parting in my hair.",
     "A woman walks out of the sea. Halfway up the beach she stops to tip the sand out of her shoes. We do that exactly alike, even the hop."},
    {"A pear bough has split at the fork. All that weight on one strip of silver. I can see daylight through it in little squares.",
     "It's a reel of film. I prop the bough with a rake and slip the reel off. Held to the light it shows the back of my neck, over and over.",
     "Twice round the fork with the line and a loop to let her grow. I take the prop away. The bough dips an inch and holds.",
     "All that blossom at once. A petal sticks to my tongue. For a second I remember what happened the summer I was eight. Then it melts."},
    {"The carriages are warm. A toolbox lies open on the platform. Somebody's taken the glass out of the headlamp.",
     "An iron crank with a square end. I thought it was oily. It's my hands. I rub the laundry soap off on my coat.",
     "Arrow up. I close the brass ring over the lens. A single white spot appears in the tunnel, so far off I have to hold my breath to keep it still.",
     "The train goes past without slowing down. Every window holds the same woman, getting a little older towards the back. The last compartment has a cot."}
};
static const char *address_line(const wh_world *w){
    unsigned b=adr(w);
    int s=b&15,p=(b>>BAY)&7;
    int knock=((sheet(w)>>9)&3)==1;
    switch(s){
    case 1:return knock?
        "I get as far as 'Milk, please.' A full cup comes through the door. There's a brass key on the saucer.":
        "The second ring has dried to the colour of weak tea. A brass key lies across the saucer. I can feel its warmth through the china.";
    case 2:return "I've slept with my nose against these flowers for years. Tonight one of them opened. There's a keyhole where the pollen ought to be.";
    case 3:return "I have to go through sideways. The stair curls back under my bed. I can hear myself breathing through the mattress. I hold my breath. She goes on.";
    case 4:
        if(p)return wing_lines[p-1][wing_view(b)];
        if(!trail(w))return "Four bridges. Each time I set foot on a new one the clock punches my ticket. I'll keep it. We may have to find our way back.";
        unsigned m=(b>>RAN)&15u;
        int done=(m&1)+((m>>1)&1)+((m>>2)&1)+((m>>3)&1);
        if(done==3)return "Three beats and a gap. I find myself holding my breath to leave room for the fourth.";
        if(done==2)return "Two bridges ticking. I stand with a foot on each and wait for the beats to come together in my knees.";
        if(done==1)return "The clock's got a limp. Put your ear to the rail. You can count the beats it's missing.";
        if(trail(w)>=1000)return "All four bridges punched on the ticket. I empty my pockets on the step and lay everything out in a row. What goes where?";
        if(trail(w)>=100)return "I've worn a path through the dust. Somebody's come along barefoot and put a heel inside every print of my boot.";
        if(trail(w)>=10)return "Somebody took one thing out of each room and put it where it wouldn't be any use. I used to do that with the knives when I was afraid.";
        return "One hole in my ticket. I hold it up to the dial. The minute hand goes past backwards.";
    case 5:return "The clock runs backwards. Four bells, one per bridge. Read the first crossings on my ticket from right to left. Let's see if she hears us.";
    case 6:return "The dial swings out from the wall. Behind it a flight of steps goes down. I can still hear all four notes, one inside the next.";
    case 7:return knock?
        "'You've missed it again.' The nick in her thumbnail catches on my button. Eight. 'They gave you my room. Did they give you my key?'":
        "She turns back her cuff. An eight in brass thread. I tell her about the drawer. 'Did they keep the address? I've got a front door somewhere.'";
    case 8:return "I give her the only key. She asks me to turn round while she opens the door. I do. I wish I could tell whether you do too.";
    case 9:return "I press the key into the wax, turn it over and press again. 'My man at the terminus can cast a copy by morning.' Eight takes my arm. 'Do you snore?'";
    case 10:return (b>>POSTCARD)?
        "The envelope smells of the soap in my bottom drawer. I promised to read it where she used to sleep. I'll have to move my coat.":
        "Her latch clicks. I hear her try it from the inside. Then her voice comes down the pipe. 'I've left you something by the first bridge. Your side.'";
    case 11:return (b>>POSTCARD)?
        "Both our names on the envelope, mine squeezed in above hers. I'll take it home. I want to see her face when I get to the end.":
        "A second bed rolls out from under mine. In the morning there's a note on her pillow. 'You do. Left you a letter by the first bridge. Your side.'";
    case 12:return "She's drawn two cups, rim to rim. I put mine to the wall. Eight is laughing so hard she can't tell me what's funny. I put the cup to my other ear.";
    case 13:return "She's drawn a way up. The sun starts at the left edge and takes eleven minutes to get across. We know how it's done. We bring our breakfast anyway.";
    default:return "";
    }
}
const char *address_note(void){return address_line(current());}
static const char *address_act(int cmd){
    unsigned b=adr(&live);
    int s=b&15,p=(b>>BAY)&7;
    focus(0);
    const char *reply=NULL;
    if(cmd<=CROSS_BRIDGE)s++;
    else if(cmd<POCKET_ITEM){
        p=1+cmd-WING;
        int order=trail(&live),n=order;
        while(n && n%10!=p)n/=10;
        if(!n)set(ADR_TRACE,WH_F_OBJECT_BITS,10*order+p);
        b|=(unsigned)p<<BAY;
    }else if(cmd==POCKET_ITEM)b|=1u<<(TOOK+p-1);
    else if(cmd<RUN_MACHINE){
        if((int)mate[cmd-TRY_ITEM]!=p-1){
            static const char *const wrong[]={
                "The rollers want a handle with a square shank. I can feel all four corners with my finger.",
                "There's a line of little teeth on each wheel. Whatever goes here has holes along both edges.",
                "I need something soft to bind the fork. Metal would cut the bark as soon as the wind got up.",
                "The lamp needs a round piece of glass. About the size of a saucer."
            };
            return wrong[p-1];
        }
        b|=1u<<(FITTED+p-1);
    }else if(cmd==RUN_MACHINE)b|=1u<<(RAN+p-1);
    else if(cmd==HUB){
        b&=~(7u<<BAY);
        if(((b>>RAN)&15)==15)s=5;
    }else if(cmd<WINDOW){
        int n=(b>>STRUCK)&3;
        int a=trail(&live);
        for(int i=0;i<n;i++)a/=10;
        b&=~(3u<<STRUCK);
        if(a%10!=cmd-CHIME+1)reply="The bolt slides shut. Start with the last new bridge we crossed. Read the ticket from right to left.";
        else if(n==3)s=6;
        else{
            static const char *const strikes[]={"One. A bolt slides back.","Two. The water under the bridge goes smooth enough to read the dial in.","Three. Somebody's holding the last note."};
            b|=(unsigned)(n+1)<<STRUCK;reply=strikes[n];
        }
    }else if(cmd==WINDOW)s=7;
    else if(cmd==GIVE_KEY || cmd==COPY_KEY)s=cmd==GIVE_KEY?8:9;
    else if(cmd==GOODNIGHT || cmd==OPEN_NOTE)s+=2;
    else if(cmd==FIND_NOTE){
        b|=1u<<POSTCARD;
        switch(live.kasandra.room){
        case 1:reply="Behind the warm pipe, folded into a laundry ticket. Eight's written 'Open this at home' in the space for special instructions.";break;
        case 5:reply="The envelope was in drawer Eight. One corner stuck out just far enough to stop it closing. She wants me to read it at home.";break;
        case 13:reply="A pressed flower in the lens tray, still wet. Underneath it, an envelope to open at home. A blue stain is spreading through the flap.";break;
        default:reply="She slipped the envelope under the singing step. It made a dry little chord when I pulled it out. Back to the Warm Wall.";break;
        }
    }
    set(ADR_BOOK,WH_F_OBJECT_BITS,(int)((b&~15u)|(unsigned)s));
    return reply?reply:address_line(&live);
}
