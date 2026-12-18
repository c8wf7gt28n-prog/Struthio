/* Both released v7 endings. Exhaust all 24 orders of four mementos and
 * both replies. Capture the result of each action, including each wrong
 * offer, then compare it with recall after a clean command tape replay. */
#include "game.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { ROOM, VIEWPOINT, FLAGS_NOW, MINUTE, CURSOR, TOTAL, FERRY = 67, PIER_NO, VISITED,
       STAGE = 81, HELD, PLACED, OWNER, ART, QUIET, VISITS, MAX_TRACE = 64 };
static int get(int key) { return readout(key, 0); }
static int attempts, start, recorded, wrong, checked;
#define CHECK(expr) do { if (!(expr)) { \
    fprintf(stderr, "Table check %d route %d turn %d stage %d in hand %d placed %x: %s\n", \
            __LINE__, attempts+1, get(CURSOR), get(STAGE), get(HELD), get(PLACED), #expr); \
    exit(1); \
} } while (0)

static uint8_t tape[SAVE_CAP];
static struct {
    uint32_t digest;
    int stage, held, placed, art, quiet, visits;
    char words[512];
} trace[MAX_TRACE];

static void snapshot(void)
{
    int i = recorded++;
    CHECK(i < MAX_TRACE && get(CURSOR) == start + i);
    trace[i].digest = digest();
    trace[i].stage = get(STAGE);
    trace[i].held = get(HELD);
    trace[i].placed = get(PLACED);
    trace[i].art = get(ART);
    trace[i].quiet = get(QUIET);
    trace[i].visits = get(VISITS);
    CHECK(strlen(line()) < sizeof trace[i].words);
    strcpy(trace[i].words, line());
}

static void step(int cmd)
{
    int t = get(TOTAL), now = get(MINUTE);
    if (!allowed(cmd)) fprintf(stderr, "Unexpected rejection of %d\n", cmd);
    CHECK(allowed(cmd) && play(cmd) == 1);
    CHECK(get(CURSOR) == t+1 && get(TOTAL) == t+1 && readout(20, t+1) == cmd);
    CHECK(get(MINUTE) > now && get(MINUTE) == readout(22, t+1));
    snapshot();
}

static void reject(int cmd)
{
    int pos = get(CURSOR), end = get(TOTAL);
    CHECK(!allowed(cmd) && !play(cmd));
    CHECK(get(CURSOR) == pos && get(TOTAL) == end);
}

/* v7 input should be byte-for-byte unchanged until a new action occurs. */
static void arrive(int pilot)
{
    FILE *f = fopen(pilot ? "extras/panel-bank/Pilot.whs" : "extras/panel-bank/Supper.whs", "rb");
    CHECK(f);
    size_t n = fread(tape, 1, sizeof tape, f);
    CHECK(n >= 16 && feof(f) && !ferror(f) && !fclose(f) && tape[3] == 7);
    memcpy(savebuf(), tape, n);
    CHECK(decode((int)n) == 1 && get(FERRY) == 11 + pilot && !get(STAGE));
    CHECK(encode() == (int)n && !memcmp(tape, savebuf(), n));
    start = get(CURSOR);
    recorded = 0;
    snapshot();
}

static int reload(void)
{
    int n = encode();
    uint32_t h = digest();
    CHECK(n == 16 + 2 * get(TOTAL) && n <= SAVE_CAP && savebuf()[3] == 8);
    memcpy(tape, savebuf(), (size_t)n);
    CHECK(new_game());
    memcpy(savebuf(), tape, (size_t)n);
    CHECK(decode(n) == 1 && get(CURSOR) == get(TOTAL) && digest() == h);
    CHECK(encode() == n && !memcmp(tape, savebuf(), (size_t)n));
    return n;
}

/* Even a correctly checksummed v7 tape must reject new commands.
 * Decoding a bad file in the middle of recall preserves both timelines. */
static void rollback(int n)
{
    uint8_t *p = savebuf();
    int at = get(CURSOR);
    uint32_t before = digest(), crc = UINT32_MAX;
    p[3] = 7;
    for (int j = 0; j < n-4; j++) {
        crc ^= p[j];
        for (int k = 0; k < 8; k++) crc = (crc >> 1) ^ ((crc & 1) ? UINT32_C(0xedb88320) : 0);
    }
    crc = ~crc;
    for (int j = 0; j < 4; j++) p[n-4+j] = (uint8_t)(crc >> (8*j));
    CHECK(decode(n) == 0 && get(CURSOR) == at && digest() == before);
    CHECK(encode() == n && !memcmp(tape, savebuf(), (size_t)n));
}

static void compare(void)
{
    int n = reload();
    for (int i = recorded-1; i >= 0; i--) {
        int pos = start + i;
        CHECK(recall(pos) && digest() == trace[i].digest);
        CHECK(get(STAGE) == trace[i].stage && get(HELD) == trace[i].held);
        CHECK(get(PLACED) == trace[i].placed && get(ART) == trace[i].art);
        CHECK(get(QUIET) == trace[i].quiet && get(VISITS) == trace[i].visits);
        CHECK(!strcmp(line(), trace[i].words));
        CHECK(!strcmp(turn_text(pos), trace[i].words));
        if (pos < get(TOTAL)) reject(readout(20, pos+1));
        if (!attempts && i == recorded/2) rollback(n);
        checked++;
    }
    CHECK(!get(STAGE) && recall(get(TOTAL)) && digest() == trace[recorded-1].digest);
}

/* Objects can be lifted in any order. A mismatch must leave both the
 * chosen object and the four places intact. Walk away mid-offer, too. */
static void set_places(const int order[4])
{
    int seat[4], mask = 0;
    for (int j = 0; j < 4; j++) {
        int guest = readout(OWNER, j);
        CHECK(guest >= 0 && guest < 4 && !(mask & (1 << guest)));
        seat[guest] = j;
        mask |= 1 << guest;
    }
    CHECK(mask == 15 && readout(OWNER, -1) == -1 && readout(OWNER, 4) == -1);
    CHECK(readout(OWNER, 0) == get(61)/1000 - 1);
    CHECK(readout(OWNER, 1) == ((readout(OWNER, 0) + (get(55) == 1 ? 1 : 3)) & 3));
    mask = 0;
    reject(SIT);
    for (int j = 0; j < 4; j++) reject(SEAT+j);
    step(PICK+order[3]);
    for (int j = 0; j < 4; j++) {
        int item = order[j], bit = 1 << item;
        CHECK(get(STAGE) == 4 && get(ART) == -1);
        reject(SIT);
        step(PICK+item);
        CHECK(get(HELD) == item+1 && get(PLACED) == mask);
        reject(PICK+item);
        for (int k = 0; k < j; k++) reject(SEAT+seat[order[k]]);
        for (int k = j+1; k < 4; k++) {
            step(SEAT+seat[order[k]]);
            CHECK(*line() && get(STAGE) == 4 && get(HELD) == item+1 && get(PLACED) == mask);
            wrong++;
        }
        if (!j && attempts < 4) {
            reload();
            step(8);
            reject(SEAT+seat[item]);
            step(0);
            CHECK(get(HELD) == item+1 && get(PLACED) == mask);
        }
        step(SEAT+seat[item]);
        mask |= bit;
        CHECK(get(STAGE) == 5 && get(ART) == 277+item && get(PLACED) == mask);
        CHECK(*line() && *table_note());
        reject(PICK+item);
        reject(SEAT+seat[item]);
        step(SET_TABLE);
        CHECK(!get(HELD) && get(PLACED) == mask);
        reject(PICK+item);
    }
    CHECK(mask == 15);
}

static void visits(void)
{
    CHECK(!get(VISITS) && get(ART) == 287);
    step(VIEW+1);
    step(KNOCK+1);
    CHECK(!get(VISITS));
    step(VIEW);
    int first = recorded;
    for (int i = 0; i < 7; i++) {
        step(KNOCK+1);
        CHECK(get(VISITS) == i+1 && get(PLACED) == 15);
        CHECK(*line() && !strcmp(line(), table_note()));
        CHECK(get(ART) == 281 || (get(ART) >= 285 && get(ART) <= 288));
        for (int j = 0; j < i; j++) CHECK(strcmp(line(), trace[first+j].words));
    }
    step(KNOCK+1);
    CHECK(get(VISITS) == 1 && !strcmp(line(), trace[first].words));
}

static void route(int pilot, int quiet, const int order[4])
{
    arrive(pilot);
    for (int i = PLANK; i < SECTION; i++) reject(i);
    if (order[0] & 1) {
        step(SAIL_AGAIN);
        if (!allowed(SAIL+3)) step(TURN_TIDE);
        step(SAIL+3);
        CHECK(get(PIER_NO) == 4);
    }
    int ferry = get(FERRY), pier = get(PIER_NO), visited = get(VISITED);
    step(INVITE);
    CHECK(get(STAGE) == 1 && get(ART) == 273+pilot && !get(ROOM) && !get(VIEWPOINT));
    reject(INVITE); reject(SET_TABLE); reject(LOOK_GLASS);
    step(PLANK);
    CHECK(get(STAGE) == 2 && get(ART) == 275);
    step(LOOK_GLASS);
    CHECK(get(STAGE) == 3 && get(ART) == 276);
    step(SET_TABLE);
    set_places(order);
    reject(ANSWER); reject(LEAVE_DARK); reject(TAP_GLASS);
    step(SIT);
    CHECK(get(STAGE) == 6 && get(ART) == 281 && *line());
    reject(ANSWER); reject(LEAVE_DARK); reject(TAP_GLASS);
    step(SIT);
    CHECK(get(STAGE) == 7 && get(ART) == 282);
    reject(SIT); reject(ANSWER); reject(RETURN_TABLE);
    step(quiet ? LEAVE_DARK : TAP_GLASS);
    CHECK(get(STAGE) == 8+quiet && get(ART) == 283+quiet);
    reject(LEAVE_DARK); reject(TAP_GLASS);
    if (quiet) {
        reject(ANSWER);
        step(AWAY_BASE+1);
        CHECK(get(QUIET) == 1);
        if (attempts < 4) {
            reload();
            step(8); step(AWAY_BASE+7); step(0);
            CHECK(get(QUIET) == 1);
        }
        step(WAIT);
        CHECK(get(QUIET) == 1);
        step(AWAY_BASE+1);
        CHECK(get(QUIET) == 2);
        reject(ANSWER);
        step(AWAY_BASE + (order[3] ? 1 : AWAY_MAX));
        CHECK(get(QUIET) == 3);
    }
    step(ANSWER);
    CHECK(get(STAGE) == 10+quiet && get(ART) == 285+quiet && *table_note());
    reject(ANSWER); reject(INVITE);
    step(RETURN_TABLE);
    CHECK(get(STAGE) == 12+quiet);
    CHECK(get(FERRY) == ferry && get(PIER_NO) == pier && get(VISITED) == visited);
    reject(RETURN_TABLE); reject(INVITE);
    step(8); step(0);
    CHECK(get(STAGE) == 12+quiet && get(PLACED) == 15);
    if (attempts % 48 < 2) visits();
    compare();
    attempts++;
}

/* Play a different first night, then answer the bell in only one timeline.
 * Keep the bridge, key, ferry and object orders fixed. The blanket and
 * telephone must remember different things even at identical seats. */
static void first_night(void)
{
    const int order[] = {0, 1, 2, 3};
    char earlier[5][512];
    for (int other = 0; other < 2; other++) {
        arrive(0);
        if (other) {
            CHECK(new_game());
            for (int i = 0; i < start; i++) {
                int cmd = tape[12+2*i] + 256*tape[13+2*i];
                if (i && cmd == USE && tape[10+2*i] + 256*tape[11+2*i] == REST)
                    cmd = VIEW+4;
                if (cmd == CHAIR && (get(FLAGS_NOW) & CLOSED)) CHECK(play(WAIT) == 1);
                CHECK(play(cmd) == 1);
            }
            CHECK(play(AWAY_BASE+480) == 1 && play(KNOCK+2) == 1);
            start = get(CURSOR);
            recorded = 0;
            snapshot();
        }
        CHECK((get(FLAGS_NOW) & (KEPT|SAW)) == (other ? SAW : KEPT));
        CHECK(!!(get(FLAGS_NOW) & BELL_ANSWER) == other);
        step(INVITE); step(PLANK); step(LOOK_GLASS); step(SET_TABLE);
        set_places(order);
        step(SIT);
        step(SIT);
        int seen = 0;
        for (int i = 0; i < recorded; i++) {
            if (trace[i].stage != 5 && trace[i].stage != 7) continue;
            int k = trace[i].stage == 5 ? trace[i].held - 1 : 4;
            CHECK(k >= 0 && k <= 4);
            seen |= 1 << k;
            if (!other) strcpy(earlier[k], trace[i].words);
            else CHECK(!!strcmp(earlier[k], trace[i].words) == (k == 0 || k >= 3));
        }
        CHECK(seen == 31);
        compare();
    }
}

int main(void)
{
    CHECK(new_game());
    for (int i = INVITE; i < SECTION; i++) reject(i);
    for (int pilot = 0; pilot < 2; pilot++)
        for (int a = 0; a < 4; a++) for (int b = 0; b < 4; b++) if (a != b)
            for (int c = 0; c < 4; c++) if (c != a && c != b) {
                const int order[] = {a, b, c, 6-a-b-c};
                for (int quiet = 0; quiet < 2; quiet++) route(pilot, quiet, order);
            }
    CHECK(attempts == 96 && wrong == 576);
    first_night();
    printf("Fourth Place passed. %d routes plus two first-night histories, both v7 endings, "
           "all 24 orders, %d mismatches, onward sailing, both replies, split absences, "
           "seven visits, v8 replay, %d recalled turns and rollback.\n", attempts, wrong, checked);
    return 0;
}
