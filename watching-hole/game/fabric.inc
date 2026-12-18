/* The Night Rounds. The street plan is permanent. Heating, lights, weather,
 * water and the improvements in each room belong to the supplied cursor. */
static int footwork(const wh_world *w,int k,int r);
typedef struct {
    int16_t landmark,shaft,landmark_dm,shaft_dm,sight;
    uint8_t traffic,egress,insulation;
} FabricPlan;
static FabricPlan fabric_plan[WH_MAX_ROOMS];
static int fabric_ready;

/* Approximate log2(1 + number of pairs) in 256ths, interpolating within
 * each octave. This keeps the small shortcuts legible beside the big lifts. */
static int fabric_scale(uint64_t n){
    int shifts=0;
    n+=8192;
    while(n>=16384){n>>=1;shifts++;}
    return 256*shifts+(int)(n-8192)/32;
}

/* Brandes betweenness on the pedestrian graph, with doors as unit steps.
 * Start one breadth-first wave per room. On the return pass each shortest
 * route shares credit in proportion to its prefix path count. Contributions
 * have twelve fractional bits. Endpoints receive no credit. Undirected pairs
 * arrive twice, hence 8192 units per pair when taking the logarithm. */
static void fabric_traffic(void){
    static int16_t distance[WH_MAX_ROOMS],parent[WH_MAX_ROOMS],link[WH_MAX_EDGES];
    static uint32_t paths[WH_MAX_ROOMS],credit[WH_MAX_ROOMS];
    static uint64_t pairs[WH_MAX_ROOMS];
    for(int s=0;s<2048;s++){
        for(int i=0;i<2048;i++)distance[i]=-1;
        int n=1;
        geo_queue[0]=s;
        distance[s]=0;paths[s]=1;credit[s]=0;
        for(int i=0;i<n;i++){
            int r=geo_queue[i],hop=distance[r]+1;
            for(int e=geo_rooms[r].head;e>=0;e=geo_ways[e].next){
                int a=geo_ways[e].to;
                if(distance[a]<0){
                    distance[a]=hop;
                    geo_queue[n++]=a;
                    parent[a]=-1;paths[a]=credit[a]=0;
                }
                if(distance[a]!=hop)continue;
                paths[a]+=paths[r];
                link[e]=parent[a];
                parent[a]=e;
            }
        }
        while(n>1){
            int r=geo_queue[--n];
            pairs[r]+=credit[r];
            for(int e=parent[r];e>=0;e=link[e]){
                int a=live.edge[e].from;
                unsigned share=4096u+credit[r];
                if(paths[a]!=paths[r])
                    share=(unsigned)(((uint64_t)share*paths[a]+paths[r]/2)/paths[r]);
                credit[a]+=share;
            }
        }
    }
    int max=1;
    for(int r=0;r<2048;r++){
        int value=fabric_scale(pairs[r]);
        if(value>max)max=value;
    }
    for(int r=0;r<2048;r++)
        fabric_plan[r].traffic=(100*fabric_scale(pairs[r])+max/2)/max;
}

/* Relax two sets of sources simultaneously. Lengths are the actual pitched
 * passage lengths, with ties awarded to the lower address. */
static int fabric_nearer(int16_t *id,int16_t *dm,int source,int length){
    if(source<0||length>*dm||(length==*dm&&source>=*id))return 0;
    *id=source;*dm=length;
    return 1;
}
static void fabric_routes(void){
    for(int r=0;r<2048;r++){
        FabricPlan *p=&fabric_plan[r];
        int site=(r-16)%31;
        int flag=r<16||(r<512?(site==1||site==16||site==23):night_site((r-512)/32)==r);
        p->landmark=flag?r:-1;p->landmark_dm=flag?0:32767;
        int shaft=geo_rooms[r].steps[GEO_SHAFT]==0;
        p->shaft=shaft?r:-1;p->shaft_dm=shaft?0:32767;
    }
    int changed;
    do{
        changed=0;
        for(int r=0;r<2048;r++){
            FabricPlan *p=&fabric_plan[r];
            for(int e=geo_rooms[r].head;e>=0;e=geo_ways[e].next){
                const GeoWay *way=&geo_ways[e];
                const FabricPlan *q=&fabric_plan[way->to];
                changed|=fabric_nearer(&p->landmark,&p->landmark_dm,q->landmark,q->landmark_dm+way->length);
                changed|=fabric_nearer(&p->shaft,&p->shaft_dm,q->shaft,q->shaft_dm+way->length);
            }
        }
    }while(changed);
}

/* Max flow with unit capacity per passage. All other shaft mouths are
 * exits. Cancelling a path via a reverse arc lets an earlier choice change
 * instead of accidentally using up two viable routes. */
static int fabric_escape(int s){
    static int16_t incoming[WH_MAX_ROOMS];
    static int8_t flow[WH_MAX_EDGES];
    for(int i=0;i<live.edge_count;i++)flow[i]=0;
    int count=0;
    while(count<4&&count<geo_rooms[s].degree){
        for(int r=0;r<2048;r++)incoming[r]=-1;
        incoming[s]=-2;
        geo_queue[0]=s;
        int n=1,exit=-1;
        for(int i=0;i<n&&exit<0;i++){
            int r=geo_queue[i];
            for(int e=geo_rooms[r].head;e>=0;e=geo_ways[e].next){
                int a=geo_ways[e].to;
                if(flow[e]>0||incoming[a]!=-1)continue;
                incoming[a]=e;
                if(fabric_plan[a].shaft==a){exit=a;break;}
                geo_queue[n++]=a;
            }
        }
        if(exit<0)break;
        for(int r=exit;r!=s;){
            int e=incoming[r],a=live.edge[e].from;
            ++flow[e];
            for(int j=geo_rooms[r].head;j>=0;j=geo_ways[j].next)
                if(geo_ways[j].to==a){--flow[j];break;}
            r=a;
        }
        count++;
    }
    return count;
}

/* Follow a sight line through successive aligned openings, stopping at
 * corners or a change of deck. Long oblique concourses must actually be
 * collinear, even if their compass labels happen to agree. */
static int fabric_sight(int s){
    const GeoRoom *p=&geo_rooms[s];
    int best=0;
    for(int e=p->head;e>=0;e=geo_ways[e].next){
        int r=geo_ways[e].to;
        if(geo_rooms[r].tier!=p->tier)continue;
        int dx=geo_rooms[r].east-p->east,dy=geo_rooms[r].south-p->south;
        int length=geo_ways[e].length;
        for(;;){
            const GeoRoom *q=&geo_rooms[r];
            int next=-1;
            for(int j=q->head;j>=0;j=geo_ways[j].next){
                const GeoRoom *a=&geo_rooms[geo_ways[j].to];
                int x=a->east-q->east,y=a->south-q->south;
                if(a->tier==p->tier&&dx*y==dy*x&&dx*x+dy*y>0){next=j;break;}
            }
            if(next<0)break;
            length+=geo_ways[next].length;r=geo_ways[next].to;
        }
        if(length>best)best=length;
    }
    return 3+(best+5)/10;
}

static void fabric_init(void){
    if(fabric_ready)return;
    static const uint8_t hold[8]={42,65,38,12,87,53,17,47};
    fabric_routes();
    fabric_traffic();
    for(int r=0;r<2048;r++){
        fabric_plan[r].egress=fabric_escape(r);
        fabric_plan[r].insulation=hold[geo_rooms[r].material];
        fabric_plan[r].sight=fabric_sight(r);
    }
    fabric_ready=1;
}

typedef struct {
    int degrees,light,noise,vapour,depth,wind,work;
} FabricAir;
static int fabric_abs(int x){return x<0?-x:x;}

/* A roof sees the sun first. Air temperature peaks three hours after noon
 * and each buried floor lags the one above it by a further 75 minutes. */
static FabricAir fabric_air(const wh_world *w,int r){
    const GeoRoom *p=&geo_rooms[r];
    int d=p->district,z=p->tier,roof=p->exposed;
    int time=w->minute%1440,rain=rain_at(w->minute,d);
    int sun=bound_percent(150-fabric_abs(time-750)/3);
    int phase=(time+1440-75*z)%1440;
    int daily=100-fabric_abs(phase-900)*200/720;
    if(phase<180)daily=100-(phase+540)*200/720;
    int work=footwork(w,308,r);
    int lantern=!!(work&4),brace=!!(work&8),bed=!!(work&2);
    int circuit=w->state[d].door,power=!(circuit&4);
    int fixture=r<512?w->state[r].damage&3:0;
    int lamp=lamp_at(w)==r||fixture==2;
    int mm=head_at(w,r,w->minute/15);
    int damp=100*mm/(mm+14),ins=fabric_plan[r].insulation;
    int wind=6+76/(1+p->steps[GEO_SHAFT])+4*p->degree+roof*(rain+2)/12;
    if((p->mask&5)==5||(p->mask&10)==10)wind+=8;
    wind=bound_percent(wind);
    if(brace)wind=(wind+1)/3;

    /* The audible machine may be across a district boundary. Its switch
     * belongs to its own circuit. Distance follows the doors, never walls. */
    const GeoRoom *machine=&geo_rooms[p->source];
    int running=!(w->state[machine->district].door&4);
    int cycle=(w->minute+47u*machine->district+19u*(p->source%7))%360u;
    int hum=running?(cycle<90?39:cycle<300?85:60):0;
    hum=hum*4/(4+3*p->steps[GEO_SOUND]);
    int warmth=153+6*z+(daily*(16+roof))/(135+z*30)
               +ins/8+hum/4+9*(circuit>>3)-damp/3-rain*(roof+25)/32;
    if(r==0)warmth+=25;
    if(p->use==9||p->use==13)warmth+=power?14:2;
    int light=2+(power&&fixture==0?10+(int)(geo_grain(r+419u)%26):0)
                +roof*sun*(10-rain)/1200;
    int noise=5+hum+wind/8+damp/5+roof*rain/7;
    int moisture=49+4*z+34*damp/100+rain*(24+roof)/17-wind/7;
    if(work&1)moisture+=4;
    if(brace)noise=noise*3/4;
    return (FabricAir){warmth+28*lantern+10*lamp+7*bed,
        light+61*lantern+42*lamp,noise,moisture-7*lantern-3*lamp,mm,wind,work};
}

static int fabric(const wh_world *w,int k,int r){
    if(!fabric_ready||(unsigned)r>=2048||k<310||k>329)return -1;
    const FabricPlan *plan=&fabric_plan[r];
    const GeoRoom *p=&geo_rooms[r];
    switch(k){
        case 318:return plan->traffic;
        case 319:return plan->landmark;
        case 320:return plan->shaft;
        case 321:return plan->shaft_dm;
        case 322:return plan->egress;
        case 325:return plan->insulation;
        case 327:return plan->landmark_dm;
    }

    /* One finite-volume exchange across each open door. Width and run
     * limit conductance. Light arriving obliquely from the next room adds
     * to direct illumination. Louder rooms also carry sound down a stair. */
    FabricAir air=fabric_air(w,r);
    int heat=0,moist=0,draft=0,noise=0,light=0,weight=0;
    for(int e=p->head;e>=0;e=geo_ways[e].next){
        const GeoWay *way=&geo_ways[e];
        int a=way->to;
        if(!path_open(w,r,a))continue;
        FabricAir peer=fabric_air(w,a);
        int g=1800/(80+way->length);
        if(g<1)g=1;
        if(geo_rooms[a].tier!=p->tier)g=(g+1)/2;
        if((air.work|peer.work)&8)g=(g+1)/2;
        weight+=g;
        heat+=g*peer.degrees;moist+=g*peer.vapour;
        draft+=g*peer.wind;noise+=g*peer.noise;
        light+=g*peer.light;
    }
    int temp=(air.degrees*46+heat)/(46+weight);
    if(k==310)return temp;
    int lit=bound_percent(air.light+light/60);
    if(k==311)return lit;
    int sound=bound_percent((air.noise*50+noise)/(42+weight));
    if(k==312)return sound;
    int wind=bound_percent((air.wind*60+draft)/(60+weight));
    if(k==316)return wind;
    int rh=bound_percent((air.vapour*42+moist)/(42+weight)+(183-temp)/5);
    if(k==313)return rh;

    /* Dew point uses the linear rule of thumb, about a degree of cooling
     * for every five percentage points below saturation. A cold uninsulated
     * wall gets there before the middle of the room. */
    int dew=temp-2*(100-rh);
    if(k==328)return dew;
    int wet=100*air.depth/(air.depth+22);
    int wall=temp-((100-plan->insulation)*(23+wind/3+wet/3))/100;
    int condensate=bound_percent(40+2*(dew-wall));
    if(k==326)return condensate;
    if(k==315){
        static const uint8_t porous[8]={12,22,14,2,31,4,1,9};
        return bound_percent((rh-55)/2+condensate/3+wet/3+porous[p->material]
                             -wind/5-(lit>60?8:0));
    }
    if(k==323){
        int limit=4+lit*lit/24;
        limit=limit*(170-condensate)/170;
        return limit<plan->sight?limit:plan->sight;
    }
    if(k==324){
        /* Speed of sound in tenths of m/s. The open room resonates at a
         * harmonic of its short dimension. A running motor adds its note. */
        int span=0;
        while((span+1)*(span+1)<=100*basin_area[r])span++;
        int mode=2+(int)(geo_grain(p->source)%4);
        int note=(3310+6*temp/10)*mode/(2*span);
        return note+sound/5+wind/8;
    }
    if(k==329){
        int drying=(100-rh)*2+wind+lit/4+temp/8;
        if(drying<10)drying=10;
        return (14400+drying-1)/drying;
    }
    int bed=!!(air.work&2),brace=!!(air.work&8);
    int shelter=bound_percent(67+plan->insulation/4-p->exposed/3-wind/3
                              -wet/3-plan->traffic/6+bed*17+brace*12);
    if(k==317)return shelter;
    return bound_percent(77+shelter/4+bed*13-fabric_abs(temp-199)/4-wind/7
                         -wet/4-sound/6-fabric_abs(rh-52)/3-(lit<20?20-lit:0));
}
