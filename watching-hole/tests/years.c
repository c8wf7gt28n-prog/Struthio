/* The long calendar, exercised only through public commands and tape reads.
 * Building this same test with WH_HISTORY_CAP=16000 forces a full event log
 * partway through a long absence, before recovery and a shorter retry. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { OPEN=YEARS, WATCH_SIX=892, ONE_DAY=893, WEEK=894, MONTH=895, SIGN=YMARK,
       SEASONS=16, WATCH_MINUTES=360, DAYS=1461, SPAN=4*DAYS, COLS=21, CAP=24576 };
#define R(k) readout((k),0)
#define Y(i,k) year_step((i),(k))
#define CHECK(cond) do{if(!(cond)){fprintf(stderr, \
    "Years L%d, turn %d, minute %d, watches %d: %s\n", \
    __LINE__,R(4),R(3),R(431),#cond);exit(1);}}while(0)

static int opening,frozen;
static int inside(int r){return (unsigned)r<WH_MAX_ROOMS;}
static void go(int cmd){
    int t=R(4);
    if(!allowed(cmd))fprintf(stderr,"Expected command %d\n",cmd);
    CHECK(allowed(cmd)&&play(cmd)==1&&R(4)==t+1&&R(5)==R(4));
    CHECK(readout(20,t+1)==cmd);
}
static void reject(int cmd){
    int t=R(4),last=R(5),events=R(6);
    uint32_t h=digest();
    CHECK(!allowed(cmd)&&!play(cmd));
    CHECK(digest()==h&&R(4)==t&&R(5)==last&&R(6)==events);
}
static void hidden(void){
    CHECK(!R(430));
    for(int k=431;k<=446;k++)CHECK(R(k)==-1);
    for(int q=0;q<SEASONS;q++)CHECK(readout(435,q)==-1);
    for(int k=0;k<COLS;k++)CHECK(Y(0,k)==-1);
    CHECK(year_path(0,0,0)==-1&&year_path(0,1,0)==-1&&!year_begin(0));
    for(int c=WATCH_SIX;c<SIGN+SEASONS;c++)CHECK(!allowed(c));
}
static void load(const char *file,int version){
    uint8_t tape[SAVE_CAP];
    FILE *f=fopen(file,"rb");CHECK(f);
    int n=(int)fread(tape,1,SAVE_CAP,f);
    CHECK(n>16&&feof(f)&&!ferror(f)&&!fclose(f));
    CHECK(tape[3]==version);
    memcpy(savebuf(),tape,(size_t)n);
    CHECK(decode(n)==1&&encode()==n&&!memcmp(tape,savebuf(),(size_t)n));
    hidden();
}
static void start(void){
    frozen=R(281);
    go(OPEN);opening=R(4);
    CHECK(R(430)&&R(282)&&R(281)==frozen&&R(436)==opening);
    CHECK(!R(431)&&!R(432)&&!R(433)&&!R(434)&&!R(437)&&!R(438));
    CHECK(!R(440)&&!R(441)&&!R(442)&&inside(R(443))&&!R(444)&&!R(445));
    CHECK(Y(0,0)==-1&&year_path(0,0,0)==-1);
    CHECK(encode()==16+2*opening&&savebuf()[3]==17);
    reject(OPEN);reject(SIGN);
}
static void chair(void){
    load("extras/panel-bank/The-Other-Chair.whs",16);
    CHECK(R(360)&&R(372)>0&&R(281)<CAP);
    start();
}
/* Check each route against the physical streets. Include even intermediate
 * rooms in the fingerprint so two schedules must take the same passages. */
static uint32_t route(int i,int who){
    int n=Y(i,who?20:10),r=year_path(i,who,0);
    CHECK((unsigned)n<WH_MAX_ROOMS&&inside(r)&&r==Y(i,who?3:1));
    CHECK(year_path(i,who,-1)==-1&&year_path(i,who,n+1)==-1);
    uint32_t h=(uint32_t)r;
    for(int j=1;j<=n;j++){
        int b=year_path(i,who,j);
        CHECK(inside(b)&&street(r,b,1)==1&&street(r,b,0)>0);
        h=(h^(uint32_t)b)*16777619u;r=b;
    }
    CHECK(r==Y(i,who?4:2));
    return h;
}
typedef struct { int col[COLS];uint32_t route[2]; } Stop;
static Stop capture(int i){
    Stop a;
    for(int k=0;k<COLS;k++)a.col[k]=Y(i,k);
    for(int who=0;who<2;who++)a.route[who]=route(i,who);
    return a;
}
static void compare(int i,const Stop *old,int split){
    Stop now=capture(i);
    for(int k=0;k<COLS;k++)if(!split||k!=17)CHECK(old->col[k]==now.col[k]);
    for(int who=0;who<2;who++)CHECK(old->route[who]==now.route[who]);
}
static void bounds(void){
    CHECK(readout(435,-1)==-1&&readout(435,SEASONS)==-1);
    CHECK(Y(-1,0)==-1&&Y(R(431),0)==-1&&Y(0,-1)==-1&&Y(0,COLS)==-1);
    CHECK(year_path(-1,0,0)==-1&&year_path(R(431),1,0)==-1);
    CHECK(year_path(0,-1,0)==-1&&year_path(0,2,0)==-1);
}
static void crc_stamp(int n){
    uint8_t *p=savebuf();uint32_t v=UINT32_MAX;
    for(int i=0;i<n-4;i++){
        v^=p[i];
        for(int j=0;j<8;j++)v=(v>>1)^(0xedb88320u&(0u-(v&1)));
    }
    v=~v;
    for(int j=0;j<4;j++)p[n-4+j]=(uint8_t)(v>>(8*j));
}
/* Import from a historical cursor. Failed imports must restore both the
 * selected past and the live future including their reconstructed paths. */
static void replay(int past){
    uint8_t tape[SAVE_CAP];
    int end=R(5),n=encode(),last=R(431)-1;
    uint32_t live=digest();
    Stop tail=capture(last);
    CHECK(n==16+2*end&&savebuf()[3]==17);
    memcpy(tape,savebuf(),(size_t)n);
    CHECK(recall(past));bounds();
    int stop=R(431)-1;
    Stop here=capture(stop);
    uint32_t old=digest();
    reject(WATCH_SIX);reject(AWAY_BASE+1);
    for(int bad=0;bad<5;bad++){
        CHECK(encode()==n&&!memcmp(savebuf(),tape,(size_t)n));
        uint8_t *p=savebuf();
        if(bad==0)p[3]=16;                     /* no calendar in v16 */
        if(bad==1)p[8]^=1;                     /* right CRC, wrong state */
        if(bad==2){p[6]=(uint8_t)opening;p[7]=(uint8_t)(opening>>8);}
        if(bad==3){                            /* sign a future card */
            p[12+2*opening]=(uint8_t)SIGN;p[13+2*opening]=SIGN>>8;
        }
        if(bad==4)p[n-1]^=1;
        else crc_stamp(n);
        CHECK(!decode(n)&&R(4)==past&&R(5)==end&&digest()==old);
        CHECK(R(431)==stop+1&&Y(last,0)==-1);
        bounds();compare(stop,&here,0);
        CHECK(recall(end)&&digest()==live);compare(last,&tail,0);
        CHECK(recall(past));
    }
    CHECK(encode()==n&&decode(n)==1&&R(4)==end&&digest()==live);
    CHECK(encode()==n&&!memcmp(savebuf(),tape,(size_t)n));
    compare(last,&tail,0);
}
static void elapse(int minutes){
    while(minutes>0){
        int span=minutes>AWAY_MAX?AWAY_MAX:minutes;
        go(AWAY_BASE+span);minutes-=span;
    }
}
static void snapshot(int i);
static void gates(void){
    load("extras/panel-bank/The-Inner-Life.whs",16);
    CHECK(!R(372));reject(OPEN);
    load("extras/panel-bank/The-Other-Chair.whs",16);
    uint32_t h=digest();
    int n=encode();
    savebuf()[3]=17;crc_stamp(n);
    CHECK(!decode(n)&&digest()==h);hidden();
    /* A later, unanswered invitation can cross the calendar boundary.
     * Silence answers it exactly once and rewinding restores the choice. */
    for(int i=0;i<128&&!R(366);i++)go(816);
    CHECK(R(366)&&allowed(INNER+4)&&R(372));
    int quiet=R(370);
    CHECK(encode()==16+2*R(4)&&savebuf()[3]==16);
    start();
    CHECK(!R(366)&&R(370)==quiet+1);reject(INNER+4);
    CHECK(recall(opening-1)&&R(366)&&R(370)==quiet);hidden();
    CHECK(recall(opening)&&!R(366)&&R(370)==quiet+1);
    go(WATCH_SIX);snapshot(0);
    /* A pin can mean staying put. It releases just as a distant pin does. */
    int here=R(0);
    go(PIN_SITE+here);go(WATCH_SIX);
    CHECK(R(0)==here&&Y(1,5)==here&&!Y(1,10)&&R(294)==-1);
    int far=here==2047?0:2047;
    go(PIN_SITE+far);
    for(int i=0;i<64&&R(294)>=0;i++){
        go(WATCH_SIX);
        CHECK(Y(R(431)-1,5)==far&&R(446)==1);
    }
    CHECK(R(0)==far&&R(294)<0&&!allowed(813));
    go(812);go(WATCH_SIX);CHECK(Y(R(431)-1,5)==R(443)&&R(446)==3);
}
static void split_time(void){
    enum { N=91*4+3, REM=53 };
    Stop original[N];
    chair();int at=R(3);
    elapse(N*WATCH_MINUTES+REM);
    CHECK(R(431)==N&&R(437)==REM&&R(433)==1&&R(281)==frozen);
    int card=R(435),doors=R(438),rooms=R(439);
    CHECK((unsigned)card<91*4);
    for(int i=0;i<N;i++)original[i]=capture(i);
    chair();
    go(814);go(815);elapse(284);
    CHECK(!R(431)&&R(437)==359);
    elapse(1);CHECK(R(431)==1&&!R(437)&&Y(0,0)==at+360);
    int past=R(4);
    go(816);go(817);go(WATCH_SIX);go(ONE_DAY);go(WEEK);go(MONTH);
    int left=N*WATCH_MINUTES+REM-(R(3)-at);
    for(int q=0;left;q++){
        int span=1+(q*673)%2219;
        if(span>left)span=left;
        elapse(span);left-=span;
    }
    CHECK(R(431)==N&&R(437)==REM&&R(435)==card&&R(433)==1);
    CHECK(R(438)==doors&&R(439)==rooms&&R(281)==frozen);
    for(int i=0;i<N;i++)compare(i,&original[i],1);
    replay(past);
}
static void private_visit(void){
    chair();go(814);go(807);
    CHECK(!R(282));reject(WATCH_SIX);reject(814);
    elapse(360);
    CHECK(!R(431)&&R(437)==15&&R(281)==frozen);
    go(807);elapse(345);
    CHECK(R(282)&&R(431)==1&&!R(437));
    Stop first=capture(0);
    go(807);
    /* Find a way home by reversing the open doors from the Warm Wall. */
    int q[WH_MAX_ROOMS]={0},next[WH_MAX_ROOMS],length=1;
    for(unsigned r=0;r<WH_MAX_ROOMS;r++)next[r]=-1;
    next[0]=0;
    const wh_world *w=current();
    for(int j=0;j<length&&next[R(0)]<0;j++)for(unsigned e=0;e<w->edge_count;e++){
        const wh_edge *d=&w->edge[e];
        if(d->to==q[j]&&next[d->from]<0&&street(d->from,q[j],1)==1){
            next[d->from]=q[j];q[length++]=d->from;
        }
    }
    CHECK(next[R(0)]>=0);
    while(R(0)){int dest=next[R(0)];go(WALK_TO(dest));CHECK(R(0)==dest);}
    for(int c=740;c<=742;c++)if(allowed(c))go(c);
    go(743);go(744);
    int closed=R(4);
    CHECK(R(154));hidden();reject(OPEN);reject(WATCH_SIX);
    go(746);CHECK(!R(154)&&R(430));compare(0,&first,0);
    CHECK(recall(closed));hidden();
    CHECK(recall(R(5)));compare(0,&first,0);
}
static void snapshot(int i){
    int t=R(4),n=R(431);uint32_t h=digest();
    CHECK(year_begin(i)&&R(431)==i+1&&R(3)==Y(i,0)&&R(0)==Y(i,2));
    CHECK(R(283)==Y(i,4)&&readout(241,R(0))==Y(i,7));
    CHECK(R(439)==Y(i,12)&&R(440)==Y(i,13)&&R(441)==Y(i,19));
    CHECK(R(443)==Y(i,14)&&R(434)==Y(i,16)&&readout(309,R(0))==Y(i,9));
    CHECK(!year_begin(0)&&!round_begin(0)&&!recall(t));
    CHECK(!allowed(WATCH_SIX)&&!allowed(SIGN)&&!allowed(AWAY_BASE+1));
    bounds();
    memory_end();
    CHECK(R(4)==t&&R(431)==n&&digest()==h);
}
static void calendar(void){
    static Stop book[SPAN];
    const int ends[]={91,182,274,365};
    int card[SEASONS],turn[SEASONS],doors=0,places=0,revisions=0,meetings=0;
    chair();
    int kas=R(0),cat=R(283),last=opening,mask=0,returned=0,repairs=0,garden=0;
    unsigned char seen[WH_MAX_ROOMS]={0};
    for(int q=0;q<SEASONS;q++){
        int day=365*(q/4)+ends[q%4]+(q==SEASONS-1);
        int begin=R(431),end=day*4,minute=R(3);
        reject(SIGN+q);
        /* One minute short, even a winning photograph is still private. */
        elapse((end-begin)*WATCH_MINUTES-1);
        CHECK(R(431)==end-1&&R(437)==359&&R(432)==day-1);
        CHECK(R(433)==q&&readout(435,q)==-1&&!allowed(SIGN+q));
        elapse(1);
        CHECK(R(431)==end&&!R(437)&&R(432)==day&&R(433)==q+1);
        CHECK(R(281)==frozen&&R(434)==mask);
        bounds();
        card[q]=readout(435,q);
        CHECK(card[q]>=begin&&card[q]<end);
        for(int i=begin;i<end;i++){
            CHECK(Y(i,0)==minute+(i-begin+1)*WATCH_MINUTES);
            CHECK(Y(i,1)==kas&&Y(i,3)==cat);
            book[i]=capture(i);
            kas=Y(i,2);cat=Y(i,4);
            CHECK(inside(Y(i,5))&&(unsigned)Y(i,6)<8&&Y(i,7)>=0&&Y(i,8)>=0);
            CHECK(Y(i,9)>=-100&&Y(i,9)<=100&&Y(i,11)==readout(231,kas));
            /* Derive the ledger from the paths and observations alone. */
            CHECK(Y(i,18)==!seen[kas]);
            for(int j=0;j<=Y(i,10);j++){
                int r=year_path(i,0,j);
                if(!seen[r]){seen[r]=1;places++;}
            }
            int newly=0;
            for(int t=0;t<q;t++)if((mask&~returned)&(1<<t)){
                if(Y(card[t],2)==kas)newly|=1<<t;
            }
            CHECK((Y(i,6)==7)==!!newly);returned|=newly;
            doors+=Y(i,10);revisions+=abs(Y(i,7)-Y(i,8))>24;
            meetings+=kas==cat;repairs+=Y(i,6)==2;garden+=Y(i,6)==6;
            CHECK(Y(i,12)==places&&Y(i,13)==revisions&&Y(i,19)==meetings);
            CHECK(Y(i,14)==R(443)&&Y(i,15)==q&&Y(i,16)==mask);
            CHECK(Y(i,17)>=last&&Y(i,17)<=R(4));last=Y(i,17);
        }
        CHECK(R(0)==kas&&R(283)==cat&&R(438)==doors&&R(439)==places);
        CHECK(R(440)==revisions&&R(441)==meetings&&R(442)==returned);
        CHECK(R(444)==repairs&&R(445)==garden&&readout(241,kas)==Y(end-1,7));
        CHECK(R(282)==(q<SEASONS-1));
        go(SIGN+q);mask|=1<<q;
        CHECK(R(434)==mask&&Y(card[q],16)==(mask^(1<<q)));
        turn[q]=R(4);reject(SIGN+q);
    }
    CHECK(R(431)==SPAN&&R(432)==DAYS&&R(434)==65535&&doors>0&&places>0);
    CHECK(returned==32767);
    reject(807);reject(814);reject(WATCH_SIX);reject(MONTH);reject(PIN_SITE);
    CHECK(!year_begin(-1)&&!year_begin(SPAN));
    snapshot(SPAN-1);snapshot(1023);snapshot(1024);snapshot(0);
    for(int q=SEASONS-1;q>=0;q--){
        CHECK(recall(turn[q])&&R(433)==q+1&&R(434)==(2<<q)-1);
        CHECK(readout(435,q)==card[q]&&readout(435,q+1)==-1);
        CHECK(!year_begin(R(431)));
        snapshot(card[q]);
    }
    CHECK(recall(opening-1));hidden();CHECK(!year_begin(0));
    CHECK(recall(R(5))&&round_begin(frozen-1));hidden();memory_end();
    CHECK(R(431)==SPAN&&R(281)==frozen);
    printf("Years: %d watches, %d doors, %d places, %d revisions, %d meetings, %d events.\n",
           SPAN,doors,places,revisions,meetings,R(6));
    elapse(AWAY_MAX);
    CHECK(R(431)==SPAN&&R(281)==frozen&&!R(282)&&R(434)==65535);
    CHECK(recall(turn[0])&&R(433)==1&&R(434)==1);
    CHECK(recall(R(5)));snapshot(SPAN-1);
    int n=encode();uint32_t h=digest();
    CHECK(decode(n)==1&&digest()==h&&R(431)==SPAN);
    for(int q=0;q<SEASONS;q++)CHECK(readout(435,q)==card[q]);
    for(int i=0;i<SPAN;i++)compare(i,&book[i],0);
    snapshot(SPAN-1);
}
/* No Inner Life at all. Fill the old ledger and verify the older tape
 * still has a future, including a full four years in the same event log. */
static void legacy(void){
    load("extras/panel-bank/The-Night-Rounds.whs",14);
    reject(OPEN);reject(WATCH_SIX);
    elapse(15*(CAP-1));
    CHECK(R(281)==CAP-1&&!R(360));reject(OPEN);
    elapse(15);CHECK(R(281)==CAP&&!R(282));
    CHECK(encode()==16+2*R(4)&&savebuf()[3]==14);
    int n=encode();CHECK(decode(n)==1);
    start();
    elapse(DAYS*1440+61);
    CHECK(R(431)==SPAN&&R(433)==SEASONS&&!R(434)&&!R(282)&&R(281)==CAP);
    CHECK(!R(360)&&R(430)&&!R(437));
    snapshot(0);snapshot(SPAN-1);
    n=encode();uint32_t h=digest();
    CHECK(decode(n)==1&&digest()==h&&R(281)==CAP&&R(431)==SPAN);
    CHECK(round_begin(CAP-1));hidden();memory_end();
    printf("Years: v14 through %d night rounds and four years, %d events.\n",CAP,R(6));
}
static void rollback(void){
    chair();go(WATCH_SIX);
    int t=R(4),events=R(6);
    uint32_t h=digest();
    Stop first=capture(0);
    /* The page reads the room left and the refusals to name a full journal. */
    CHECK(R(18)==(int)WH_HISTORY_CAP-events&&R(19)==0);
    CHECK(allowed(MONTH)&&play(MONTH)==-1);
    CHECK(R(4)==t&&R(5)==t&&R(6)==events&&digest()==h&&R(431)==1);
    CHECK(R(18)==(int)WH_HISTORY_CAP-events&&R(19)>0);
    compare(0,&first,0);bounds();CHECK(!year_begin(1));
    go(WATCH_SIX);
    Stop retry=capture(1);h=digest();
    int n=encode();CHECK(decode(n)==1&&digest()==h);
    compare(0,&first,0);compare(1,&retry,0);
    puts("Years: partial absence rolled back and retried.");
}
int main(void){
    CHECK(new_game());hidden();reject(OPEN);
    if(WH_HISTORY_CAP==16000){rollback();return 0;}
    gates();split_time();private_visit();calendar();legacy();
    puts("Years passed. Split clocks, shutters, routes, seasonal cards, rewind and v17 import.");
    return 0;
}
