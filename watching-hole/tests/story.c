/* Native black-box playthrough. Use the same entry points as the browser.
 * No room, flag or item is set directly. Bad imports must preserve both
 * the live game and the current read-only view of its past. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define CHECK(expr) do { if (!(expr)) { \
    fprintf(stderr, "Story check failed at line %d, %s\n", __LINE__, #expr); \
    exit(1); \
} } while (0)

enum { ROOM, CAMERA, FLAGS_NOW, MINUTE, CURSOR, TOTAL, EVENTS };
static int get(int key) { return readout(key, 0); }
static int has(int flags) { return (get(FLAGS_NOW) & flags) == flags; }
static uint32_t hashes[TURN_CAP + 1];
static uint8_t tape[SAVE_CAP];
static int flooded_turn;
static void begin(void)
{
    CHECK(new_game() == 1);
    CHECK(get(TOTAL) == 0 && get(CURSOR) == 0 && get(ROOM) == 0);
    CHECK(current()->room_count == WH_MAX_ROOMS && get(FLAGS_NOW) == 0);
    CHECK(current()->state[0].temperature == 220 && !current()->state[0].water);
    CHECK(plate_count(current()) == 0 && line() && *line() && goal() && *goal());
    hashes[0] = digest();
}

static void step(int cmd)
{
    int n = get(TOTAL), minute = get(MINUTE);
    if (!allowed(cmd) || play(cmd) != 1) {
        fprintf(stderr, "Unexpected rejection of %d in room %d on turn %d\n", cmd, get(ROOM), n);
        exit(1);
    }
    CHECK(get(TOTAL) == n + 1 && get(CURSOR) == n + 1);
    CHECK(get(MINUTE) > minute && readout(22, n + 1) == get(MINUTE));
    CHECK(readout(20, n + 1) == cmd && readout(21, n + 1) == get(ROOM));
    CHECK(get(EVENTS) > readout(23, n));
    CHECK(current()->next_sequence == (uint32_t)get(EVENTS) + 1u);
    if (cmd < VIEW) CHECK(get(ROOM) == cmd);
    CHECK(get(CAMERA) < current()->room[get(ROOM)].view_count);
    CHECK(line() && goal() && *goal());
    hashes[n + 1] = digest();
}

static void denied(int cmd)
{
    uint32_t state = digest();
    int cursor = get(CURSOR), total = get(TOTAL);
    CHECK(!allowed(cmd));
    CHECK(play(cmd) == 0);
    CHECK(state == digest() && get(CURSOR) == cursor && get(TOTAL) == total);
}

static void see(int turn)
{
    CHECK(recall(turn) == 1);
    CHECK(turn == get(CURSOR) && hashes[turn] == digest());
    CHECK(get(ROOM) == readout(21, turn) && get(MINUTE) == readout(22, turn));
    CHECK(get(EVENTS) == readout(23, turn));
}

/* The v2 command tape uses a CRC32 trailer. Compute it independently to
 * exercise semantic rejection after the transport checksum has passed. */
static void repair_crc(int n)
{
    uint8_t *p = savebuf();
    uint32_t crc = UINT32_MAX;
    for (int i = 0; i < n - 4; ++i) {
        crc ^= p[i];
        for (int b = 0; b < 8; ++b)
            crc = (crc & 1u) ? (crc >> 1) ^ UINT32_C(0xedb88320) : crc >> 1;
    }
    crc = ~crc;
    for (int j = 0; j < 4; ++j) p[n - 4 + j] = (uint8_t)(crc >> (8 * j));
}

static void import_checks(void)
{
    int n = encode(), end = get(TOTAL);
    CHECK(n == 16 + 2 * end && n <= SAVE_CAP);
    memcpy(tape, savebuf(), (size_t)n);
    see(flooded_turn);
    CHECK(current()->state[0].water == 80 && !has(CLEARED));
    denied(WAIT);
    CHECK(!recall(-1) && !recall(end + 1));
    CHECK(encode() == n && !memcmp(tape, savebuf(), (size_t)n));
    CHECK(!decode(-1) && !decode(0) && !decode(n - 1) && !decode(SAVE_CAP + 1));
    for (int i = 0; i < 6; ++i) {
        memcpy(savebuf(), tape, (size_t)n);
        uint8_t *p = savebuf();
        switch (i) {
        case 0: p[n - 1] ^= 1; break;                 /* bad CRC */
        case 1: p[12] ^= 1; break;                    /* changed action */
        case 2: p[0] ^= 1; repair_crc(n); break;       /* unknown format */
        case 3: p[4] ^= 1; repair_crc(n); break;       /* wrong count */
        case 4: p[8] ^= 1; repair_crc(n); break;       /* wrong state */
        case 5: p[n - 6] = p[n - 5] = 255; repair_crc(n); break; /* illegal last action */
        }
        CHECK(decode(n) == 0);
        CHECK(get(CURSOR) == flooded_turn && digest() == hashes[flooded_turn]);
        CHECK(get(TOTAL) == end && encode() == n && !memcmp(tape, savebuf(), (size_t)n));
    }
    CHECK(new_game() == 1 && !has(HOME));
    memcpy(savebuf(), tape, (size_t)n);
    CHECK(decode(n) == 1 && get(CURSOR) == end && get(TOTAL) == end);
    CHECK(digest() == hashes[end] && has(HOME));
    CHECK(encode() == n && !memcmp(tape, savebuf(), (size_t)n));
}

/* Leave the 02:14 choice pending. Its action shares the USE command with
 * reading H3, so it must not mask or repeat the tag after she comes back. */
static void pending_night(void)
{
    begin();
    step(REST);
    CHECK(allowed(USE));
    step(8); step(1); step(VALVE + 3); step(8); step(0);
    CHECK(get(MINUTE) % 1440 < 240 && !has(TAG));
    step(USE);
    CHECK(has(TAG) && !has(KEPT) && !has(SAW));
    denied(USE);
}

/* Wait out her question. The hour that runs past four closes it with
 * neither answer and a line of its own. The next night asks again. */
static const char lapse[] = "At four she stops glancing up at the glass. 'Not tonight, then.' She unpicks the seam to the last good stitch and starts again.";
static void lapsed_night(void)
{
    begin();
    step(REST);
    denied(AWAY_BASE + 1);
    step(WAIT);
    CHECK(get(MINUTE) % 1440 == 194 && allowed(USE) && strcmp(line(), lapse));
    step(WAIT);
    int closed = get(TOTAL);
    CHECK(get(MINUTE) % 1440 == 254 && !allowed(USE) && allowed(AWAY_BASE + 1));
    CHECK(!has(KEPT) && !has(SAW) && !strcmp(line(), lapse));
    step(WAIT);
    CHECK(strcmp(line(), lapse));
    see(closed - 1); CHECK(strcmp(line(), lapse));
    see(closed); CHECK(!strcmp(line(), lapse) && !strcmp(turn_text(closed), lapse));
    see(get(TOTAL));
    /* A save this early is written as v4, and a v4 tape replays every turn
     * under the earlier rules. The line must survive the reload anyway, or
     * it would vanish from History the next time the page opens. */
    {
        static uint8_t again[SAVE_CAP];
        int n = encode(), end = get(TOTAL);
        uint32_t hash = digest();
        CHECK(n == 16 + 2 * end && savebuf()[3] == 4);
        memcpy(again, savebuf(), (size_t)n);
        CHECK(new_game() == 1 && get(TOTAL) == 0);
        memcpy(savebuf(), again, (size_t)n);
        CHECK(decode(n) == 1 && get(TOTAL) == end && digest() == hash);
        CHECK(!strcmp(turn_text(closed), lapse) && strcmp(turn_text(closed - 1), lapse));
        CHECK(strcmp(turn_text(closed + 1), lapse));
    }
    step(REST);
    CHECK(get(MINUTE) % 1440 == 134 && allowed(USE));
    step(USE);
    CHECK(has(KEPT) && !has(SAW));
    step(WAIT); step(WAIT);
    CHECK(get(MINUTE) % 1440 == 255 && strcmp(line(), lapse));
}

/* Solve each physical gate. The two choices are independent, so exercise
 * all four combinations of the night at B5-02 and the later shutter. */
static void play_story(int watch_at_night, int give)
{
    begin();
    denied(-1); denied(LIMIT); denied(7); denied(16); denied(VIEW + 7);
    denied(USE); denied(GIVE); denied(RETURN); denied(MARK); denied(RAIN);
    step(REST);
    CHECK(get(MINUTE) % 1440 == 134);
    step(watch_at_night ? VIEW + 4 : USE);
    CHECK(has(watch_at_night ? SAW : KEPT));
    denied(USE);
    step(8); step(3);
    denied(0); /* Sound crosses this wall. Kasandra cannot. */
    step(KNOCK); step(KNOCK + 1);
    CHECK(!has(SIGNAL));
    step(KNOCK + 2);
    CHECK(has(SIGNAL));
    step(8); step(1);
    denied(0); /* H3 is a pipe. */
    for (int i = 0; i < 3; ++i) {
        step(VALVE + i);
        CHECK(!has(FLOOD) && !current()->state[0].water);
    }
    step(VALVE + 3);
    flooded_turn = get(TOTAL);
    CHECK(has(FLOOD) && current()->state[0].epoch == 1);
    CHECK(current()->state[0].temperature == 130 && current()->state[1].pressure == 20);
    CHECK(current()->state[0].water == 80 && current()->state[2].water == 80);
    CHECK(current()->state[4].water == 80 && current()->state[3].water == 0);
    denied(VALVE + 3);
    step(9); step(10); denied(DRAIN + 2);
    step(4); step(2); step(0);
    denied(REST);
    step(WAIT);
    CHECK(get(ROOM) == 8);
    step(0); step(USE);
    CHECK(has(TAG)); denied(USE);
    step(2); step(4); step(10);
    step(DRAIN); step(DRAIN + 1); step(DRAIN + 3);
    CHECK(!has(CLEARED) && current()->state[0].water == 80);
    step(DRAIN + 2);
    CHECK(has(CLEARED) && current()->state[0].epoch == 2);
    CHECK(!current()->state[0].water && !current()->state[2].water && !current()->state[4].water);
    denied(DRAIN + 2);
    step(9); step(15); denied(11); denied(USE);
    step(9); step(USE);
    CHECK(has(FUSE)); denied(USE);
    step(15); denied(11); step(USE);
    CHECK(has(LIFT) && current()->state[5].power);
    step(11); step(5); step(6);
    denied(0); denied(14); denied(USE);
    step(5); step(USE); denied(USE);
    CHECK(has(RECORD));
    if (give) {
        step(12); denied(0); step(USE); CHECK(has(KITCHEN));
        step(13);
    } else {
        step(6); denied(USE); step(13);
    }
    step(USE); CHECK(has(LENS)); step(6); step(USE);
    CHECK(has(EYE) && current()->state[0].observation);
    step(14); step(7); denied(RETURN);
    for (int k = INSPECT; k < RAIN; ++k) step(k);
    CHECK(readout(12, 0) == 31 && has(MIRROR));
    step(RETURN); denied(RETURN); denied(INSPECT);
    step(14); step(6); step(5); step(11); step(15); step(0);
    denied(8); denied(WAIT); denied(VIEW + 2);
    step(give ? GIVE : WATCH);
    CHECK(has(CLOSED) && !has(HOME) && current()->state[0].epoch == 3);
    denied(KNOCK); denied(VIEW + 1); denied(8); denied(GIVE);
    step(WAIT);
    if (!give || watch_at_night) {
        CHECK(has(CLOSED) && !has(HOME));
        step(WAIT);
    }
    CHECK(has(HOME) && !has(CLOSED));
    CHECK(current()->kasandra.autonomy == 255 && current()->state[0].epoch == 4);
    CHECK(current()->state[0].temperature == 220 && current()->state[1].pressure == 100);
    int total = get(TOTAL);
    for (int i = total; i >= 0; --i) see(i);
    denied(8);
    see(total);
    import_checks();
}

/* A depth-first walk follows physical links and takes the reverse route
 * after each branch. The atlas must be connected and walkable in both
 * directions after the shutter opens. */
static unsigned rooms, views, plates;
static uint8_t seen[WH_MAX_ROOMS];
static void explore(int room)
{
    const wh_world *w = current();
    CHECK(w->kasandra.room == room && !seen[room]);
    seen[room] = 1;
    ++rooms;
    for (int i = 0; i < w->room[room].view_count; ++i) {
        if (get(CAMERA) != i) step(VIEW + i);
        CHECK(get(CAMERA) == i);
        ++views;
    }
    if (room >= 16) {
        if (allowed(TAKE_TICKET)) step(TAKE_TICKET);
        step(MARK);
        CHECK(w->state[room].object_bits & CHALK);
        if (plate_at(room) >= 0) {
            step(USE);
            ++plates;
            CHECK(w->state[room].object_bits & FOUND);
            CHECK(plate_count(w) == (int)plates && *line());
            denied(USE);
        }
        step(MARK);
        CHECK(!(w->state[room].object_bits & CHALK));
        CHECK(plate_count(w) == (int)plates);
    }
    for (unsigned i = 0; i < w->edge_count; ++i) {
        const wh_edge *e = &w->edge[i];
        if (!e->open || e->from != room || e->kind > WH_EDGE_LIFT || seen[e->to]) continue;
        step(WALK_TO(e->to));
        explore(e->to);
        step(WALK_TO(room));
    }
}

int main(void)
{
    pending_night();
    lapsed_night();
    for (int watch = 0; watch <= 1; ++watch)
        for (int give = 0; give <= 1; ++give) play_story(watch, give);
    explore(0);
    CHECK(rooms == WH_MAX_ROOMS && plates == 48 && get(ROOM) == 0);
    CHECK(get(50) == 48 && get(40) == 0);
    CHECK(!has(ROOF));
    step(RAIN);
    CHECK(has(ROOF) && get(CAMERA) == 2);
    see(get(TOTAL)-1); CHECK(!has(ROOF));
    see(get(TOTAL)); CHECK(has(ROOF));
    step(RAIN);
    for (unsigned i = 0; i < WH_MAX_ROOMS; ++i) CHECK(readout(30, (int)i) > 0);
    import_checks();
    int end = get(TOTAL);
    for (int i = 256; i < end - 1; i += 256) {
        see(i - 1); see(i); see(i + 1);
    }
    see(end);
    CHECK(plate_count(current()) == 48);
    printf("Story passed. Four privacy paths, %u rooms, %u views, %u plates, "
           "%d turns, %d events, digest %08lx.\n",
           rooms, views, plates, end, get(EVENTS), (unsigned long)digest());
#if WH_HISTORY_CAP >= 32768
    while (get(TOTAL) < TURN_CAP) step(WAIT);
    denied(WAIT);
    CHECK(encode() == SAVE_CAP);
    import_checks();
    see(TURN_CAP - 1); see(TURN_CAP);
    printf("Full %d-turn save, corruption rejection and recovery passed.\n", TURN_CAP);
#endif
    return 0;
}
