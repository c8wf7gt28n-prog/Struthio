/* Host clock and renderer are deliberately absent. Only recorded commands
 * can advance Kasandra's work or change the map. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define CHECK(x) do { if (!(x)) { \
    fprintf(stderr, "Absence check failed at line %d, %s\n", __LINE__, #x); \
    exit(1); \
} } while (0)

enum { ROOM, CAMERA, NOW_FLAGS, CLOCK_MIN, CURSOR, TOTAL, STAGE=13, MINUTES, ANSWERED };
static int get(int key) { return readout(key, 0); }
static void step(int cmd)
{
    int t = get(TOTAL);
    if(!allowed(cmd))fprintf(stderr,"Rejected %d in room %d on turn %d\n",cmd,get(ROOM),t);
    CHECK(allowed(cmd) && play(cmd) == 1);
    CHECK(get(TOTAL) == t + 1 && get(CURSOR) == t + 1);
    CHECK(readout(20, t + 1) == cmd && readout(22, t + 1) == get(CLOCK_MIN));
}

static void away(int n)
{
    int before = get(CLOCK_MIN), total = get(MINUTES);
    step(AWAY_BASE + n);
    CHECK(get(CLOCK_MIN) == before + n && get(MINUTES) == total + n);
}

static void blocked(int n)
{
    uint32_t hash = digest();
    int t = get(TOTAL), pos = get(CURSOR);
    CHECK(!allowed(AWAY_BASE + n) && play(AWAY_BASE + n) == 0);
    CHECK(get(TOTAL) == t && get(CURSOR) == pos && digest() == hash);
}

static void reload_live(void)
{
    static uint8_t tape[SAVE_CAP];
    int size = encode(), t = get(TOTAL);
    CHECK(size > 0 && size <= SAVE_CAP && recall(t));
    uint32_t hash = digest();
    memcpy(tape, savebuf(), (size_t)size);
    CHECK(new_game());
    memcpy(savebuf(), tape, (size_t)size);
    CHECK(decode(size) == 1 && get(TOTAL) == t && digest() == hash);
}

static void milestones(void)
{
    const int minute[] = {0, 15, 60, 180, 360, 480};
    const int room[] = {0, 0, 8, 3, 8, 0};
    uint32_t hashes[6];
    CHECK(new_game() && get(MINUTES) == 0 && !get(STAGE));
    CHECK(AWAY_MAX == 31 * 1440);
    blocked(0); blocked(AWAY_MAX + 1);
    for (int n = 1; n <= AWAY_MAX; ++n) CHECK(allowed(AWAY_BASE + n));
    hashes[0] = digest();
    for (int i = 1; i <= 5; ++i) {
        away(minute[i] - minute[i-1] - 1);
        CHECK(get(STAGE) == i - 1);
        away(1);
        CHECK(get(STAGE) == i && get(ROOM) == room[i]);
        hashes[i] = digest();
    }
    CHECK(!get(ANSWERED));
    step(KNOCK + 2);
    CHECK(get(ANSWERED));
    CHECK(!readout(30, 2) && !readout(30, 15));
    away(119);
    CHECK(!readout(30, 2) && !readout(30, 15));
    away(1);
    CHECK(get(ROOM) == 0 && !!readout(30, 2) + !!readout(30, 15) == 1);
    for (int i = 5; i >= 0; --i) {
        CHECK(recall(i * 2) && digest() == hashes[i] && !get(ANSWERED));
        blocked(1);
    }
    reload_live(); /* Export during recall must still save the live bell. */
    CHECK(get(ANSWERED) && get(MINUTES) == 600);
    CHECK(recall(6) && digest() == hashes[3]);
}

static void shutter(int choice, int duration)
{
    const int trip[] = {8,3,KNOCK+2,8,1,VALVE+3,8,0,USE,2,4,10,DRAIN+2,
        9,USE,15,USE,11,5,USE,12,13,USE,6,USE,14,7,INSPECT,RETURN,14,6,5,11,15,0};
    CHECK(new_game());
    step(REST); blocked(AWAY_MAX); step(USE);
    CHECK(allowed(AWAY_BASE + 1));
    for (size_t i = 0; i < sizeof trip / sizeof *trip; ++i) step(trip[i]);
    blocked(AWAY_MAX);
    step(choice);
    away(duration - 1);
    CHECK((get(NOW_FLAGS) & (CLOSED | HOME)) == CLOSED);
    reload_live();
    away(1);
    CHECK((get(NOW_FLAGS) & (CLOSED | HOME)) == HOME);
}

static void long_absence(void)
{
    CHECK(new_game());
    away(AWAY_MAX);
    CHECK(get(ROOM) == 0 && get(STAGE) == 5 && !get(ANSWERED));
    CHECK(!(get(NOW_FLAGS) & (FLOOD | SIGNAL | SAW | KEPT | HOME)));
    reload_live();
    step(8); step(1); step(VALVE + 3); step(8); step(0);
    away(AWAY_MAX);
    CHECK(get(ROOM) != 0 && readout(32, 0) == 80);
    CHECK(!(get(NOW_FLAGS) & (TAG | CLEARED | LIFT | HOME)));
    CHECK(get(MINUTES) == 2 * AWAY_MAX);
    reload_live();
}

static void old_save(const char *name, int plates)
{
    FILE *f = fopen(name, "rb");
    CHECK(f);
    size_t n = fread(savebuf(), 1, SAVE_CAP, f);
    CHECK(fgetc(f) == EOF && !ferror(f) && fclose(f) == 0);
    CHECK(decode((int)n) == 1 && (get(NOW_FLAGS) & HOME) && get(11) == plates);
    CHECK(!get(STAGE) && !get(MINUTES) && !get(ANSWERED));
    away(15); reload_live();
    CHECK(get(STAGE) == 1 && get(11) == plates);
}

int main(void)
{
    milestones();
    shutter(GIVE, 60);
    shutter(WATCH, 120);
    long_absence();
    old_save("extras/panel-bank/After-the-shutter.whs", 0);
    old_save("extras/panel-bank/tour.whs", 48);
    puts("Absence passed. Bell, scouting, privacy, flood, 31 days, recall and old saves.");
    return 0;
}
