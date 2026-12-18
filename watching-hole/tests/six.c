/* Six Minutes. Solve from the visible slip, then replay both choices.
 * This test uses the same commands and portable saves as the browser. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define CHECK(x) do { if (!(x)) { \
    fprintf(stderr, "Six Minutes check %d, room %d, turn %d, stage %d: %s\n", \
            __LINE__, readout(0,0), readout(4,0), readout(51,0), #x); exit(1); \
} } while (0)

enum { ROOM, CAMERA, FLAGS_NOW, MINUTE, CURSOR, TOTAL, BELL_STAGE=13, AWAY_TIME,
       STAGE=51, BEATS, PATTERN, ELAPSED, RESPONSE, BENCH };
static int get(int k) { return readout(k,0); }
static uint8_t tape[SAVE_CAP];

static void reject(int cmd)
{
    uint32_t hash = digest();
    int turn = get(CURSOR), end = get(TOTAL);
    CHECK(!allowed(cmd) && play(cmd)==0);
    CHECK(hash==digest() && turn==get(CURSOR) && end==get(TOTAL));
}

static void step(int cmd, int stage)
{
    int turn=get(TOTAL)+1, minute=get(MINUTE), away=get(AWAY_TIME);
    CHECK(allowed(cmd) && play(cmd)==1);
    CHECK(get(CURSOR)==turn && get(TOTAL)==turn && readout(20,turn)==cmd);
    CHECK(get(STAGE)==stage && get(MINUTE)>minute);
    if (cmd>AWAY_BASE && cmd<=AWAY_BASE+AWAY_MAX) {
        CHECK(get(MINUTE)-minute==cmd-AWAY_BASE);
        CHECK(get(AWAY_TIME)-away==cmd-AWAY_BASE);
    }
}

static void reload(int version)
{
    uint32_t hash=digest();
    int n=encode(), turn=get(TOTAL);
    CHECK(n==16+turn*2 && n<=SAVE_CAP && savebuf()[3]==version);
    memcpy(tape,savebuf(),(size_t)n);
    CHECK(new_game());
    memcpy(savebuf(),tape,(size_t)n);
    CHECK(decode(n)==1 && get(CURSOR)==turn && digest()==hash);
}

static void start(void)
{
    CHECK(new_game() && get(STAGE)==0);
    for (int cmd=CHAIR;cmd< SECTION;cmd++) reject(cmd);
    FILE *f=fopen("extras/panel-bank/After-the-shutter.whs","rb");
    CHECK(f);
    size_t n=fread(savebuf(),1,SAVE_CAP,f);
    CHECK(n>16 && feof(f) && !ferror(f) && !fclose(f));
    CHECK(decode((int)n)==1 && get(ROOM)==0 && (get(FLAGS_NOW)&HOME));
    CHECK(get(STAGE)==0 && get(RESPONSE)==0);
    reload(4);
    reject(CHALK_LINE);
    step(CHAIR,1);
    reject(CHAIR);
    step(CHALK_LINE,2);
    reject(LAMP_SLIP);
}

static void play_route(int silence)
{
    start();
    /* Leaving the room, waiting in front of her, and time away in a
     * different room must not consume the six private minutes. */
    step(AWAY_BASE+2,2);
    CHECK(get(ELAPSED)==2);
    reload(5);
    step(8,2);
    for (int cmd=CHAIR;cmd< SECTION;cmd++) reject(cmd);
    step(AWAY_BASE+7,2);
    step(0,2);
    step(WAIT,2);
    CHECK(get(ELAPSED)==2);
    step(AWAY_BASE+3,2);
    CHECK(get(ELAPSED)==5);
    int before=get(TOTAL);
    uint32_t pending=digest();
    step(AWAY_BASE+1,3);
    step(LAMP_SLIP,4);
    int n=get(PATTERN), group[]={n/100,n/10%10,n%10};
    for (int i=0;i<3;i++) CHECK(group[i]>=1 && group[i]<=3);
    CHECK(group[0]!=group[1] && group[0]!=group[2] && group[1]!=group[2]);
    reject(SPOON);
    step(GROUP_ONE+group[0]-1,4);
    step(GROUP_ONE+group[1]-1,4);
    CHECK(get(BEATS)==2);
    step(GROUP_ONE+group[0]-1,4);
    CHECK(get(BEATS)==0 && get(PATTERN)==n);
    step(GROUP_ONE+group[0]-1,4);
    step(8,4);
    reject(GROUP_ONE+group[1]-1);
    step(0,4);
    reload(5);
    CHECK(get(BEATS)==1 && get(PATTERN)==n);
    step(GROUP_ONE+group[1]-1,4);
    step(GROUP_ONE+group[2]-1,5);
    reject(GROUP_ONE+group[0]-1);
    step(SPOON,6);
    step(STITCH,7);
    step(TURN_LIGHT,8);
    step(EAR,9);
    reject(PASS_SPOON);
    step(AWAY_BASE+5,9);
    CHECK(get(ELAPSED)==5 && !get(RESPONSE) && get(CAMERA)==0);
    int choice=get(TOTAL);
    if (silence) step(AWAY_BASE+1,10);
    else step(SOFT_KNOCK,10);
    CHECK(get(RESPONSE)==silence+1);
    reject(SOFT_KNOCK);
    reject(TWO_CUPS);
    step(PASS_SPOON,11);
    step(TWO_CUPS,12);
    CHECK(allowed(SAUCER));
    for (int cmd=CHAIR;cmd< SECTION;cmd++) if(cmd!=SAUCER) reject(cmd);
    step(8,12);
    step(0,12);
    reload(5);
    CHECK(get(RESPONSE)==silence+1 && get(ROOM)==0);
    uint32_t final=digest();
    CHECK(recall(choice)==1 && get(STAGE)==9 && !get(RESPONSE) && get(ELAPSED)==5);
    reject(SOFT_KNOCK);
    reject(AWAY_BASE+1);
    CHECK(recall(before)==1 && digest()==pending && get(ELAPSED)==5);
    int len=encode();
    CHECK(savebuf()[3]==5 && decode(len)==1 && digest()==final);
}

int main(void)
{
    play_route(0);
    play_route(1);
    start();
    /* Even a whole month may only deliver the first slip. */
    step(AWAY_BASE+AWAY_MAX,3);
    CHECK(get(ROOM)==0 && get(BELL_STAGE)==5 && !get(RESPONSE));
    reload(5);
    step(VIEW+1,3);
    int seen=0;
    for (int hour=0;hour<24;hour+=6) {
        int image=get(BENCH);
        CHECK(image>=105 && image<=108 && *bench_note());
        seen |= 1<<(image-105);
        step(AWAY_BASE+360,3);
    }
    CHECK(seen==15 && get(ROOM)==0);
    puts("Six Minutes passed. Both choices, split absences, interruptions, wrong rhythm, "
         "recall, old saves, v5 export, a month away and four bench scenes.");
    return 0;
}
