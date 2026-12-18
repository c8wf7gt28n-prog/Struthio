/* The Second Cup. The API replays the previous chapter, without injecting
 * a state. The two routes meet at the same eye but retain different waits. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>
#define CHECK(test) do {if(!(test)){fprintf(stderr,"Visit failed on line %d, room %d, phase %d, turn %d: %s\n",__LINE__,R(0),R(150),R(4),#test);exit(1);}}while(0)
static int R(int key){return readout(key,0);}
static void go(int c){
    if(!allowed(c))fprintf(stderr,"Visit command %d rejected\n",c);
    CHECK(allowed(c)&&play(c)==1);
}
static void start(void){
    FILE *file=fopen("extras/panel-bank/Two-Keys.whs","rb");CHECK(file);
    int n=(int)fread(savebuf(),1,SAVE_CAP,file);CHECK(!fclose(file));
    CHECK(decode(n)&&R(0)==0&&(R(2)&HOME)&&!allowed(740)&&R(151)==-1);
    go(712);CHECK(R(150)==0&&R(151)==313&&R(159)==45);
}
static void replay(void){
    int n=encode(),end=R(5);uint32_t h=digest();
    CHECK(n==16+2*end&&!readout(152,-1)&&!readout(153,-1));
    CHECK(decode(n)&&end==R(4)&&digest()==h);
}
static void ask(void){
    go(740);CHECK(R(150)==1&&R(152)&&R(153)==2);
    go(741);CHECK(R(150)==2&&R(152)&&R(164));
    go(742);CHECK(R(150)==3&&!R(152)&&readout(152,8));
    go(743);CHECK(R(150)==4&&!R(154)&&(R(155)&7)==7);
}
int main(void){
    CHECK(new_game());
    for(int i=740;i<=759;i++)CHECK(!allowed(i));
    start();int begin=R(4);
    ask();go(744);
    CHECK(R(154)&&R(151)==318&&!allowed(662)&&!allowed(8)&&!allowed(740));
    int quiet=R(159);CHECK(quiet>0&&quiet<60&&allowed(534));
    replay();go(746);CHECK(R(167)==quiet&&R(161)==1&&!R(154)&&R(150)==6);
    go(748);CHECK(R(150)==7&&R(153)==3&&R(157)==2&&R(158)==1&&R(155)==95);
    replay();
    for(int j=0;j<=7;j++){
        CHECK(recall(begin+j)&&R(151)==313+j&&R(150)==j);
        CHECK(R(154)==(j==5));
        if(j<7)CHECK(!allowed(740)&&!allowed(746));
    }
    for(int turn=1;turn<8;turn++){
        go(751);ask();go(744);go(746);go(748);
        CHECK(R(158)==1+turn&&R(155)==223&&R(165)==1+turn);
    }
    CHECK(R(166)==255&&R(156)==8&&R(169)<8*quiet);
    go(751);ask();go(745);CHECK(R(159)>quiet&&!allowed(745));
    go(WAIT);CHECK(R(150)==6&&R(162)==1&&R(163)&&!R(154));
    go(747);CHECK(R(158)==1&&R(157)==1&&R(155)==255);replay();
    start();ask();go(744);go(745);CHECK(R(154)&&R(162)==1&&R(167)==1);
    go(746);CHECK(R(167)>quiet&&R(169)==R(167));go(750);CHECK(R(157)==4);
    go(751);ask();go(744);go(AWAY_BASE+5);CHECK(R(154)&&R(167)==5);
    int left=R(159);go(AWAY_BASE+left);CHECK(!R(154)&&R(150)==6&&R(167)==5+left);
    go(750);CHECK(R(158)==2);
    start();go(AWAY_BASE+31);CHECK(readout(152,3)&&!R(152));
    go(AWAY_BASE+7);CHECK(readout(152,8));go(AWAY_BASE+7);
    CHECK(R(152)&&R(150)==1&&R(156)==1);go(AWAY_BASE+12);
    CHECK(R(150)==2);go(AWAY_BASE+36);CHECK(R(150)==3&&R(165)==1);
    int stamp=R(168);go(AWAY_BASE+1440);CHECK(R(150)==3&&R(156)==2&&R(168)==stamp);
    start();go(8);go(AWAY_BASE+70);
    CHECK(R(150)==3&&R(151)==-1&&!R(164)&&!allowed(743));
    go(0);CHECK(allowed(740)&&allowed(743));ask();go(AWAY_BASE+1440);
    CHECK(!R(154)&&R(161)==1&&(R(155)&64));replay();
    start();go(AWAY_BASE+AWAY_MAX);
    CHECK(R(156)==31&&R(166)==255&&!R(154));
    replay();
    /* One pip from each half. Reach the planting bed by walking, then
     * share the actual harvested fruit at the door, before letting Eight in. */
    start();go(2);go(4);go(140);go(722);go(723);go(717);go(715);go(724);go(734);
    for(int n=0;n<16&&!allowed(726);n++){
        if(allowed(725))go(725);
        else go(715);
    }
    go(726);CHECK(R(142)==1);go(4);go(2);go(0);
    if(R(150)==2)go(742);
    if(R(150)==3)go(AWAY_BASE+R(159));
    if(R(150)==0)go(740);
    CHECK(R(150)==1&&allowed(727));
    go(727);CHECK(R(150)==2&&!R(142)&&R(164)&&(R(140)&256));
    go(742);CHECK(R(160)==4);go(743);
    replay();
    puts("Second Cup passed. Eight traces, private gap, intrusions, learned knock, 31 days, home-grown pear and replay.");
    return 0;
}
