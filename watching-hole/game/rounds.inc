/* Night Rounds. Visits are physical wh_world mutations. The two trails
 * are rebuilt by replaying the input tape, never read from a sidecar. */
enum {
 NR_START=1912,NR_COUNT,NR_ACTIVE,NR_CAT,NR_GOAL,NR_JOB,NR_CGOAL,NR_FATIGUE,
 NR_TRUST,NR_LENGTH,NR_UNIQUE,NR_PROJECTS,NR_MET,NR_PREF,NR_PIN,NR_MASK,NR_GAP,
 NR_LAST,NR_MOOD,NR_PROGRESS,NR_PART,NR_SLEEP,NR_BID,NR_SECOND,NR_SECOND_BID,
 NR_TIME,NR_DECK,NR_LAST_MET,NR_SEEN=1940,NR_COVER=1956,NR_MAX=24576,NR_PAGE=1024
};
enum { RD_GO,RD_LINE,RD_BED,RD_LIGHT,RD_BRACE,RD_REST,RD_STROKE,RD_COLLECT,RD_HIDE,RD_RETURN };
typedef struct { int32_t v[40]; unsigned end; } Footfall;
static Footfall rounds[NR_MAX];
static int last_stop[2][2048],rounds_built;
static Checkpoint night_book[NR_MAX/NR_PAGE];
static void reset_rounds(void){
    for(int r=0;r<2048;r++)last_stop[0][r]=last_stop[1][r]=-1;
    rounds_built=0;
}
static void discard_rounds(int keep){
    while(rounds_built>keep){
        const int32_t *v=rounds[--rounds_built].v;
        last_stop[0][v[2]]=v[20];last_stop[1][v[4]]=v[21];
    }
    replay_end=0;
}
static int round_visible(const wh_world *w){return self(w,NR_START)&&hydro_visible(w);}
static int footwork(const wh_world *w,int k,int r){
    const wh_room_state *s=&w->state[r];
    unsigned v=s->tread,f=s->furniture;
    int age=s->made?(int)(w->minute-s->made):-1;
    switch(k){
    case 300:return v&255;
    case 301:return (v>>8)&255;
    case 302:return (f>>4)&15;
    case 303:return s->visited?(int)(w->minute-s->visited):-1;
    case 304:return s->cat_time?(int)(w->minute-s->cat_time):-1;
    case 305:return (v>>16)&63;
    case 306:return (v>>22)&63;
    case 307:return bound_percent(3*(v&255)+(int)((v>>8)&255));
    case 308:return f&15;
    case 309:return (v&255)?(int)((f>>16)&255)-100:0;
    case 330:return age;
    case 331:return (f>>8)&255;
    case 332:{int left=(int)(f>>24)*15-age;return !(f&1)?-1:left<0?0:left;}
    default:return -1;
    }
}
static int round_read(const wh_world *w,int k,int r){
    if(k==280)return round_visible(w);
    if(!round_visible(w))return -1;
    if(k>=300){
        if((unsigned)r>=2048)return -1;
        if(k==333)return self(w,NR_PROGRESS);
        if(k==334)return NR_MAX;
        if(k==335)return self(w,NR_TIME);
        return k>=310&&k<=329?fabric(w,k,r):footwork(w,k,r);
    }
    static const int slots[]={NR_COUNT,NR_ACTIVE,NR_CAT,NR_GOAL,NR_JOB,NR_CGOAL,NR_FATIGUE,NR_TRUST,NR_LENGTH,
        NR_UNIQUE,NR_PROJECTS,NR_MET,NR_PREF,NR_PIN,NR_START,NR_MASK,NR_GAP,NR_LAST,NR_MOOD};
    return self(w,slots[k-281])-(k==284||k==286||k==294);
}
int round_step(int i,int k){
    const wh_world *w=current();
    if((unsigned)k>=40||(k>=32&&(!self(w,1988)||i<self(w,1989)))||i<0||i>=rounds_built||i>=self(w,NR_COUNT)||!round_visible(w))return -1;
    return rounds[i].v[k];
}
int round_begin(int i){
    if(in_memory||round_step(i,0)<0)return 0;
    int page=(i+1)/NR_PAGE;
    unsigned end=rounds[i].end,first=page?rounds[page*NR_PAGE-1].end:0;
    if(!replay_end||replay_end>end||replay_end<first){
        if(page){
            const Checkpoint *c=&night_book[page-1];memory_world=live;
            for(int a=0;a<2048;a++)memory_world.state[a]=c->state[a];
            memory_world.minute=c->minute;memory_world.next_sequence=c->sequence;
            memory_world.kasandra=c->kas;memory_world.observer=c->obs;
        }else wh_clone_layout(&memory_world,&live);
        replay_end=first;
    }
    while(replay_end<end){
        if(wh_apply(&memory_world,logbook.event+replay_end)){replay_end=0;return 0;}
        ++replay_end;
    }
    if(!round_visible(&memory_world))return 0;
    in_memory=1;return 1;
}
static int round_free(void){
    if(!self(&live,NR_ACTIVE)||!round_visible(&live)||aboard(&live)||self(&live,PROJECT))return 0;
    if(live.kasandra.room)return 1;
    return beat(&live)!=2&&beat(&live)!=9&&!(sitting(&live)==9&&table_quiet(&live)<3)&&visits_read(&live,150,0)!=4;
}
static int round_allowed(int c){
    if(!hydro_visible(&live))return 0;
    if(c==ROUNDS)return !evidence(NR_START)&&!aboard(&live)&&!evidence(PROJECT);
    if(!evidence(NR_START)||evidence(NR_COUNT)>=NR_MAX)return 0;
    if(c==807)return 1;
    if(c>=808&&c<=812)return c-808!=evidence(NR_PREF)||evidence(NR_PIN);
    if(c==813)return evidence(NR_PIN)>0;
    if(c>=PIN_SITE)return c<PIN_SITE+2048&&evidence(NR_PIN)!=1+c-PIN_SITE;
    return c>=814&&c<=817&&round_free()&&evidence(NR_COUNT)<NR_MAX;
}
static const char *round_act(int c){
    if(c==ROUNDS){
        fabric_init();
        int d=geo(231,live.kasandra.room),cat=512+96*d+64+7;
        wheel(NR_START,total+1);wheel(NR_ACTIVE,1);wheel(NR_CAT,cat);wheel(NR_TRUST,7);
        wheel(NR_FATIGUE,12);wheel(NR_MOOD,1);wheel(NR_SLEEP,3);
        wheel(HOURS_SCENE,0);look(0);
        return "Four small, perfectly dry pawprints on my clean sheet. I've been wringing out my stockings for ten minutes. How did you manage the stairs?";
    }
    if(c==807){
        wheel(NR_ACTIVE,!evidence(NR_ACTIVE));
        return evidence(NR_ACTIVE)?"I found the little bell in my coat. Shall we see who comes?":"I hung the night keys on the short nail. They've cut a neat little flight of steps through the bottom of my pocket.";
    }
    wheel(NR_GOAL,0);wheel(NR_PROGRESS,0);wheel(NR_PIN,0);
    if(c==813)return "All right. You can take the pin out. The hole will stay in the paper.";
    if(c>=PIN_SITE){
        wheel(NR_PIN,c-PIN_SITE+1);wheel(NR_PREF,0);
        return "A brass pin. I can feel the point of it through the map. I'll see how far I get while the stairs are dry.";
    }
    static const char *const answer[]={"I've got a few places of my own in mind.",
        "Some of those doors still have a skin of paint across the crack. I'll take a knife to run round the edges.",
        "I'll take the long screws and the good wool. I was saving that for a coat.",
        "I know the sound of a paw going into a puddle now. It's the way the other three stop.",
        "I can get back by the long way if the other one's wet."};
    wheel(NR_PREF,c-808);return answer[c-808];
}
/* Reprice each passage when its traveller moves. Each search freezes
 * present conditions. One test forecast for the next tick discounts a
 * fast rising channel, without looking ahead at future commands. */
static int rd_prev[2048],rd_cost[2048],rd_first[2048],rd_pos[2048],rd_queue[2049],rd_size;
static int rd_less(int a,int b){return rd_cost[a]==rd_cost[b]?a<b:rd_cost[a]<rd_cost[b];}
static void rd_push(int a){
    int p=rd_pos[a];if(!p)p=++rd_size;
    while(p>1&&rd_less(a,rd_queue[p/2])){rd_queue[p]=rd_queue[p/2];rd_pos[rd_queue[p]]=p;p/=2;}
    rd_pos[a]=p;rd_queue[p]=a;
}
static int rd_pop(void){
    int a=rd_queue[1],b=rd_queue[rd_size--],i=1;
    rd_pos[a]=-1;
    if(rd_size){
        while(2*i<=rd_size){
            int j=2*i;
            if(j<rd_size&&rd_less(rd_queue[j+1],rd_queue[j]))j++;
            if(!rd_less(rd_queue[j],b))break;
            rd_queue[i]=rd_queue[j];rd_pos[rd_queue[i]]=i;i=j;
        }
        rd_queue[i]=b;rd_pos[b]=i;
    }
    return a;
}
#include "inner.inc"
static void rd_paths(int start,int stop,int cat){
    for(int r=0;r<2048;r++){rd_cost[r]=1000000;rd_first[r]=-1;rd_pos[r]=0;}
    rd_size=0;rd_cost[start]=0;rd_first[start]=start;rd_push(start);
    int tick=live.minute/15,learning=!cat&&(evidence(IL_START)||live.state[0].annual);
    while(rd_size){
        int a=rd_pop();if(a==stop)break;
        for(int e=geo_rooms[a].head;e>=0;e=geo_ways[e].next){
            int b=geo_ways[e].to;
            if(rd_pos[b]<0||!path_open(&live,a,b))continue;
            int wet=learning?0:head_at(&live,b,tick),next=learning?0:head_at(&live,b,tick+1);
            int z=geo(235,b)-geo(235,a);
            int price=rd_cost[a]+5+geo_ways[e].length/75+(z>0?z/105:-z/250)+
                (learning?il_bias(&live,b):(2*wet+next)/(cat?22:52))+(footwork(&live,308,b)&4?0:1);
            if(price<rd_cost[b]){rd_prev[b]=a;rd_cost[b]=price;rd_first[b]=a==start?b:rd_first[a];rd_push(b);}
        }
    }
}
static int rd_lag(int age,int width){return age<0||age>=width?0:(width-age)*40/width;}
static int rd_cat(int pos,int kas,int tick){
    int sleep=evidence(NR_SLEEP),goal=evidence(NR_CGOAL)-1,aff=evidence(NR_TRUST);
    int depth=head_at(&live,pos,live.minute/15);
    if(sleep&&depth<90){
        wheel(NR_SLEEP,sleep-1);wheel(NR_MOOD,1);return pos;
    }
    wheel(NR_SLEEP,0);
    /* A cat with a new scent may come close, then head for cover.
     * At low trust it only follows on quiet approaches. */
    int follow=(aff>=30&&tick%24<4)||(evidence(NR_PREF)==3&&tick%10<5)||
        (tick%96>=19&&tick%96<28&&fabric(&live,312,kas)<80);
    if(follow)goal=kas;
    if(goal<0||goal==pos||head_at(&live,goal,live.minute/15)>92||tick%11==0){
        rd_paths(pos,-1,1);
        int best=-100000;
        for(int a=0;a<2048;a++){
            if(rd_cost[a]>150&&a!=kas)continue;
            int fixture=footwork(&live,308,a),scent=rd_lag(footwork(&live,303,a),450);
            int v=fabric(&live,314,a)+fabric(&live,317,a)/2-rd_cost[a]/2
                +((fixture&2)?40:0)-head_at(&live,a,live.minute/15)
                -2*rd_lag(footwork(&live,304,a),500)+scent*aff/90
                +(!live.state[a].cat_time?36:0)+(int)(geo_grain(a+97u*(tick/4))%20);
            if(a==kas)v+=aff+10;
            if(a==pos)v-=55;
            if(v>best){goal=a;best=v;}
        }
    }else rd_paths(pos,goal,1);
    if(goal<0){bad=1;return pos;}
    int p=rd_first[goal];
    if(p<0){bad=1;return pos;}
    wheel(NR_CGOAL,goal+1);
    wheel(NR_MOOD,depth>95?2:follow?4:p==goal?3:0);
    if(p==goal)wheel(NR_SLEEP,(footwork(&live,308,p)&2?9:2)+(tick+p)%4);
    return p;
}
typedef struct { int r,kind,score; } Prospect;
static int rd_duration(int job){
    static const int times[]={1,2,3,2,3,3,2,1,2,1};return times[job];
}
static Prospect rd_job(int r,int pref){
    int mask=footwork(&live,308,r),depth=head_at(&live,r,live.minute/15);
    int use=geo(256,r),v[10]={0};
    if(evidence(IL_START))depth=il_guess(&live,r);
    if((mask&1)&&!footwork(&live,332,r))return (Prospect){r,RD_COLLECT,106};
    if(mask&1)return (Prospect){r,RD_HIDE,5};
    if(!(mask&1))v[1]=24+fabric(&live,316,r)/2+(use==10?40:0)+(fabric(&live,329,r)<88?14:0);
    if(!(mask&2))v[2]=18+fabric(&live,317,r)/3+(use==11?45:0)+evidence(NR_FATIGUE)/3;
    if(!(mask&4))v[3]=79-fabric(&live,311,r)/2+fabric(&live,318,r)/6;
    if(!(mask&8))v[4]=fabric(&live,316,r)*2/3+depth/6+(pref==2?38:2)
        +(depth>=90&&fabric(&live,321,r)==0?26:0);
    int j=1;
    for(int k=2;k<=4;k++)if(v[k]>v[j])j=k;
    return (Prospect){r,j,v[j]};
}
static Prospect rd_choose(int r,int cat,int n){
    int wanted=evidence(NR_PIN)-1,pref=evidence(NR_PREF),fatigue=evidence(NR_FATIGUE);
    Prospect best={-1,0,-100000},second=best;
    rd_paths(r,-1,0);
    int inner=evidence(IL_START);
    if(inner)il_plan(n);
    for(int a=0;a<2048;a++){
        int d=geo(231,a),tier=geo(232,a),count=evidence(NR_SEEN+d);
        int unseen=!(evidence(NR_COVER+d)&(1<<tier));
        if((!inner||a+1!=evidence(IL_GOAL))&&a!=wanted&&a!=cat&&a!=r&&a!=0&&!(live.state[a].furniture&1)&&rd_cost[a]>165&&a!=16+31*d&&
            (!unseen||geo(255,a)>1))continue;
        int works=footwork(&live,308,a),visits=footwork(&live,300,a),wet=inner?il_guess(&live,a):head_at(&live,a,live.minute/15);
        int interest=visits?0:pref==1?118:56;
        int penalty=rd_cost[a]/2+rd_lag(footwork(&live,303,a),420);
        int low=0;
        if(fatigue>=84){
            low=fabric(&live,314,a)+(works&2?50:0)-wet-rd_cost[a]*3;
        }
        Prospect b=rd_job(a,pref);
        b.score+=interest+(unseen?87:0)+230/(count+2)+
            (int)(geo_grain(a+31u*(n/8))%17)+footwork(&live,309,a)/5-
            penalty-wet/6-(visits>6?30:visits*5);
        if((works&1)&&!footwork(&live,332,a))b.score+=115+footwork(&live,330,a)/90;
        if(works&1&&footwork(&live,332,a))b.score-=92;
        if(a==cat&&n>0&&(n-evidence(NR_LAST_MET)>8||(r==cat&&evidence(NR_LAST)!=RD_STROKE))){
            /* Her interest builds over two days. A meeting resets it. */
            int lonely=n-evidence(NR_LAST_MET);
            if(lonely>192)lonely=192;
            int greet=(r==cat?384:165)-rd_cost[a]/2+evidence(NR_TRUST)/5+(pref==0?lonely*2:0);
            if(greet>b.score)b=(Prospect){a,RD_STROKE,greet};
        }
        if(fatigue>=84)b=(Prospect){a,RD_REST,low};
        if(pref==4&&a==0)b=(Prospect){a,RD_RETURN,1400};
        if(pref==3&&a==cat)b=(Prospect){a,RD_STROKE,1450};
        if(inner){
            if(a+1==evidence(IL_DEN)&&fatigue>=84)b.score+=85;
            if(a+1==evidence(IL_BELL))b.score+=12;
            if(a+1==evidence(IL_GOAL)&&fatigue<84&&pref!=4&&wanted<0)
                b=(Prospect){a,RD_HIDE,1600};
        }
        if(a==wanted)b=(Prospect){a,b.kind,1700};
        if(b.score>best.score){second=best;best=b;}
        else if(b.score>second.score)second=b;
    }
    wheel(NR_BID,best.score+100000);
    wheel(NR_SECOND,second.r+1);wheel(NR_SECOND_BID,second.score+100000);
    wheel(NR_JOB,best.kind);wheel(NR_GOAL,best.r+1);
    return best;
}
static void rd_mark(int r,int prev,int who){
    const wh_room_state *s=&live.state[r];
    int shift=who*8,orient=16+6*who;
    unsigned v=s->tread;
    if(((v>>shift)&255)<255)v+=1u<<shift;
    if(prev!=r){
        int back=geo_street(r,prev,6);
        if(back<0){bad=1;return;}
        v=(v&~(63u<<orient))|((unsigned)back<<orient);
    }
    set(r,WH_F_TREAD,(int)v);set(r,who?WH_F_CAT_TIME:WH_F_VISITED,(int)live.minute);
}
static void rd_complete(int r,int job){
    unsigned f=live.state[r].furniture,mask=f&15;
    if(job==RD_COLLECT)mask&=~1u;else mask|=1u<<(job-1);
    unsigned jobs=(f>>8)&255;
    if(jobs<255)jobs++;
    int dry=job==RD_LINE?(fabric(&live,329,r)+14)/15:0;
    if(dry>127)dry=127;
    set(r,WH_F_FURNITURE,(int)((f&0xff0000u)|mask|((unsigned)job<<4)|(jobs<<8)|((unsigned)dry<<24)));
    set(r,WH_F_MADE,(int)live.minute);
    int d=geo(231,r);
    wheel(NR_MASK,evidence(NR_MASK)|(1<<d));wheel(NR_SEEN+d,evidence(NR_SEEN+d)+1);
    wheel(NR_PROJECTS,evidence(NR_PROJECTS)+1);wheel(NR_GAP,0);
}
static void rd_tick(void){
    int i=evidence(NR_COUNT),a=live.kasandra.room,b=evidence(NR_CAT);
    int cat=rd_cat(b,a,i),fatigue=evidence(NR_FATIGUE),trust=evidence(NR_TRUST);
    int goal=evidence(NR_GOAL)-1,kind=evidence(NR_JOB),progress=evidence(NR_PROGRESS);
    if(bad)return;
    if(goal<0){
        Prospect offer=rd_choose(a,cat,i);goal=offer.r;kind=offer.kind;progress=0;
    }else if(goal!=a)rd_paths(a,goal,0);
    int r=a==goal?a:rd_first[goal],action=RD_GO,flags=0,need=rd_duration(kind);
    if(r<0||(r!=a&&geo_street(a,r,0)<0)){bad=1;return;}
    int moved=r!=a,dm=moved?geo_street(a,r,0):0;
    int value=footwork(&live,309,r),novel=!live.state[r].visited;
    int cat_age=footwork(&live,304,r),water=head_at(&live,r,live.minute/15);
    if(novel){flags|=1;wheel(NR_UNIQUE,evidence(NR_UNIQUE)+1);}
    if(moved){
        arrive(r);
        if(geo(232,r)!=geo(232,a))flags|=32;
        if(!r)flags|=64;
    }
    if(cat==r){
        flags|=2;
        if(a!=b||!i){wheel(NR_LAST_MET,i);flags|=4;wheel(NR_MET,evidence(NR_MET)+1);trust+=5;}
    }
    if(cat_age>=0&&cat_age<=180&&cat!=r)flags|=256;
    if(moved&&cat==a&&b==r){flags|=512;trust++;}
    int32_t *iv=rounds[i].v;
    for(int j=32;j<40;j++)iv[j]=0;
    if(evidence(IL_START))iv[38]=il_guess(&live,r);
    int d=geo(231,r);
    wheel(NR_COVER+d,evidence(NR_COVER+d)|(1<<geo(232,r)));
    rd_mark(r,a,0);rd_mark(cat,b,1);
    wheel(NR_CAT,cat);
    wheel(NR_LENGTH,evidence(NR_LENGTH)+dm);
    wheel(NR_GAP,evidence(NR_GAP)+1);
    if(moved)fatigue+=2+dm/440+((flags&32)?3:0)+water/110;
    int done=0;
    if(!moved){
        action=kind;
        if(kind==RD_STROKE&&r!=cat){kind=action=RD_HIDE;progress=0;need=1;}
        if(kind==RD_STROKE){trust+=4;wheel(NR_LAST_MET,i);fatigue-=6;}
        else if(kind==RD_REST)fatigue-=24;
        else if(kind==RD_HIDE)fatigue-=6;
        else if(kind==RD_RETURN)fatigue-=10;
        else fatigue+=2;
        progress++;
        if(progress>=need){
            done=1;
            if((kind>=RD_LINE&&kind<=RD_BRACE)||kind==RD_COLLECT){rd_complete(r,kind);flags|=16;}
            if(kind==RD_RETURN){flags|=64;wheel(NR_PREF,0);}
            if(evidence(NR_PIN)==r+1){flags|=128;wheel(NR_PIN,0);}
            wheel(NR_GOAL,0);
        }else flags|=8;
    }
    if(i%48==47&&cat!=r&&trust>2)trust--;
    wheel(NR_PROGRESS,done?0:progress);
    wheel(NR_LAST,action);wheel(NR_FATIGUE,bound_percent(fatigue));wheel(NR_TRUST,bound_percent(trust));
    int comfort=fabric(&live,314,r);
    int reward=comfort-48+(novel?16:0)-water/8+((flags&2)?18:0)+((flags&16)?35:0);
    int delta=reward-value;
    value+=(delta+(delta>0?3:-3))/4;
    value=value>100?100:value< -100?-100:value;
    set(r,WH_F_FURNITURE,(int)((live.state[r].furniture&~0xff0000u)|((unsigned)(100+value)<<16)));
    int32_t *v=rounds[i].v;
    v[0]=(int)live.minute;v[1]=a;v[2]=r;v[3]=b;v[4]=cat;v[5]=goal;v[6]=action;v[7]=kind;
    v[8]=evidence(NR_FATIGUE);v[9]=evidence(NR_TRUST);v[10]=water;v[11]=comfort;v[12]=dm;
    v[13]=evidence(NR_BID)-100000;v[14]=evidence(NR_SECOND)-1;v[15]=evidence(NR_SECOND_BID)-100000;
    v[16]=flags;v[17]=total+1;v[18]=evidence(NR_MOOD);v[19]=evidence(NR_CGOAL)-1;
    v[20]=last_stop[0][r];v[21]=last_stop[1][cat];v[22]=progress;v[23]=need;
    v[24]=evidence(NR_LENGTH);v[25]=head_at(&live,cat,live.minute/15);
    v[26]=fabric(&live,310,r);v[27]=fabric(&live,311,r);v[28]=fabric(&live,312,r);
    v[29]=footwork(&live,305,r);v[30]=evidence(NR_UNIQUE);v[31]=evidence(NR_GAP);
    if(evidence(IL_START))il_tick(i,r,water,done,kind,v);
    last_stop[0][r]=last_stop[1][cat]=i;
    rounds_built=i+1;wheel(NR_COUNT,i+1);
    if(i+1==NR_MAX)wheel(NR_ACTIVE,0);
    rounds[i].end=logbook.count;
    if(!((i+1)%NR_PAGE))store_checkpoint(&night_book[(i+1)/NR_PAGE-1]);
}
static const char *round_time(int mins){
    int previous=evidence(NR_COUNT),left=mins,part=evidence(NR_PART);
    look(0);wheel(HOURS_SCENE,0);
    while(left>0&&!bad&&evidence(NR_COUNT)<NR_MAX){
        int m=15-part;if(m>left)m=left;
        elapsed((unsigned)m);visits_tick((unsigned)m,AWAY_BASE+m);
        left-=m;part=(part+m)%15;wheel(NR_PART,part);wheel(NR_TIME,evidence(NR_TIME)+m);
        if(!part&&!drawn_shutter(&live))rd_tick();
    }
    if(left&&!bad){elapsed((unsigned)left);visits_tick((unsigned)left,AWAY_BASE+left);}
    if(drawn_shutter(&live))return "The slats are down. I need a little time.";
    if(evidence(NR_COUNT)==previous)return "A wet print on the step. I'll wait for the next one. Then I'll know which way we're going.";
    static const char *const notes[]={
        "I've got the key between my teeth so I can use both hands on the rail.",
        "There's a clean side to everything if you fold it carefully enough.",
        "Two planks and a length of ticking. I've left a hollow at one end for anyone who likes to sleep curled up.",
        "I can see all the way to the first turn. There's a pair of eyes in the reflection.",
        "The door used to breathe in time with the pump. I wedged a piece of wood under the hinge.",
        "My feet went on climbing for a little while after I lay down.",
        "A head came up under my hand. I was being very careful to look the other way. We both were.",
        "It dried in the shape of the draught. I'll have to put it on crooked.",
        "I can hear each drop go down a different stair.",
        "The floor at home is warm. I'd walked halfway across the room in my stocking feet before I remembered how cold the stairs were."};
    if(evidence(IL_START)){
        if(evidence(IL_ASK)==1)return "I tapped the wire with a spoon. Let's see whether it can count.";
        if(evidence(IL_ASK))return "I used the backs of three photographs. Tell me which one you remember.";
        for(int j=evidence(NR_COUNT)-1;j>=previous;j--)if(rounds[j].v[32])
            return il_line(rounds[j].v[32],rounds[j].v[34]);
    }
    return notes[evidence(NR_LAST)];
}
