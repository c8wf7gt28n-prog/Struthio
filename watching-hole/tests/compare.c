/* One tour for both renderers. --trace writes a JSON array per position
 * for parity.js, only after native recall has reproduced every sample. */
#include "game.h"
#include "kas.h"
#include "window_captions.h"
#include <inttypes.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

static const int tour[] = {
    -1, /* opening frame */
    REST, USE, 8, 3, KNOCK + 2, 8, 1, VALVE + 3, 8, 0, USE,
    2, 4, 10, DRAIN + 2, 9, USE, 15, USE, 11, 5, USE,
    12, USE, 13, USE, 6, USE, 14, 7, INSPECT + 1, RETURN,
    14, 6, 5, 11, 15, 0, GIVE, WAIT,
    CHAIR,CHALK_LINE,AWAY_BASE+6,LAMP_SLIP,GROUP_ONE,GROUP_TWO,GROUP_THREE,GROUP_ONE,
    SPOON,STITCH,TURN_LIGHT,EAR,AWAY_BASE+6,PASS_SPOON,TWO_CUPS,VIEW+1,AWAY_BASE+6,VIEW,
    SAUCER,PAPER_EDGE,LOW_DOOR,CROSS_BRIDGE,
    WING+3,POCKET_ITEM,HUB,WING,POCKET_ITEM,TRY_ITEM,TRY_ITEM+3,RUN_MACHINE,HUB,
    WING+2,POCKET_ITEM,TRY_ITEM,RUN_MACHINE,HUB,WING+1,POCKET_ITEM,TRY_ITEM+2,RUN_MACHINE,HUB,
    WING+3,TRY_ITEM+1,RUN_MACHINE,HUB,CHIME,CHIME+1,CHIME+2,CHIME,CHIME+3,
    WINDOW,COPY_KEY,GOODNIGHT,8,FIND_NOTE,0,OPEN_NOTE,
    NIGHT_FERRY,FARE,PIER,WHEEL,CAST_OFF,SAIL+14,VIEW+1,LISTEN_PIER,TURN_TIDE,
    SAIL+10,VIEW+1,LISTEN_PIER,SAIL+11,SAIL+7,SAIL+3,VIEW+1,LISTEN_PIER,SAIL+7,
    REGISTER,CABIN,CABIN+7,BOARD_TEN,PUNCH_FARE,FINISH_FERRY,
    INVITE,PLANK,LOOK_GLASS,SET_TABLE,
    PICK,SEAT,SEAT+2,SET_TABLE,PICK+1,SEAT+3,SET_TABLE,
    PICK+2,SEAT+1,SET_TABLE,PICK+3,SEAT,SET_TABLE,
    SIT,SIT,LEAVE_DARK,AWAY_BASE+1,AWAY_BASE+2,ANSWER,RETURN_TABLE,KNOCK+1,
    712,740,741,742,743,744,746,748,751,710,
    696,697,698,699,662,663,664,665,670,667,666,668,669,674,672,671,671,669,671,673,
    707,707,673,710,2,4,696,697,698,699,700,670,701,696,697,698,699,662,667,
    668,702,666,669,703,705,707,707,704,705,706,704,710,2,0,
    16,NIGHT_STEP,VIEW+1,VIEW+2,NIGHT_STEP+32,MARK,NIGHT_STEP+64,NIGHT_STEP+32,NIGHT_STEP,16, MARK, VIEW + 1, 17, 23, 24, 25, 26, 27, 21, USE, MARK,
    AWAY_BASE+15,AWAY_BASE+45,AWAY_BASE+120,AWAY_BASE+180,
    AWAY_BASE+120,KNOCK+2,AWAY_BASE+120,AWAY_BASE+AWAY_MAX,
    752,1084,1144,1504,2464,759,756,2464,758,1744,754,753,1084,753,761,1084,1144,1504,764,2464,2464,2464,45664,786
};
enum { COUNT = sizeof tour / sizeof tour[0], MODES = 13 };
typedef struct { uint32_t state, pixel[MODES]; } sample;
static sample live[COUNT];
static int turn, mode = -1;

#define CHECK(expr) do { if (!(expr)) { \
    fprintf(stderr, "Render check at turn %d mode %d, line %d: %s\n", \
            turn, mode, __LINE__, #expr); exit(1); \
} } while (0)

static void load_plates(void)
{
    FILE *f = fopen("assets/ink.pak", "rb");
    CHECK(f != NULL);
    CHECK(fread(plates_buf(), 1, INK_SIZE, f) == INK_SIZE);
    CHECK(fgetc(f) == EOF && !ferror(f));
    CHECK(fclose(f) == 0);
}

static uint32_t frame_hash(int closed)
{
    const uint8_t *p = mode==5 ? small_frame(0) : frame(mode==12?17:mode==11?16:mode>=6?mode-1:mode);
    CHECK(p != NULL);
    uint32_t hash = UINT32_C(2166136261);
    unsigned ink = 0, paper = 0;
    for (int i = 0; i < (mode==5 ? SMALL_BYTES : KAS_FB_BYTES); ++i) {
        hash = (hash ^ p[i]) * UINT32_C(16777619);
        ink |= p[i];
        paper |= 255u ^ p[i];
    }
    /* The shutter must hide even the coat, plan and transcript. */
    CHECK(closed ? !paper : (ink && paper));
    if (!closed && !readout(154,0) && mode == 3 && (readout(2, 0) & RECORD))
        CHECK(memcmp(p, plates_buf() + 14 * KAS_FB_BYTES, KAS_FB_BYTES) == 0);
    return hash;
}

static void check_position(int recalling)
{
    CHECK(readout(4, 0) == turn);
    int flags = readout(2, 0);
    sample *ref = &live[turn];
    if (!recalling) ref->state = digest();
    CHECK(digest() == ref->state);
    /* Reverse draw order on recall to reveal stale pixels in a reused buffer. */
    for (int i = 0; i < MODES; ++i) {
        mode = recalling ? MODES - 1 - i : i;
        uint32_t h = frame_hash(flags & CLOSED);
        if (recalling) CHECK(ref->pixel[mode] == h);
        else ref->pixel[mode] = h;
    }
    mode = -1;
    CHECK(digest() == ref->state);
    if (!(flags & CLOSED) && !readout(154,0)) {
        CHECK(ref->pixel[0] != ref->pixel[1] && ref->pixel[0] != ref->pixel[2]);
        CHECK(ref->pixel[1] != ref->pixel[2]);
        if (!(flags & RECORD)) CHECK(ref->pixel[3] == ref->pixel[0]);
    }
}

int main(int argc, char **argv)
{
    CHECK(argc == 1 || (argc == 2 && !strcmp(argv[1], "--trace")));
    load_plates();
    CHECK(new_game() == 1);
    for (turn = 0; turn < COUNT; ++turn) {
        if (turn) CHECK(allowed(tour[turn]) && play(tour[turn]) == 1);
        /* The tour looks through every window: at the Warm Wall after
           supper, then at the full and the empty bath. */
        if (turn && tour[turn] >= WINDOW_LENS && tour[turn] < WINDOW_LENS + 4) {
            const char *want = window_caption(readout(108, readout(0, 0)) + tour[turn] - WINDOW_LENS);
            CHECK(want && !strcmp(line(), want));
        }
        check_position(0);
    }
    CHECK((readout(2, 0) & HOME) && readout(11, 0) == 1);
    for (turn = COUNT - 1; turn >= 0; --turn) {
        CHECK(recall(turn) == 1);
        check_position(1);
    }
    if (argc == 2) {
        for (int t = 0; t < COUNT; ++t) {
            printf("[%d,%" PRIu32, tour[t], live[t].state);
            for (int i = 0; i < MODES; ++i) printf(",%" PRIu32, live[t].pixel[i]);
            puts("]");
        }
    } else {
        printf("Native: %d positions live + recalled, %d frames, final state %08" PRIx32,
               COUNT, COUNT * MODES * 2, live[COUNT - 1].state);
        printf(", pixels");
        for (int i = 0; i < MODES; ++i)
            printf(" %08" PRIx32, live[COUNT - 1].pixel[i]);
        puts("");
    }
    return 0;
}
