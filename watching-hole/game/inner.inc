/* The Inner Life. One life slot is 24 bits. The words below are journalled,
 * including the order of each find. No second random tape is needed. */
enum {IL_START=1988,IL_BASE,IL_DESK,IL_STAGE,IL_GOAL,IL_CARRY,IL_NEXT,
      IL_RIGHT,IL_WRONG,IL_QUIET,IL_ASKED,IL_ASK,IL_SUBJECT,IL_CODE,IL_BEGAN,
      IL_ODDS,IL_END=2007,IL_SEED,IL_JOB,IL_JOBS,IL_LATELY,IL_KNOWN,
      IL_LAST,IL_MISSES,IL_DRAIN,IL_DEN,IL_BELL,IL_THINGS};
enum {IL_FIND=1,IL_LAY,IL_DECIDE,IL_PUMP,IL_SHELF,IL_CHORD,IL_AGAIN};
static int il_alive(const wh_world *w){return self(w,IL_START)&&round_visible(w);}
static int il_item(int a,int k){return IL_THINGS+a*5+k;}
static int il_count(const wh_world *w){return self(w,NR_COUNT)-self(w,IL_BASE);}
static int il_age(const wh_world *w,int r){
    return w->state[r].survey?(int)(w->minute-w->state[r].visited):-1;
}
static int il_conf(const wh_world *w,int r){
    int m=il_age(w,r);if(m<0)return 0;
    int hours=m/60,seen=(w->state[r].survey>>17)&255u,half=15+(seen>15?15:seen)*4;
    return 100*half/(half+hours);
}
/* Unknown rooms inherit a rough district prior. No look ahead at the new
 * flood. A familiar scar keeps a passage expensive long after it dries. */
static int il_guess(const wh_world *w,int r){
    unsigned a=w->state[r].survey;
    int conf=il_conf(w,r),base=12+geo_rooms[r].exposed*5+(geo_rooms[r].tier==3?18:0);
    return ((int)(a&1023u)*conf+base*(100-conf)+50)/100;
}
static int il_bias(const wh_world *w,int r){
    unsigned a=w->state[r].survey;
    int stick=(a>>10)&127u,aff=footwork(w,309,r);
    int cost=il_guess(w,r)/12+stick/6+(100-il_conf(w,r))/35-aff/15;
    if(self(w,IL_DEN)==r+1||self(w,IL_BELL)==r+1)cost-=3;
    if(self(w,IL_DRAIN)==r+1)cost-=stick/9;
    return cost< -4?-4:cost;
}
static int il_verdict(const wh_world *w){
    int best=0;
    for(int j=1;j<4;j++)if(self(w,IL_ODDS+j)>self(w,IL_ODDS+best))best=j;
    return best;
}
static int il_offer(const wh_world *w,int k){
    int c=self(w,IL_CODE);
    return (c>>(2+3*k))&7;
}
static int il_read(const wh_world *w,int k,int n){
    if(k==360)return il_alive(w)?1:0;
    if(!il_alive(w))return -1;
    int q=self(w,IL_ASK);
    if(k==389)return self(w,IL_KNOWN);
    if(k>=380&&k<389){
        if((unsigned)n>=2048)return -1;
        unsigned v=w->state[n].survey;
        switch(k){
        case 380:return v?(int)(v&1023u):-1;
        case 381:return il_conf(w,n);
        case 382:return il_age(w,n);
        case 383:return bound_percent(il_guess(w,n)/3+((v>>10)&127u)/2);
        case 384:return il_guess(w,n);
        case 385:return footwork(w,309,n);
        case 386:return (v>>17)&255;
        case 387:return head_at(w,n,w->minute/15);
        case 388:return (v>>10)&127;
        }
    }
    if(k>=390&&k<=398)return il_ecology(w,k,n);
    if(k>=400&&k<=409){
        if((unsigned)n>=6)return -1;
        int a=il_item(n,0),start=self(w,a+1),end=self(w,a+2);
        if(k==402)return !start?0:end?2:1;
        if(!start)return -1;
        int age=(end?end:self(w,NR_COUNT))-start;
        switch(k){
        case 400:return self(w,a)-1;
        case 401:return end?self(w,IL_DESK):w->kasandra.room;
        case 403:return start;
        case 404:return end;
        case 405:return bound_percent(self(w,a+3)+age/3);
        case 406:return age+1;
        case 407:return bound_percent(self(w,a+4)+age/2+(end?10:0));
        case 408:return geo_grain((unsigned)self(w,a)+31u*n)%10000;
        case 409:return round_step(start-1,0);
        }
    }
    switch(k){
    case 361:return self(w,IL_START);
    case 362:return self(w,IL_STAGE);
    case 363:return self(w,IL_DESK);
    case 364:return il_count(w);
    case 365:return self(w,IL_GOAL)-1;
    case 366:return q;
    case 367:return self(w,IL_ASKED);
    case 368:return self(w,IL_RIGHT);
    case 369:return self(w,IL_WRONG);
    case 370:return self(w,IL_QUIET);
    case 371:return il_verdict(w);
    case 372:return self(w,IL_END);
    case 373:return (unsigned)n<4?self(w,IL_ODDS+n):-1;
    case 374:return q>1&&(unsigned)n<3?self(w,il_item(il_offer(w,n),0))-1:-1;
    case 375:return q>1?self(w,IL_SUBJECT):-1;
    case 376:return q==1?self(w,IL_CODE):-1;
    case 377:return q?self(w,IL_BEGAN)+64-self(w,NR_COUNT):0;
    case 378:return q?self(w,IL_BEGAN):-1;
    case 379:return self(w,IL_CARRY)-1;
    case 410:return self(w,IL_JOB);
    case 411:return self(w,IL_JOBS);
    case 412:return self(w,IL_DRAIN)-1;
    case 413:return self(w,IL_DEN)-1;
    case 414:return self(w,IL_BELL)-1;
    case 415:return self(w,IL_MISSES);
    case 416:return self(w,IL_LAST);
    case 417:return self(w,IL_LATELY);
    case 418:return self(w,IL_BASE);
    case 419:return self(w,IL_NEXT);
    case 420:return q>1&&(unsigned)n<3?il_offer(w,n):-1;
    case 421:return self(w,IL_SEED);
    case 422:return (unsigned)n<2048?il_bias(w,n):-1;
    }
    return -1;
}
static int il_allowed(int c){
    if(!round_visible(&live))return 0;
    if(c==INNER)return !evidence(IL_START)&&evidence(NR_COUNT)<NR_MAX&&round_free();
    return c>INNER&&c<INNER_LIMIT&&evidence(IL_ASK);
}
static void il_ask(int type,int step){
    int count=evidence(IL_ASKED),list[6],m=0;
    unsigned hash=geo_grain(evidence(IL_SEED)+step*37u+count*457u+evidence(IL_RIGHT)*9u);
    wheel(IL_BEGAN,step);wheel(IL_ASK,type);wheel(IL_ASKED,count+1);
    if(type==1){wheel(IL_CODE,1+hash%3);return;}
    for(int j=0;j<6;j++)if(evidence(il_item(j,2)))list[m++]=j;
    if(m<3){bad=1;return;}
    int pos=(hash>>16)%3,code=pos+1;
    for(int j=0;j<3;j++){
        int k=j+hash%(m-j),swap=list[j];list[j]=list[k];list[k]=swap;
        code|=list[j]<<(2+3*j);hash=geo_grain(hash+51);
    }
    wheel(IL_CODE,code);wheel(IL_SUBJECT,list[pos]);
}
/* Rows are the evidence for echo, clock, occasional visitor, continuous
 * witness. A small mixing prior keeps a discredited theory recoverable. */
static int il_answer(int reply){
    static const int likelihood[6][4]={
        {85,30,58,82},{11,28,23,9},{4,42,19,9},
        {10,15,34,89},{25,22,40,7},{65,63,26,4}};
    int q=evidence(IL_ASK),key=evidence(IL_CODE)&3;
    int ev=!reply?2:reply==key?0:1;
    int weight[4],sum=0,left=10000;
    for(int j=0;j<4;j++){
        weight[j]=(evidence(IL_ODDS+j)*98+5000)*likelihood[ev+(q==1?0:3)][j];
        sum+=weight[j];
    }
    for(int j=0;j<4;j++){
        int p=j==3?left:(int)((uint64_t)weight[j]*10000u/(unsigned)sum);
        wheel(IL_ODDS+j,p);left-=p;
    }
    wheel(IL_RIGHT+ev,evidence(IL_RIGHT+ev)+1);wheel(IL_LAST,ev+1);wheel(IL_ASK,0);
    return ev;
}
static const char *il_act(int cmd){
    if(cmd==INNER){
        int desk=live.kasandra.room,score=-9999;
        for(int r=0;r<2048;r++){
            if(!live.state[r].visited&&r!=live.kasandra.room&&r!=0)continue;
            int value=fabric(&live,314,r)+footwork(&live,309,r)+
                    (live.state[r].furniture&2?64:0)-head_at(&live,r,live.minute/15)/2;
            if(value>score){score=value;desk=r;}
        }
        wheel(IL_START,total+1);wheel(IL_BASE,evidence(NR_COUNT));wheel(IL_DESK,desk);
        wheel(IL_NEXT,evidence(NR_COUNT)+3);
        wheel(IL_SEED,geo_grain(19u+desk+live.minute+311u*live.kasandra.room+evidence(NR_MET))&0xffffffu);
        int trust=live.kasandra.trust/5;
        wheel(IL_ODDS,3000);wheel(IL_ODDS+1,2400-trust*42);
        wheel(IL_ODDS+2,2700);wheel(IL_ODDS+3,1900+trust*42);
        wheel(NR_GOAL,0);wheel(NR_PROGRESS,0);
        return "I need a table nobody eats at. I've been trying to draw this place. I keep running out of paper at the same wall.";
    }
    int q=evidence(IL_ASK),ev=il_answer(cmd-INNER==4?0:cmd-INNER);
    if(ev==2)return "I waited till I could hear the blood in my ear. In the space for your answer I put a dash. A dash is a proper answer.";
    if(ev)return q==1?"I tried it again with my eyes shut. The sound came back with a different number of feet.":"You chose the other one. I went all the way back and knelt on the floor to make sure. I thought perhaps it was me.";
    if(q==1)return "Exactly. A pipe could do that. I'm going to have to ask you something a pipe wouldn't know.";
    if(q==2)return "I turned the photographs over before I asked. How far back can you see?";
    return "I lied about where I found it. You remembered anyway. I had to sit down. For a minute there were two of us who knew where I'd been.";
}
/* A project competes with the ordinary rounds. Once selected its address
 * survives rest, pins, changes to the water and intervening manual trips. */
static void il_plan(int step){
    int stage=evidence(IL_STAGE),seed=evidence(IL_SEED),desk=evidence(IL_DESK);
    int target=-1,score=-10000000,kind=0;
    if(evidence(IL_GOAL)||step<evidence(IL_NEXT)||evidence(IL_ASK))return;
    if(stage<6){
        if(evidence(IL_CARRY)){target=desk;kind=IL_LAY;}
        else{
            kind=IL_FIND;
            for(int r=0;r<2048;r++){
                if(r==desk||rd_cost[r]>=1000000)continue;
                int used=0;
                for(int j=0;j<6;j++)if(evidence(il_item(j,0))==r+1)used=1;
                if(used)continue;
                unsigned hash=geo_grain(seed+stage*743u+r*1013u);
                int distance=rd_cost[r],spread=distance-85-stage*11;
                int v=(int)(hash%129)+footwork(&live,309,r)/3-(spread<0?-spread:spread)
                     +(geo_rooms[r].use==(int)(hash%13u)?55:0)+(live.state[r].survey?11:0);
                if(v>score){score=v;target=r;}
            }
        }
    }else if(!evidence(IL_END)){kind=IL_DECIDE;target=7;}
    else{
        int job=evidence(IL_JOBS);
        if(job%4==3){kind=IL_AGAIN;target=desk;}
        else{
            int order=(job+(seed%3))%3;
            kind=IL_PUMP+order;
            for(int r=0;r<2048;r++){
                if(!live.state[r].survey||rd_cost[r]>=1000000)continue;
                int warp=(live.state[r].survey>>10)&127;
                int quality=order==0?warp*4+il_guess(&live,r)/2:
                    order==1?footwork(&live,309,r)+(int)((live.state[r].tread>>8)&255u)*2:
                    (int)fabric_plan[r].traffic+il_age(&live,r)/1440;
                int v=quality-rd_cost[r]/3+(int)(geo_grain(r+job*13u)%18);
                if(r+1==evidence(IL_DRAIN+order))v-=180;
                if(v>score){score=v;target=r;}
            }
        }
    }
    if(target>=0){wheel(IL_GOAL,target+1);wheel(IL_JOB,kind);}
}
static int il_complete(int i,int r){
    int job=evidence(IL_JOB),stage=evidence(IL_STAGE),seed=evidence(IL_SEED);
    wheel(IL_GOAL,0);wheel(IL_JOB,0);wheel(IL_LATELY,i);
    int delay=42+(int)(geo_grain(seed+i)%24u);
    if(job==IL_FIND){
        int piece=(int)(geo_grain(seed+r*109u+stage*331u)%6);
        while(evidence(il_item(piece,0)))piece=(piece+1)%6;
        int a=il_item(piece,0);
        wheel(a,r+1);wheel(a+1,i);wheel(a+3,il_ecology(&live,390,r)/3+seed%11);
        wheel(a+4,bound_percent(35+footwork(&live,309,r)/4+evidence(NR_TRUST)/6+(stage==0?24:0)));
        wheel(IL_CARRY,piece+1);delay=2;
    }else if(job==IL_LAY){
        int piece=evidence(IL_CARRY)-1;
        if(piece<0||piece>=6||r!=evidence(IL_DESK)){bad=1;return 0;}
        wheel(il_item(piece,2),i);wheel(IL_CARRY,0);stage++;wheel(IL_STAGE,stage);
        if(!(stage%2))il_ask(stage/2,i);
    }else if(job==IL_DECIDE){
        int witness=evidence(IL_ODDS+3),right=evidence(IL_RIGHT);
        wheel(IL_END,(right>=2&&witness>=3000)?1:2);
        delay=72;
    }else{
        if(job==IL_AGAIN)il_ask(2+(evidence(IL_JOBS)/4)%2,i);
        else wheel(IL_DRAIN+job-IL_PUMP,r+1);
        wheel(IL_JOBS,evidence(IL_JOBS)+1);
        delay=135+(int)(geo_grain(seed+i*311u)%76);
    }
    wheel(IL_NEXT,i+delay);
    return job;
}
static void il_tick(int i,int r,int water,int done,int kind,int32_t *v){
    int step=i+1;
    il_weather(step,r);
    unsigned old=live.state[r].survey;
    int warp=il_ecology(&live,392,r),prior=old?(int)(old&1023u):-1;
    int seen=(old>>17)&255;
    v[35]=prior;v[36]=warp;v[37]=old?(int)((old>>10)&127):-1;
    if(!seen)wheel(IL_KNOWN,evidence(IL_KNOWN)+1);
    if(prior>=0&&(prior-water>24||water-prior>24)){
        wheel(IL_MISSES,evidence(IL_MISSES)+1);v[39]|=1;
    }
    set(r,WH_F_SURVEY,water|(warp<<10)|((seen<255?seen+1:255)<<17));
    if(evidence(IL_ASK)&&step>=evidence(IL_BEGAN)+64){il_answer(0);v[39]|=2;}
    int job=0;
    if(done&&kind==RD_HIDE&&evidence(IL_GOAL)==r+1){
        int oldPiece=evidence(IL_CARRY)-1;
        job=il_complete(step,r);
        v[33]=job==IL_LAY?oldPiece:evidence(IL_CARRY)-1;
    }else v[33]=evidence(IL_CARRY)-1;
    v[32]=job;v[34]=evidence(IL_STAGE);
    if(evidence(IL_BEGAN)==step)v[39]|=4;
}
static const char *il_line(int event,int stage){
    static const char *const made[]={
        "A floor will do to begin with.",
        "There's the floor. I got down so low to look along it that my cheek took the pattern of the table.",
        "I made the water out of old silver. It stays where I put it. That took some getting used to.",
        "The first street curled up in the night. I put my cup on the post office.",
        "From here I can see both ends of every walk I've ever taken.",
        "I cut the hole at the height of my eyes. I had to stand on a book to get to the other side.",
        "I built a chair on the other side of the wall. I don't know how long your legs are."};
    if(event==IL_LAY)return made[stage];
    if(event==IL_FIND)return "I nearly left it there. Then I held it at arm's length, with one eye shut, and it was just the right size.";
    if(event==IL_DECIDE)return evidence(IL_END)==1?
        "I kept one hinge. The door can open the width of a finger. For now that's as far outside as I want to be.":
        "I put the screws in from this side. I want to be here tomorrow. There's a small chair I haven't finished sanding.";
    if(event==IL_PUMP)return "I put a little tongue of tin under the drain. The stain is still there. I can live with the stain.";
    if(event==IL_SHELF)return "The shelf is up. I measured it with the cat asleep and left room for a tail.";
    if(event==IL_CHORD)return "The string runs under the door. I shall hear it if anybody comes back.";
    if(event==IL_AGAIN)return "I've turned the cards face down again. You must have had a life before this. How much of it can you see from where you're sitting?";
    return "";
}
