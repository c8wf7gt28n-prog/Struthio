/* The Watershed. The observed head is stored in mm of water, above the
 * standing line pressure. Only *retired* tests require permanent crests.
 * All other samples can be reconstructed from a cursor and a launch time. */
enum { HYDRO=1860, H_HIGH, H_ORIGIN, H_TRIAL=1864, H_COUNT=1896, PERIOD=288 };
static int drawn_shutter(const wh_world *w);
static int hydro_on(const wh_world *w){return life_get(w,HYDRO)!=0;}
static uint16_t runoff[2048][PERIOD],annual[2048],basin_area[2048];
static int works_ready;
static int bound_percent(int x){return x<0?0:x>100?100:x;}
static int gauge(int r,int q){
    int mm=(15*q+basin_area[r]/2)/basin_area[r];
    return mm>800?800:mm;
}
/* Each room holds one quarter-hour of flow. Assemble a periodic solution
 * once in reverse topological order. Tributaries add without losses. */
static void works_init(void){
    if(works_ready)return;
    geography_init(&live);
    int longest=0;
    for(int r=0;r<2048;r++){
        int reach=geo(237,r);
        if(reach>longest)longest=reach;
        basin_area[r]=24+(r*37+geo(248,r)*19)%17+geo(238,r)/9;
        int roof=geo(254,r),d=geo(231,r);
        int z=geo(232,r),rate=2+roof/20,delay=0;
        if(z){
            /* A second inlet. Groundwater from the nearest street column
             * seeps across the casing at each buried site, later on each
             * level. Pump houses have a larger wet perimeter. */
            int site=(r-512)%32;
            int above=16+31*d+6*(site/8)+(site%8>5?5:site%8);
            rate=(geo(254,above)+9)/21+(geo(256,r)==4?3:0);
            delay=6*z+site%6;
        }
        for(int i=0;i<PERIOD;i++)
            runoff[r][i]=rate*rain_at(((i+PERIOD-delay)%PERIOD)*15,d);
    }
    for(int h=longest;h>=0;h--)for(int r=0;r<2048;r++)if(geo(237,r)==h){
        int down=geo(236,r);
        for(int i=0;i<PERIOD;i++){
            int q=runoff[r][i];
            if(down>=0)runoff[down][(i+1)%PERIOD]+=q;
            if(annual[r]<q)annual[r]=q;
        }
    }
    works_ready=1;
}
static int h_start(const wh_world *w){
    return (int)(life_get(w,H_ORIGIN)|(life_get(w,H_HIGH)<<24));
}
typedef struct{int origin,tick,width;} Trial;
static Trial sluice(const wh_world *w,int d){
    unsigned info=life_get(w,H_TRIAL+2*d);
    return (Trial){(int)(info&4095)-1,(int)(life_get(w,H_TRIAL+2*d+1)|((info>>13)<<24)),info&4096?8:4};
}
static int wave_offset(Trial a,int r){
    if(a.origin<0)return -1;
    int n=geo(237,a.origin)-geo(237,r),p=a.origin;
    for(int j=0;j<n;j++)p=geo(236,p);
    return p==r?n:-1;
}
static int pulse_left(Trial a,int tick){
    int n=a.origin<0?0:a.tick+geo(237,a.origin)+a.width-tick;
    return n>0?n:0;
}
static int discharge(const wh_world *w,int r,int tick){
    Trial a=sluice(w,geo(231,r));
    int q=runoff[r][tick%PERIOD];
    if(!pulse_left(a,tick))return q;
    int lag=wave_offset(a,r);
    if(lag>=0&&(unsigned)(tick-a.tick-lag)<(unsigned)a.width)q+=2560/a.width;
    return q;
}
static int head_at(const wh_world *w,int r,int tick){return gauge(r,discharge(w,r,tick));}
static int wet_class(int mm){return !mm?0:mm<12?1:mm<105?2:3;}
static int trial_mark(Trial a,int r,int tick){
    int lag=wave_offset(a,r),q=0;
    if(lag<0)return 0;
    for(int i=a.tick+lag;i<=tick&&i<a.tick+lag+a.width;i++){
        int f=runoff[r][i%PERIOD]+2560/a.width;
        if(f>q)q=f;
    }
    return gauge(r,q);
}
static int standing_line(const wh_world *w,int r){return (w->room[r].systems&1)?100:0;}
static int retired(const wh_world *w,int r){return w->state[r].pressure-standing_line(w,r);}
static int crest(const wh_world *w,int r){
    int tick=(int)w->minute/15,first=h_start(w);
    int peak=trial_mark(sluice(w,geo(231,r)),r,tick);
    if(retired(w,r)>peak)peak=retired(w,r);
    int q=0;
    if(tick-first>=PERIOD-1)q=annual[r];
    else for(int t=first;t<=tick;t++)if(runoff[r][t%PERIOD]>q)q=runoff[r][t%PERIOD];
    return peak>gauge(r,q)?peak:gauge(r,q);
}
static int hydro_visible(const wh_world *w){
    return hydro_on(w)&&!(FLAGS(w)&CLOSED)&&!drawn_shutter(w);
}
static int path_open(const wh_world *w,int a,int b){
    if((a==15&&b==11)||(b==15&&a==11))return !!(FLAGS(w)&LIFT);
    if((a==6&&b==14)||(b==6&&a==14))return !!(FLAGS(w)&EYE);
    return 1;
}
static int grade_cost(int a,int b){
    int z=geo(235,b)-geo(235,a);
    return (z>0?z/40:-z/120)+geo_street(a,b,0)/125;
}
int street(int a,int b,int k){
    const wh_world *w=current();
    if(!hydro_visible(w))return -1;
    int dm=geo_street(a,b,0);
    if(dm<0)return -1;
    if(k==1)return path_open(w,a,b);
    if(k==4||k==5){
        int mm=head_at(w,b,w->minute/15);
        if(k==5)return wet_class(mm);
        int rise=geo(235,b)-geo(235,a);
        return dm+(rise>0?rise/2:-rise/8)+mm*2+wet_class(mm)*18+(geo(232,a)!=geo(232,b)?80:0);
    }
    return geo_street(a,b,k);
}
static int hydro_read(const wh_world *w,int k,int r){
    int active=hydro_visible(w);
    if(k==230)return active;
    if(!active||(unsigned)r>=2048)return -1;
    int metric=geo(k,r);
    if(metric!=-1||k==236)return metric;
    int tick=w->minute/15,d=geo(231,r),tier=geo(232,r);
    int q=discharge(w,r,tick),mm=gauge(r,q),shaft=geo(255,r);
    int rain=rain_at(w->minute,d),sun=daylight(w->minute);
    int plant=!(w->state[d].door&4),exposure=geo(254,r);
    Trial pulse=sluice(w,d);
    switch(k){
    case 241:return mm;
    case 242:return crest(w,r);
    case 243:return wet_class(mm);
    case 244:return 167+9*tier+(sun==2?52:sun==0?-46:3)*exposure/100+
        (plant?40:0)/(1+geo(262,r))-mm/10-3*rain+5*(w->state[d].door>>3);
    case 245:return bound_percent((plant?87:12)*5/(5+geo(262,r)*2)+rain*exposure/12+mm/5+geo(240,r)*2);
    case 246:return bound_percent((plant?23+(r*13+d*5)%32:3)+(sun==2?67:sun?39:6)*exposure/100-rain*3);
    case 247:return bound_percent(85/(shaft+1)+geo(240,r)*5+rain*4+(plant?9:0));
    case 249:return q;
    case 250:return head_at(w,r,tick+4);
    case 252:return w->state[r].memory-1;
    case 258:{int s=crest(w,r)-mm;return s<6?0:s<50?1:s<180?2:3;}
    case 260:return head_at(w,r,tick+12);
    case 261:return basin_area[r];
    case 263:return pulse.origin;
    case 264:return pulse_left(pulse,tick);
    case 265:return pulse.origin<0?0:pulse.width;
    case 266:return pulse.origin<0?-1:tick-pulse.tick;
    case 267:return wave_offset(pulse,r);
    case 268:return (int)life_get(w,H_COUNT+d);
    case 269:return (int)life_get(w,HYDRO);
    case 270:return runoff[r][tick%PERIOD];
    case 271:return retired(w,r)>0||trial_mark(pulse,r,tick)>0;
    case 272:return h_start(w);
    default:return -1;
    }
}
/* Sample the same hydraulic model for the graph and the instrument plot.
 * Negative offsets are deliberately excluded. Recall owns the past. */
int forecast(int r,int n){
    const wh_world *w=current();
    if(!hydro_visible(w)||(unsigned)r>=2048||(unsigned)n>PERIOD)return -1;
    return head_at(w,r,w->minute/15+n);
}
static int hydro_allowed(int c){
    if(!life_on(&live)||!bit(HOME)||bit(CLOSED)||drawn_shutter(&live))return 0;
    if(c==WATERSHED)return !hydro_on(&live);
    if(!hydro_on(&live))return 0;
    if(c>WATERSHED&&c<LIMIT)return 1;
    if(c>=TEST_HEAD&&c<TEST_HEAD+4096){
        int d=geo(231,(c-TEST_HEAD)%2048);
        return !pulse_left(sluice(&live,d),live.minute/15);
    }
    return 0;
}
static const char *hydro_act(int c){
    if(c==WATERSHED){
        works_init();
        unsigned tick=live.minute/15;
        life_set(HYDRO,total+1);life_set(H_ORIGIN,tick&0xffffffu);life_set(H_HIGH,tick>>24);
        return "I poured half a cup through a hole in the floor. Eight sent the button back in an envelope. It was still wet.";
    }
    if(c<TEST_HEAD){
        elapsed(c==803?15:c==804?60:360);
        return "I tied a bit of cotton to the lowest rung. From here I can see whether the end has gone dark.";
    }
    int r=(c-TEST_HEAD)%2048,d=geo(231,r),slow=c>=TEST_HEAD+2048;
    Trial prev=sluice(&live,d);
    for(int p=prev.origin;p>=0;p=geo(236,p)){
        int mm=trial_mark(prev,p,live.minute/15);
        if(mm>retired(&live,p))set(p,WH_F_PRESSURE,standing_line(&live,p)+mm);
    }
    if(live.minute%15)elapsed(15-live.minute%15);
    unsigned tick=live.minute/15;
    life_set(H_TRIAL+2*d,(unsigned)(r+1+4096*slow)|((tick>>24)<<13));
    life_set(H_TRIAL+2*d+1,tick&0xffffffu);
    life_set(H_COUNT+d,life_get(&live,H_COUNT+d)+1);
    return slow?"The narrow key turns twice. A fine sheet slips over the lip of the tank.":"I had both hands on the wheel and I still felt it kick. You should hear the stairs.";
}
