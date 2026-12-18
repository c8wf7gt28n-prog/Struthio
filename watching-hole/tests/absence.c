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

/* Which bell note, if any, the latest turn says. */
static int bell_line(void)
{
    for (int k = 0; k <= 6; ++k) if (!strcmp(line(), bell_note(k))) return k;
    return -1;
}

static void shutter_save(void)
{
    FILE *f = fopen("extras/panel-bank/After-the-shutter.whs", "rb");
    CHECK(f);
    size_t n = fread(savebuf(), 1, SAVE_CAP, f);
    CHECK(fgetc(f) == EOF && !ferror(f) && fclose(f) == 0);
    CHECK(decode((int)n) == 1 && (get(NOW_FLAGS) & HOME));
    CHECK(!get(STAGE) && !get(MINUTES) && !get(ANSWERED));
}

/* Her own hours move the bell's clock in one write. The stage it reaches
 * is still the news when you come back, and replay keeps the same words. */
static void life_bell(void)
{
    shutter_save();
    step(HOURS); step(OWN_LIFE);
    CHECK(readout(180, 0) == 1);
    away(10);
    CHECK(!get(STAGE) && bell_line() < 0);
    away(5);
    CHECK(get(STAGE) == 1 && bell_line() == 1);
    int decisions = readout(181, 0), t = get(TOTAL) + 1;
    away(600);
    CHECK(readout(181, 0) == decisions + 10);
    CHECK(get(STAGE) == 5 && !get(ANSWERED) && bell_line() == 5);
    step(KNOCK + 2);
    CHECK(get(ANSWERED) && bell_line() == 6);
    away(60);
    CHECK(bell_line() < 0);
    CHECK(recall(t) && !get(ANSWERED) && bell_line() == 5);
    reload_live();
    CHECK(!strcmp(turn_text(t), bell_note(5)) && !strcmp(turn_text(t + 1), bell_note(6)));
}

/* A lamp job finished in the same absence waits behind the bell. With
 * nothing new on the bell, the lamp speaks as before. */
static void lamp_bell(void)
{
    CHECK(new_game());
    step(8); step(1); step(662); step(669); step(708);
    CHECK(readout(107, 1) == 1);
    away(60);
    CHECK(get(ROOM) == 1 && get(STAGE) == 2 && bell_line() == 2);
    CHECK(!readout(107, 1) && readout(111, 1) == 1);
    step(708);
    away(60);
    CHECK(get(STAGE) == 2 && !readout(107, 1) && bell_line() < 0 && *line());
}

/* A stage reached in an absence that ends behind Kas's slats stays
 * unsaid. Her own hours bring her home into her private time. On the
 * ordinary route a lamp job at the Warm Wall finishes as the slats close. */
static void private_bell(void)
{
    const int own[] = {HOURS, OWN_LIFE, 758, AWAY_BASE + 50, 741, 742, 743, 8};
    const int lamp[] = {HOURS, AWAY_BASE + 300, 8, 0, 662, 669, 708, AWAY_BASE + 55, 740, 741, 742, 743};
    shutter_save();
    for (size_t i = 0; i < sizeof own / sizeof *own; ++i) step(own[i]);
    CHECK(get(ROOM) == 8 && get(STAGE) == 1 && !readout(154, 0));
    away(12);
    CHECK(get(ROOM) == 0 && readout(154, 0) && get(STAGE) == 2 && bell_line() < 0);
    shutter_save();
    for (size_t i = 0; i < sizeof lamp / sizeof *lamp; ++i) step(lamp[i]);
    CHECK(get(ROOM) == 0 && get(STAGE) == 3 && readout(150, 0) == 4 && readout(107, 0));
    away(8);
    CHECK(get(ROOM) == 0 && readout(154, 0) && get(STAGE) == 4 && bell_line() < 0);
    CHECK(!readout(107, 0) && readout(111, 0) == 1);
}

int main(void)
{
    milestones();
    shutter(GIVE, 60);
    shutter(WATCH, 120);
    long_absence();
    old_save("extras/panel-bank/After-the-shutter.whs", 0);
    old_save("extras/panel-bank/tour.whs", 48);
    life_bell();
    lamp_bell();
    private_bell();
    puts("Absence passed. Bell, scouting, privacy, flood, 31 days, recall and old saves.");
    return 0;
}
