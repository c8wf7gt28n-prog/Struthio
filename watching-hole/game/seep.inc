/* What the skirting boards remember. A gravity drain carries the water.
 * This layer measures what stays in the wood and masonry. The filtered
 * background follows the catchment even where nobody walks. Concentrated
 * stains are recorded when a footfall, a drain or the maintenance sweep
 * disturbs the surface. Every measurement belongs to a single replay cursor.
 *
 * patina  [0..6] trapped moisture   [7..15] abrasion in fifths of a point
 *         [16..30] last staining footfall + 1 (zero means never).
 * The timestamp is indexed through the real trail. A pause between rounds
 * therefore dries a wall without spending any extra journal entries. */
static int seep_age(const wh_world *w,int r){
    int step=(int)(w->state[r].patina>>16);
    if(!step)return -1;
    int when=step>24576?year_step(step-24577,0):round_step(step-1,0);
    /* During the commit of this step its footfall has no index yet. */
    return when<0||w->minute<(unsigned)when?0:(int)(w->minute-(unsigned)when);
}
static int seep_residual(const wh_world *w,int r){
    /* Flagstone, brick, concrete, iron grille, oak, tile, brass, slate. */
    static const uint16_t half_life[8]={230,435,265,65,580,90,55,165};
    int age=seep_age(w,r);
    if(age<0)return 0;
    int half=half_life[geo_rooms[r].material];
    if(w->state[r].furniture&4u)half=half*3/4;
    int held=(int)(w->state[r].patina&127u);
    return held*half/(age+half);
}
static int seep_fixed(const wh_world *w,int r){return self(w,2015)==r+1;}
static int seep_wet(int mm){return 100*mm/(mm+19);}
static int seep_feed(const wh_world *w,int r,int *source){
    /* The actual last discharge arrives one quarter hour after release.
     * The rim of a pipe also wicks moisture from an older upstream stain.
     * Each score describes a single wettest joint, not extra water volume. */
    int tick=(int)(w->minute/15),best=0;
    *source=-1;
    if(tick<=h_start(w))return 0;
    for(int e=geo_rooms[r].head;e>=0;e=geo_ways[e].next){
        int a=geo_ways[e].to;
        if(geo_rooms[a].receiver!=r)continue;
        int flow=seep_wet(head_at(w,a,tick-1));
        int leak=(3*flow+2*seep_residual(w,a))/10;
        if(w->state[a].furniture&8u)leak=leak*2/3;
        if(seep_fixed(w,a))leak/=4;
        if(w->state[r].furniture&8u)leak=leak*2/3;
        if(seep_fixed(w,r))leak/=4;
        if(leak>best||(leak==best&&a<*source)){best=leak;*source=a;}
    }
    return best;
}
static int seep_fresh(const wh_world *w,int r,int *peer,int *feed){
    /* A short, causal response to the actual head plus a slower tail
     * from the repeating rain load. No walk over the whole catchment. */
    static const uint8_t uptake[8]={66,92,73,34,100,46,28,61};
    static const uint8_t lag[5]={0,1,4,16,48};
    static const uint8_t mass[5]={9,4,3,2,2};
    int tick=(int)(w->minute/15),first=h_start(w),soak=0;
    for(int i=0;i<5&&tick-lag[i]>=first;i++)
        soak+=mass[i]*seep_wet(head_at(w,r,tick-lag[i]));
    int local=soak*uptake[geo_rooms[r].material]/2000;
    if(w->state[r].furniture&8u)local=local*3/4;
    if(seep_fixed(w,r))local=local*2/5;
    *feed=seep_feed(w,r,peer);
    return bound_percent(local+*feed);
}
static int il_ecology(const wh_world *w,int k,int r){
    if((unsigned)r>=2048||!works_ready||!hydro_on(w))return -1;
    unsigned mark=w->state[r].patina;
    int wear=(int)((mark>>7)&511u)/5;
    if(k==391)return wear;
    if(k==396)return seep_age(w,r);
    if(k==397)return seep_residual(w,r);
    if(k==398)return (int)(mark>>16)-1;
    int peer,flow;
    if(k==393||k==394){
        flow=seep_feed(w,r,&peer);
        return k==393?peer:flow;
    }
    int fresh=seep_fresh(w,r,&peer,&flow),held=seep_residual(w,r);
    int damp=fresh>held?fresh:held;
    if(k==390)return damp;
    if(k==392){
        static const uint8_t swell[8]={56,82,68,33,125,40,32,58};
        int warp=damp*swell[geo_rooms[r].material]/100+wear/2;
        if(w->state[r].furniture&8u)warp/=3;
        if(seep_fixed(w,r))warp/=2;
        return bound_percent(warp);
    }
    if(k==395){
        int glass=100-damp/3-wear/4;
        return (fabric(w,311,r)*glass+50)/100;
    }
    return -1;
}
static unsigned seep_sample(int step,int r,int walked){
    int peer,flow;
    int fresh=seep_fresh(&live,r,&peer,&flow);
    unsigned old=live.state[r].patina;
    if(fresh<9||fresh<seep_residual(&live,r))return old;
    /* Drying leaves the damage behind. A brace or a restored drain slows
     * further damage but cannot un-scratch the surface. */
    int amount=fresh+(walked?12:0);
    if(live.state[r].furniture&8u)amount/=2;
    if(seep_fixed(&live,r))amount/=2;
    int wear=(int)((old>>7)&511u)+amount/24;
    if(wear>500)wear=500;
    return (unsigned)fresh|((unsigned)wear<<7)|((unsigned)step<<16);
}
static void il_weather(int tick,int room){
    /* One visit and at most one second sample. Alternate the next drain
     * with a coprime sweep covering every address in 4,096 quarter hours.
     * Evaluate both samples before either write to avoid order feedback. */
    int other=(tick&1)?geo_rooms[room].receiver:((tick/2*863)&2047);
    unsigned a=seep_sample(tick,room,1);
    int pair=other>=0&&other!=room;
    unsigned b=pair?seep_sample(tick,other,0):0;
    if(a!=live.state[room].patina)set(room,WH_F_PATINA,(int)a);
    if(pair&&b!=live.state[other].patina)set(other,WH_F_PATINA,(int)b);
}
