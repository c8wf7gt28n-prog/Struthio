/* Begin with the two released v6 key endings and play the ferry in both
 * directions. This test links the simulation alone, without art or a host. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { ROOM, CAMERA, FLAGS_NOW, MINUTE, CURSOR, TOTAL, EVENTS,
       ADDRESS = 57, STAGE = 67, STOP, VISITED, TIDE, HEARD, CABIN_BITS,
       CROSSED, PICTURE, ALONE, CHANGE, CHANNEL, MOORING };
static int get(int key) { return readout(key,0); }
static int attempts, crossings, waits;
static uint8_t tape[SAVE_CAP];
#define CHECK(x) do { if (!(x)) { \
    fprintf(stderr,"Ferry check %d route %d turn %d stage %d room %d pier %d: %s\n", \
            __LINE__, attempts+1, get(CURSOR), get(STAGE), get(ROOM), get(STOP), #x); \
    exit(1); \
} } while (0)

static void step(int cmd)
{
    int t=get(TOTAL), now=get(MINUTE);
    if (!allowed(cmd)) fprintf(stderr,"Unexpected rejection of %d\n",cmd);
    CHECK(allowed(cmd) && play(cmd)==1);
    CHECK(get(CURSOR)==t+1 && get(TOTAL)==t+1 && readout(20,t+1)==cmd);
    CHECK(get(MINUTE)>now && readout(22,t+1)==get(MINUTE));
}

static void reject(int cmd)
{
    int t=get(TOTAL), pos=get(CURSOR);
    uint32_t hash=digest();
    CHECK(!allowed(cmd) && play(cmd)==0);
    CHECK(t==get(TOTAL) && pos==get(CURSOR) && hash==digest());
}

static int snapshot(int version)
{
    int n=encode();
    CHECK(n==16+2*get(TOTAL) && n<=SAVE_CAP && savebuf()[3]==version);
    memcpy(tape,savebuf(),(size_t)n);
    return n;
}

static void restart(int n, uint32_t expected)
{
    CHECK(new_game());
    memcpy(savebuf(),tape,(size_t)n);
    CHECK(decode(n)==1 && get(CURSOR)==get(TOTAL) && digest()==expected);
}

static void reload(void)
{
    uint32_t hash=digest();
    int n=snapshot(7);
    restart(n,hash);
}

/* Even a valid checksum must not let a v6 file smuggle ferry actions
 * past replay. Failure must preserve the live save and the selected turn. */
static void downgrade(int n)
{
    uint8_t *p=savebuf();
    p[3]=6;
    uint32_t crc=UINT32_MAX;
    for (int i=0;i<n-4;i++) {
        crc^=p[i];
        for (int b=0;b<8;b++) crc=(crc>>1)^((crc&1)?UINT32_C(0xedb88320):0);
    }
    crc=~crc;
    for (int i=0;i<4;i++) p[n-4+i]=(uint8_t)(crc>>(8*i));
    CHECK(decode(n)==0);
}

static int dock(int pier) { return 16+31*(pier-1)+23; }

static void old_save(int both)
{
    CHECK(new_game());
    FILE *f=fopen(both?"extras/panel-bank/Two-Keys.whs":"extras/panel-bank/One-Key.whs","rb");
    CHECK(f);
    size_t n=fread(tape,1,SAVE_CAP,f);
    CHECK(n>=16 && tape[3]==6 && feof(f) && !ferror(f) && !fclose(f));
    memcpy(savebuf(),tape,n);
    CHECK(decode((int)n)==1 && get(ADDRESS)==12+both && !get(STAGE) && !get(ROOM));
    CHECK(encode()==(int)n && !memcmp(tape,savebuf(),n));
}

static void begin(int both)
{
    reject(PIER); reject(CAST_OFF); reject(SAIL);
    step(NIGHT_FERRY);
    CHECK(get(STAGE)==1 && get(PICTURE)==229+both && *ferry_note());
    reject(NIGHT_FERRY);
    step(FARE);
    CHECK(get(STAGE)==2);
    step(PIER);
    int start=both?16:1;
    CHECK(get(STAGE)==3 && get(STOP)==start && get(ROOM)==dock(start));
    CHECK(get(MOORING)==get(ROOM));
    reject(TURN_TIDE); reject(CAST_OFF);
    step(WHEEL);
    CHECK(get(STAGE)==4 && get(PICTURE)==233+both);
    step(CAST_OFF);
    CHECK(get(STAGE)==5 && get(VISITED)==(1<<(start-1)));
    CHECK(!get(HEARD) && !get(CABIN_BITS) && !get(CROSSED));
    CHECK(!get(ALONE));
    reject(REGISTER); reject(LISTEN_PIER);
    reload();
}

static void check_chart(void)
{
    int here=get(STOP), now=get(MINUTE);
    CHECK(here>=1 && here<=16 && get(ROOM)==dock(here));
    CHECK(get(TIDE)==((now/15)&1) && get(CHANGE)==15-now%15);
    for (int to=1;to<=16;to++) {
        int hops=abs((here-1)%4-(to-1)%4)+abs((here-1)/4-(to-1)/4);
        int edge=readout(CHANNEL,100*here+to);
        CHECK(hops==1 ? (edge==0 || edge==1) : edge==-1);
        CHECK(allowed(SAIL+to-1)==(edge==1));
    }
}

static void wait_tide(void)
{
    int now=get(MINUTE), delay=get(CHANGE), here=get(STOP), wet=get(TIDE);
    step(TURN_TIDE);
    CHECK(get(MINUTE)==now+delay && get(CHANGE)==15 && get(TIDE)!=wet);
    CHECK(get(STOP)==here);
    waits++;
}

static void cross(int to)
{
    int seen=get(VISITED), cmd=SAIL+to-1;
    check_chart();
    if (!allowed(cmd)) {
        reject(cmd);
        wait_tide();
        check_chart();
    }
    int now=get(MINUTE), wet=get(TIDE);
    step(cmd);
    CHECK(get(MINUTE)==now+15 && get(TIDE)!=wet);
    CHECK(get(STOP)==to && get(ROOM)==dock(to) && get(MOORING)==get(ROOM));
    CHECK(get(VISITED)==(seen|(1<<(to-1))) && !get(CAMERA));
    crossings++;
}

static void sail_to(int to)
{
    while ((get(STOP)-1)%4!=(to-1)%4)
        cross(get(STOP)+((get(STOP)-1)%4<(to-1)%4?1:-1));
    while (get(STOP)!=to) cross(get(STOP)+(get(STOP)<to?4:-4));
}

/* Leave via an existing two-way walkway. Walking and absence ashore
 * cannot move the boat or grant private minutes at a distance. */
static void ashore(void)
{
    int origin=get(ROOM), pier=get(STOP), seen=get(VISITED);
    int away=get(ALONE);
    const wh_world *w=current();
    for (int i=0;i<w->edge_count;i++) {
        const wh_edge *e=&w->edge[i];
        if (e->from!=origin || e->to>=512 || !allowed(e->to)) continue;
        step(e->to);
        CHECK(get(ROOM)!=origin && get(MOORING)==origin);
        reject(TURN_TIDE); reject(LISTEN_PIER); reject(FINISH_FERRY);
        for (int p=0;p<16;p++) CHECK(!allowed(SAIL+p));
        step(AWAY_BASE+17);
        CHECK(get(STOP)==pier && get(VISITED)==seen && get(ALONE)==away);
        step(origin);
        return;
    }
    CHECK(0);
}

static void witness(int index)
{
    static const int sites[]={4,11,15};
    int old=get(HEARD), before=get(CABIN_BITS);
    sail_to(sites[index]);
    reject(LISTEN_PIER);
    step(VIEW+1);
    step(LISTEN_PIER);
    CHECK(get(HEARD)==(old|(1<<index)));
    CHECK((get(CABIN_BITS)&~(4>>index))==before);
    if (!get(CAMERA)) step(VIEW+1);
    reject(LISTEN_PIER);
    step(VIEW);
}

static void solve(void)
{
    CHECK(get(HEARD)==7 && get(CABIN_BITS)>=0 && get(CABIN_BITS)<8);
    reject(REGISTER);
    sail_to(8);
    reject(CABIN); reject(BOARD_TEN);
    step(REGISTER);
    CHECK(get(STAGE)==6 && get(PICTURE)==-1);
    reject(REGISTER); reject(TURN_TIDE);
    int answer=get(CABIN_BITS), wrong=0;
    for (int n=0;n<8;n++) if (n!=answer) {
        step(CABIN+n);
        wrong|=1<<n;
        CHECK(get(CROSSED)==wrong && get(STAGE)==6 && get(CABIN_BITS)==answer);
        reject(CABIN+n);
    }
    reload();
    CHECK(get(CROSSED)==wrong);
    step(CABIN+answer);
    CHECK(get(STAGE)==7 && get(PICTURE)==235);
    reject(CABIN+answer); reject(PUNCH_FARE); reject(PRIVACY);
    step(BOARD_TEN);
    CHECK(get(STAGE)==8 && get(PICTURE)==236);
}

static void finish(int quiet)
{
    reject(FINISH_FERRY);
    step(quiet?PRIVACY:PUNCH_FARE);
    CHECK(get(STAGE)==9+quiet);
    reject(PRIVACY); reject(PUNCH_FARE);
    if (quiet) {
        reject(FINISH_FERRY);
        step(AWAY_BASE+4);
        CHECK(get(ALONE)==4);
        reload();
        ashore();
        step(WAIT); CHECK(get(ALONE)==4);
        step(AWAY_BASE+5); CHECK(get(ALONE)==9);
        reject(FINISH_FERRY);
        step(AWAY_BASE+(attempts==1?AWAY_MAX:1));
        CHECK(get(ALONE)==10 && get(STAGE)==10);
    }
    step(FINISH_FERRY);
    CHECK(get(STAGE)==11+quiet && get(ROOM)==(quiet?dock(8):0));
    CHECK(get(PICTURE)==239+quiet);
    reject(FINISH_FERRY);
    reload();
    step(SAIL_AGAIN);
    CHECK(get(STAGE)==13+quiet && get(ROOM)==get(MOORING) && get(STOP)==8);
    reject(SAIL_AGAIN); reject(REGISTER); reject(NIGHT_FERRY);
    /* From here every numbered pier must remain reachable without
     * changing the ending or consuming another clue. */
    static const int snake[]={4,3,2,1,5,6,7,8,12,11,10,9,13,14,15,16};
    for (int i=0;i<16;i++) {
        cross(snake[i]);
        step(VIEW+1); reject(LISTEN_PIER);
    }
    CHECK(get(VISITED)==65535 && get(HEARD)==7 && get(STAGE)==13+quiet);
}

static void voyage(int both, int quiet, int a, int b)
{
    old_save(both);
    begin(both);
    wait_tide();
    ashore();
    witness(a);
    int pause=get(TOTAL);
    uint32_t old=digest();
    reload();
    witness(b);
    sail_to(8); reject(REGISTER);
    witness(3-a-b);
    solve();
    finish(quiet);
    uint32_t end=digest();
    CHECK(recall(pause) && digest()==old && get(STAGE)==5 && get(HEARD)==(1<<a));
    reject(TURN_TIDE);
    int n=snapshot(7);
    if (!attempts) {
        downgrade(n);
        CHECK(get(CURSOR)==pause && digest()==old);
        CHECK(encode()==n && !memcmp(tape,savebuf(),(size_t)n));
    }
    restart(n,end);
    CHECK(get(STAGE)==13+quiet && get(ADDRESS)==12+both);
    attempts++;
}

/* Re-enter the story at the old chair decision by replaying the accepted
 * prefix of one original tape. Vary all four first bridges, the knock
 * and the key independently. Every cabin must be obtainable from play. */
static void cabin_history(void)
{
    static const int tool[]={3,2,0,1};
    static const int path[4][5]={{8,1},{15,11,5},{15,11,5,12,13},{8}};
    int answers=0;
    for (int first=0;first<4;first++) for (int knock=0;knock<2;knock++)
        for (int copy=0;copy<2;copy++) {
            old_save(0);
            int total=get(TOTAL);
            CHECK(new_game());
            for (int j=0;j<total;j++) {
                int cmd=tape[12+2*j]+256*tape[13+2*j];
                if (cmd==SOFT_KNOCK) break;
                step(cmd);
            }
            CHECK(get(51)==9);
            step(knock?SOFT_KNOCK:AWAY_BASE+6);
            step(PASS_SPOON); step(TWO_CUPS);
            step(SAUCER); step(PAPER_EDGE); step(LOW_DOOR); step(CROSS_BRIDGE);
            for (int j=0;j<4;j++) {
                step(WING+(first+j)%4); step(POCKET_ITEM); step(HUB);
            }
            for (int j=0;j<4;j++) {
                step(WING+j); step(TRY_ITEM+tool[j]); step(RUN_MACHINE); step(HUB);
            }
            for (int j=3;j>=0;j--) step(CHIME+(first+j)%4);
            step(WINDOW); step(copy?COPY_KEY:GIVE_KEY); step(GOODNIGHT);
            int i=0;
            while (i<5 && path[first][i]) step(path[first][i++]);
            step(FIND_NOTE);
            while (--i>0) step(path[first][i-1]);
            step(0); step(OPEN_NOTE);
            begin(copy);
            for (int j=0;j<3;j++) witness(j);
            CHECK(get(CABIN_BITS)==2*first+(knock!=copy));
            answers|=1<<get(CABIN_BITS);
            sail_to(8); step(REGISTER);
            step(CABIN+get(CABIN_BITS));
            CHECK(!get(CROSSED) && get(STAGE)==7);
        }
    CHECK(answers==255);
}

int main(void)
{
    CHECK(new_game());
    for (int i=NIGHT_FERRY;i< SECTION;i++) reject(i);
    for (int both=0;both<2;both++)
        for (int a=0;a<3;a++) for (int b=0;b<3;b++) if (a!=b)
            for (int quiet=0;quiet<2;quiet++) voyage(both,quiet,a,b);
    CHECK(attempts==24 && waits>attempts);
    cabin_history();
    printf("Ferry passed. %d full routes plus 16 earlier histories, all 8 cabins, "
           "%d crossings, %d tide waits. Both v6 keys, "
           "all witness orders, cabin retries, split privacy, both outcomes, all piers, "
           "v7 saves, recall and rollback.\n",attempts,crossings,waits);
    return 0;
}
