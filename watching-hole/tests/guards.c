/* Progress and custody invariants across chapters. Use the public command
 * interpreter exclusively. Shortest walks use only the physical edge list
 * and the two named locks, never an answer or hint from the live planner. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define R(k) readout((k),0)
#define CHECK(q) do{if(!(q)){fprintf(stderr,"Gates L%d room %d turn %d: %s\n", \
    __LINE__,R(0),R(4),#q);exit(1);}}while(0)

static void go(int c){
    int turn=R(4);
    if(!allowed(c))fprintf(stderr,"Command %d rejected\n",c);
    CHECK(allowed(c)&&play(c)==1&&R(4)==turn+1);
}
static void blocked(int c){
    int turn=R(4),events=R(6);uint32_t hash=digest();
    if(allowed(c))fprintf(stderr,"Unexpected command %d\n",c);
    CHECK(!allowed(c)&&!play(c)&&R(4)==turn&&R(6)==events&&hash==digest());
}
static void replay(void){
    int n=encode(),end=R(4);uint32_t h=digest();
    CHECK(n>16&&decode(n)==1&&digest()==h);
    CHECK(recall(end-1));blocked(WAIT);
    CHECK(recall(end)&&digest()==h);
}
static void load(const char *name){
    FILE *fp=fopen(name,"rb");CHECK(fp);
    int n=(int)fread(savebuf(),1,SAVE_CAP,fp);
    CHECK(!ferror(fp)&&!fclose(fp)&&decode(n)==1);
}
static int edge_open(int a,int b,int mask){
    if(a>b){int t=a;a=b;b=t;}
    if(b>=16&&!(mask&HOME))return 0;
    if(a==11&&b==15)return !!(mask&LIFT);
    if(a==6&&b==14)return !!(mask&EYE);
    return 1;
}
static void walk(int dest){
    const wh_world *w=current();
    int start=R(0),mask=R(2),q[WH_MAX_ROOMS],prev[WH_MAX_ROOMS],count=1;
    for(int i=0;i<w->room_count;i++)prev[i]=-1;
    q[0]=start;prev[start]=start;
    for(int j=0;j<count&&prev[dest]<0;j++)for(int i=0;i<w->edge_count;i++){
        const wh_edge *e=w->edge+i;
        int a=e->from,b=e->to;
        if(a!=q[j]||prev[b]!=-1||!e->open||e->kind>WH_EDGE_LIFT||!edge_open(a,b,mask))continue;
        if(b==0&&dest!=0&&(mask&RETURNING)&&!(mask&HOME))continue;
        prev[b]=a;q[count++]=b;
    }
    CHECK(prev[dest]>=0);count=0;
    for(int j=dest;j!=start;j=prev[j])q[count++]=j;
    while(count){int d=q[--count];go(WALK_TO(d));CHECK(R(0)==d);}
}
static void aperture(void){
    /* Checking the lens and tapping at 20:14 cannot commit the later choice. */
    CHECK(new_game());go(VIEW+4);go(KNOCK);CHECK(!(R(2)&(KEPT|SAW)));replay();
    go(REST);blocked(AWAY_BASE+1);go(WAIT);go(WAIT);go(VIEW+4);go(KNOCK);
    CHECK(!(R(2)&(KEPT|SAW)));blocked(USE);replay();
    /* At precisely 03:59 the action is still available. */
    go(REST);go(WAIT);for(int i=0;i<45;i++)go(KNOCK);
    CHECK(R(3)%1440==239&&allowed(USE));go(VIEW+4);
    CHECK((R(2)&(SAW|KEPT))==SAW);blocked(USE);replay();
    /* Water replaces the choice with the H3 collar even during the window. */
    CHECK(new_game());go(REST);go(8);go(1);go(VALVE+3);go(8);go(0);
    go(VIEW+4);go(KNOCK);go(USE);CHECK((R(2)&(SAW|KEPT|TAG))==TAG);
    blocked(USE);replay();
}
static void legacy_window(void){
    /* Captured from 0.16.0 before and after knocking at the opening bench.
     * Replaying an old knock preserves its consequence. A new one, entered
     * a turn earlier at the same spot, follows the new rules immediately. */
    static const uint8_t before[]={
        0x57,0x48,0x39,0x04,0x01,0x00,0x00,0x00,0xde,0x43,0x23,0x98,
        0x04,0x02,0x03,0x5c,0xea,0x5e
    };
    memcpy(savebuf(),before,sizeof before);CHECK(decode(sizeof before)==1);
    go(KNOCK);CHECK(!(R(2)&SAW));replay();
    CHECK(savebuf()[3]==15&&savebuf()[6]==1&&savebuf()[7]==0);
    CHECK(recall(1)&&digest()==0x982343deu);CHECK(recall(2)&&!(R(2)&SAW));
    static const uint8_t v4[]={
        0x57,0x48,0x39,0x04,0x02,0x00,0x00,0x00,0x7a,0x4d,0x3f,0x05,
        0x04,0x02,0x08,0x02,0xb7,0x88,0xda,0x7a
    };
    memcpy(savebuf(),v4,sizeof v4);CHECK(decode(sizeof v4)==1);
    CHECK(R(2)==SAW&&R(10)==16&&digest()==0x053f4d7au);
    CHECK(encode()==sizeof v4&&!memcmp(savebuf(),v4,sizeof v4));
    go(REST);blocked(USE);
    walk(1);go(VALVE+3);walk(0);go(USE);walk(10);go(DRAIN+2);
    walk(9);go(USE);walk(3);go(KNOCK+2);walk(15);go(USE);
    walk(13);go(USE);walk(5);go(USE);walk(6);go(USE);
    walk(7);go(INSPECT);go(RETURN);walk(0);go(GIVE);
    go(WAIT);CHECK((R(2)&(SECOND|CLOSED|HOME))==(SECOND|CLOSED));blocked(8);go(WAIT);
    /* A later half-hour pollination is the first change requiring v15. */
    CHECK(R(2)&HOME);go(HOURS);walk(140);go(722);go(723);
    go(717);go(715);go(724);go(734);
    for(int j=0;j<40&&!allowed(725);j++)go(714);
    while(R(3)%30!=29)go(721);
    CHECK(readout(134,140)==11);go(725);CHECK(readout(134,140)==12);replay();
    CHECK(savebuf()[3]==15&&savebuf()[6]==2&&savebuf()[7]==0);
    CHECK(recall(1)&&!(R(2)&SAW));CHECK(recall(2)&&R(2)==SAW&&digest()==0x053f4d7au);blocked(WAIT);
    CHECK(recall(R(5))&&(R(2)&SAW)&&readout(134,140)==12);
    walk(0);go(HOUSE);replay();CHECK(R(340)&&savebuf()[6]==2);
}
static void shelter(void){
    static const struct { int bit,need,room,cmd; } steps[]={
        {FLOOD,0,1,VALVE+3},{TAG,FLOOD,0,USE},{CLEARED,TAG,10,DRAIN+2},
        {FUSE,0,9,USE},{LIFT,CLEARED|FUSE,15,USE},{SIGNAL,0,3,KNOCK+2},
        {LENS,LIFT,13,USE},{RECORD,LIFT,5,USE},{EYE,LENS|RECORD|SIGNAL,6,USE},
        {MIRROR,EYE,7,INSPECT},{RETURNING,MIRROR,7,RETURN}
    };
    const int n=(int)(sizeof steps/sizeof steps[0]);
    int states=0,pairs=0;
    for(int m=0;m<1<<n;m++){
        int ok=1;
        for(int j=0;j<n;j++)if((m&steps[j].bit)&&(steps[j].need&m)!=steps[j].need)ok=0;
        if(!ok)continue;
        CHECK(new_game());states++;
        for(int j=0;j<n;j++)if(m&steps[j].bit){walk(steps[j].room);go(steps[j].cmd);}
        CHECK((R(2)&((1<<n)-1))==m);
        for(int j=1;j<=16;j++){
            int r=j%16;
            if((r==7||r==14)&&!(m&EYE))continue;
            if((r==5||r==6||r==11||r==12||r==13)&&!(m&LIFT))continue;
            walk(r);pairs++;
            CHECK(!allowed(RAIN)&&!allowed(CHAIR)&&!allowed(16)&&!allowed(WALK_TO(512)));
            CHECK(!allowed(HOURS)&&!allowed(INVITE)&&!allowed(ROUNDS)&&!allowed(HOUSE));
            if(!r&&(m&RETURNING)){
                blocked(AWAY_BASE+AWAY_MAX);blocked(8);blocked(SECTION);
                CHECK(allowed(GIVE)&&allowed(WATCH));break;
            }
            CHECK(!allowed(GIVE)&&!allowed(WATCH));
            int usable=r==12;
            for(int j=0;j<n;j++){
                int expected=r==steps[j].room&&((m&steps[j].need)==steps[j].need)&&
                    (!(m&steps[j].bit)||steps[j].bit==SIGNAL||(steps[j].bit==MIRROR&&!(m&RETURNING)));
                if(steps[j].cmd==USE)usable|=expected;
                else if(steps[j].bit!=SIGNAL)CHECK(!!allowed(steps[j].cmd)==expected);
            }
            CHECK(!!allowed(USE)==usable);
            if(r==15)CHECK(!!allowed(11)==!!(m&LIFT));
            if(r==6)CHECK(!!allowed(14)==!!(m&EYE));
        }
    }
    CHECK(states==27&&pairs==304);
    printf("Shelter frontier: %d reachable prerequisite sets and %d walkable room checks.\n",states,pairs);
    /* Answering the bell elsewhere cannot substitute for knocking at the door. */
    CHECK(new_game());go(AWAY_BASE+480);go(KNOCK+2);
    CHECK(R(15)&&!(R(2)&SIGNAL));walk(3);go(KNOCK+2);CHECK(R(2)&SIGNAL);
}
static void letters(void){
    enum { PICK_STREET=675,DIAL_STREET=676 };
    load("extras/panel-bank/After-the-shutter.whs");
    for(int a=0;a<3;a++){
        int u=readout(112,a),v=readout(42,a);
        walk(a==1?v:u);go(a==1?TAKE_TICKET:PICK_STREET);
        CHECK(R(50)==a+1);
        walk(a==1?u:v);blocked(a==1?PICK_STREET:TAKE_TICKET);
        go(MARK);go(MARK);CHECK(R(50)==a+1);
        walk(16);if(a<2)blocked(DIAL_STREET);
    }
    CHECK(R(43)==123&&R(41)==1);go(DIAL_STREET);
    walk(512);CHECK(R(44)==1);go(SEND);CHECK(R(44)==0&&R(50)==3);
    go(SEND);go(SEND+2);walk(16);replay();CHECK(R(44)==2);
    go(DIAL_STREET+1);CHECK(R(40)==1&&R(45));blocked(DIAL_STREET);
    walk(512);blocked(SEND);go(MAIL_HOME);blocked(FIT_LOCK);blocked(LAST_LETTER);
}
static void threshold(void){
    load("extras/panel-bank/Six-Minutes.whs");go(CHALK_LINE);go(AWAY_BASE+5);
    walk(15);go(AWAY_BASE+360);CHECK(R(51)==2&&R(54)==5);walk(0);blocked(LAMP_SLIP);
    go(AWAY_BASE+1);go(LAMP_SLIP);int code=R(53);
    go(GROUP_ONE+code/100-1);go(GROUP_ONE+code/100-1);
    CHECK(!R(52));blocked(SPOON);blocked(SAUCER);replay();
    go(GROUP_ONE+code/100-1);go(GROUP_ONE+code/10%10-1);go(GROUP_ONE+code%10-1);
    go(SPOON);blocked(SPOON);go(STITCH);go(TURN_LIGHT);go(EAR);
    go(SOFT_KNOCK);go(PASS_SPOON);blocked(PASS_SPOON);go(TWO_CUPS);
    go(SAUCER);go(PAPER_EDGE);go(LOW_DOOR);go(CROSS_BRIDGE);
    go(WING+3);go(POCKET_ITEM);go(HUB);go(WING);
    blocked(TRY_ITEM+3);go(POCKET_ITEM);go(TRY_ITEM);
    CHECK(R(59)==9&&!R(60));blocked(RUN_MACHINE);
    walk(15);blocked(TRY_ITEM+3);go(AWAY_BASE+240);walk(0);replay();
    CHECK(R(59)==9&&!R(60)&&R(58)==1);go(TRY_ITEM+3);
    CHECK(R(60)==1);blocked(POCKET_ITEM);go(RUN_MACHINE);go(HUB);
    go(WING+1);go(POCKET_ITEM);blocked(TRY_ITEM+3);
    CHECK(R(59)==11&&R(60)==1&&R(64)==1);
    blocked(CHIME);blocked(NIGHT_FERRY);
}
static void sailing(void){
    /* Enter the privacy fork with the actual route, before its last wait. */
    load("extras/panel-bank/Pilot.whs");int turns=R(5);
    static int route[TURN_CAP];
    for(int j=1;j<=turns;j++)route[j-1]=readout(20,j);
    CHECK(route[turns-3]==PRIVACY&&route[turns-1]==FINISH_FERRY);
    CHECK(new_game());for(int j=0;j<turns-2;j++)go(route[j]);
    int pier=R(78);CHECK(R(67)==10&&!R(75));go(AWAY_BASE+9);blocked(FINISH_FERRY);
    walk(15);go(AWAY_BASE+120);CHECK(R(75)==9);blocked(INVITE);
    walk(pier);blocked(FINISH_FERRY);go(AWAY_BASE+1);go(FINISH_FERRY);replay();
    CHECK(R(67)==12&&allowed(INVITE));walk(15);blocked(INVITE);walk(0);CHECK(allowed(INVITE));
    load("extras/panel-bank/Supper.whs");CHECK(R(67)==11&&allowed(INVITE));
    walk(8);blocked(INVITE);walk(R(78));blocked(INVITE);walk(512);blocked(INVITE);
    walk(0);go(SAIL_AGAIN);CHECK(allowed(INVITE));go(INVITE);blocked(INVITE);
    go(PLANK);go(LOOK_GLASS);go(SET_TABLE);go(PICK);
    int place=0;while(place<4&&readout(84,place))place++;
    CHECK(place<4);go(SEAT+(place+1)%4);CHECK(R(82)==1&&!R(83));
    walk(15);go(AWAY_BASE+20);blocked(SEAT+place);walk(0);replay();
    CHECK(R(82)==1&&!R(83));go(SEAT+place);CHECK(R(83)==1&&R(81)==5);
    go(SET_TABLE);CHECK(!R(82));blocked(PICK);blocked(SIT);
}
int main(void){
    shelter();letters();threshold();aperture();legacy_window();sailing();
    puts("Gates passed. Privacy window, v4/v15 history, ticket aliases, away clocks, installed parts, invitations and table custody.");
    return 0;
}
