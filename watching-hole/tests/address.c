/* The Second Address. Walk real passages to each of the four destinations.
 * Vary the choice in Six Minutes independently of the two key outcomes. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { ROOM, CAMERA, FLAGS_NOW, MINUTE, CURSOR, TOTAL, EVENTS,
       SIX=51, PATTERN=53, STAGE=57, LOCATION, TAKEN, FITTED, ORDER, RINGS,
       IMAGE, DONE, DESTINATION, LETTER };
static int get(int key) { return readout(key,0); }
static unsigned runs;
static uint8_t tape[SAVE_CAP];
#define CHECK(x) do { if (!(x)) { \
    fprintf(stderr,"Address check %d on route %u, room %d, turn %d, stage %d, wing %d: %s\n", \
        __LINE__,runs+1,get(ROOM),get(CURSOR),get(STAGE),get(LOCATION),#x); exit(1); \
} } while (0)

static void step(int cmd)
{
    int t=get(TOTAL), clock=get(MINUTE);
    CHECK(allowed(cmd) && play(cmd)==1);
    CHECK(get(TOTAL)==t+1 && get(CURSOR)==t+1 && readout(20,t+1)==cmd);
    CHECK(get(MINUTE)>clock && readout(22,t+1)==get(MINUTE));
    if (cmd>=SAUCER && cmd<LIMIT) CHECK(!get(CAMERA));
}

static void reject(int cmd)
{
    int t=get(TOTAL), pos=get(CURSOR);
    uint32_t hash=digest();
    CHECK(!allowed(cmd) && play(cmd)==0);
    CHECK(t==get(TOTAL) && pos==get(CURSOR) && hash==digest());
}

static int save(int version)
{
    int n=encode();
    CHECK(n==16+get(TOTAL)*2 && n<=SAVE_CAP && savebuf()[3]==version);
    memcpy(tape,savebuf(),(size_t)n);
    return n;
}

static void restore(int n, uint32_t hash)
{
    CHECK(new_game());
    memcpy(savebuf(),tape,(size_t)n);
    CHECK(decode(n)==1 && digest()==hash && get(CURSOR)==get(TOTAL));
}

static void reload(int version)
{
    uint32_t hash=digest();
    int n=save(version);
    restore(n,hash);
}

/* Begin with an actual old tape, finish Six Minutes and check v5 before
 * allowing any v6 command. No test-only state changes. */
static void start(int knock)
{
    CHECK(new_game());
    FILE *f=fopen("extras/panel-bank/After-the-shutter.whs","rb");
    CHECK(f);
    size_t n=fread(savebuf(),1,SAVE_CAP,f);
    CHECK(n>16 && feof(f) && !ferror(f) && !fclose(f));
    CHECK(decode((int)n)==1 && !get(ROOM) && (get(FLAGS_NOW)&HOME));
    CHECK(!get(STAGE));
    reject(SAUCER);
    step(CHAIR); step(CHALK_LINE); step(AWAY_BASE+6); step(LAMP_SLIP);
    int pattern=get(PATTERN);
    for (int div=100;div>0;div/=10) step(GROUP_ONE-1+(pattern/div)%10);
    step(SPOON); step(STITCH); step(TURN_LIGHT); step(EAR);
    step(knock?SOFT_KNOCK:AWAY_BASE+6);
    step(PASS_SPOON);
    reject(SAUCER);
    step(TWO_CUPS);
    CHECK(get(SIX)==12 && !get(STAGE) && get(55)==(knock?1:2));
    reload(5);
    step(VIEW+1);
    step(SAUCER); CHECK(get(STAGE)==1);
    reject(CROSS_BRIDGE);
    step(PAPER_EDGE); CHECK(get(STAGE)==2);
    step(LOW_DOOR); CHECK(get(STAGE)==3);
    step(CROSS_BRIDGE); CHECK(get(STAGE)==4 && !get(LOCATION));
    CHECK(*address_note());
    reload(6);
}

static void machines(const int order[4])
{
    /* Collect in first-visit order and use the parts in reverse. The
     * receiving wing for each solution is independent of visit order. */
    const int solution[]={3,2,0,1};
    int digits=0, taken=0, done=0;
    reject(RUN_MACHINE); reject(CHIME);
    for (int i=0;i<4;i++) {
        int w=order[i], mask=1<<w;
        step(WING+w);
        digits=10*digits+w+1;
        CHECK(get(LOCATION)==w+1 && get(ORDER)==digits);
        reject(RUN_MACHINE);
        if (!i) {
            step(HUB); step(WING+w);
            CHECK(get(ORDER)==digits);
            reject(TRY_ITEM+solution[w]);
        }
        step(POCKET_ITEM);
        taken|=mask;
        CHECK(get(TAKEN)==taken);
        reject(POCKET_ITEM);
        /* The part from this room always belongs to another machine. */
        step(TRY_ITEM+w);
        CHECK(get(TAKEN)==taken && !get(FITTED) && !get(DONE));
        reject(RUN_MACHINE);
        step(HUB);
        CHECK(!get(LOCATION) && get(STAGE)==4);
    }
    CHECK(taken==15);
    for (int i=3;i>=0;i--) {
        int w=order[i], tool=TRY_ITEM+solution[w], mask=1<<w;
        step(WING+w);
        CHECK(get(ORDER)==digits);
        step(tool);
        CHECK(get(FITTED)==(done|mask) && get(DONE)==done);
        reject(tool);
        if (i==3) {
            /* Pause with a fitted part before operating the machine. */
            int image=get(IMAGE);
            CHECK(image>=0);
            step(VIEW+1); CHECK(get(IMAGE)==-1);
            step(8); CHECK(get(IMAGE)==-1);
            reject(RUN_MACHINE);
            step(0); reload(6);
            CHECK(get(LOCATION)==w+1 && get(IMAGE)==image);
        }
        step(RUN_MACHINE); done|=mask;
        CHECK(get(DONE)==done && get(FITTED)==done);
        reject(RUN_MACHINE);
        step(HUB);
        CHECK(get(STAGE)==(i?4:5));
    }
    CHECK(get(ORDER)==digits && get(DONE)==15 && !get(LOCATION));
}

static void epilogue(int target, int copy)
{
    /* Independent physical routes through the sixteen inner rooms. */
    static const int routes[][5]={{8,1,0},{15,11,5,0},{15,11,5,12,13},{8,0}};
    static const int lengths[]={2,3,5,1};
    const int *path=routes[target];
    int n=lengths[target];
    CHECK(get(DESTINATION)==path[n-1] && !get(LETTER));
    reject(OPEN_NOTE); reject(FIND_NOTE);
    for (int i=0;i<n;++i) {
        step(path[i]);
        if (i+1<n) reject(FIND_NOTE);
    }
    step(FIND_NOTE); CHECK(get(LETTER)==1);
    reject(FIND_NOTE); reject(OPEN_NOTE);
    reload(6);
    for (int i=n-2;i>=0;--i) step(path[i]);
    step(0); step(OPEN_NOTE);
    CHECK(get(STAGE)==12+copy && *address_note());
    reject(OPEN_NOTE); reject(SAUCER);
}

/* A good checksum on a falsely downgraded v6 tape must not allow v6
 * commands in an older save. Reject it and restore the recalled turn. */
static void bad_version(int size)
{
    uint8_t *p=savebuf();
    p[3]=5;
    uint32_t v=UINT32_MAX;
    for (int i=0;i<size-4;i++) {
        v^=p[i];
        for (int j=0;j<8;++j) v=(v>>1)^((v&1)?UINT32_C(0xedb88320):0);
    }
    v=~v;
    for (int i=0;i<4;i++) p[size-4+i]=(uint8_t)(v>>(8*i));
    CHECK(decode(size)==0);
}

static void route(const int order[4], int knock, int copy)
{
    start(knock);
    machines(order);
    reject(WINDOW);
    step(CHIME+order[3]); step(CHIME+order[2]);
    CHECK(get(RINGS)==2);
    step(CHIME+order[0]);
    CHECK(!get(RINGS) && get(STAGE)==5 && get(DONE)==15);
    step(CHIME+order[3]); step(CHIME+order[2]);
    int middle=get(TOTAL);
    uint32_t partial=digest();
    reload(6);
    CHECK(get(RINGS)==2);
    step(CHIME+order[1]); step(CHIME+order[0]);
    CHECK(get(STAGE)==6);
    reject(CHIME); reject(COPY_KEY);
    step(WINDOW); CHECK(get(STAGE)==7);
    step(copy?COPY_KEY:GIVE_KEY); CHECK(get(STAGE)==8+copy);
    reject(copy?GIVE_KEY:COPY_KEY);
    step(GOODNIGHT); CHECK(get(STAGE)==10+copy);
    epilogue(order[0],copy);

    uint32_t end=digest();
    CHECK(recall(middle)==1 && digest()==partial && get(RINGS)==2 && !get(LETTER));
    reject(CHIME+order[1]);
    int size=save(6);
    if (!runs) {
        bad_version(size);
        CHECK(get(CURSOR)==middle && digest()==partial);
    }
    restore(size,end);
    CHECK(get(STAGE)==12+copy && get(LETTER)==1 && get(SIX)==12);
    CHECK(get(55)==(knock?1:2));
    runs++;
}

int main(void)
{
    CHECK(new_game());
    for (int cmd=SAUCER;cmd< SECTION;cmd++) reject(cmd);
    for (int a=0;a<4;a++) for (int b=0;b<4;b++) if (a!=b)
        for (int c=0;c<4;c++) if (c!=a && c!=b) {
            const int order[]={a,b,c,6-a-b-c};
            for (int knock=0;knock<=1;knock++) {
                route(order,knock,0);
                route(order,knock,1);
            }
        }
    CHECK(runs==96);
    puts("The Second Address passed. 96 runs across all 24 visit orders, both replies "
         "and both key choices, four return routes, mistakes, interruptions, recall, "
         "v5 to v6 and rollback.");
    return 0;
}
