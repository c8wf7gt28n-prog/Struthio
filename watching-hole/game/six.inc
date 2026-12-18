/* Six Minutes. All persistent data uses a previously unused room word.
 * [0..3] scene, [4..5] correct groups, [6..8] minutes of privacy,
 * [9..10] choice at the threshold, [11..13] order of the groups.
 * No unrecorded clock or random generator is consulted during recall. */
#define SIX_STORE 12
static unsigned sheet(const wh_world *w){return w->state[SIX_STORE].object_bits;}
static int beat(const wh_world *w){return sheet(w)&15u;}
static int minutes_alone(const wh_world *w){return (sheet(w)>>6)&7u;}
static int rhythm(const wh_world *w){
    const int orders[]={213,321,132,312,123,231};
    return beat(w)?orders[(sheet(w)>>11)%6]:0;
}
static void record_sheet(unsigned n){set(SIX_STORE,WH_F_OBJECT_BITS,(int)n);}
static int six_allowed(int cmd,int r){
    int s=beat(&live);
    if(r || !bit(HOME) || bit(CLOSED))return 0;
    if(cmd==CHAIR)return !s;
    if(cmd==CHALK_LINE)return s==1;
    if(cmd==LAMP_SLIP)return s==3;
    if(cmd>=GROUP_ONE && cmd<=GROUP_THREE)return s==4;
    return cmd>=SPOON && cmd<=TWO_CUPS && s==cmd-SPOON+5;
}
static const char *storyline(const wh_world *w){
    const int branch=(sheet(w)>>9)&3;
    switch(beat(w)){
    case 0:return "The chair's been the length of the room again. One of these nights I'll sit up and catch it on the way back.";
    case 1:return "Last night I wedged the back of the chair under the door handle. This morning the back was facing me.";
    case 2:return "Chalk across the sill. A ring round each of the four feet. Give us six minutes alone. I think she'll try again.";
    case 3:return "All four feet are in their rings. A strip of paper has come under the door. I turn it over. There's chalk on that side too.";
    case 4:return "Six holes in three groups. Keep the nick on the left. I'll tap the chair leg if you give me the rhythm.";
    case 5:return "A teaspoon slides under the door. I touch the bowl to my lip. Two sugars. I used to take two.";
    case 6:return "It fits the pocket in the blanket. Hold the wool up to the lamp. Wherever the bowl has rubbed against it you can see right through.";
    case 7:return "I stitch a cross so she'll know which corner. Before I can get my hand underneath, the point of the needle comes back up between my fingers.";
    case 8:return "I turn my lamp towards the floor. A thin line of light comes back under the door. My bulb goes out. The line stays.";
    case 9:return "Buttons knocking against the wood. She's doing up a coat. She misses the same one three times.";
    case 10:return branch==1?
        "One knock. The door opens a hand's width. 'You've missed one,' says my own voice. I look down at my coat.":
        "I sit on my hands. Six minutes later she opens the door herself. Her shadow falls across my floor. Mine makes room.";
    case 11:return branch==1?
        "She takes the spoon by the bowl. A little crescent out of her thumbnail. I fold my thumb into my fist. I shut it in the lift yesterday.":
        "Neither of us lets go. I give the handle a quarter turn. She turns it back. We do this till the metal gets warm.";
    case 12:return branch==1?
        "I ask how she takes her tea. 'You first,' she says. I stand there with the milk jug in my hand, trying to remember.":
        "We take our tea on opposite sides of the door. I lift my cup. A wet ring. I lift the spare, the one I never filled. Another ring.";
    default:return "";
    }
}
const char *six_note(void){return storyline(current());}
static int bench_scene(const wh_world *w){
    if(!(FLAGS(w)&HOME)||w->state[AWAY_CLOCK].object_bits<15)return -1;
    /* 06:00 tea, noon boots, 18:00 washing, midnight reading. */
    return 105+(int)((w->minute/360+3)%4);
}
const char *bench_note(void){
    switch(bench_scene(current())){
    case 105:return "There are two good minutes between too hot and too cold. I try to be here for both of them.";
    case 106:return "I changed the laces over. Now the left boot goes squeak instead of the right. It was the lace all along.";
    case 107:return "A sock at each end of the line, both heels facing me. If anything walks along it tonight I'll know which way it went.";
    case 108:return "Page forty again. I keep falling asleep here. Tonight I put the bookmark in forty-one to give myself a sporting chance.";
    default:return "";
    }
}
static const char *six_act(int cmd){
    unsigned b=sheet(&live);
    int stage=beat(&live);
    focus(0);
    if(cmd==CHAIR){
        unsigned variant=(live.state[0].memory+letter_count(&live)+live.minute/1440u)%6;
        b=variant<<11;
    }
    if(cmd>=GROUP_ONE && cmd<=GROUP_THREE){
        int step=(b>>4)&3;
        int n=rhythm(&live)/(step==0?100:step==1?10:1)%10;
        affect(WH_SIGNAL_TAP,cmd-GROUP_ONE+1);
        if(cmd-GROUP_ONE+1!=n){
            record_sheet(b&~48u);
            return "The paper slid back an inch. Start again at the nick, on the left. Count each bunch of holes as one group.";
        }
        if(step<2){
            record_sheet(b+16);
            return step?"The second leg answers. One group left. I've got my ear to the seat.":"The first chair leg jumps. A little chalk comes loose.";
        }
    }
    if(cmd==SOFT_KNOCK)b|=1u<<9;
    record_sheet((b&~511u)|(unsigned)(stage+1));
    return storyline(&live);
}
/* The first six minutes of an absence are shared by the bell clock
 * and the door. A long absence cannot answer a question for the player. */
static const char *six_away(int n){
    int s=beat(&live);
    unsigned b=sheet(&live);
    if(live.kasandra.room || (s!=2 && s!=9))return NULL;
    int count=minutes_alone(&live)+n;
    if(count<6){
        record_sheet((b&~448u)|((unsigned)count<<6));
        return s==2?"All four circles still whole. I can wait.":"A loose button rolls under the door, spins on its edge and lies down. I hear her swear.";
    }
    record_sheet((b&~511u)|(unsigned)(s+1)|(s==9?1024u:0u));
    focus(0);
    return storyline(&live);
}
