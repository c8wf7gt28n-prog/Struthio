/* Night Rounds, using only public actions and real saves. Check the paths
 * and their consequences independently of which destinations win a bid. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>

enum { N=2048, FOUR_NIGHTS=384, MONTH=2976, LIMIT_STEPS=24576, FIELDS=32 };
enum { NEW=1,TOGETHER=2,MEET=4,WORKING=8,BUILT=16,STAIR=32,AT_HOME=64,
       PINNED=128,TRACKS=256,CROSSING=512 };
#define R(k) readout((k),0)
#define STEP(k) round_step(i,(k))
static int step=-1;
#define CHECK(q) do{if(!(q)){fprintf(stderr,"Rounds line %d, turn %d, step %d: %s\n",__LINE__,R(4),step,#q);exit(1);}}while(0)
static int initial_minute,initial_kas,initial_cat;
static int recorded[LIMIT_STEPS][FIELDS];
static void go(int c){
    int t=R(4);
    if(!allowed(c))fprintf(stderr,"Rejected command %d\n",c);
    CHECK(allowed(c)&&play(c)==1&&R(4)==t+1&&readout(20,t+1)==c);
}
static void hidden(void){
    CHECK(!R(280)&&R(281)==-1&&R(300)==-1&&readout(308,2047)==-1);
    CHECK(!allowed(PIN_SITE)&&!allowed(814)&&round_step(0,0)==-1&&!round_begin(0));
}
static void begin(void){
    FILE *f=fopen("extras/panel-bank/Two-Keys.whs","rb");CHECK(f);
    int n=(int)fread(savebuf(),1,SAVE_CAP,f);CHECK(!fclose(f)&&decode(n)==1);
    hidden();go(712);go(752);go(761);
    CHECK(!allowed(ROUNDS));go(WATERSHED);hidden();
    CHECK(encode()>0&&savebuf()[3]==13);go(ROUNDS);
    initial_minute=R(3);initial_kas=R(0);initial_cat=R(283);
    CHECK(R(280)&&R(282)&&!R(281)&&R(295)==R(4)&&!allowed(ROUNDS));
    CHECK(R(284)==-1&&R(294)==-1&&R(334)==LIMIT_STEPS&&!R(335));
    CHECK(!allowed(PIN_SITE+N)&&!allowed(818)&&!allowed(813));
    CHECK(round_step(-1,0)==-1&&round_step(0,0)==-1&&!round_begin(0));
}
static void capture(void){
    CHECK(R(281)<=LIMIT_STEPS);
    for(int i=0;i<R(281);i++)for(int k=0;k<FIELDS;k++)recorded[i][k]=STEP(k);
}
static void compare(int n,int split){
    CHECK(R(281)==n);
    for(int i=0;i<n;i++)for(int k=0;k<FIELDS;k++){
        if(split&&k==17)continue; /* Different turn boundaries. */
        step=i;
        if(STEP(k)!=recorded[i][k])fprintf(stderr,"Field %d, got %d, expected %d\n",k,STEP(k),recorded[i][k]);
        CHECK(STEP(k)==recorded[i][k]);
    }
    step=-1;
}
static int clipped(int n,int top){return n>top?top:n;}
typedef struct {int count,last,facing;} Track;
typedef struct {int jobs,kind,mask,when;} Work;
static void audit(void){
    Track tracks[2][N]={0};Work made[N]={0};
    int kas=initial_kas,cat=initial_cat,minute=initial_minute;
    int length=0,unique=0,jobs=0,meets=0,mask=0,gap=0;
    int n=R(281),previous_turn=R(295);
    CHECK(n>0&&round_step(n,0)==-1&&round_step(n-1,FIELDS)==-1&&round_step(0,-1)==-1);
    for(int i=0;i<n;i++){
        step=i;
        int r=STEP(2),p=STEP(4),flags=STEP(16),act=STEP(6),turn=STEP(17);
        CHECK((unsigned)r<N&&(unsigned)p<N&&STEP(1)==kas&&STEP(3)==cat);
        CHECK(turn>=previous_turn&&turn<=R(4)&&STEP(0)==minute+15);
        CHECK(readout(22,turn-1)<STEP(0)&&readout(22,turn)>=STEP(0));
        CHECK((unsigned)STEP(5)<N&&STEP(19)>=-1&&STEP(19)<N);
        CHECK(STEP(14)>=-1&&STEP(14)<N&&STEP(13)>=STEP(15));
        CHECK((unsigned)STEP(18)<5&&(unsigned)STEP(8)<=100&&(unsigned)STEP(9)<=100);
        CHECK((unsigned)STEP(10)<=800&&(unsigned)STEP(25)<=800);
        CHECK((unsigned)act<10&&(unsigned)STEP(7)<10&&STEP(23)>0);
        CHECK(STEP(22)>=0&&STEP(22)<=STEP(23));
        CHECK((kas!=r)==(act==0));
        CHECK(!!(flags&WORKING)==(act!=0&&STEP(22)<STEP(23)));
        CHECK(!!(flags&TOGETHER)==(r==p));
        CHECK(!!(flags&MEET)==(r==p&&(!i||kas!=cat)));
        CHECK(!!(flags&CROSSING)==(kas!=r&&p==kas&&r==cat));
        CHECK(!!(flags&STAIR)==(readout(232,kas)!=readout(232,r)));
        if(flags&AT_HOME)CHECK(r==0);
        if(flags&MEET)meets++;
        int last=tracks[1][r].last;
        CHECK(!!(flags&TRACKS)==(last&&p!=r&&STEP(0)-round_step(last-1,0)<=180));
        CHECK(!!(flags&NEW)==!tracks[0][r].count);
        if(!tracks[0][r].count)unique++;
        for(int who=0;who<2;who++){
            int a=who?cat:kas,b=who?p:r;
            Track *t=&tracks[who][b];
            CHECK(STEP(20+who)==t->last-1);
            t->last=i+1;t->count++;
            if(a!=b){
                CHECK(street(a,b,0)>0&&street(a,b,1)==1);
                t->facing=street(b,a,6);
            }
        }
        CHECK(STEP(29)==tracks[0][r].facing);
        CHECK(STEP(12)==(r==kas?0:street(kas,r,0)));
        length+=STEP(12);gap++;
        CHECK(STEP(24)==length&&STEP(30)==unique);
        if(flags&BUILT){
            CHECK(STEP(22)==STEP(23)&&r==STEP(5));
            Work *w=&made[r];
            if(act==7){CHECK(w->mask&1);w->mask&=~1;}
            else{CHECK(act>=1&&act<=4);w->mask|=1<<(act-1);}
            w->when=STEP(0);w->kind=act;w->jobs++;
            mask|=1<<readout(231,r);jobs++;gap=0;
        }
        CHECK(STEP(31)==gap);
        kas=r;cat=p;previous_turn=turn;minute=STEP(0);
    }
    step=-1;
    CHECK(R(0)==kas&&R(283)==cat&&R(289)==length&&R(290)==unique);
    CHECK(R(291)==jobs&&R(292)==meets&&R(296)==mask&&R(297)==gap);
    for(int r=0;r<N;r++){
        for(int who=0;who<2;who++){
            Track t=tracks[who][r];
            CHECK(readout(300+who,r)==clipped(t.count,255));
            CHECK(readout(303+who,r)==(t.last?R(3)-round_step(t.last-1,0):-1));
            CHECK(readout(305+who,r)==t.facing);
        }
        Work w=made[r];
        CHECK(readout(302,r)==w.kind&&readout(308,r)==w.mask);
        CHECK(readout(307,r)==clipped(tracks[0][r].count*3+tracks[1][r].count,100));
        CHECK(abs(readout(309,r))<=100&&readout(331,r)==clipped(w.jobs,255));
        CHECK(readout(330,r)==(w.when?R(3)-w.when:-1));
        CHECK((readout(332,r)>=0)==!!(w.mask&1));
    }
}
static void snapshot(int i){
    step=i;int t=R(4);uint32_t h=digest();
    CHECK(round_begin(i)&&!round_begin(i)&&!allowed(814)&&!recall(0)&&!play(814));
    CHECK(STEP(0)==R(3)&&STEP(2)==R(0)&&STEP(4)==R(283));
    CHECK(STEP(8)==R(287)&&STEP(9)==R(288)&&STEP(18)==R(299));
    CHECK(STEP(24)==R(289)&&STEP(30)==R(290)&&STEP(31)==R(297));
    CHECK(STEP(10)==readout(241,R(0))&&STEP(25)==readout(241,R(283)));
    CHECK(readout(303,R(0))==0&&readout(304,R(283))==0);
    CHECK(R(281)==i+1&&round_step(i+1,0)==-1);
    memory_end();CHECK(R(4)==t&&digest()==h);step=-1;
}
static void sign_tape(int n){
    uint8_t *p=savebuf();uint32_t v=UINT32_MAX;
    for(int i=0;i<n-4;i++){
        v^=p[i];
        for(int j=0;j<8;j++)v=(v>>1)^(0xedb88320u&(0u-(v&1)));
    }
    v=~v;
    for(int j=0;j<4;j++)p[n-4+j]=(uint8_t)(v>>(8*j));
}
static void replay(int failures){
    int end=R(4),n=R(281),size=encode();uint32_t h=digest();
    CHECK(size==16+2*end&&savebuf()[3]==14);
    capture();
    if(failures){
        int old=R(295)-1;
        CHECK(recall(old));hidden();
        uint32_t old_hash=digest();
        for(int i=0;i<3;i++){
            CHECK(encode()==size);
            if(!i)savebuf()[3]=13;
            else if(i==1)savebuf()[8]^=1;
            else savebuf()[size-1]^=1;
            if(i<2)sign_tape(size);
            CHECK(decode(size)==0&&R(4)==old&&digest()==old_hash);
            hidden();CHECK(recall(end)&&digest()==h);compare(n,0);
            CHECK(recall(old));
        }
    }
    CHECK(encode()==size&&decode(size)==1&&R(4)==end&&digest()==h);
    compare(n,0);
}
static void split_clocks(void){
    begin();go(AWAY_BASE+FOUR_NIGHTS*15);CHECK(R(281)==FOUR_NIGHTS);audit();replay(1);
    begin();go(AWAY_BASE+7);go(AWAY_BASE+7);
    CHECK(!R(281)&&R(335)==14);
    go(AWAY_BASE+1);CHECK(R(281)==1);
    int early=R(4);
    int remaining=(FOUR_NIGHTS-1)*15;
    for(int i=0;remaining;i++){
        int n=clipped(1+(i*43)%113,remaining);
        go(AWAY_BASE+n);remaining-=n;
    }
    compare(FOUR_NIGHTS,1);audit();
    CHECK(recall(early)&&R(281)==1&&round_step(1,0)==-1&&!round_begin(1));
    CHECK(!allowed(PIN_SITE+1)&&!allowed(814));
    snapshot(0);CHECK(recall(R(5)));snapshot(FOUR_NIGHTS-1);
    begin();
    const int sizes[]={1,4,24,96};
    for(int k=0;k<4;k++){
        int minute=R(3),count=R(281);
        go(814+k);CHECK(R(3)==minute+15*sizes[k]&&R(281)==count+sizes[k]);
    }
    audit();
}
static void directions(void){
    begin();
    for(int i=1;i<=4;i++){go(808+i);CHECK(R(293)==i&&!allowed(808+i));}
    go(808);CHECK(!R(293));
    go(PIN_SITE);CHECK(!R(294)&&allowed(813));go(813);CHECK(R(294)<0);
    go(PIN_SITE+2047);CHECK(R(294)==2047&&!allowed(PIN_SITE+2047));
    int decks=1;
    for(int j=0;j<240&&R(294)>=0;j++){
        go(814);decks|=1<<readout(232,R(0));
    }
    CHECK(R(0)==2047&&decks==15&&R(294)<0&&(round_step(R(281)-1,16)&PINNED));
    int far=R(4),stops=R(281);
    go(812);
    for(int j=0;j<240&&R(293)==4;j++)go(814);
    CHECK(!R(0)&&!R(293)&&(round_step(R(281)-1,16)&AT_HOME));
    CHECK(recall(far)&&R(0)==2047&&R(281)==stops&&!allowed(815));
    CHECK(recall(R(5)));audit();replay(0);
}
/* Both diaries may share a command tape. The dormant walker must not
 * accrue any stops while the other diary advances. */
static void off_duty(void){
    begin();go(807);
    CHECK(R(280)&&!R(282)&&!allowed(814)&&!allowed(817));
    go(AWAY_BASE+120);
    CHECK(!R(281)&&!R(335)&&R(181)==2&&episode(1,75)>=0);
    int before=R(4),mouse=R(202);
    go(807);go(AWAY_BASE+120);
    CHECK(R(282)&&R(281)==8&&R(181)==2&&R(202)==mouse);
    snapshot(7);
    CHECK(memory_begin(1)&&!R(281)&&!round_begin(0)&&round_step(0,0)==-1);
    memory_end();snapshot(0);
    CHECK(recall(before)&&!R(281)&&R(181)==2&&!allowed(807));
    CHECK(recall(R(5)));replay(0);
    begin();go(PIN_SITE+16);go(814);CHECK(R(0)==16);
    go(0);CHECK(R(284)==-1&&!R(333));
    go(807);CHECK(!R(282));
    go(740);go(741);go(742);go(743);go(744);
    int closed=R(4);
    CHECK(R(154));hidden();go(746);CHECK(!R(154)&&R(280));
    CHECK(recall(closed));hidden();CHECK(recall(R(5)));snapshot(0);
}
static void long_run(void){
    begin();go(AWAY_BASE+AWAY_MAX);
    CHECK(R(281)==MONTH&&R(335)==AWAY_MAX&&R(291)>0&&R(290)>1);
    audit();snapshot(1023);snapshot(1024);snapshot(15);snapshot(MONTH-1);
    int month=R(4);uint32_t first=digest();
    printf("31 days: %d steps, %d rooms, %d projects, %d meetings.\n",
           R(281),R(290),R(291),R(292));
    for(int j=1;j<9;j++)go(AWAY_BASE+AWAY_MAX);
    CHECK(R(3)==initial_minute+9*AWAY_MAX&&R(281)==LIMIT_STEPS&&R(335)==15*LIMIT_STEPS);
    CHECK(!R(282)&&!allowed(PIN_SITE)&&!allowed(PIN_SITE+N-1));
    for(int cmd=807;cmd<=817;cmd++)CHECK(!allowed(cmd));
    CHECK(round_step(LIMIT_STEPS,0)==-1&&!round_begin(LIMIT_STEPS));
    audit();snapshot(LIMIT_STEPS-1);snapshot(0);snapshot(LIMIT_STEPS-2);
    CHECK(recall(month)&&digest()==first&&R(281)==MONTH&&!round_begin(MONTH));
    CHECK(recall(R(5)));replay(0);snapshot(LIMIT_STEPS-1);
    go(AWAY_BASE+60);CHECK(R(281)==LIMIT_STEPS&&!R(282));
}
int main(void){
    CHECK(new_game());hidden();
    split_clocks();directions();off_duty();long_run();
    puts("Night Rounds passed. Two trails, split clocks, pins, pauses, checkpoints, privacy, v14 replay and the 24576-step limit.");
    return 0;
}
