/* Test the ordinary command tape. Even a century of rain is played, not injected. */
#include "game.h"
#include <stdlib.h>
#include <stdio.h>
#define CHECK(q) do {if(!(q)){fprintf(stderr,"Hours line %d at turn %d in %d failed: %s\n",__LINE__,R(4),R(0),#q);exit(1);}}while(0)
static int R(int k){return readout(k,0);}
static int at(int k){return readout(k,R(0));}
static void go(int c){
    if(!allowed(c))fprintf(stderr,"Rejected %d\n",c);
    CHECK(allowed(c)&&play(c)==1);
}
static void start(void){
    FILE *f=fopen("extras/panel-bank/Two-Keys.whs","rb");CHECK(f);
    int n=(int)fread(savebuf(),1,SAVE_CAP,f);CHECK(!fclose(f)&&decode(n)==1);
    CHECK(!R(120)&&!allowed(721));go(712);CHECK(R(120)&&!allowed(712));
}
static void back(void){
    int n=encode(),end=R(5);uint32_t h=digest();
    CHECK(n==16+end*2&&savebuf()[3]==10);
    savebuf()[n-1]^=1;CHECK(decode(n)==0&&digest()==h);
    savebuf()[n-1]^=1;CHECK(decode(n)==1&&R(4)==end&&digest()==h);
}
int main(void){
    CHECK(new_game()&&!allowed(712));
    start();
    int seen=0,rain[288];
    for(int t=0;t<288;t++){
        int i=R(130);
        seen|=1<<i;
        rain[t]=i;if(t>=23)CHECK(readout(130,15)==rain[t-23]);
        go(713);
    }
    CHECK(seen==15&&R(132)==4320);
    start();go(2664);
    int trace=R(160),mask=R(166);
    start();go(2557);go(1131);CHECK(R(160)==trace&&R(166)==mask);
    start();go(730);go(2);go(4);go(140);
    int minute=R(3),t=R(4);
    go(1144);CHECK(R(0)==140&&R(144)==-1&&R(145)==0&&R(147)==1&&R(128)&&R(139));
    CHECK(R(3)==minute+120&&R(127)>0);
    const int itinerary[]={4,2,0,2,4,140},elapsed[]={7,14,21,58,65,72};
    for(int i=0;i<6;i++){
        CHECK(away_event(t+1,i,0)==6&&away_event(t+1,i,2)==itinerary[i]);
        CHECK(away_event(t+1,i,1)==minute+elapsed[i]);
    }
    CHECK(recall(t)&&R(144)==0&&!R(128)&&!R(139));CHECK(recall(t+1)&&R(147)==1);back();
    start();go(730);go(1054);CHECK(R(146)==30&&!R(147));
    go(1054);CHECK(R(147)==1&&!R(146));go(732);go(1114);CHECK(R(147)==2&&R(145)>0&&R(0)==0);back();
    start();go(2);go(4);go(140);go(729);go(722);go(723);go(717);
    CHECK(at(129)==1&&at(127)==1&&!allowed(724));
    go(715);CHECK(at(127)==3&&at(134)==0);
    go(724);go(734);int stages=0;
    for(int i=0;i<256&&!allowed(726);i++){
        stages|=1<<at(129);
        if(allowed(725))go(725);else go(713);
    }
    CHECK(stages==30&&at(136)&&at(134)==36&&allowed(726));go(721);
    CHECK(at(139)&32);go(726);CHECK(R(142)==1&&at(137)&&R(141)==328);
    go(728);CHECK(at(129)==3&&!at(137));go(4);CHECK(!allowed(723));
    go(2);CHECK(allowed(723));go(723);CHECK(R(143)==2&&at(129)==1&&readout(129,140)==3);
    go(717);go(715);go(724);go(734);go(AWAY_BASE+AWAY_MAX);
    CHECK(at(133)&&readout(133,140));back();
    start();go(717);
    for(int m=41943040;m>0;m-=AWAY_MAX)go(AWAY_BASE+(m>AWAY_MAX?AWAY_MAX:m));
    CHECK(R(127)==3);go(2);go(717);CHECK(at(127)==1);
    go(715);CHECK(R(127)==3&&at(127)==3);back();
    puts("Hours passed. Rain, split visits, timed return trip, rounds, crops, century clock and v10 replay.");
    return 0;
}
