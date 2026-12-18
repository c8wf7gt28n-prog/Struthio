/* Hours are opt-in on old tapes. The low seven bits always belong to the
 * original postal system. No derived quantity is copied to the save. */
enum { HOURS_BEGIN=1551, HOURS_HIGH, HOURS_SCENE, PIPS, FRUIT, PROJECT,
       JOB_MINS, JOB_DONE, LAST_JOB, LAST_STUDY, CARE_MODE, PICKED, BEDS=1570 };
static unsigned life_get(const wh_world *w,int slot){
    return w->state[slot].object_bits>>7;
}
static void life_set(int slot,unsigned data){
    if(data>0xffffffu){bad=1;return;}
    set(slot,WH_F_OBJECT_BITS,(live.state[slot].object_bits&127u)|(data<<7));
}
static int life_on(const wh_world *w){return !!life_get(w,HOURS_HIGH);}
static unsigned time_alive(const wh_world *w){
    if(!life_on(w))return 0;
    return w->minute-(life_get(w,HOURS_BEGIN)|((life_get(w,HOURS_HIGH)-1)<<24));
}
/* Drifting weather fronts. A district reaches the inlet's pressure 23 minutes
 * after its predecessor. Every burst has a tail, even when the inlet clears. */
static int rain_at(unsigned minute,int d){
    static const unsigned char pulse[48]={
      0,0,1,3,2,1,0,1,2,3,1,0,0,0,1,2,
      2,1,0,0,3,3,2,1,0,1,0,0,1,2,1,0,
      1,2,2,1,0,0,0,3,2,0,1,0,2,2,3,1};
    return pulse[((minute+4320u-23u*d)/90u)%48u];
}
static int sky(const wh_world *w){return rain_at(w->minute,0);}
static int daylight(unsigned minute){
    int h=minute%1440u/60u;
    return h<5||h>=21?0:h<8?1:h<18?2:3;
}
#include "watershed.inc"
static int mended(const wh_world *w,int r){return !!(w->state[512+r].object_bits&(1u<<19));}
static int shift_at(const wh_world *w,int r){
    int d=circuit(r);
    if(w->state[d].door&4)return 0;
    unsigned i=(w->minute+47u*d+5u*(unsigned)(r%7))%360u;
    return i<90?0:i<135?1:i<315?2:3;
}
static int wet_at(const wh_world *w,int r,unsigned minute){
    int d=circuit(r),cloud=rain_at(minute,d);
    int feed=w->state[d].door,heat=feed>>3,wet=cloud+(feed&3);
    int up=r<16?16+d*31+30:(r-16)%31==0?d:r-1;
    if(!cloud && rain_at(minute+4320u-60u,d)>1)wet++;
    if((r*7+d)%5==3)wet--;
    if(hydro_on(w)){
        int film=wet_class(head_at(w,r,minute/15));
        wet=(wet+film*2+1)/3;
        if(film==3)wet=4;
    }
    if(mended(w,up))wet--;
    if(mended(w,r))wet-=2;
    if(heat>0)wet--;
    if(heat==2)wet--;
    if(floor_water(w,r)&&wet<2)wet=2;
    return wet<0?0:wet>3?3:wet;
}
static int damp(const wh_world *w,int r){return wet_at(w,r,w->minute);}
static int minerals(const wh_world *w,int r){
    if(mended(w,r))return 0;
    unsigned days=time_alive(w)/1440u;
    unsigned k=(days+(unsigned)(r%3)+w->state[r].memory/4u)/3u;
    return k>3?3:(int)k;
}
/* A pan passively receives one measure of condensation every five minutes.
 * Integrate rainfall in those same quanta, bounded by the fill time. */
static int pan(const wh_world *w,int r){
    unsigned stamp=life_get(w,1024+r);
    if(!stamp)return 0;
    if(stamp==0xffffffu)return 3;
    /* The five high bits share the room's observation word. The legal
       journal can outlast a 23-bit clock at five minutes per tick. */
    unsigned origin=(stamp-1u)|((w->state[512+r].object_bits>>26)<<23);
    unsigned now=w->minute/5u,since=now-origin;
    if(since>=36)return 3;
    int water=(int)since;
    for(unsigned i=0;i<since;i++)water+=rain_at((now-i)*5u,circuit(r));
    return water>=36?3:water>=18?2:1;
}
static unsigned bed(const wh_world *w,int d){return life_get(w,BEDS+d);}
static int bedsite(unsigned b,int d){
    int loc=b&63;
    return !loc?-1:loc==1?d:16+31*d+loc-2;
}
static unsigned here_bed(const wh_world *w,int r){
    int d=circuit(r);
    unsigned b=bed(w,d);
    return bedsite(b,d)==r?b:0;
}
enum { DRIP=4096, POLLEN=8192, GATHERED=16384 };
static int points(unsigned b){return (b>>6)&63;}
static int shoot(unsigned b){
    return !b?0:points(b)<3?1:points(b)<10?2:points(b)<24?3:4;
}
static int ripe(unsigned b){return points(b)>=36&&(b&POLLEN)&&!(b&GATHERED);}
static int moth_count(const wh_world *w,int r){
    int nectar=shoot(here_bed(w,r))>=3;
    int lit=lamp_at(w)==r||(w->state[r].damage&3)==2;
    int phase=daylight(w->minute),k=nectar+lit+(phase==3||!phase);
    if(!nectar&&!lit&&(r%3==1||!shift_at(w,r)))k=0;
    if(damp(w,r)==3&&!lit&&k>0)k--;
    return k;
}
static int cause_here(const wh_world *w,int r){
    if(shoot(here_bed(w,r))>=2)return 5;
    if(moth_count(w,r)>=2)return 1;
    if(damp(w,r)>=2)return 0;
    if(minerals(w,r))return 2;
    return shift_at(w,r)==2?3:4;
}
static unsigned notes_at(const wh_world *w,int r){return (w->state[512+r].object_bits>>20)&63;}
static void chalk_note(int r,int cause){
    set(512+r,WH_F_OBJECT_BITS,live.state[512+r].object_bits|(1u<<(20+cause)));
}
static void mark_pips(unsigned bits){life_set(PIPS,life_get(&live,PIPS)|bits);}
static void grow(unsigned from,unsigned to){
    /* Integrate half-hour boundaries, not UI turns. Even a month away is a
       bounded computation and watering the next bed does not change the first. */
    if(from/30==to/30)return;
    for(int d=0;d<16;d++){
        unsigned b=bed(&live,d);
        if(!(b&DRIP)||ripe(b)||(b&GATHERED))continue;
        int r=bedsite(b,d),power=!(live.state[d].door&4),n=points(b);
        int lamp=lamp_at(&live)==r||(live.state[r].damage&3)==2;
        for(unsigned j=from/30+1;j<=to/30;j++){
            unsigned time=j*30;
            int light=daylight(time),wet=wet_at(&live,r,time);
            if((live.state[d].door>>3)==2||wet==3)continue;
            if(n>=10&&(!light||light==3)&&lamp)b|=POLLEN;
            if(n<36&&(lamp||light==2||power))n+=1+(light==2&&wet==1);
            if(n>=36){n=36;if(b&POLLEN)break;}
        }
        b=(b&~(63u<<6))|((unsigned)n<<6);
        life_set(BEDS+d,b);
        if(r==140)mark_pips((n>=3?8:0)|(n>=10?16:0)|(n>=24?32:0));
    }
}
