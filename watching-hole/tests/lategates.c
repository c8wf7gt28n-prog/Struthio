/* Two edge cases in the orchard tested through actual commands and portable
 * saves. Each pre-upgrade regression extends a real prefix with the last
 * command and final state hash observed in the original 0.16 player. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define R(k) readout((k),0)
#define HERE(k) readout((k),R(0))
#define CHECK(test) do { if(!(test)){fprintf(stderr,"Late gate %d (turn %d, room %d, minute %d) failed: %s\n",__LINE__,R(4),R(0),R(3),#test);exit(1);} } while(0)
static uint8_t source[SAVE_CAP];
static void go(int cmd){
    if(!allowed(cmd))fprintf(stderr,"Rejected %d\n",cmd);
    CHECK(allowed(cmd)&&play(cmd)==1);
}
static void denied(int cmd){
    uint32_t hash=digest();int turn=R(4),last=R(5);
    CHECK(!allowed(cmd)&&!play(cmd)&&digest()==hash&&R(4)==turn&&R(5)==last);
}
static void replay(void){
    int size=encode(),turn=R(4);uint32_t hash=digest();
    CHECK(size==16+2*turn);
    memcpy(source,savebuf(),size);
    CHECK(decode(size)==1&&digest()==hash&&R(4)==turn);
    CHECK(encode()==size&&!memcmp(source,savebuf(),size));
}
static void put32(uint8_t *p,uint32_t x){
    for(int j=0;j<4;j++)p[j]=(uint8_t)(x>>(8*j));
}
static void legacy(int cmd,uint32_t expected){
    int n=encode()+2;
    uint8_t *p=savebuf();p[3]=10;
    put32(p+4,R(4)+1);put32(p+8,expected);
    p[n-6]=(uint8_t)cmd;p[n-5]=(uint8_t)(cmd>>8);
    uint32_t crc=UINT32_MAX;
    for(int i=0;i<n-4;i++){
        crc^=p[i];
        for(int j=0;j<8;j++)crc=(crc>>1)^(0xedb88320u&(0u-(crc&1)));
    }
    put32(p+n-4,~crc);
    CHECK(decode(n)==1&&digest()==expected);
    replay();
}
static void load_home(void){
    FILE *f=fopen("extras/panel-bank/Two-Keys.whs","rb");CHECK(f);
    int n=(int)fread(savebuf(),1,SAVE_CAP,f);CHECK(!fclose(f)&&decode(n)==1);
    denied(722);denied(727);denied(752);denied(761);denied(WATERSHED);denied(ROUNDS);
}
static void start(void){
    load_home();go(712);denied(723);denied(726);denied(727);denied(761);denied(ROUNDS);
    go(2);go(4);go(140);denied(723);go(722);denied(722);go(723);denied(723);
    denied(724);denied(725);go(717);denied(717);denied(724);
    go(715);go(724);denied(724);go(734);
}
static void boundary(void){
    start();
    for(int i=0;i<7;i++)go(714);
    while(R(3)%30!=29)go(721);
    CHECK(R(3)==4379&&HERE(134)==11&&allowed(725));
}
static void harvest(void){
    for(int i=0;i<24&&!allowed(726);i++)go(allowed(725)?725:715);
    go(726);denied(726);denied(727);CHECK(HERE(137));
}
static void fruit(void){
    start();harvest();go(728);denied(728);harvest();
    CHECK(R(149)==2&&R(142)==2);
    go(4);go(2);go(0);
    if(R(150)==2)go(742);
    if(R(150)==3)go(AWAY_BASE+R(159));
    if(!R(150))go(740);
    CHECK(R(150)==1&&R(152));go(727);
    CHECK(R(150)==2&&R(142)==1&&R(149)==2);
}
static void phase_change(void){
    boundary();go(721);int expected=HERE(134);CHECK(expected==12);
    boundary();int before=R(4);go(725);
    CHECK(HERE(134)==expected&&HERE(136));denied(725);
    replay();CHECK(savebuf()[3]==15);
    CHECK(recall(before)&&HERE(134)==11);denied(725);
    CHECK(recall(R(5))&&HERE(134)==expected);
    boundary();legacy(725,0xb5f7ef91u);CHECK(HERE(134)==11&&HERE(136));
}
static void one_per_visit(void){
    fruit();denied(727);replay();denied(727);
    go(742);CHECK(R(160)==4);denied(727);
    go(AWAY_BASE+R(159));go(740);CHECK(R(150)==1);go(741);
    go(727);CHECK(!R(142)&&R(149)==2);denied(727);go(742);CHECK(R(160)==4);
    replay();
}
static void old_then_new(void){
    fruit();legacy(727,0x11e32fc2u);CHECK(!R(142)&&R(149)==2);
    int old=R(4);uint32_t past=digest();
    go(2);go(4);go(140);go(728);
    CHECK(R(3)==7919&&HERE(134)==10);go(725);
    CHECK(HERE(134)==11&&HERE(136));replay();CHECK(savebuf()[3]==15);
    CHECK(recall(old)&&digest()==past);denied(727);
    CHECK(recall(R(5))&&HERE(134)==11);
}
/* Reconstruct both inventories from the action log of a simultaneous
 * orchard, correspondence and visit run. Verify every historical frame. */
static void month(void){
    load_home();go(712);go(752);go(761);denied(766);denied(767);denied(786);
    go(AWAY_BASE+AWAY_MAX);int count=R(181);
    CHECK(count==744);
    int trees=0,picked=0,given=0,sent=0,delivered=0,last_visit=-1;
    uint32_t final=digest();
    for(int j=0;j<count;j++){
        CHECK(memory_begin(j));
        int job=episode(j,4),result=episode(j,17);
        if(job==5&&result==5)++trees;
        if(job==5&&result==3)++picked;
        if(job==4&&result==1){
            CHECK(R(152)&&!R(0)&&R(156)>last_visit&&picked>given);
            ++given;last_visit=R(156);
        }
        sent+=job==10;delivered+=!!(episode(j,78)&16);
        CHECK(R(143)==trees&&R(149)==picked&&R(194)==given&&R(142)==picked-given);
        CHECK(R(207)==sent&&R(206)==delivered&&sent-delivered==(R(203)==2));
        CHECK(!allowed(727)&&!allowed(725)&&!allowed(761));
        memory_end();
    }
    CHECK(digest()==final&&trees>0&&given>0&&delivered>=16);
    CHECK(R(205)==65535&&allowed(786));denied(766);denied(767);
    replay();
    printf("744 hours with the mouse. %d trees, %d harvested, %d shared, %d in reserve, %d replies delivered.\n",
        trees,picked,given,picked-given,delivered);
}
int main(void){
    CHECK(new_game());phase_change();one_per_visit();old_then_new();month();
    puts("Late gates passed. One pear per visit, pollination on a growth tick, two legacy v10 endings and a mixed v10/v15 journal.");
    return 0;
}
