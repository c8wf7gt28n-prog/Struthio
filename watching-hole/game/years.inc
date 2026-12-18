/* The Long Years. The earlier quarter-hour book stays addressable. Annual
 * state uses a separate journal lane. Bit 30 records every threshold crossed
 * by Kas. Low bits of the first 48 words keep the calendar and glass index. */
enum {Y_START,Y_COUNT,Y_PART,Y_DOORS,Y_UNIQUE,Y_MASK,Y_CARDS,Y_ERRORS,Y_MET,
      Y_BEST,Y_SCORE,Y_RETURNED,Y_REPAIRS,Y_GARDEN,Y_DESK,Y_REASON,
      Y_CARD=32,Y_MAX=5844,Y_SEEN=1<<30};
typedef struct {int32_t v[21];uint16_t route[2][10];unsigned end;} YearWatch;
static YearWatch leaves[Y_MAX];
static Checkpoint almanac[16];
static unsigned chapter[16];
static int ya(const wh_world *w,int n){return w->state[n].annual&(Y_SEEN-1);}
static int yv(int n){return ya(&live,n);}
static void yw(int n,int val){
    set(n,WH_F_ANNUAL,(int)(live.state[n].annual&Y_SEEN)|val);
}
static int yr_season(int i){
    int d=i/4,y=d/365;if(y>3)y=3;
    d-=365*y;return 4*y+(d>=91)+(d>=182)+(d>=274);
}
static int yr_read(const wh_world *w,int k,int q){
    int on=ya(w,Y_START)&&round_visible(w);
    if(k==430)return on;
    if(!on)return -1;
    switch(k){
    case 431:return ya(w,Y_COUNT);
    case 432:return ya(w,Y_COUNT)/4;
    case 433:return ya(w,Y_CARDS);
    case 434:return ya(w,Y_MASK);
    case 435:return (unsigned)q<16?ya(w,Y_CARD+q)-1:-1;
    case 436:return ya(w,Y_START);
    case 437:return ya(w,Y_PART);
    case 438:return ya(w,Y_DOORS);
    case 439:return ya(w,Y_UNIQUE);
    case 440:return ya(w,Y_ERRORS);
    case 441:return ya(w,Y_MET);
    case 442:return ya(w,Y_RETURNED);
    case 443:return ya(w,Y_DESK);
    case 444:return ya(w,Y_REPAIRS);
    case 445:return ya(w,Y_GARDEN);
    case 446:return ya(w,Y_REASON);
    default:return -1;
    }
}
int year_step(int i,int k){
    const wh_world *w=current();
    if((unsigned)k>=21||i<0||i>=ya(w,Y_COUNT)||!yr_read(w,430,0))return -1;
    return leaves[i].v[k];
}
int year_path(int i,int who,int k){
    if((unsigned)who>1||k<0||k>year_step(i,who?20:10))return -1;
    return leaves[i].route[who][k];
}
int year_begin(int i){
    if(in_memory||year_step(i,0)<0)return 0;
    int q=yr_season(i);
    const Checkpoint *c=&almanac[q];
    replay_end=0;memory_world=live;
    for(int r=0;r<2048;r++)memory_world.state[r]=c->state[r];
    memory_world.minute=c->minute;memory_world.next_sequence=c->sequence;
    memory_world.kasandra=c->kas;memory_world.observer=c->obs;
    for(unsigned j=chapter[q];j<leaves[i].end;j++)
        if(wh_apply(&memory_world,logbook.event+j))return 0;
    if(!yr_read(&memory_world,430,0))return 0;
    in_memory=1;return 1;
}
static int yr_allowed(int c){
    if(!round_visible(&live))return 0;
    if(c==YEARS)return !yv(Y_START)&&!aboard(&live)&&!evidence(PROJECT)&&
        (evidence(IL_END)||evidence(NR_COUNT)>=NR_MAX);
    if(!yv(Y_START))return 0;
    if(c>=YMARK&&c<YEARS_LIMIT)return yv(Y_CARD+c-YMARK)&&!(yv(Y_MASK)&(1<<(c-YMARK)));
    if(yv(Y_COUNT)>=Y_MAX)return 0;
    if(c==807)return 1;
    if(c>=808&&c<=812)return c-808!=evidence(NR_PREF)||evidence(NR_PIN);
    if(c==813)return evidence(NR_PIN)>0;
    if(c>=PIN_SITE&&c<PIN_SITE+2048)return 1+c-PIN_SITE!=evidence(NR_PIN);
    return ((c>=814&&c<=817)||(c>=892&&c<YMARK))&&round_free();
}
static const char *yr_act(int c){
    if(c==YEARS){
        if(evidence(IL_ASK))il_answer(0);
        yw(Y_START,total+1);yw(Y_DESK,evidence(IL_START)?evidence(IL_DESK):live.kasandra.room);
        wheel(NR_ACTIVE,1);wheel(NR_GOAL,0);wheel(NR_PROGRESS,0);
        return "I cut the paper into sixteen pieces. If I write small I can put a whole season on the back of each one.";
    }
    yw(Y_MASK,yv(Y_MASK)|(1<<(c-YMARK)));
    return yv(Y_COUNT)==Y_MAX?"Your thumb on one side. Mine on the other. Between the two of them, a whole season.":"That's the one you kept? I'll go back if I can. I'd like to stand a little to the left this time.";
}
/* Choose among remembered and unexplored addresses. Only the cat consults
 * the current depth remotely. Never take a door the walker cannot take. */
static int yr_destination(int a,int b,unsigned seed,int season,int *reason){
    int pref=evidence(NR_PREF),pin=evidence(NR_PIN)-1,desk=yv(Y_DESK);
    int pending=yv(Y_MASK)&~yv(Y_RETURNED);
    if(pin>=0){*reason=1;return pin;}
    if(pending){
        for(int q=0;q<16;q++)if(pending&(1<<q)){
            *reason=2;return leaves[yv(Y_CARD+q)-1].v[2];
        }
    }
    if(evidence(NR_GOAL)){*reason=yv(Y_REASON);return evidence(NR_GOAL)-1;}
    if(pref==4||(pref==0&&seed%9u==0)){*reason=3;return desk;}
    if(pref==3||(pref==0&&seed%11u==0)){*reason=4;return b;}
    int score=-100000,r=a;
    *reason=pref==2?6:5;
    for(unsigned j=0;j<72;j++){
        unsigned h=geo_grain(seed+j*331u);
        int t=(int)(h&2047u);if(t==a)continue;
        int fresh=!(live.state[t].annual&Y_SEEN),aff=footwork(&live,309,t);
        int warp=(int)((live.state[t].survey>>10)&127u);
        int want=(int)((h>>16)%61)+fresh*(pref==1?150:pref==2?0:42)+aff/2+
           (pref==2?warp*3:warp/5)-il_guess(&live,t)*(season==3?2:1)/3+
           (geo_rooms[a].district==geo_rooms[t].district?16:0);
        if(pref==2&&live.state[t].survey&&!(footwork(&live,308,t)&8))want+=50;
        if(want>score){score=want;r=t;}
    }
    return r;
}
static int yr_walk(int start,int target,int who,int limit,uint16_t out[10]){
    out[0]=(uint16_t)start;
    if(start==target||!limit)return 0;
    rd_paths(start,target,who);
    if(rd_first[target]<0)return 0;
    int n=0,r=target;
    while(r!=start&&n<2048){r=rd_prev[r];n++;}
    if(n>=2048){bad=1;return 0;}
    r=target;
    for(int i=n;i>0;i--){if(i<=limit)out[i]=(uint16_t)r;r=rd_prev[r];}
    return n<limit?n:limit;
}
static void yr_tick(void){
    int i=yv(Y_COUNT),q=yr_season(i),season=q&3;
    if(!i||q!=yr_season(i-1)){store_checkpoint(almanac+q);chapter[q]=logbook.count;}
    YearWatch *page=leaves+i;
    int a=live.kasandra.room,b=evidence(NR_CAT),desk=yv(Y_DESK),why=0;
    unsigned seed=geo_grain(313u*i+7919u*desk+37u*a+11u*b+evidence(IL_END));
    int goal=yr_destination(a,b,seed,season,&why);
    int rest=(i%4==3&&seed%4u==0&&why!=1&&why!=2);
    int limit=rest?0:5+(int)(seed%5u)-(season==3?2:0);
    int n=yr_walk(a,goal,0,limit,page->route[0]),r=page->route[0][n];
    int guess=il_guess(&live,r),fresh=!(live.state[r].annual&Y_SEEN);
    int distinct=yv(Y_UNIQUE);
    for(int j=0;j<=n;j++){
        int addr=page->route[0][j];
        if(!(live.state[addr].annual&Y_SEEN)){
            set(addr,WH_F_ANNUAL,(int)live.state[addr].annual|Y_SEEN);distinct++;
        }
        if(j)arrive(addr);
    }
    int chase=seed%7u<3?r:season==3&&seed%2u?desk:(int)(geo_grain(seed)&2047);
    int m=yr_walk(b,chase,1,3+(int)((seed>>8)%5u),page->route[1]),cat=page->route[1][m];
    wheel(NR_CAT,cat);wheel(NR_CGOAL,chase+1);
    if(evidence(NR_PIN)==r+1)wheel(NR_PIN,0);
    wheel(NR_GOAL,goal==r||(!n&&!rest)?0:goal+1);yw(Y_REASON,why);
    int aff=footwork(&live,309,r);
    rd_mark(r,page->route[0][n?n-1:0],0);rd_mark(cat,page->route[1][m?m-1:0],1);
    int back=0;
    for(int t=0;t<16;t++)if((yv(Y_MASK)&~yv(Y_RETURNED))&(1<<t)){
        if(leaves[yv(Y_CARD+t)-1].v[2]==r)back|=1<<t;
    }
    if(back)yw(Y_RETURNED,yv(Y_RETURNED)|back);
    il_weather(NR_MAX+i+1,r);
    int water=head_at(&live,r,live.minute/15),warp=il_ecology(&live,392,r);
    int err=water>guess?water-guess:guess-water,seen=(int)(live.state[r].survey>>17)&255;
    if(!seen&&evidence(IL_START))wheel(IL_KNOWN,evidence(IL_KNOWN)+1);
    set(r,WH_F_SURVEY,water|(warp<<10)|((seen<255?seen+1:255)<<17));
    int activity=back?7:rest?5:r==desk?6:cat==r?4:
        (evidence(NR_PREF)==2||warp>=28||seed%19==0)&&!(footwork(&live,308,r)&8)?2:
        water>32&&!(footwork(&live,308,r)&1)?3:fresh?1:0;
    /* Carry their actual activity into the existing cutaway renderer.
     * The earlier journal and the current pose have different lifetimes. */
    static const int pose[]={RD_GO,RD_GO,RD_BRACE,RD_LINE,RD_STROKE,RD_REST,RD_HIDE,RD_RETURN};
    wheel(NR_LAST,pose[activity]);wheel(NR_JOB,pose[activity]);
    wheel(NR_MOOD,head_at(&live,cat,live.minute/15)>95?2:
        cat==r?4:(i%4==3||!m)?1:cat==chase?3:0);
    if(activity==2||activity==3){
        rd_complete(r,activity==2?RD_BRACE:RD_LINE);
        if(activity==2)yw(Y_REPAIRS,yv(Y_REPAIRS)+1);
    }
    if(activity==6)yw(Y_GARDEN,yv(Y_GARDEN)+1);
    if(cat==r)yw(Y_MET,yv(Y_MET)+1);
    if(err>24)yw(Y_ERRORS,yv(Y_ERRORS)+1);
    aff+=back?16:cat==r?9:water>80?-6:activity==2?5:2;
    if(aff>100)aff=100;
    if(aff< -100)aff=-100;
    set(r,WH_F_FURNITURE,(int)(live.state[r].furniture&~0xff0000u)|((100+aff)<<16));
    yw(Y_UNIQUE,distinct);yw(Y_DOORS,yv(Y_DOORS)+n);
    int32_t *v=page->v;
    v[0]=(int)live.minute;v[1]=a;v[2]=r;v[3]=b;v[4]=cat;v[5]=goal;v[6]=activity;
    v[7]=water;v[8]=guess;v[9]=aff;v[10]=n;v[11]=geo(231,r);v[12]=distinct;
    v[13]=yv(Y_ERRORS);v[14]=desk;v[15]=q;v[16]=yv(Y_MASK);v[17]=total+1;
    v[18]=fresh;v[19]=yv(Y_MET);v[20]=m;
    /* A single exposure per season. Repeated subjects lose weight. */
    int score=180+aff/2+(err>90?90:err)+47*fresh+60*(r==cat)+
        56*(activity==2)+66*(activity==7)+(int)(seed%55u);
    for(int t=0;t<q;t++)if(leaves[yv(Y_CARD+t)-1].v[2]==r)score-=90;
    if(!yv(Y_BEST)||score>yv(Y_SCORE)){yw(Y_SCORE,score<1?1:score);yw(Y_BEST,i+1);}
    if(i+1==Y_MAX||yr_season(i+1)!=q){
        yw(Y_CARD+q,yv(Y_BEST));yw(Y_CARDS,q+1);yw(Y_SCORE,0);yw(Y_BEST,0);
    }
    yw(Y_COUNT,i+1);
    if(i+1==Y_MAX)wheel(NR_ACTIVE,0);
    page->end=logbook.count;
}
static const char *yr_time(int mins){
    int start=yv(Y_COUNT),cards=yv(Y_CARDS),left=mins,part=yv(Y_PART);
    look(0);wheel(HOURS_SCENE,0);
    while(left>0&&!bad&&yv(Y_COUNT)<Y_MAX){
        int m=360-part;if(m>left)m=left;
        elapsed((unsigned)m);visits_tick((unsigned)m,AWAY_BASE+m);
        left-=m;part=(part+m)%360;yw(Y_PART,part);
        if(!part&&!drawn_shutter(&live))yr_tick();
    }
    if(left&&!bad){elapsed((unsigned)left);visits_tick((unsigned)left,AWAY_BASE+left);}
    if(drawn_shutter(&live))return "The slats are down. I need a little time.";
    if(start==yv(Y_COUNT))return "Give it a little longer. The paper's still wet enough to take the print of a finger.";
    if(yv(Y_COUNT)==Y_MAX)return "I wrote the date on the last one. Then I went back and wrote it on the first. Four years. My hand's changed so much I had to copy my own name.";
    if(cards!=yv(Y_CARDS))return "There's a new one in the box. Hold it by the edges. I want to know which marks are yours.";
    static const char *const lines[]={
        "I know which stair I'm on by the ache in my knee. The one before the turn is a fraction higher than the rest.",
        "There was a room behind the paper. Someone had papered straight across the door.",
        "That beam will hold now. I put my weight on it twice, the second time with both feet off the ground.",
        "The thread was short. I hung the stockings by the toes.",
        "He walked with me as far as the light went. I took one more step in the dark and felt his whiskers against my ankle.",
        "I lay down for five minutes. When I woke up the kettle was cold.",
        "A little white root has come through the hole in the pot. It's been feeling its way along the underside of the sill.",
        "I stood where I stood for that picture. I tried to remember what I was thinking about when I took it. You were right to keep it."};
    return lines[leaves[yv(Y_COUNT)-1].v[6]];
}
