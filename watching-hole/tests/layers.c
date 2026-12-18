#include "game.h"
#include "window_captions.h"
#include <stdlib.h>
#include <stdio.h>
#include <string.h>
#define R(k,r) readout(k,r)
#define CHECK(x) do{if(!(x)){fprintf(stderr,"Layer test failed at %d, turn %d: %s\n",__LINE__,R(4,0),#x);exit(1);}}while(0)
static void go(int c){if(!allowed(c))fprintf(stderr,"Rejected %d in %d proof %d camera %d stool %d chalk %d shade %d\n",c,R(0,0),R(105,0),R(99,0),R(93,0),R(94,0),R(96,0));CHECK(allowed(c));CHECK(play(c)==1);}
static void start(void){
    FILE *f=fopen("extras/panel-bank/Two-Keys.whs","rb");CHECK(f);
    int n=(int)fread(savebuf(),1,SAVE_CAP,f);CHECK(!fclose(f));
    CHECK(decode(n)&&R(0,0)==0);
}
static uint32_t hashes[TURN_CAP+1];
/* Each window shows the plate readout 108 names, and Kas speaks that plate's line. */
static void windows(int room,int base){
    CHECK(R(0,0)==room&&R(108,room)==base);
    for(int i=0;i<4;i++){
        go(696+i);
        const char *want=window_caption(base+i);
        if(!want||strcmp(line(),want))fprintf(stderr,"Plate %d said: %s\n",base+i,line());
        CHECK(want&&!strcmp(line(),want));
    }
}
int main(void){
    CHECK(new_game());CHECK(!allowed(700)&&!allowed(711)&&!allowed(998));
    CHECK(R(108,-1)==-1&&R(94,512)==-1&&R(91,4)==2);
    go(662);go(670);go(667);go(668);go(666);CHECK(R(105,0)==2);
    go(669);CHECK(R(97,0)&&R(90,0));go(708);go(1054);CHECK(R(107,0)&&!R(111,0));go(1054);
    if(R(0,0)==8)go(0); /* Kas can stop at Brass Landing to work on her bell. */
    CHECK(!R(107,0)&&R(111,0)&&R(94,0)&&R(93,0)==1);
    go(671);CHECK(R(93,0)==0&&!R(94,0)&&R(96,0)==0&&R(97,0));
    go(671);CHECK(R(93,0)==1&&R(94,0)&&R(96,0)==1);
    CHECK(R(110,0)==11);
    go(672);go(674);go(673);
    for(int i=0;i<512;i++){
        int peer=!i||(i>=16&&i<47);
        CHECK(R(101,i)==peer&&R(102,i)==!peer&&R(103,i)==peer);
    }
    go(8);CHECK(R(98,8)&&R(25,R(4,0))==0&&R(21,R(4,0))==8);
    CHECK(R(26,R(4,0))>=2);
    start();
    go(673);CHECK(R(109,0)==30);go(707);CHECK(R(0,0)==30&&R(109,30)==0);
    go(707);go(673);CHECK(!allowed(707)&&R(110,0)==4);
    go(2);go(4);go(696);CHECK(!allowed(701)&&!allowed(700));
    go(699);go(700);CHECK(!allowed(701));go(670);int t=R(4,0);
    go(701);CHECK(R(108,4)==293&&R(91,4)==0&&R(91,2)==1&&R(91,10)==1);
    CHECK(!allowed(702));go(667);go(668);go(702);CHECK(!allowed(703));
    go(666);CHECK(!R(90,4));go(669);go(703);go(705);go(707);CHECK(R(0,0)==6);
    go(707);go(704);CHECK(R(104,0)==6&&R(108,4)==289&&!allowed(707));
    go(705);CHECK(allowed(707));go(704);go(671);
    CHECK(R(104,0)==6&&R(91,4)==2&&R(97,4));
    int end=R(5,0),n=encode();uint32_t h=digest();
    CHECK(savebuf()[3]==9&&recall(t)&&R(104,0)==1&&R(91,4)==2);
    CHECK(!allowed(701)&&!play(701)&&recall(t+1)&&R(104,0)==2);
    CHECK(recall(end)&&digest()==h&&decode(n)&&digest()==h);
    savebuf()[n-1]^=1;CHECK(!decode(n)&&digest()==h);
    /* Warm Wall: a dry evening reads, a flooded one hauls the wool. */
    CHECK(new_game());windows(0,301);
    go(8);go(1);go(526);go(8);go(0);windows(0,305);
    /* The bath before and after the drain. */
    start();go(2);go(4);windows(4,289);go(700);go(670);go(701);windows(4,293);
    CHECK(new_game());
    hashes[0]=digest();
    for(int i=1;i<=1300;i++){go(662+i%4);hashes[i]=digest();}
    for(int i=1300;i>=0;i--)CHECK(recall(i)&&digest()==hashes[i]);
    for(int i=0;i<=1300;i++)CHECK(recall(i)&&digest()==hashes[i]);
    for(int i=1301;i<=TURN_CAP;i++)go(662+i%4);
    CHECK(!allowed(662)&&encode()==SAVE_CAP&&decode(SAVE_CAP));
    puts("Layers passed. Circuit, prints, lamp, footprints, wet and dry routes, old tape, v9 replay and 20,000 turns.");
    return 0;
}
