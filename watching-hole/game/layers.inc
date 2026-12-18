/* The Deep End. New information lives in the same wh_set journal as the
 * original story. No change to the world layout or to pre-v9 replay.
 * Rooms 11 and 13 previously had no object. Each room's impression occupies
 * bits 8..20 at a fixed night address. The post owns bits 0..5 there. */
#define DEEP_MARK 0x10000000u
static unsigned gear(const wh_world *w){return w->state[11].object_bits;}
static void gear_write(unsigned g){set(11,WH_F_OBJECT_BITS,(int)g);}
static void look(unsigned n){gear_write((gear(&live)&~15u)|n);}
static void earned(unsigned n){gear_write(gear(&live)|(n<<16));}
static int bath(const wh_world *w){return (int)w->state[13].object_bits;}
static void bathing(int n){set(13,WH_F_OBJECT_BITS,n);}
static int dry_bath(const wh_world *w){int n=bath(w);return n>=2&&n<=5;}
static int circuit(int r){return r<16?r:(r-16)/31;}
static int lamp_at(const wh_world *w){return (int)((gear(w)>>4)&1023u)-1;}
static int chalk_at(const wh_world *w,int r){
    return r<16?!!(w->state[r].damage&16):!!(w->state[r].object_bits&CHALK);
}
static void chalk_set(int r,int n){
    if(r<16)set(r,WH_F_DAMAGE,(live.state[r].damage&~16)|(n<<4));
    else set(r,WH_F_OBJECT_BITS,(live.state[r].object_bits&~CHALK)|(n<<1));
}
static int floor_water(const wh_world *w,int r){
    if(r==4)return dry_bath(w)?0:2;
    int level=w->state[circuit(r)].door&3;
    if(w->state[r].water>0 && !level)level=1;
    if(dry_bath(w)&&(r==2||r==10)&&!level)level=1;
    return level;
}
static int passage(const wh_world *w,int r){
    if(!(FLAGS(w)&HOME))return -1;
    if((r==4||r==6)&&bath(w)>=4&&dry_bath(w))return 10-r;
    int d=circuit(r),s=w->state[d].door;
    if(!(s&4)||(s&3)||(s&24))return -1;
    /* Paired maintenance cages. Open a return route from either end. */
    if(r==d)return 16+31*d+14;
    if(r==16+31*d+14)return d;
    int place=(r-16)%31;
    return place<14?r+16:place>=16&&place<30?r-16:place==30?r-15:r+15;
}
static int imprint(const wh_world *w,int r){
    int m=w->state[r].damage&15;
    return m|(chalk_at(w,r)<<4)|(w->state[circuit(r)].door<<5)|1024;
}
static int proof(const wh_world *w,int r){return (w->state[512+r].object_bits>>8)&2047;}
static void print_at(int r,int m){
    int n=512+r;
    set(n,WH_F_OBJECT_BITS,(live.state[n].object_bits&~(2047u<<8))|((unsigned)m<<8));
}
static int layer_read(const wh_world *w,int k,int r){
    int cam=gear(w)&15;
    if(k==99)return cam;
    if(k==100)return cam>=1&&cam<=4?cam-1:-1;
    if(k==104)return bath(w);
    if(k==106)return lamp_at(w);
    if(k==110)return (gear(w)>>16)&15;
    if(r<0||r>=512)return -1;
    const wh_room_state *s=&w->state[r];
    int g=w->state[circuit(r)].door;
    switch(k){
    case 90:return lamp_at(w)==r||(s->damage&3)==2||(!(s->damage&3)&&!(g&4));
    case 91:return floor_water(w,r);
    case 92:return g>>3;
    case 93:return (s->damage>>2)&3;
    case 94:return chalk_at(w,r);
    case 95:return s->memory<3?0:s->memory<5?1:s->memory<8?2:s->memory<12?3:4;
    case 96:return s->damage&3;
    case 97:return lamp_at(w)==r;
    case 98:return !!(s->damage&32)||((r==2||r==10||r==4)&&bath(w)>=2)||
        ((FLAGS(w)&FLOOD)&&(r==0||r==2||r==10));
    case 101:return g&3;
    case 102:return !(g&4);
    case 103:return g>>3;
    case 105:return proof(w,r)?(imprint(w,r)==proof(w,r)?1:2):0;
    case 107:return !!(s->damage&64);
    case 108:return r==4?(dry_bath(w)?293:289):r==0?(floor_water(w,0)?305:sitting(w)>=6?309:301):-1;
    case 109:return passage(w,r);
    case 111:return !!(s->damage&128);
    default:return -1;
    }
}
static int layer_allowed(int c,int r){
    if(r>=512)return 0;
    int a=gear(&live)&15,n=bath(&live),p=lamp_at(&live);
    if(c<666)return a!=c-661;
    if(c>=696&&c<=699)return (r==0||r==4)&&a!=c-691;
    if(c==710)return !!a;
    if(c==707)return passage(&live,r)>=0;
    if(c==709)return p>=0&&p!=r&&bit(HOME);
    if(r==4&&bit(HOME)){
        if(c==700)return n==0&&a==8;
        if(c==701)return n==1&&proof(&live,4);
        if(c==702)return n==2&&layer_read(&live,93,4)==1&&chalk_at(&live,4);
        if(c==703)return n==3&&p==4&&(live.state[4].damage&3)==1;
        if(c==704)return (n==4||n==5);
        if(c==705)return n==4||n==6;
    }
    if(c==706)return r==4&&bath(&live)>=4&&dry_bath(&live)&&a!=11;
    if(c==708)return p==r;
    if(c>=700)return 0;
    if(c==669)return p<0||p==r;
    if(c==671)return layer_read(&live,105,r)==2;
    return c>=666&&c<=674;
}
static const char *tend_room(int before,int minutes,const char *message){
    int r=lamp_at(&live);
    if(r<0||bit(CLOSED)||before>=512||!(live.state[r].damage&64))return message;
    minutes+=(int)((gear(&live)>>20)&63u);
    if(minutes<60){
        gear_write((gear(&live)&~(63u<<20))|((unsigned)minutes<<20));
        return message;
    }
    if(gear(&live)&(63u<<20))gear_write(gear(&live)&~(63u<<20));
    int v=live.state[r].damage;
    /* One job per request, even when a long absence is caught up in one step. */
    set(r,WH_F_DAMAGE,(v&~(64|12))|128|(floor_water(&live,r)?40:4));
    chalk_set(r,1);earned(8);
    if(r!=live.kasandra.room||live.kasandra.room!=before)return message;
    return floor_water(&live,r)?"I got the lamp up on the ledge. The rings on the wall are an hour apart.":"I put the light in the middle. When the wick went out I drew round the last bit I could see.";
}
static const char *layer_act(int c){
    int r=live.kasandra.room,d=circuit(r),g=live.state[d].door,m=live.state[r].damage;
    elapsed(c==707?4:c==701||c==704?12:1);
    if(c<666){
        look(c-661);return sightline(r,c-662);
    }
    if(c>=696&&c<700){
        static const char *const view[]={
          "It was a swimming bath. All this time I've been drinking the water.",
          "Somebody has wrapped a towel round the end of the board to stop it knocking.",
          "The cubicle doors are numbered on the inside too.",
          "Someone's undone the laces all the way down to the toes.",
          "The rail throws a straight shadow all the way to the bottom.",
          "Three people lay here. Somebody went round each of them with a bit of chalk.",
          "A round window at the deep end. I can see my own hand on the other side.",
          "Three wet prints. Both shoes are still here.",
          "I was halfway down a page when I felt you pick me up.",
          "I can see the print of my forehead on the glass from here.",
          "The door catches on that board. I leave it like that so I'll hear it open.",
          "That's where all the needles went.",
          "The wool's gone heavy. Give me a hand with this end.",
          "You could see the water coming before I could.",
          "I've stood on the same dry board for twenty minutes.",
          "I can feel the current coming through the floor.",
          "We saved the chipped cup for you.",
          "Eight caught me looking up. She looked up too.",
          "From the door you can see how little it took to make two beds.",
          "There's a fourth shadow under the table. I counted twice."};
        look(c-691);
        {
            /* The captions follow the plates: 289-296 at the bath, then
               301-312 at the Warm Wall. Plates 297-300 have none, so the
               Warm Wall blocks start four places earlier in view[]. */
            int k=layer_read(&live,108,r)-289;
            if(k>=8)k-=4;
            k+=c-696;
            return k>=0&&k<(int)(sizeof view/sizeof *view)?view[k]:"";
        }
    }
    if(c==710){look(0);return "She puts her eye back to the crack in the plaster.";}
    if(c==707){
        int dest=passage(&live,r);
        earned(4);if((gear(&live)&15)>4)look(1);arrive(dest);
        return (r==4&&dest==6)||(r==6&&dest==4)?"I went through on my hands and knees. There was a chair on the other side, still warm.":"The cage only moves when the current cuts out. I rode the counterweight across.";
    }
    if(c==700){bathing(1);return "The left one has a folded bus ticket in the toe. I used to do that. My left foot's a little smaller."; }
    if(c==701){bathing(2);look(9);return "I give it half a turn. The water leaves so quietly I can hear a pin roll off the bench upstairs.";}
    if(c==702){bathing(3);look(10);return "Look at the short leg. It fits the nick in the tile. They drew round me while I was asleep.";}
    if(c==703||c==706){if(bath(&live)==3)bathing(4);look(11);return "I always thought you were behind it. There's an empty chair. The seat's worn right through."; }
    if(c==704){bathing(6);look(12);return "Eight asks how far we got. I put my feet in beside hers. 'Far enough to come back.'";}
    if(c==705){bathing(5);look(5);return "I leave it empty. Eight says she can bring me a cushion for the chair. I ask her to bring two.";}
    if(!(gear(&live)&15)||(gear(&live)&15)>4)look(1);
    if(c==666){
        int hood=((m&3)+1)%3;
        set(r,WH_F_DAMAGE,(m&~3)|hood);
        return hood==1?"She pulls the hood over the ceiling light.":hood?"A short length of wire brings the little spare bulb on.":"She hooks the shade back over its nail.";
    }
    if(c==667){
        int seat=(((m>>2)&3)+1)%3;
        set(r,WH_F_DAMAGE,(m&~12)|(seat<<2)|(floor_water(&live,r)?32:0));
        return seat==1?"She tries the stool in the middle. It rocks.":seat?"The far wall takes the weight off the short leg.":"Back under the hook. There's a pale square where it lived.";
    }
    if(c==668){chalk_set(r,!chalk_at(&live,r));return chalk_at(&live,r)?"A cross, just above the highest water mark.":"Chalk dust sticks to the wet palm of her hand.";}
    if(c==669||c==709){
        int p=lamp_at(&live);
        if(p>=0)set(p,WH_F_DAMAGE,live.state[p].damage&~64);
        gear_write((gear(&live)&~((1023u<<4)|(63u<<20)))|(p<0?(unsigned)(r+1)<<4:0));
        return p<0?"She hangs the little tin lamp from the stool.":"She winds in the long cord and lifts the lamp by its cold handle.";
    }
    if(c==670){print_at(r,imprint(&live,r));earned(1);return "She presses thin paper over the teeth of the wheels and rubs it with the side of a pencil.";}
    if(c==671){
        int a=proof(&live,r);
        print_at(r,imprint(&live,r));earned(2);
        set(r,WH_F_DAMAGE,(m&~15)|(a&15));chalk_set(r,(a>>4)&1);
        set(d,WH_F_DOOR,(a>>5)&31);
        return "All the teeth fit the old marks. I can put the room back. I can't put myself back in it.";
    }
    if(c==672){
        int a=((g&3)+1)%3;
        set(d,WH_F_DOOR,(g&~3)|a);
        return a==1?"Water beads at every joint along the line.":a?"The pipes buck. A row of floor drains spills over.":"She vents the branch. The last of the water runs back down the line.";
    }
    if(c==673){set(d,WH_F_DOOR,g^4);return g&4?"A shiver of light comes along the cable.":"The relay falls open. In the sudden quiet a cage comes down.";}
    if(c==674){
        int a=((g>>3)+1)%3;set(d,WH_F_DOOR,(g&7)|(a<<3));
        return !a?"A run of cold drops along the handrail.":a==1?"Steam begins to curl out of the bleed holes.":"She wipes a little window in the steam with her sleeve.";
    }
    if(gear(&live)&(63u<<20))gear_write(gear(&live)&~(63u<<20));
    set(r,WH_F_DAMAGE,m^64);
    return m&64?"Never mind. I'll leave it there.":"Give me an hour with the lamp. I'll find a place for it.";
}
