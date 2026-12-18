/* The night post. Included by game.c after the journal helpers.
 * The delivered bit and the partial dial position live at the exchange.
 * The room containing the coat hook holds each ticket's taken bit.
 * A small word in the theater holds the lock plate and last visitor.
 * All mutations go through the ordinary turn journal. */
#define EXCHANGE(d) (512+96*(d))
static const int delivery_order[]={123,231,312,321,132,213};
static const int addresses[16]={132,312,213,231,123,321,211,332,121,232,133,311,122,223,313,112};
static int digit(int n,int k){return (n/(k==0?100:k==1?10:1))%10;}
int night_site(int area){
    if(area<0||area>=48)return -1;
    int d=area/3,deck=area%3;
    return 512+area*32+5+(d*11+deck*7+2*d*deck)%27;
}
int night_stamp(int r){
    if(r<512||r>=2048)return 0;
    int a=(r-512)/32;
    if(night_site(a)!=r)return 0;
    int d=a/3;
    for(int i=0;i<3;i++)if(digit(delivery_order[d%6],i)==1+a%3)return digit(addresses[d],i);
    return 0;
}
int night_solved(const wh_world *w,int d){
    return d>=0&&d<16&&!!(w->state[EXCHANGE(d)].object_bits&DELIVERED);
}
static int held(const wh_world *w,int a){
    int r=night_site(a);
    return r<0||!(w->state[r].object_bits&TICKET)?0:night_stamp(r);
}
int letter_count(const wh_world *w){
    int count=0;
    for(int d=0;d<16;d++)count+=night_solved(w,d);
    return count;
}
static int progress(const wh_world *w,int d){
    return (w->state[EXCHANGE(d)].object_bits>>4)&3;
}
static int night_read(const wh_world *w,int what,int id){
    unsigned lock=w->state[LOCK_BITS].object_bits;
    switch(what){
        case 40:return letter_count(w);
        case 41:return held(w,id);
        case 42:return night_site(id);
        case 43:return id>=0&&id<16?delivery_order[id%6]:0;
        case 44:return id>=0&&id<16?progress(w,id):0;
        case 45:return night_solved(w,id);
        case 46:return lock&3;
        case 47:return (lock>>2)&3;
        case 48:return !!(lock&16);
        case 49:return night_stamp(id);
        case 50:{
            int n=0;
            for(int i=0;i<48;i++)if(held(w,i))n++;
            return n;
        }
        default:return -1;
    }
}
static int night_allowed(int cmd,int r){
    if(!bit(HOME))return 0;
    int d=(r-512)/96;
    unsigned lock=live.state[LOCK_BITS].object_bits;
    if(cmd==TAKE_TICKET)return night_stamp(r)&&!(live.state[r].object_bits&TICKET);
    if(cmd>=SEND&&cmd<SEND+3)return r>=512&&r==EXCHANGE(d)&&!night_solved(&live,d)
        &&held(&live,3*d)&&held(&live,3*d+1)&&held(&live,3*d+2);
    if(cmd>=FIT_LOCK&&cmd<FIT_LOCK+3)return !r&&letter_count(&live)>=4&&(int)(lock&3)!=cmd-FIT_LOCK+1;
    if(cmd==VISITOR)return !r&&(lock&3);
    if(cmd==LAST_LETTER)return !r&&(lock&3)&&letter_count(&live)==16&&!(lock&16);
    if(cmd==MAIL_HOME)return r>=512&&r==EXCHANGE(d)&&night_solved(&live,d);
    if(cmd>=MAIL_LINE&&cmd<MAIL_LINE+16)return !r&&night_solved(&live,cmd-MAIL_LINE);
    return 0;
}
static const char *night_move(int r){
    int d=(r-512)/96,deck=((r-512)/32)%3;
    if(night_stamp(r)&&!(live.state[r].object_bits&TICKET))
        return "A stiff ticket in a brass clip. Light comes through the holes.";
    if(r==EXCHANGE(d)){
        if(night_solved(&live,d))return "There's a seat on the mail lift now. One end of the cord runs straight to my bed.";
        if(night_allowed(SEND,r))return "All three tickets. Someone's pasted the order on the dial. Start at the top.";
        return "Three floors, three tickets. The brass dial takes the hole count from each one.";
    }
    if((r-512)%32==0)return deck==1?"The next flight goes down to the rooms where the night staff slept.":"Every door has a hook. Every hook is a little higher than the last.";
    if(live.state[r].object_bits&CHALK)return "My cross is still here. Someone's put a small dot in each corner.";
    return ""; /* Show the room's own observation. */
}
static const char *night_act(int cmd,int r){
    unsigned lock=live.state[LOCK_BITS].object_bits;
    if(cmd==TAKE_TICKET){
        unsigned old=live.state[r].object_bits;
        set(r,WH_F_OBJECT_BITS,old|TICKET);
        static const char *const readings[]={
            "One hole. I can see the lamp through it.",
            "Two holes. I put my fingertips over them and the card went warm.",
            "Three holes in a row. The last one goes through a name."
        };
        return readings[night_stamp(r)-1];
    }
    if(cmd>=SEND&&cmd<SEND+3){
        int d=(r-512)/96,k=progress(&live,d);
        int clear=(int)live.state[r].object_bits&~48;
        if(cmd-SEND+1!=digit(addresses[d],k)){
            set(r,WH_F_OBJECT_BITS,clear);
            return "The wheel runs backwards. Start again at the first floor on the slip.";
        }
        if(k<2){
            set(r,WH_F_OBJECT_BITS,clear|((k+1)<<4));
            return k?"Two catches up. The third's still down.":"The first catch stays up.";
        }
        set(r,WH_F_OBJECT_BITS,clear|DELIVERED);
        int n=letter_count(&live);
        if(n==4)return "Four letters. Four brass corners. Lay them together and there's a keyhole in the middle. Take me home.";
        if(n==16)return "A seventeenth envelope. 'To the woman doing the rounds.' I turn to hand it to her. Oh. I'll open it at home.";
        static const char *const dispatch[]={
            "A letter for Eight. I nearly put it back. There's a brass corner caught in the flap.",
            "The letter comes out warm. I slip its brass corner off before it burns a hole in my coat.",
            "Another brass corner. Three of them now. I try them against the door of the lift.",
            "",
            "The machine waits for me to hold out my hand. This time I make it wait a little longer.",
            "A letter lands face down. A small wave of dust runs to the edge of the counter.",
            "The envelope comes out sideways. There's a thumbprint in the gum. I put my thumb over it.",
            "Halfway round. I've worn a pale patch on my coat where I carry the letters.",
            "The paper crackles. For a moment the whole shaft sounds full of people unwrapping presents.",
            "I slip a finger under the flap. The lift rings. It can wait.",
            "A letter for Eight. That's the first time I've read her name without answering to it.",
            "Only four more rounds. My feet know the way to the lift. I keep reading as I walk.",
            "The ink comes off on my cuff. One word, backwards. I hold it up to the glass.",
            "A corner catches in the slot. I take my time. I've torn enough things getting them out.",
            "One more district after this. I put the letter away and smooth my pocket twice."
        };
        return dispatch[n-1];
    }
    if(cmd==MAIL_HOME){
        arrive(0);
        return "I used to think the knocking came from the pipes. Listen to the letters hitting the sides of the cage.";
    }
    if(cmd>=MAIL_LINE&&cmd<MAIL_LINE+16){
        arrive(EXCHANGE(cmd-MAIL_LINE));
        return "The cage tips me out neatly beside the sacks. My coat goes another six inches.";
    }
    if(cmd==LAST_LETTER){
        set(LOCK_BITS,WH_F_OBJECT_BITS,lock|16);
        return "A time sheet for tomorrow. Six minutes to make up the bench. I signed it. Then I turned the page over and wrote down how I like my tea.";
    }
    if(cmd==VISITOR){
        int style=lock&3,prior=(lock>>2)&3;
        int opens=style==2?(prior!=1):(style==1&&(bit(BELL_ANSWER)||prior==2));
        set(LOCK_BITS,WH_F_OBJECT_BITS,(lock&~12u)|(opens?4:8));
        if(style==3)return "A pair of shoes stops outside. A folded newspaper slides under the door. I put the kettle on.";
        if(!opens)return prior==1?"Not tonight. I can say that now.":"The handle moves a fraction. Then a hand lets go. We wait, one on each side.";
        return style==2?"I opened it a hand's width. A woman on the step asked if she could borrow a spoon.":"Three knocks first. Then I drew the bolt back. I had time to put my shoes on.";
    }
    static const char *const signs[]={
        "I fit the lock and hang the key on a nail. I'll hear the knock from bed.",
        "I slide the chain out of its slot. I rather fancy a bit of company.",
        "I turned the little sign round. Then I sat in the chair with both hands empty."
    };
    set(LOCK_BITS,WH_F_OBJECT_BITS,(lock&16)|(cmd-FIT_LOCK+1));
    return signs[cmd-FIT_LOCK];
}
