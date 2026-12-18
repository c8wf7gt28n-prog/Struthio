/*
 * evening_dump.c — the scripted first evening, natively, with the real
 * renderer: every frame the core asks for is written as a P4 PBM, and one line
 * per frame (local time, redraw kind, art_slot, caption) goes to stdout.
 *
 * The same script the browser run follows (test/sim_evening.js): a life begun
 * at 10:00 with the owner's hour 21; the stand at 20:55; lifted at her hour
 * (the door); a 2 s hold let go (no tick); a 3.2 s hold (tick, far glass);
 * let go; a second hold (near glass) kept until she pauses and turns; put
 * down; the next morning on the stand and lifted; face-down in her hour on
 * night two; 31 days in a drawer at 0 lux; lifted after.
 *
 *   make evening          writes the frames as PBM in build/evening
 *   ./build/evening_dump DIR
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "../core/kas.h"

#define FAIL(...) do { printf("FAIL %s:%d: ", __FILE__, __LINE__); \
                       printf(__VA_ARGS__); printf("\n"); exit(1); } while (0)

static kas_state *S;
static kas_input  in;
static uint32_t   ms = 1000;
static uint32_t   t0;            /* unix_s at 10:00 local on the first day */
static uint32_t   now;           /* unix_s */
static unsigned   nframe, nticks;
static const char *dir;
static const char *label = "";

static const int16_t TZ = 60;    /* Berlin in December */

static void room(void)
{
    uint32_t mod = ((now + (uint32_t)(TZ * 60)) / 60u) % 1440u;
    uint32_t h = mod / 60u;
    uint16_t l = h < 7u ? 0u : h < 9u ? 120u : h < 17u ? 500u : 120u;
    in.face_lux = in.face_down ? 0u : l;
    in.back_lux = in.lifted ? (uint16_t)(l / 10u) : l;
}

static void dump(const kas_output *o)
{
    static const char *kinds[] = { "", "partial", "full", "flash" };
    kas_debug d;
    char path[512];
    uint32_t mod = ((now + (uint32_t)(TZ * 60)) / 60u) % 1440u;
    uint32_t sec = (now + (uint32_t)(TZ * 60)) % 60u;
    FILE *f;

    kas_debug_get(S, &d);
    nframe++;
    printf("%03u day %2u %02u:%02u:%02u %-7s view %u  [%s] %s%s%s\n", nframe, d.local_day,
           mod / 60u, mod % 60u, sec, kinds[o->redraw & 3], d.view, label, d.art_slot,
           d.caption[0] ? "  | caption: " : "", d.caption);
    if (!dir)
        return;
    snprintf(path, sizeof path, "%s/f%03u.pbm", dir, nframe);
    f = fopen(path, "wb");
    if (!f)
        FAIL("cannot write %s", path);
    fprintf(f, "P4\n%d %d\n", KAS_W, KAS_H);
    fwrite(kas_fb(S), 1, KAS_FB_BYTES, f);
    fclose(f);
}

/* One step at the current time and ms. */
static kas_output step(void)
{
    kas_output o;
    in.unix_s = now;
    in.tz_min = TZ;
    in.ms = ms;
    room();
    o = kas_step(S, &in);
    in.knocks = 0;
    if (o.tick)
        nticks++;
    if (o.redraw)
        dump(&o);
    return o;
}

/* Real time passes: ms and the clock together, in steps of every ms. */
static void wait_ms(uint32_t span, uint32_t every)
{
    for (uint32_t t = 0; t < span; t += every) {
        ms += every;
        if ((ms % 1000u) < every)
            now++;
        step();
    }
}

/* The clock skips ahead (the harness steps the gap five minutes apart, on the
 * stand, as the device would wake on its own). */
static void skip_to(uint32_t target)
{
    while (now + 300u < target) {
        now += 300u;
        ms += 100u;
        step();
    }
    now = target;
    ms += 100u;
    step();
}

static uint32_t local_at(uint32_t day, uint32_t hh, uint32_t mm)
{
    return t0 + day * 86400u + (hh * 60u + mm) * 60u - 10u * 3600u;
}

int main(int argc, char **argv)
{
    static uint8_t blob[KAS_STATE_BYTES];
    kas_debug d;
    kas_energy e;

    dir = argc > 1 ? argv[1] : 0;
    S = (kas_state *)(void *)blob;
    if (kas_state_size() > sizeof blob)
        FAIL("state too big");
    t0 = 1797411600u;   /* 2026-12-16 09:00 UTC = 10:00 Berlin */
    now = t0;
    kas_init(S, 20261216u, 21u);
    label = "begin";
    step();
    wait_ms(4000, 100);

    label = "20:55 stand";
    skip_to(local_at(0, 20, 55));
    label = "to her hour";
    skip_to(local_at(0, 21, 5));
    kas_debug_get(S, &d);
    printf("     at 21:05: place %u activity %u\n", d.place, d.activity);

    label = "lift";
    in.lifted = 1;
    wait_ms(1500, 100);
    label = "hold 2 s";
    in.pad = 1;
    wait_ms(2000, 100);
    in.pad = 0;
    label = "let go";
    wait_ms(1500, 100);
    if (nticks)
        FAIL("a 2 s hold ticked");
    label = "hold 3.2 s";
    in.pad = 1;
    wait_ms(3200, 100);
    if (nticks != 1)
        FAIL("no tick at 3 s");
    wait_ms(1500, 100);
    label = "let go";
    in.pad = 0;
    wait_ms(1500, 100);
    label = "hold near";
    in.pad = 1;
    for (int i = 0; i < 1200; i++) {
        wait_ms(100, 100);
        kas_debug_get(S, &d);
        if (d.turning == 0 && i > 40 && strstr(d.art_slot, "door"))
            break;          /* turned, covered, back to the door */
    }
    in.pad = 0;
    label = "let go";
    wait_ms(1500, 100);
    label = "put down";
    in.lifted = 0;
    wait_ms(12000, 500);

    label = "next morning";
    skip_to(local_at(1, 7, 40));
    label = "lift morning";
    in.lifted = 1;
    wait_ms(2000, 100);
    in.lifted = 0;
    label = "put down";
    wait_ms(12000, 500);

    label = "night two";
    skip_to(local_at(1, 21, 5));
    label = "face-down";
    in.face_down = 1;
    wait_ms(12000, 500);
    skip_to(local_at(1, 21, 20));
    in.face_down = 0;
    label = "after face-down";
    wait_ms(2000, 500);
    label = "lift";
    in.lifted = 1;
    wait_ms(2000, 100);
    in.lifted = 0;
    label = "put down";
    wait_ms(12000, 500);

    label = "drawer";
    kas_energy_get(S, &e);
    printf("     into the drawer: store %d uAh\n", e.store_uah);
    {
        /* the drawer: 0 lux on both sides, 31 days, stepped every 5 minutes */
        uint32_t end = local_at(33, 10, 0);   /* 21:20 on day 2 to 10:00 31 days on */
        while (now + 300u < end) {
            now += 300u;
            ms += 100u;
            in.unix_s = now;
            in.tz_min = TZ;
            in.ms = ms;
            in.face_lux = 0;
            in.back_lux = 0;
            kas_output o = kas_step(S, &in);
            if (o.redraw)
                dump(&o);
        }
        now = end;
    }
    kas_energy_get(S, &e);
    printf("     out of the drawer: store %d uAh\n", e.store_uah);
    label = "out";
    wait_ms(3000, 500);
    label = "lift";
    in.lifted = 1;
    wait_ms(2000, 100);

    if (!kas_valid(S))
        FAIL("state not valid");
    printf("evening: %u frames, %u ticks, %u record entries\n", nframe, nticks, kas_record_count(S));
    for (uint16_t i = 0; i < kas_record_count(S); i++) {
        kas_rec r;
        kas_record_get(S, i, &r);
        uint32_t loc = r.unix_s + (uint32_t)(TZ * 60);
        printf("  record %u: day +%u %02u:%02u kind %u place %u glass %u value %u\n", i,
               (loc - (t0 + 3600u - 36000u)) / 86400u, (loc / 3600u) % 24u, (loc / 60u) % 60u,
               r.kind, r.place, r.glass, r.value);
    }
    return 0;
}
