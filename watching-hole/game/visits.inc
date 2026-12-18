/* The Second Cup. The clock, the objects left behind and the greeting are
 * independent of the eye the player happens to be using. life_set preserves
 * the pre-existing postal record at the lower end of each object word.
 *
 * Store a day's small transitions in locals. Even a month away is a single
 * command and never needs a separate journal allocation per minute. */
enum { CUP_CLOCK=1536, CUP_BOOK, CUP_KNOCKS, CUP_TRACE, CUP_MINUTES };
enum { CUP_DRY, CUP_DOOR, CUP_TEA, CUP_REMAINS, CUP_REQUEST, CUP_PRIVATE,
       CUP_EYE, CUP_OFFER };
enum { CUP_ARRIVED=1, CUP_SHARED=2, CUP_READ=4, CUP_SHUT=8, CUP_TRUST=16,
       CUP_DISTURBED=32, CUP_GIVEN=64, CUP_RECOGNIZED=128 };
typedef struct {
    unsigned phase,age,trace,disturbed,shared,missed,pear;
    unsigned marks,count;
    unsigned rhythm,streak,kept,intrusions;
    unsigned known,hush,arrival,total;
} CupVisit;
static CupVisit cup_load(const wh_world *w){
    unsigned t=life_get(w,CUP_CLOCK),b=life_get(w,CUP_BOOK),
             k=life_get(w,CUP_KNOCKS),e=life_get(w,CUP_TRACE);
    CupVisit a={
      t&7,(t>>3)&2047,(t>>14)&7,(t>>17)&1,(t>>18)&1,(t>>19)&1,(t>>21)&1,
      b&255,(b>>8)&65535,
      k&7,(k>>3)&31,(k>>8)&255,(k>>16)&255,
      e&255,(e>>8)&63,(e>>14)&1023,life_get(w,CUP_MINUTES)
    };
    a.arrival|=((t>>20)&1)<<10;
    return a;
}
static void cup_put(int slot,unsigned data){
    if(life_get(&live,slot)!=data)life_set(slot,data);
}
static void cup_commit(CupVisit a){
    cup_put(CUP_CLOCK,a.phase|(a.age<<3)|(a.trace<<14)|(a.disturbed<<17)|
                      (a.shared<<18)|(a.missed<<19)|((a.arrival>>10)<<20)|(a.pear<<21));
    cup_put(CUP_BOOK,a.marks|(a.count<<8));
    cup_put(CUP_KNOCKS,a.rhythm|(a.streak<<3)|(a.kept<<8)|(a.intrusions<<16));
    cup_put(CUP_TRACE,a.known|(a.hush<<8)|((a.arrival&1023)<<14));
    cup_put(CUP_MINUTES,a.total);
}
static unsigned cup_known(unsigned mask){
    unsigned n=0;
    for(;mask;mask>>=1)n+=mask&1;
    return n;
}
/* Once Kas shuts the slats, the pause belongs to her. Her first night and
 * the last few visits affect how long she keeps the latch down. */
static unsigned cup_span(const wh_world *w,CupVisit a){
    switch(a.phase){
    case CUP_DRY:return 45;
    case CUP_DOOR:return 12;
    case CUP_TEA:return 36;
    case CUP_REMAINS:return a.missed?1383:1347; /* next visit at the same hour tomorrow */
    case CUP_REQUEST:return 3;
    case CUP_PRIVATE:{
        unsigned t=a.streak>=2&&a.kept>a.intrusions?12:17;
        if(!a.kept&&((FLAGS(w)&SAW)||w->observer.intrusion>=10))t+=6;
        if(a.intrusions>a.kept)t+=5;
        if(a.disturbed)t+=19;
        return t;
    }
    case CUP_EYE:return 120;
    default:return 720;
    }
}
static unsigned cup_left(const wh_world *w,CupVisit a){
    unsigned span=cup_span(w,a);
    return a.age<span?span-a.age:1;
}
static int cup_guest(CupVisit a){
    if(a.phase==CUP_DRY&&a.age>=30)return a.age<38?3:8;
    if(a.phase==CUP_DOOR||a.phase==CUP_TEA)return 0;
    if(a.phase==CUP_REMAINS&&a.age<14)return a.age<7?8:3;
    return -1;
}
static int visits_read(const wh_world *w,int k,int id){
    if(!life_on(w)||!(FLAGS(w)&HOME))return k==151||k==159||k==168?-1:0;
    CupVisit a=cup_load(w);
    switch(k){
    case 150:return (int)a.phase;
    case 151:return !w->kasandra.room?313+(int)a.phase:-1;
    case 152:return id>=0&&id==cup_guest(a);
    case 153:return id==0?(a.phase==CUP_OFFER?3:2):0;
    case 154:return a.phase==CUP_PRIVATE&&!w->kasandra.room;
    case 155:return (int)a.marks;
    case 156:return (int)a.count;
    case 157:return (int)a.rhythm;
    case 158:return (int)a.streak;
    case 159:return (int)cup_left(w,a);
    case 160:return (int)a.trace;
    case 161:return (int)a.kept;
    case 162:return (int)a.intrusions;
    case 163:return (int)a.disturbed;
    case 164:return (int)a.shared;
    case 165:return (int)cup_known(a.known);
    case 166:return (int)a.known;
    case 167:return (int)a.hush;
    case 168:return a.count?(int)a.arrival:-1;
    case 169:return (int)a.total;
    default:return -1;
    }
}
static void cup_phase(CupVisit *a,unsigned n){
    a->phase=n;a->age=0;
}
static void cup_arrive(CupVisit *a,unsigned minute){
    cup_phase(a,CUP_DOOR);
    a->disturbed=a->shared=a->missed=a->pear=0;
    a->arrival=minute%1440;
    if(a->count<65535)++a->count;
    a->marks|=CUP_ARRIVED;
}
static void cup_enter(CupVisit *a){
    cup_phase(a,CUP_TEA);
    a->shared=1;a->marks|=CUP_SHARED;
}
/* Recurrent evidence follows local conditions. The first hosted visit
 * leaves a palm print. An unanswered door leaves a different trace. */
static void cup_depart(CupVisit *a,unsigned departed){
    cup_phase(a,CUP_REMAINS);
    unsigned tr;
    if(!a->shared){tr=7;a->missed=1;}
    else if(a->pear)tr=4;
    else if(!a->known)tr=0;
    else{
        unsigned n=a->count+a->streak+(unsigned)rain_at(departed,0)+
                   (unsigned)wet_at(&live,0,departed)+(a->arrival/360);
        tr=n%8;
        /* Eight changes what she leaves as the visits become familiar. */
        if(a->known!=255)
            while(a->known&(1u<<tr))tr=(tr+1)%8;
        else if(a->trace==tr)tr=(tr+3)%8;
    }
    a->trace=tr;a->known|=1u<<tr;
}
static void cup_shut(CupVisit *a){
    cup_phase(a,CUP_PRIVATE);a->hush=0;a->marks|=CUP_SHUT;
}
static void cup_breach(CupVisit *a){
    if(a->disturbed)return;
    a->disturbed=1;a->marks|=CUP_DISTURBED;
    if(a->intrusions<255)++a->intrusions;
}
static void cup_open(CupVisit *a){
    if(!a->disturbed){
        if(a->kept<255)++a->kept;
        a->marks|=CUP_TRUST;
    }
    cup_phase(a,CUP_EYE);
}
static void cup_offer(CupVisit *a,unsigned reply){
    if(reply){
        if(a->rhythm==reply){
            if(a->streak<31)++a->streak;
            a->marks|=CUP_RECOGNIZED;
        }else{a->streak=1;a->rhythm=reply;}
    }
    cup_phase(a,CUP_OFFER);a->marks|=CUP_GIVEN;
}
static void cup_clear(CupVisit *a){
    cup_phase(a,CUP_DRY);
    a->disturbed=a->shared=a->missed=a->pear=0;
}
static void cup_pass(CupVisit *a,unsigned minutes){
    while(minutes){
        unsigned left=cup_left(&live,*a),n=minutes<left?minutes:left;
        if(a->phase==CUP_PRIVATE){
            a->hush+=n;
            a->total=(a->total+n>0xffffffu)?0xffffffu:a->total+n;
        }
        a->age+=n;
        minutes-=n;
        if(n<left)break;
        switch(a->phase){
        case CUP_DRY:cup_arrive(a,live.minute-minutes);break;
        case CUP_DOOR:
            if(live.kasandra.room||(live.state[LOCK_BITS].object_bits&3)==3){
                cup_depart(a,live.minute-minutes);
            }else cup_enter(a);
            break;
        case CUP_TEA:cup_depart(a,live.minute-minutes);break;
        case CUP_REMAINS:cup_clear(a);break;
        case CUP_REQUEST:cup_shut(a);break;
        case CUP_PRIVATE:cup_open(a);break;
        case CUP_EYE:cup_offer(a,0);break;
        default:cup_clear(a);break;
        }
    }
}
static void visits_tick(unsigned minutes,int cmd){
    if(!(FLAGS(&live)&HOME)||!life_on(&live)||!minutes||(cmd>=740&&cmd<=759))return;
    CupVisit a=cup_load(&live);
    if(cmd==727&&(a.phase==CUP_DOOR||a.phase==CUP_TEA)){
        /* Eight stays for her half of the pear, even if she was putting
         * on her coat. The paper twist will hold a seed from each half. */
        if(a.phase==CUP_DOOR)cup_enter(&a);
        if(a.age>24)a.age=24;
        a.pear=1;
    }
    cup_pass(&a,minutes);
    cup_commit(a);
}
static int visits_allowed(int c,int r){
    if(r||!life_on(&live)||!bit(HOME)||bit(CLOSED))return 0;
    CupVisit a=cup_load(&live);
    switch(c){
    case 740:return a.phase==CUP_DRY||(a.phase==CUP_REMAINS&&a.missed);
    case 741:return a.phase==CUP_DOOR;
    case 742:return a.phase==CUP_TEA;
    case 743:return a.phase==CUP_REMAINS;
    case 744:return a.phase==CUP_REQUEST;
    case 745:return a.phase==CUP_REQUEST||(a.phase==CUP_PRIVATE&&!a.disturbed);
    case 746:return a.phase==CUP_PRIVATE;
    case 747:case 748:case 749:case 750:return a.phase==CUP_EYE;
    case 751:return a.phase==CUP_OFFER;
    default:return 0;
    }
}
static const char *cup_trace_line(CupVisit a){
    static const char *const traces[]={
        "I put my thumb on hers. All four fingers point to your end of the table.",
        "She left the spoon upright in the sugar. Last time I did that she said it was a sign of rain.",
        "A blue thread on the hook. She wore that coat the day we met. It came down to her ankles then.",
        "I thought it was a ring from the cup. There's a little road in it. It goes right round the stain and home.",
        "Two black pips in a twist of paper. 'One in case it doesn't take,' she's written. She knows me.",
        "A square of ferry ticket under the short leg of the stool. I can put both elbows down.",
        "A new stitch in my cuff. She must have done it while I was still in the sleeve.",
        "She put the button back on the outside of the door. Now I can tell which side she was on."};
    if(a.trace==4&&a.pear)return "I unfold the twist she made from the corner of the paper. One pip from her half. One from mine.";
    return traces[a.trace];
}
static const char *cup_greet(CupVisit a,unsigned reply){
    static const char *const repeated[]={
        "", "One. This time she knocks at the very same instant. We listen for the difference.",
        "The two little knocks come from inside before your finger lands. 'You always leave the same gap.'",
        "Three. She's put three little dents in the rim of your cup so she can find you in the dark.",
        "She waits with her palm against yours. 'I know this one. We stay until the glass gets warm.'"};
    if(a.disturbed)return "She sets the cup down a little way from the glass. 'When I close it, I want you to let it stay closed.'";
    if(a.rhythm==reply)return repeated[reply];
    if(a.streak>=2)return "She taps the old greeting on the enamel, then tries yours. 'That can be the one for coming home late.'";
    if(a.intrusions>a.kept)return "She tries the latch once before she comes near. 'I think I can leave this here tonight.'";
    if(reply==4)return "She presses her palm against the glass. The cup leaves a little ring of warmth inside it.";
    if(a.shared)return "She turns the chip to her side of the cup. 'If you put your mouth there you won't cut yourself.'";
    return "She rinses the cup that Eight never used and sets it by the glass. 'It's still early where you are, isn't it?'";
}
static const char *visits_act(int c){
    CupVisit a=cup_load(&live);
    const char *line;
    unsigned wait=cup_left(&live,a);
    switch(c){
    case 740:
        elapsed(a.missed?45:wait);
        cup_arrive(&a,live.minute);
        if(a.streak>=2)line="Eight taps the door. 'You know she does that little knock of yours in her sleep?'";
        else if(a.count>1)line="I know her by the pause on the last stair. She likes to get her breath before she comes in.";
        else line=sky(&live)?"Eight arrives with her coat over her arm. It goes on raining in the doorway after she's stepped inside.":"Two knocks on the pipe, then a third one low down. 'I've brought the washing,' says Eight. 'It's still dripping.'";
        break;
    case 741:
        elapsed(1);cup_enter(&a);
        if((live.state[LOCK_BITS].object_bits&3)==3)line="'I saw the sign,' says Eight. 'I know. I turned it round after I saw you coming.'";
        else if(a.count>1)line="She goes straight to the hook and takes down her cup. She used to wait for me to do it.";
        else if(sitting(&live)>=6)line="Eight sits in the same place she had at supper. She's been keeping a spoon there, tucked under the plank.";
        else line="'How long have I got?' I ask. Eight tips the last of the kettle into my cup. 'Until that gets cold.'";
        break;
    case 742:
        elapsed(wait);cup_depart(&a,live.minute);
        line=a.trace?"I keep finding little things in the hour after she goes. It's the best part of having her over.": "Two cups. A wet handprint on the table. I was carrying the kettle when she did it.";
        break;
    case 743:
        elapsed(1);cup_phase(&a,CUP_REQUEST);a.marks|=CUP_READ;
        line=cup_trace_line(a);
        break;
    case 744:
        elapsed(1);cup_shut(&a);
        line="A nail hole keeps one small star of light. The catch slips into place.";
        break;
    case 745:
        elapsed(1);
        if(a.phase==CUP_REQUEST)cup_shut(&a);
        else {++a.age;++a.hush;if(a.total<0xffffffu)++a.total;}
        cup_breach(&a);
        line="You knock against the wood. A second catch slides across.";
        break;
    case 746:
        elapsed(wait);cup_pass(&a,wait);
        if(a.disturbed)line="One eye in the gap. 'I heard you the first time.'";
        else if(a.streak>=2)line="There was a time when she'd ask who was there. Now she taps the rim of the cup and waits.";
        else line="A little wet gleam between the slats. 'Are you still there?'";
        break;
    case 751:
        elapsed(2);cup_clear(&a);
        line=a.streak>=2?"She washes your cup first. You can hear her tapping the old greeting on the bottom of it.":"She dries the inside of the cup. On the outside she leaves the ring where you touched it.";
        break;
    default:
        elapsed(1);line=cup_greet(a,(unsigned)(c-746));cup_offer(&a,(unsigned)(c-746));
        break;
    }
    cup_commit(a);return line;
}
