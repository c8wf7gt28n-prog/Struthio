/* A Life of Her Own. All generative choices are integer functions of
   things Kas knows. No host time, entropy or subsequent commands enter
   the policy. Scores are saved at decision time, before the outcome. */
enum { SELF=1600, TENDENCY, BECKON, BODY, HOURS_ALONE, NDEC, MOBILE, NFOUND,
       LAST_GIFT, SWEET, STARTED, TOTAL_ALONE, UNFINISHED, REWARDS=1620,
       RETURNS=1632, FORECASTS=1640, MARKED=1705, OLD_PLAN, LAST_STEP,
       LIFE_CAP=32768 };
enum { NAP, REPAIR, FRONTIER, STUDY, TEA, GARDEN, KEYS, STRIDE, REFUGE, LINGER, TIN_LETTER };
typedef struct {
    unsigned end,minute;
    int16_t v[106];
} Decision;
/* A rebuildable index, never an independent source of random numbers. */
static Decision diary[LIFE_CAP];
static int last_mouse[512];
static int last_here[512],room_links[512],next_link[WH_MAX_EDGES];
static unsigned replay_end;
static int indexed;
static Checkpoint bookmarks[LIFE_CAP/INTERVAL];
static int unit(int n){return n<0?0:n>100?100:n;}
static int self(const wh_world *w,int slot){return (int)life_get(w,slot);}
static int mind_on(void){return self(&live,SELF);}
static int bodypart(const wh_world *w,int i){return (self(w,BODY)>>(i*7))&127;}
static int site(const wh_world *w){return (self(w,MOBILE)>>3)-1;}
static int comp(const wh_world *w){return self(w,MOBILE)&7;}
static void reset_index(void){
    replay_end=0;indexed=0;
    for(int i=0;i<512;i++){last_here[i]=last_mouse[i]=-1;room_links[i]=-1;}
    for(int i=(int)live.edge_count-1;i>=0;i--){
        const wh_edge *e=live.edge+i;
        if(e->from>=512||e->to>=512||!e->open||e->kind>WH_EDGE_LIFT)continue;
        next_link[i]=room_links[e->from];room_links[e->from]=i;
    }
}
static int evidence(int slot){return self(&live,slot);}
static int chance(int data){return 100*(1+(data&255))/(2+(data&255)+(data>>8));}
static void update_counts(int slot,int yes){
    int row=evidence(slot),a=row&255,b=row>>8;
    if(a+b>=240){a/=2;b/=2;}
    life_set(slot,(a+yes)+256*(b+1-yes));
}
static int rain_slot(int r){return FORECASTS+4*circuit(r)+rain_at(live.minute,circuit(r));}
static int risk(int r){return chance(evidence(rain_slot(r)));}
static int band(int h){
    return h<=4?h-1:h<=8?4:h<=12?5:h<=24?6:7;
}
static int reward(int a){return self(&live,REWARDS+a)-32;}
static void learn_reward(int a,int target){
    int y=reward(a),delta=target-y;
    if(delta)life_set(REWARDS+a,32+y+(delta+(delta>0?3:-3))/4);
}
/* Value of a place, relative to an unvisited one. Per-address value
   occupies an otherwise unused night safety field, initially 64. */
static int learned(const wh_world *w,int r){
    return (int)w->state[512+r].safety-64;
}
static int scale4(int n){return (n+(n>0?2:-2))/4;}
#include "tin.inc"
static int mind_read(const wh_world *w,int k,int r){
    switch(k){
    case 180:return self(w,SELF);
    case 181:return self(w,NDEC);
    case 182:case 183:case 184:return bodypart(w,k-182);
    case 185:return self(w,TENDENCY);
    case 186:return self(w,BECKON);
    case 187:return self(w,HOURS_ALONE);
    case 188:return self(w,NFOUND);
    case 189:return self(w,MARKED);
    case 190:return site(w);
    case 191:return comp(w);
    case 192:return r>=0&&r<512?w->state[512+r].epoch:0;
    case 193:return r>=0&&r<512?(int)w->state[1024+r].epoch-1:-1;
    case 194:return self(w,SWEET);
    case 195:return self(w,TOTAL_ALONE);
    case 196:return r>=0&&r<11?self(w,REWARDS+r)-32:0;
    case 197:return self(w,UNFINISHED);
    case 198:return LIFE_CAP;
    case 199:return self(w,STARTED);
    case 200:return r>=0&&r<512?learned(w,r):0;
    default:return -1;
    }
}
int episode(int i,int k){
    const wh_world *w=current();
    if(i<0||i>=indexed||i>=self(w,NDEC)||k<0||k>=106||drawn_shutter(w)||(FLAGS(w)&CLOSED))return -1;
    if(k>=74&&(!self(w,TIN)||i<self(w,TIN)-1))return -1;
    if(k==79)return (uint16_t)diary[i].v[k];
    return k==1?(int)diary[i].minute:diary[i].v[k];
}
/* A second, read-only cursor for the exact instant AFTER a decision,
   even if 743 other decisions fall under the very same command. */
int memory_begin(int i){
    if(in_memory||episode(i,0)<0)return 0;
    unsigned end=diary[i].end;
    int page=(i+1)/INTERVAL;
    unsigned start=page?diary[page*INTERVAL-1].end:0;
    if(!replay_end||replay_end>end||replay_end<start){
        if(page){
            Checkpoint *b=&bookmarks[page-1];memory_world=live;
            for(int j=0;j<2048;j++)memory_world.state[j]=b->state[j];
            memory_world.kasandra=b->kas;memory_world.observer=b->obs;
            memory_world.minute=b->minute;memory_world.next_sequence=b->sequence;
        }else wh_clone_layout(&memory_world,&live);
        replay_end=start;
    }
    while(replay_end<end){
        if(wh_apply(&memory_world,logbook.event+replay_end)){replay_end=0;return 0;}
        ++replay_end;
    }
    if(drawn_shutter(&memory_world)||(FLAGS(&memory_world)&CLOSED))return 0;
    in_memory=1;return 1;
}
void memory_end(void){in_memory=0;}
static int free_hours(void){
    int r=live.kasandra.room;
    if(r>=512||!bit(HOME)||aboard(&live)||bit(CLOSED)||drawn_shutter(&live))return 0;
    if(!r&&(beat(&live)==2||beat(&live)==9||(sitting(&live)==9&&table_quiet(&live)<3)))return 0;
    if(!r&&visits_read(&live,150,0)==4)return 0;
    return !self(&live,PROJECT);
}
static int mind_allowed(int c){
    if(!life_on(&live)||!bit(HOME)||bit(CLOSED)||drawn_shutter(&live)||live.kasandra.room>=512)return 0;
    if(c==752)return !mind_on()&&free_hours();
    if(!mind_on())return 0;
    if(c>=761)return tin_allowed(c);
    if(c==753)return 1;
    if(c>=754&&c<=757)return self(&live,TENDENCY)!=c-754;
    if(c==758)return 1;
    if(c==759||c==760)return self(&live,NDEC)>self(&live,MARKED);
    return 0;
}
static const char *mind_act(int c){
    look(13);life_set(HOURS_SCENE,0);
    if(c>=761)return tin_act(c);
    if(c==752){
        life_set(SELF,1);life_set(BODY,76+128*42+16384*59);
        for(int i=0;i<10;i++)life_set(REWARDS+i,32);
        life_set(STARTED,total+1);
        return "Leave the latch like that. I want to find out how far I can get before I start to miss you.";
    }
    if(c==753){
        life_set(SELF,3-mind_on());
        return mind_on()==1?"I'll take the long way round.":"I can stay here a while. Take the other end of the blanket.";
    }
    if(c>=754&&c<=757){
        static const char *const asks[]={
            "Good. There's a sound in the wall I've been meaning to follow.",
            "You heard the drip too? I thought I'd got used to it.",
            "I want to see the paint on the other side of the door.",
            "I'll take the little tin. The big one frightens the moths."};
        life_set(TENDENCY,c-754);return asks[c-754];
    }
    if(c==758){
        life_set(BECKON,!self(&live,BECKON));
        return self(&live,BECKON)?"When I hear that, I'll try to get back to the Warm Wall.":"I'll stay out as long as I like, then.";
    }
    int n=self(&live,NDEC),a=diary[n-1].v[6];
    life_set(MARKED,n);learn_reward(a,c==759?30:-26);
    return c==759?"I drew a little star by that one. You can see it through the back of the page.":"I left your mark in the margin. I'll think about it next time.";
}
/* Consecutive away commands are one absence. The first active command
   closes it. Only then can the departure teach the next forecast. */
static void come_back(void){
    int m=self(&live,HOURS_ALONE);
    if(!m)return;
    int j=band((m+59)/60);
    for(int k=0;k<=j;k++)update_counts(RETURNS+k,k==j);
    life_set(HOURS_ALONE,0);
}

/* A shortest-path tree over visited rooms plus the one-door frontier.
   Unknown rooms may be goals but cannot be shortcuts. The heap contains
   at most one live entry per address, with room ID breaking ties. */
typedef struct {int cost,hops,first,pos,wet;} RouteNode;
static RouteNode network_map[512];
static int heap[513],nh;
static int precedes(int a,int b){
    int d=network_map[a].cost-network_map[b].cost;
    return d<0||(!d&&a<b);
}
static void enqueue(int n){
    int i=network_map[n].pos;
    if(i<1)i=++nh;
    while(i>1&&precedes(n,heap[i/2])){
        heap[i]=heap[i/2];network_map[heap[i]].pos=i;i/=2;
    }
    heap[i]=n;network_map[n].pos=i;
}
static int take_min(void){
    int a=heap[1],b=heap[nh--],i=1;
    network_map[a].pos=-1;
    if(nh){
        while(i*2<=nh){
            int j=2*i;if(j<nh&&precedes(heap[j+1],heap[j]))++j;
            if(precedes(b,heap[j]))break;
            heap[i]=heap[j];network_map[heap[i]].pos=i;i=j;
        }
        heap[i]=b;network_map[b].pos=i;
    }
    return a;
}
static int known(int n){return live.state[n].memory>1;}
static void routes(int start,int energy,int mouse){
    nh=0;
    for(int i=0;i<512;i++)network_map[i]=(RouteNode){30000,0,-1,0,mouse?tin_risk(i):risk(i)};
    network_map[start].cost=0;network_map[start].first=start;enqueue(start);
    while(nh){
        int a=take_min();RouteNode at=network_map[a];
        if(!known(a))continue;
        for(int j=room_links[a];j>=0;j=next_link[j]){
            const wh_edge *e=live.edge+j;int n=e->to;
            if(network_map[n].pos<0||(((a==15&&n==11)||(a==11&&n==15))&&!bit(LIFT)))continue;
            if(((a==6&&n==14)||(a==14&&n==6))&&!bit(EYE))continue;
            int cost=at.cost+5+network_map[n].wet/16+(energy<30?4:0)+
              (e->kind==WH_EDGE_LADDER?3:e->kind==WH_EDGE_CRAWL?2:0)+
              (known(n)&&floor_water(&live,n)==2?5:0);
            if(mouse)cost=at.cost+tin_cost(n,e->kind,network_map[n].wet);
            else if(tin_on()&&(tint(&live,n)&128))cost-=2;
            if(hydro_on(&live)){
                cost+=grade_cost(a,n);
                if(known(n))cost+=head_at(&live,n,live.minute/15)/(mouse?12:24);
            }
            if(cost>=network_map[n].cost)continue;
            network_map[n].cost=cost;network_map[n].first=a==start?n:at.first;
            network_map[n].hops=at.hops+1;enqueue(n);
        }
    }
}
#include "dispatch.inc"
typedef struct {int r,kind,score,p[8];} Bid;
typedef struct {
    int start,en,lonely,curious,dark,expect,go_home,bias,task,last,stage,where,n;
    Bid best,other;
} Plan;
static int outranks(Bid a,Bid b){
    if(a.score!=b.score)return a.score>b.score;
    if(a.r!=b.r)return a.r<b.r;
    return a.kind<b.kind;
}
static void offer(Plan *p,int r,int kind,int use,int body,int friend,int interest,int later){
    int bias=0;
    if(p->bias==1&&(kind==REPAIR||kind==REFUGE))bias=31;
    if(p->bias==2&&kind==FRONTIER)bias=40;
    if(p->bias==3&&kind==GARDEN)bias=46;
    if(p->go_home&&!r&&kind==TEA)bias=1200;
    int habit=reward(kind)+scale4(learned(&live,r));
    if(p->n>=1&&diary[p->n-1].v[2]==r&&r!=p->start)habit-=11;
    if(p->task==1+kind*512+r&&r!=p->start)habit+=21;
    if(p->last==kind&&kind!=KEYS&&kind!=TEA)habit-=18;
    if(kind!=NAP&&kind!=TEA&&kind!=LINGER&&p->en<23)body-=42;
    if(r!=p->start)later-=(network_map[r].hops>1?p->expect/6:0);
    if(!r)later+=p->expect/4;
    Bid b={r,kind,0,{use,body,friend,interest,later,habit,-network_map[r].cost,bias}};
    for(int i=0;i<8;i++)b.score+=b.p[i];
    if(outranks(b,p->best)){p->other=p->best;p->best=b;}
    else if(outranks(b,p->other))p->other=b;
}
/* Slowly increasing pressure on unfinished work. The clock is in
   decisions, not commands, so opening a screen cannot change it. */
static int delay_bonus(int n,int kind,int weight,int ceiling){
    for(int j=1;j*weight<=ceiling&&j<=n;j++)if(diary[n-j].v[4]==kind)return (j-1)*weight;
    return n*weight<ceiling?n*weight:ceiling;
}
static int garden_job(int r){
    int d=circuit(r);unsigned b=here_bed(&live,r);
    if(!b){
        if(r==140)return !(self(&live,PIPS)&1)?7:5;
        /* A new bed needs a familiar, repaired site and one harvested pear. */
        if(!bed(&live,d)&&(self(&live,PIPS)&128)&&d!=4&&mended(&live,r)&&
           live.state[512+r].epoch>=2&&r!=0&&floor_water(&live,r)<2)return 5;
        return -1;
    }
    if(ripe(b))return 3;
    if(b&GATHERED)return 4;
    if(!pan(&live,r))return 0;
    if(!(b&DRIP)&&pan(&live,r)>=2)return 1;
    if(!mended(&live,r)&&damp(&live,r)>=2)return 6;
    if(!(b&POLLEN)&&(live.state[r].damage&3)!=2&&lamp_at(&live)!=r)return 2;
    if(!(b&POLLEN)&&points(b)>=10&&moth_count(&live,r)>1)return 8;
    return -1;
}
static void evaluate(Plan *p){
    int a=p->start,soak=damp(&live,a);
    routes(a,p->en,0);
    int left=visits_read(&live,159,0),phase=visits_read(&live,150,0);
    int company=visits_read(&live,152,0);
    int neglect=delay_bonus(p->n,GARDEN,2,38);
    int pencil=delay_bonus(p->n,STUDY,2,40);
    int until=phase==0?left:phase==3?left+45:2000;
    for(int r=0;r<512;r++){
        RouteNode node=network_map[r];if(node.first<0)continue;
        int h=node.hops,same=r==a,rain=node.wet;
        if(!known(r)){
            int unknown=0;
            for(int j=room_links[r];j>=0;j=next_link[j])unknown+=!known(live.edge[j].to);
            int e=evidence(rain_slot(r)),uncertain=22/(1+(e&255)+(e>>8));
            offer(p,r,FRONTIER,34,-rain/8,0,p->curious*3/4+uncertain,unknown*6);
            continue;
        }
        int wet=damp(&live,r),times=live.state[512+r].epoch;
        int next_rain=rain_at(live.minute+60,circuit(r)),future=chance(evidence(FORECASTS+4*circuit(r)+next_rain));
        if(same){
            offer(p,r,NAP,4,112-p->en*2+(p->dark?43:0)-wet*6+(p->en<18?90:0),0,0,-future/9);
            offer(p,r,LINGER,16,10-wet*4,0,0,p->expect/7);
        }
        if(tin_on()&&r==evidence(CUT_BASE)-1&&p->n-evidence(CUT_LAST)>=20){
            int wait=p->n-evidence(CUT_LAST)-20,open=evidence(CUT_CHOICE)==2;
            int pull=wait<32?wait*4:128;
            offer(p,r,LINGER,20+pull,p->dark?18:0,open?p->expect/2:p->lonely/4,7,8);
        }
        if(tin_on()&&evidence(T_MODE)==READY&&r==evidence(T_ROOM)){
            int wait=evidence(T_WAIT),novel=!(evidence(T_LIGHT)&(1<<circuit(r)));
            int pull=wait>16?176:wait*11;
            offer(p,r,TIN_LETTER,24+pull,-2*wet,14+p->lonely/3,p->curious/5,novel?18:5);
        }
        if(!r){
            int coming=until<=60*h+60&&until>=60*(h-1);
            int intimacy=visits_read(&live,158,0)*2-visits_read(&live,162,0)*4;
            if(intimacy>14)intimacy=14;
            if(intimacy< -15)intimacy=-15;
            offer(p,r,TEA,6,0,p->lonely+(company?120:0)+intimacy-(coming||company?0:24),0,
                    (coming?82:0)+(self(&live,FRUIT)>0&&until<=300?34:0));
        }
        if(h==1&&soak>=2&&wet<soak)
            offer(p,r,REFUGE,15,26*(soak-wet)+(p->en<40?25:0),0,0,(100-future)/6);
        if(!mended(&live,r)&&(!h||wet||pan(&live,r)))
            offer(p,r,REPAIR,21+wet*16,wet*4,0,0,future/4+(pan(&live,r)?7:0));
        if(!(notes_at(&live,r)&(1u<<cause_here(&live,r))))
            offer(p,r,STUDY,21+(!times?8:0)+pencil,0,0,p->curious/2,wet>=2?6:0);
        int job=garden_job(r);
        if(job>=0){
            int urgent=job==3?51:job==6?26:job==1?17:job==7?28:0;
            if(r==140&&!(self(&live,PIPS)&128))urgent+=17;
            offer(p,r,GARDEN,49+urgent+neglect,-wet*2,job==3?p->lonely/6:0,job==5?10:0,
                  (job==0||job==1?future/6:0)+(job==2&&p->dark?15:0));
        }
        if(p->stage<6&&((!p->stage&&same&&p->n>=3&&wet<3)||p->where==r)){
            int wait=p->n-self(&live,LAST_GIFT);
            int pressure=wait>20?140:wait*7;
            offer(p,r,KEYS,27+pressure,p->dark?4:0,p->lonely/6,12,shift_at(&live,r)==2?10:0);
        }
    }
}
static int tend_bed(int r){
    int job=garden_job(r),d=circuit(r);unsigned b=here_bed(&live,r);
    switch(job){
    case 0:install_pan(r);break;
    case 1:life_set(BEDS+d,b|DRIP);mark_pips(4);break;
    case 2:set(r,WH_F_DAMAGE,(live.state[r].damage&~3)|2);break;
    case 3:
        life_set(BEDS+d,b|GATHERED);mark_pips(128);
        life_set(FRUIT,self(&live,FRUIT)+1);life_set(PICKED,self(&live,PICKED)+1);break;
    case 4:life_set(BEDS+d,(b&63)|DRIP|(10u<<6));break;
    case 5:life_set(BEDS+d,site_for(r));mark_pips(2);break;
    case 6:mend(r);break;
    case 7:mark_pips(1);break;
    case 8:life_set(BEDS+d,b|POLLEN);mark_pips(64);break;
    default:bad=1;
    }
    return job;
}
static int make_tea(void){
    CupVisit a=cup_load(&live);
    if(a.phase!=CUP_DOOR&&a.phase!=CUP_TEA)return 2;
    if(a.phase==CUP_DOOR)cup_enter(&a);
    int gift=self(&live,FRUIT)>0&&!a.pear;
    if(gift){
        a.pear=1;mark_pips(256);life_set(FRUIT,self(&live,FRUIT)-1);
        life_set(SWEET,self(&live,SWEET)+1);
    }
    cup_commit(a);return gift;
}
static int illustration(int action,int result){
    static const int portraits[]={329,330,331,332,315,334,335,331,331,313,339};
    if(action==KEYS&&result==6)return 336;
    if(action==TEA)return result==1?333:result==2?313:315;
    if(action==GARDEN){
        static const int inserts[]={321,326,323,328,322,334,330,325,327};
        return inserts[result];
    }
    if(action==LINGER)return 332;
    return portraits[action];
}
static void record_bid(int16_t *v,int offset,Bid b){
    for(int k=0;k<8;k++)v[offset+k]=b.p[k];
}
static void one_hour(int hour){
    int n=self(&live,NDEC),a=live.kasandra.room;
    if(n>=LIFE_CAP||bad)return;
    Decision *entry=diary+n;int16_t *v=entry->v;
    if(tin_on()){wind_mouse(n,v);if(bad)return;}
    int odds=evidence(RETURNS+band(hour));
    Plan p={.start=a,.en=bodypart(&live,0),.lonely=bodypart(&live,1),.curious=bodypart(&live,2),
        .dark=daylight(live.minute)==0||daylight(live.minute)==3,.expect=chance(odds),
        .go_home=self(&live,BECKON),.bias=self(&live,TENDENCY),.task=self(&live,OLD_PLAN),
        .last=self(&live,LAST_STEP)-1,.stage=comp(&live),.where=site(&live),.n=n,
        .best={-1,-1,-30000,{0}},.other={-1,-1,-30000,{0}}};
    evaluate(&p);
    Bid b=p.best,o=p.other;
    if(b.r<0||o.r<0){bad=1;return;}
    int r=network_map[b.r].first;
    int kind=(r==b.r?b.kind:STRIDE),result=0;
    int wet=damp(&live,r),row=rain_slot(r),before=evidence(row),visit=last_here[r];
    v[0]=total+1;entry->minute=live.minute;v[2]=a;v[3]=r;v[4]=kind;v[5]=b.r;v[6]=b.kind;
    v[7]=o.r;v[8]=o.kind;v[9]=b.score;v[10]=o.score;v[14]=wet;v[15]=chance(before);
    v[16]=visit;v[20]=visit<0?-1:diary[visit].v[20]<0?visit:diary[visit].v[20];
    v[21]=visit<0?1:diary[visit].v[21]<32767?diary[visit].v[21]+1:32767;
    v[23]=rain_at(live.minute,circuit(r));v[24]=p.expect;v[25]=network_map[b.r].hops;
    v[26]=shift_at(&live,r);v[27]=p.bias;v[28]=p.dark;
    record_bid(v,30,b);record_bid(v,40,o);
    v[50]=p.en;v[51]=p.lonely;v[52]=p.curious;v[53]=before&255;v[54]=before>>8;
    v[55]=odds&255;v[56]=odds>>8;v[57]=hour>32767?32767:hour;
    v[58]=network_map[b.r].cost;v[59]=network_map[o.r].cost;
    v[60]=network_map[b.r].wet;v[61]=network_map[o.r].wet;
    v[62]=reward(b.kind);v[63]=reward(o.kind);v[64]=p.go_home;
    v[70]=learned(&live,b.r);v[71]=learned(&live,o.r);
    if(r!=a){
        if(!path(a,r)){bad=1;return;}
        if(floor_water(&live,a)||damp(&live,a)==3)set(r,WH_F_DAMAGE,live.state[r].damage|32);
        arrive(r);
    }
    if(!r&&p.go_home)life_set(BECKON,0);
    int effort=8,solitude=5,interest=8,gain=0;
    switch(kind){
    case NAP:effort=-44;solitude=1;interest=3;gain=p.en<32?11:1;break;
    case REPAIR:
        mend(r);if(!pan(&live,r))install_pan(r);
        effort=14;gain=wet*5-4;break;
    case FRONTIER:
        life_set(NFOUND,self(&live,NFOUND)+1);interest=-42;effort=12;gain=14-wet*7;break;
    case STUDY:
        result=cause_here(&live,r);chalk_note(r,result);life_set(LAST_STUDY,1+6*r+result);
        interest=-27;effort=4;gain=6+(result==5?7:0);break;
    case TEA:
        result=make_tea();solitude=result==2?-19:-90;effort=-13;gain=result==2?-13:18;break;
    case GARDEN:
        result=tend_bed(r);gain=result==3?22:result==5?14:5;solitude=-3;break;
    case KEYS:
        result=p.stage+1;life_set(MOBILE,((r+1)<<3)|result);life_set(LAST_GIFT,n);
        gain=result==6?22:4;interest=-14;solitude=-3;break;
    case LINGER:
        effort=-10;interest=11;gain=1;
        if(tin_on()&&r==evidence(CUT_BASE)-1&&n-evidence(CUT_LAST)>=20){
            result=evidence(CUT_CHOICE);effort=-23;solitude=-45;interest=-20;gain=17;
            wheel(CUT_LAST,n);wheel(CUT_RETURNS,evidence(CUT_RETURNS)+1);
        }
        break;
    case TIN_LETTER:result=circuit(r);effort=7;solitude=-38;interest=-14;gain=19-wet*2;break;
    case STRIDE:effort=9;gain=4-wet*4;break;
    case REFUGE:gain=12;effort=5;break;
    default:bad=1;return;
    }
    if(effort>0)effort+=wet;
    v[11]=unit(p.en-effort);v[12]=unit(p.lonely+solitude);v[13]=unit(p.curious+interest);
    life_set(BODY,v[11]+128*v[12]+16384*v[13]);
    /* TD(0) with a quarter-step learning rate and 3/4 discount.
       A useful discovery on the far side of a door changes the
       remembered approach, even when the approach itself was dull. */
    int from=learned(&live,a),to=learned(&live,r);
    int utility=gain+((p.en<30&&kind==NAP)?6:0)-(kind==NAP?wet*4:wet*2);
    int td=utility+scale4(3*to)-from;
    int after=from+scale4(td);
    if(after>60)after=60;
    if(after< -60)after=-60;
    set(512+a,WH_F_SAFETY,64+after);
    v[65]=from;v[66]=to;v[67]=utility;v[68]=td;v[69]=after;
    v[72]=gain;v[73]=row-FORECASTS;
    update_counts(row,wet>=2);learn_reward(kind,gain);
    life_set(OLD_PLAN,kind==STRIDE?1+512*b.kind+b.r:0);
    life_set(LAST_STEP,1+kind);
    v[17]=result;v[18]=comp(&live);v[19]=site(&live);v[22]=shoot(here_bed(&live,r));
    v[29]=illustration(kind,result);
    if(tin_on())finish_mouse(n,v);
    set(512+r,WH_F_EPOCH,v[21]>255?255:v[21]);
    set(1024+r,WH_F_EPOCH,kind+1);
    life_set(NDEC,n+1);
    entry->end=logbook.count;last_here[r]=n;indexed=n+1;
    if(!(indexed%INTERVAL))store_checkpoint(&bookmarks[indexed/INTERVAL-1]);
}
static const char *own_time(int minutes){
    int left=minutes,old=self(&live,NDEC),away=self(&live,HOURS_ALONE);
    int part=self(&live,UNFINISHED);
    set(AWAY_CLOCK,WH_F_OBJECT_BITS,(int)live.state[AWAY_CLOCK].object_bits+minutes);
    life_set(TOTAL_ALONE,(unsigned)(self(&live,TOTAL_ALONE)+minutes)>0xffffffu?
        0xffffffu:(unsigned)self(&live,TOTAL_ALONE)+minutes);
    int bell=work(&live);if(bell<480)set(WIRE_CLOCK,WH_F_OBJECT_BITS,bell+minutes>480?480:bell+minutes);
    look(13);life_set(HOURS_SCENE,0);
    while(left&&!bad){
        int step=60-part;if(step>left)step=left;
        elapsed((unsigned)step);visits_tick((unsigned)step,AWAY_BASE+step);
        part+=step;away+=step;left-=step;
        if(part==60){
            part=0;
            if(!drawn_shutter(&live))one_hour(1+(away-1)/60);
        }
    }
    life_set(UNFINISHED,part);life_set(HOURS_ALONE,away>0xffffff?0xffffff:away);
    int n=self(&live,NDEC);
    if(n==old)return n==LIFE_CAP?"The book is full. I can still come and sit with you.":"The pencil is still rocking in the groove beside the bed.";
    int16_t *v=diary[n-1].v;
    life_set(HOURS_SCENE,v[29]);
    static const char *const end[]={
        "An open book is warming the place where she left her hands.",
        "The joint is holding. I've left a pan underneath in case the wool slips.",
        "I could see the shadow of my foot under a door I'd never opened.",
        "I draw each place while I'm still standing in it.",
        "There are two damp rings in the wood.",
        "I carried a little of the garden back under my nails.",
        "You can feel the keys turn in the draught before you hear them.",
        "Give me a minute. I can do the rest from here.",
        "The seam of my coat is wet. I've taken it off to dry.",
        "Sometimes the pipes go quiet all at once.",
        "I had to hold its little feet still while I threaded the paper through."};
    if(tin_on()&&(v[78]&ALL_LIT))return "I lay there till morning. Eight took the lamp down and I could still see every one.";
    if(tin_on()&&(v[78]&NEW_LIGHT))return "I put my finger in the light. There was a room on the back of my hand.";
    return end[v[4]];
}
