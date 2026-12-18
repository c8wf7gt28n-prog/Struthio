/* The Watershed. Only fixed geometry lives here. Historical inspections and
 * live turns share it without adding a single word to the turn journal.
 * The atlas validator guarantees a simple, connected, reciprocal walk graph.
 * Pipes, sound links and observation slots never count as ways through. */
enum { GEO_HOME, GEO_SHAFT, GEO_SOUND };
typedef struct {
    int16_t east, south, height, head, bridge_to, receiver, apex, source;
    int16_t steps[3];
    uint8_t district, tier, use, material, exposed, degree, mask, bridges;
    uint8_t to_sink, upstream;
} GeoRoom;
typedef struct {
    int16_t to, next, length;
    uint8_t bearing;
} GeoWay;
static GeoRoom geo_rooms[WH_MAX_ROOMS];
static GeoWay geo_ways[WH_MAX_EDGES];
static int16_t geo_queue[WH_MAX_ROOMS];

static unsigned geo_grain(unsigned n){
    n=(n^0xb6e42d9bu)*0x9e3779b9u;
    n=(n^(n>>16))*0x85ebca6bu;
    return n^(n>>13);
}

/* Room uses follow the authored titles. Rotate night entries by the same
 * amount as the district's post, including its tools and machinery. */
static void geo_address(int r){
    enum { LANDING,PASSAGE,STORE,WORKSHOP,PUMP,OFFICE,COUNTER,SORT,LOOKOUT,
           KITCHEN,WASH,BEDROOM,COMMON,POWER,ARCHIVE,YARD };
    static const uint8_t hubs[16]={
        COMMON,PUMP,PUMP,LOOKOUT,PUMP,ARCHIVE,LOOKOUT,PASSAGE,
        LANDING,POWER,PUMP,LANDING,KITCHEN,WORKSHOP,LANDING,PASSAGE
    };
    static const uint8_t streets[31]={
        PASSAGE,STORE,PASSAGE,WORKSHOP,PASSAGE,YARD,PASSAGE,COUNTER,
        PUMP,STORE,WORKSHOP,SORT,STORE,POWER,COUNTER,WORKSHOP,
        COMMON,PUMP,COUNTER,LANDING,WORKSHOP,WORKSHOP,STORE,PASSAGE,
        OFFICE,LOOKOUT,WORKSHOP,STORE,YARD,WORKSHOP,PASSAGE
    };
    static const uint8_t night[3][32]={
        {LANDING,SORT,WORKSHOP,COUNTER,OFFICE,WORKSHOP,SORT,SORT,
         LOOKOUT,WORKSHOP,STORE,OFFICE,COUNTER,COUNTER,STORE,PASSAGE,
         ARCHIVE,OFFICE,WASH,OFFICE,COUNTER,STORE,SORT,POWER,
         SORT,OFFICE,OFFICE,COUNTER,COMMON,COUNTER,SORT,SORT},
        {LANDING,PUMP,WORKSHOP,PUMP,PASSAGE,PUMP,PUMP,PUMP,
         PASSAGE,POWER,PUMP,PUMP,STORE,POWER,PUMP,LOOKOUT,
         PUMP,PUMP,PUMP,POWER,PUMP,PUMP,PUMP,LANDING,
         WORKSHOP,POWER,WASH,WORKSHOP,PUMP,POWER,PUMP,PUMP},
        {LANDING,BEDROOM,KITCHEN,BEDROOM,KITCHEN,COMMON,STORE,LOOKOUT,
         COMMON,BEDROOM,BEDROOM,COMMON,BEDROOM,PASSAGE,OFFICE,BEDROOM,
         WASH,LOOKOUT,KITCHEN,STORE,BEDROOM,COMMON,COMMON,COMMON,
         WASH,BEDROOM,STORE,WORKSHOP,WORKSHOP,BEDROOM,LOOKOUT,BEDROOM}
    };
    /* Flagstone, brick, concrete, iron grating, oak, tile, brass, slate.
     * Choose between floors appropriate to the work done in the room. */
    static const uint8_t floor[16][3]={
        {0,3,6},{0,1,7},{1,2,4},{1,2,6},{2,3,5},{4,5,7},{4,5,6},{1,4,7},
        {0,6,7},{1,5,7},{2,5,5},{4,4,7},{0,4,5},{1,2,3},{4,5,7},{0,1,7}
    };
    int d=r<16?r:r<512?(r-16)/31:(r-512)/96;
    int z=r<512?0:1+(r-512)/32%3;
    int row=d/4,col=(row&1)?3-d%4:d%4;
    int site=r<16?-1:z?(r-512)%32:(r-16)%31;
    int width=z?8:6;
    GeoRoom *p=&geo_rooms[r];
    *p=(GeoRoom){.district=d,.tier=z,.head=-1,.bridge_to=-1,
                 .receiver=-1,.upstream=1,.apex=r,.source=-1};
    p->east=100*col+(site<0?0:10+10*(site%width));
    p->south=100*row+(site<0?0:10+10*(site/width));
    if(r<16){
        p->use=hubs[r];
        if(r==1||r==9||r==11)p->source=r;
    }else if(!z){
        int i=(site+11*d)%31;
        p->use=!site?LANDING:site==1||site==16||site==23?YARD:
               site==29?PASSAGE:site==30?STORE:streets[i];
        if(p->use==POWER||(p->use==WORKSHOP&&(i==15||i==21)))p->source=r;
    }else{
        int i=site?1+(site-1+11*d+7*(z-1))%31:0;
        p->use=night[z-1][i];
        /* Seal forge and address mill. Fan, chain drive and piston bed.
         * Even the quietest lodging hears a machine through real doors. */
        if((z==1&&(i==5||i==9))||(z==2&&(i==9||i==13||i==29)))p->source=r;
    }
    unsigned grain=geo_grain(r);
    p->material=r==8?6:floor[p->use][grain%3];
    p->exposed=z?0:p->use==YARD?74+grain%27:site==0?64+grain%20:
               r<16?3+grain%16:12+grain%56;
    if(z==3&&!site){
        /* South and east run down towards the sea. Fix the outfall first,
         * then survey upwards along each actual drain. Datum in cm. */
        p->height=90+42*(3-row)+19*(3-col)+(int)(grain%31)-1800;
    }
}

/* All 16 outfalls at once. Every district's four decks join at the same
 * stack of stairs. Reverse discovery order puts the complete catchment
 * above a drain in hand before we pass it to the next lower room. */
static void geo_drainage(void){
    int n=0;
    for(int d=0;d<16;d++)geo_queue[n++]=512+96*d+64;
    for(int i=0;i<n;i++){
        int r=geo_queue[i];
        GeoRoom *p=&geo_rooms[r];
        for(int e=p->head;e>=0;e=geo_ways[e].next){
            int a=geo_ways[e].to;
            GeoRoom *q=&geo_rooms[a];
            if(q->district!=p->district||q->tier>p->tier||q->receiver>=0||
               (q->tier==3&&a%32==0))continue;
            unsigned grain=geo_grain(a+2048);
            q->receiver=r;
            q->to_sink=p->to_sink+1;
            q->height=p->height+(p->tier==q->tier?4+(int)(grain%13):570+(int)(grain%61));
            geo_queue[n++]=a;
        }
    }
    while(n>0){
        GeoRoom *p=&geo_rooms[geo_queue[--n]];
        if(p->receiver<0)continue;
        GeoRoom *q=&geo_rooms[p->receiver];
        q->upstream+=p->upstream;
        int a=p->apex,b=q->apex;
        int delta=geo_rooms[a].to_sink-geo_rooms[b].to_sink;
        if(delta>0||(delta==0&&a<b))q->apex=a;
    }
}

/* Iterative Tarjan bridge search. An exit is a bridge exactly when the
 * child's subtree has no return to the parent or any of its ancestors.
 * Store the parent on the child, so both directions answer identically. */
static void geo_bridges(void){
    static int16_t first[WH_MAX_ROOMS],low[WH_MAX_ROOMS],next[WH_MAX_ROOMS];
    for(int r=0;r<2048;r++)first[r]=0;
    int top=0,clock=1;
    geo_queue[0]=0;
    first[0]=low[0]=1;
    next[0]=geo_rooms[0].head;
    while(top>=0){
        int r=geo_queue[top],e=next[r];
        int parent=top?geo_queue[top-1]:-1;
        if(e<0){
            top--;
            if(parent<0)break;
            if(low[r]>first[parent]){
                geo_rooms[r].bridge_to=parent;
                geo_rooms[r].bridges++;
                geo_rooms[parent].bridges++;
            }
            if(low[r]<low[parent])low[parent]=low[r];
            continue;
        }
        next[r]=geo_ways[e].next;
        int a=geo_ways[e].to;
        if(a==parent)continue;
        if(!first[a]){
            first[a]=low[a]=++clock;
            next[a]=geo_rooms[a].head;
            geo_queue[++top]=a;
        }else if(first[a]<low[r])low[r]=first[a];
    }
}

/* Multi-source shortest walks. The first machine to reach an address
 * wins. Seeding in atlas order breaks equal-distance ties by room id. */
static void geo_walks(int kind){
    int n=0;
    for(int r=0;r<2048;r++){
        GeoRoom *p=&geo_rooms[r];
        int seed=kind==GEO_HOME?r==0:kind==GEO_SOUND?p->source==r:
                 r>=512?r%32==0:r>=16&&(r-16)%31==0;
        p->steps[kind]=seed?0:-1;
        if(seed)geo_queue[n++]=r;
    }
    for(int i=0;i<n;i++){
        GeoRoom *p=&geo_rooms[geo_queue[i]];
        for(int e=p->head;e>=0;e=geo_ways[e].next){
            int a=geo_ways[e].to;
            GeoRoom *q=&geo_rooms[a];
            if(q->steps[kind]>=0)continue;
            q->steps[kind]=p->steps[kind]+1;
            if(kind==GEO_SOUND)q->source=p->source;
            geo_queue[n++]=a;
        }
    }
    /* Light attenuates rapidly away from the open shaft and by deck. */
    if(kind==GEO_SHAFT)for(int r=512;r<2048;r++){
        GeoRoom *p=&geo_rooms[r];
        int sky=geo_rooms[16+31*p->district].exposed;
        p->exposed=(sky>>(2*p->tier))/(1+p->steps[GEO_SHAFT]);
    }
}

/* Find the nearest decimetre by comparing half-step thresholds in cm.
 * The whole map fits inside 400 x 400 x 30 m (diagonal below 6000 dm). */
static int geo_length(int dx,int dy,int dz){
    uint32_t square=(uint32_t)(dx*dx+dy*dy)*10000u+(uint32_t)(dz*dz);
    int lo=0,hi=6000;
    while(lo+1<hi){
        int mid=(lo+hi)/2;
        unsigned threshold=10u*mid-5u;
        if(square>=threshold*threshold)lo=mid;
        else hi=mid;
    }
    return lo;
}

static void geography_init(const wh_world *w){
    for(int r=0;r<2048;r++)geo_address(r);
    /* Prepending in reverse keeps the validator's original door order. */
    for(int i=(int)w->edge_count-1;i>=0;i--){
        const wh_edge *e=&w->edge[i];
        if(!e->open||e->kind<WH_EDGE_DOOR||e->kind>WH_EDGE_LIFT)continue;
        GeoRoom *p=&geo_rooms[e->from];
        geo_ways[i]=(GeoWay){.to=e->to,.next=p->head};
        p->head=i;
        p->degree++;
    }
    geo_drainage();
    geo_bridges();
    geo_walks(GEO_HOME);
    geo_walks(GEO_SHAFT);
    geo_walks(GEO_SOUND);
    for(int r=0;r<2048;r++){
        GeoRoom *p=&geo_rooms[r];
        for(int e=p->head;e>=0;e=geo_ways[e].next){
            GeoWay *way=&geo_ways[e];
            GeoRoom *q=&geo_rooms[way->to];
            int x=q->east-p->east,y=q->south-p->south;
            way->length=geo_length(x,y,q->height-p->height);
            /* Long diagonal concourses take their dominant compass axis.
             * A tie always uses east/west, including the reverse trip. */
            way->bearing=q->tier<p->tier?16:q->tier>p->tier?32:
                         x*x>=y*y?(x>0?2:8):(y>0?4:1);
            p->mask|=way->bearing;
        }
    }
}

static int geo_street(int a,int b,int k){
    if((unsigned)a>=2048||(unsigned)b>=2048||!geo_rooms[a].degree)return -1;
    const GeoRoom *p=&geo_rooms[a],*q=&geo_rooms[b];
    for(int e=p->head;e>=0;e=geo_ways[e].next)if(geo_ways[e].to==b){
        switch(k){
            case 0:return geo_ways[e].length;
            case 2:return p->bridge_to==b||q->bridge_to==a;
            case 3:return q->height-p->height;
            case 6:return geo_ways[e].bearing;
            default:return -1;
        }
    }
    return -1;
}

static int geo(int k,int r){
    if((unsigned)r>=2048||!geo_rooms[r].degree)return -1;
    const GeoRoom *p=&geo_rooms[r];
    switch(k){
        case 231:return p->district;
        case 232:return p->tier;
        case 233:return p->east;
        case 234:return p->south;
        case 235:return p->height;
        case 236:return p->receiver;
        case 237:return p->to_sink;
        case 238:return p->upstream;
        case 239:return p->bridges;
        case 240:return p->degree;
        case 248:return p->material;
        case 251:return p->steps[GEO_HOME];
        case 253:return p->mask;
        case 254:return p->exposed;
        case 255:return p->steps[GEO_SHAFT];
        case 256:return p->use;
        case 257:return p->source;
        case 259:return p->apex;
        case 262:return p->steps[GEO_SOUND];
        default:return -1;
    }
}
