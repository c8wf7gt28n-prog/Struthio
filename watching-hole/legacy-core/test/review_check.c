/*
 * review_check.c — the code review's own checks (test/review_code.md).
 *
 * Built natively with the life and the real renderer, best under
 * -fsanitize=address,undefined. Modes:
 *   det FILE     a scripted eight days (lifts, both glasses, a catch chance,
 *                knocks, face-down, the clock lost mid-glass, a drawer, a long
 *                unseen gap, a time-zone change) run three ways: clean buffer,
 *                garbage-filled buffer and dirtied stack, and a save/restore
 *                into a fresh garbage buffer every 97 steps. Every output, every
 *                frame and the whole state must agree at every step. Writes the
 *                inputs to FILE for test/review_wasm.js and prints one digest.
 *   valid        checksum coverage and refusal of corrupted blobs
 *   time         catch-up cost: one step over 365 days, 120 days in five-minute
 *                slices (as sim.js does), and a clock that jumps to 2106
 *   energy LUX   four days at LUX on the back 08:00-16:00 with a look each
 *                evening; prints the books for test/review_energy.py
 *   render       caption, page and font bounds, and random scenes through the
 *                real renderer
 *   long         400 days, looks every third evening, bright and dark spells
 *   forge        a blob with a recomputed checksum and an out-of-range ring
 *                index: kas_valid accepts it (expected to fail under ASan)
 *   msreset      a restart (ms from zero) during the grace flash
 *   clockback    a clock that comes back years early but not zero
 *
 * Not part of `make test`. Build line in test/review_code.md.
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include "../core/kas.h"
#include "../core/scene.h"
#include "../core/state.h"
#include "../core/util.h"
#include "../core/font.h"

#define CHECK(c) do { if (!(c)) { fprintf(stderr, "FAIL %s:%d: %s\n", __FILE__, __LINE__, #c); exit(1); } } while (0)

#define DAY0_0000 1797379200u   /* 2026-12-16 00:00 UTC */

/* ---- FNV-1a ------------------------------------------------------------------- */
static uint32_t fnv(uint32_t h, const void *p, size_t n)
{
    const uint8_t *b = p;
    for (size_t i = 0; i < n; i++) { h ^= b[i]; h *= 16777619u; }
    return h;
}

/* ---- A scripted life ------------------------------------------------------------ */
typedef struct ev {
    uint32_t unix_s; int32_t tz; uint32_t ms;
    uint32_t lifted, face_down, pad, knocks, face, back;
} ev;

typedef struct script {
    ev *v; size_t n, cap;
    uint64_t real_ms;   /* real ms since the first step */
    uint32_t unix;      /* wall clock */
    int32_t tz;
    int lifted, fd, pad, drawer, lost;
    uint32_t knocks, back;
} script;

static uint32_t local_min(const script *k)
{
    return (uint32_t)((((int64_t)k->unix + k->tz * 60) / 60) % 1440);
}

static void emit(script *k)
{
    ev e;
    uint32_t lm = local_min(k);
    if (k->n == k->cap) {
        k->cap = k->cap ? 2 * k->cap : 4096;
        k->v = realloc(k->v, k->cap * sizeof *k->v);
        CHECK(k->v != NULL);
    }
    e.unix_s = k->lost ? 0u : k->unix;
    e.tz = k->tz;
    e.ms = (uint32_t)(1000u + k->real_ms);
    e.lifted = (uint32_t)k->lifted;
    e.face_down = (uint32_t)k->fd;
    e.pad = (uint32_t)k->pad;
    e.knocks = k->knocks;
    e.face = (!k->drawer && !k->fd && lm >= 420 && lm < 1380) ? 150u : 0u;
    e.back = (!k->drawer && lm >= 480 && lm < 960) ? k->back : 0u;
    k->knocks = 0;
    k->v[k->n++] = e;
}

static void tick_ms(script *k, uint32_t dt)
{
    uint64_t before = k->real_ms / 1000u;
    k->real_ms += dt;
    k->unix += (uint32_t)(k->real_ms / 1000u - before);
}

static void run(script *k, uint32_t total, uint32_t dt)
{
    for (uint32_t t = 0; t < total; t += dt) { tick_ms(k, dt); emit(k); }
}

/* minute steps until local hh:mm of day d (0 = 2026-12-16) */
static void until(script *k, uint32_t d, uint32_t hh, uint32_t mm)
{
    uint32_t target = DAY0_0000 + d * 86400u + hh * 3600u + mm * 60u - (uint32_t)(k->tz * 60);
    while (k->unix + 60u <= target) { tick_ms(k, 60000u); emit(k); }
    if (k->unix < target) { tick_ms(k, (target - k->unix) * 1000u); emit(k); }
}

static void hold(script *k, uint32_t ms)
{
    k->pad = 1; run(k, ms, 100);
    k->pad = 0; run(k, 1000, 100);
}

static void look(script *k, uint32_t far_ms, uint32_t near_ms)
{
    k->lifted = 1; run(k, 1000, 100);
    hold(k, 3000 + far_ms);
    hold(k, 3000 + near_ms);
    k->lifted = 0; run(k, 11000, 500);
}

static script build_script(void)
{
    script k;
    memset(&k, 0, sizeof k);
    k.unix = DAY0_0000 + 7u * 3600u;
    k.back = 500;
    emit(&k);
    /* day 0: the first evening, a long near hold (she may turn), a knock */
    until(&k, 0, 21, 5);
    k.lifted = 1; run(&k, 1000, 100);
    hold(&k, 3000 + 5000);
    k.pad = 1; run(&k, 3000 + 25000, 100);
    k.knocks = 1; run(&k, 2000, 100);
    k.pad = 0; run(&k, 1000, 100);
    k.lifted = 0; run(&k, 11000, 500);
    until(&k, 0, 22, 10);
    look(&k, 2000, 2000);                       /* the map hour: a lean */
    /* day 1, 200 lux: face-down in her hour, then a lift, a hold let go at 2 s */
    k.back = 200;
    until(&k, 1, 21, 10);
    k.fd = 1; run(&k, 15000, 500); k.fd = 0; run(&k, 2000, 500);
    k.lifted = 1; run(&k, 1000, 100);
    k.pad = 1; run(&k, 2000, 100); k.pad = 0; run(&k, 1000, 100);
    hold(&k, 3000 + 4000);
    k.lifted = 0; run(&k, 11000, 500);
    /* day 2: the clock lost under a held glass */
    k.back = 500;
    until(&k, 2, 21, 5);
    k.lifted = 1; run(&k, 1000, 100);
    k.pad = 1; run(&k, 4000, 100);
    k.lost = 1; run(&k, 5000, 100);
    k.lost = 0; run(&k, 2000, 100);
    k.pad = 0; run(&k, 1000, 100);
    k.lifted = 0; run(&k, 11000, 500);
    until(&k, 2, 23, 30);
    look(&k, 3000, 3000);                       /* her bed */
    /* day 3: a drawer from 10:00 for three days, one jump */
    until(&k, 3, 10, 0);
    k.drawer = 1; run(&k, 20u * 60000u, 60000u);
    tick_ms(&k, 3u * 86400000u); emit(&k);
    run(&k, 60u * 60000u, 60000u);
    k.drawer = 0;
    /* day 6: a lit gap of 40 minutes (unseen), a tz change, knocks 2 and 3 */
    until(&k, 6, 11, 0);
    tick_ms(&k, 40u * 60000u); emit(&k);
    until(&k, 6, 12, 0);
    k.tz = 60;
    until(&k, 6, 21, 5);
    k.lifted = 1; run(&k, 1000, 100);
    k.knocks = 2; run(&k, 3000, 100);
    k.knocks = 3; run(&k, 3000, 100);
    hold(&k, 3000 + 6000);
    k.lifted = 0; run(&k, 11000, 500);
    until(&k, 7, 23, 59);
    return k;
}

static kas_input to_input(const ev *e)
{
    kas_input in;
    memset(&in, 0, sizeof in);
    in.unix_s = e->unix_s; in.tz_min = (int16_t)e->tz; in.ms = e->ms;
    in.lifted = (uint8_t)e->lifted; in.face_down = (uint8_t)e->face_down;
    in.pad = (uint8_t)e->pad; in.knocks = (uint8_t)e->knocks;
    in.face_lux = (uint16_t)e->face; in.back_lux = (uint16_t)e->back;
    return in;
}

static uint32_t pack(kas_output o)
{
    return (uint32_t)o.redraw | (uint32_t)(o.tick ? 1u : 0u) << 8 | (uint32_t)(o.listening ? 1u : 0u) << 9;
}

static kas_state *fresh(int fill)
{
    kas_state *s = malloc(KAS_STATE_BYTES);
    CHECK(s != NULL);
    memset(s, fill, KAS_STATE_BYTES);
    return s;
}

static void dirty_stack(void)
{
    volatile uint8_t junk[65536];
    for (size_t i = 0; i < sizeof junk; i++) junk[i] = (uint8_t)(0x5A ^ i);
}

static int mode_det(const char *path)
{
    script k = build_script();
    size_t n = kas_state_size();
    kas_state *a = fresh(0x00), *b = fresh(0xA5), *c = fresh(0x3C);
    uint32_t h = 2166136261u, redraws = 0, ticks = 0, recs;
    FILE *f;

    kas_init(a, 0xC0FFEEu, 21); kas_init(b, 0xC0FFEEu, 21); kas_init(c, 0xC0FFEEu, 21);
    CHECK(memcmp(a, b, n) == 0 && memcmp(a, c, n) == 0);
    for (size_t i = 0; i < k.n; i++) {
        kas_input in = to_input(&k.v[i]);
        uint32_t oa, ob, oc;
        oa = pack(kas_step(a, &in));
        dirty_stack();
        ob = pack(kas_step(b, &in));
        if (i % 97u == 0u) {                    /* save, power off, restore elsewhere */
            kas_state *c2 = fresh(0xFF);
            memcpy(c2, c, n);
            free(c);
            c = c2;
            CHECK(kas_valid(c));
        }
        oc = pack(kas_step(c, &in));
        CHECK(oa == ob && oa == oc);
        CHECK(memcmp(a, b, n) == 0);
        CHECK(memcmp(a, c, n) == 0);
        h = fnv(h, &oa, 4);
        if (oa & 255u) { h = fnv(h, kas_fb(a), KAS_FB_BYTES); redraws++; }
        if (oa & 256u) ticks++;
    }
    recs = kas_record_count(a);
    h = fnv(h, a, n);
    printf("det: %zu steps, %u redraws, %u ticks, %u records; three runs identical at every step\n",
           k.n, redraws, ticks, recs);
    for (uint16_t i = 0; i < recs; i++) {
        kas_rec r;
        kas_record_get(a, i, &r);
        printf("  record %u: unix %u kind %u place %u glass %u value %u\n", i, r.unix_s, r.kind, r.place, r.glass, r.value);
    }
    printf("det digest %08x\n", h);
    if (path) {
        f = fopen(path, "wb");
        CHECK(f != NULL);
        for (size_t i = 0; i < k.n; i++) {
            uint32_t w[9] = { k.v[i].unix_s, (uint32_t)k.v[i].tz, k.v[i].ms, k.v[i].lifted, k.v[i].face_down,
                              k.v[i].pad, k.v[i].knocks, k.v[i].face, k.v[i].back };
            CHECK(fwrite(w, sizeof w, 1, f) == 1);
        }
        fclose(f);
    }
    free(a); free(b); free(c); free(k.v);
    return 0;
}

/* ---- Checksum and refusal ---------------------------------------------------------- */
static int mode_valid(void)
{
    script k = build_script();
    size_t n = kas_state_size(), flips = 0, refused = 0;
    kas_state *s = fresh(0);
    uint8_t *raw = (uint8_t *)s;
    kas_input in;
    kas_output o;
    uint32_t keep;

    kas_init(s, 7, 21);
    for (size_t i = 0; i < k.n / 2; i++) { in = to_input(&k.v[i]); kas_step(s, &in); }
    CHECK(kas_valid(s));
    /* every byte outside the frame, every 7th byte of the frame, one bit each */
    for (size_t i = 0; i < n; i += (i < n - KAS_FB_BYTES) ? 1u : 7u) {
        for (unsigned bit = 0; bit < 8; bit += 3) {
            raw[i] ^= (uint8_t)(1u << bit);
            flips++;
            if (!kas_valid(s)) refused++;
            raw[i] ^= (uint8_t)(1u << bit);
        }
    }
    CHECK(kas_valid(s));
    printf("valid: %zu single-bit corruptions across the %zu-byte state, %zu refused\n", flips, n, refused);
    CHECK(flips == refused);
    /* two bytes changed together */
    raw[300] ^= 0x01; raw[40000] ^= 0x80;
    CHECK(!kas_valid(s));
    raw[300] ^= 0x01; raw[40000] ^= 0x80;
    /* a zeroed blob, a blob of another version, a blob of another size */
    keep = s->version; s->version = 2; CHECK(!kas_valid(s)); s->version = keep;
    keep = s->size; s->size = keep - 4; CHECK(!kas_valid(s)); s->size = keep;
    CHECK(kas_valid(s));
    /* kas_step itself checks only the magic: a corrupted blob still runs */
    raw[n - 1] ^= 0xFF;
    CHECK(!kas_valid(s));
    in = to_input(&k.v[k.n / 2]);
    o = kas_step(s, &in);
    printf("valid: kas_step ran a blob that kas_valid refuses (redraw %u) and re-signed it: kas_valid now %d\n",
           o.redraw, kas_valid(s));
    memset(s, 0, n);
    CHECK(!kas_valid(s));
    o = kas_step(s, &in);
    CHECK(o.redraw == 0);
    free(s); free(k.v);
    return 0;
}

/* ---- Catch-up cost ------------------------------------------------------------------ */
static double now_s(void)
{
    struct timespec ts;
    timespec_get(&ts, TIME_UTC);
    return (double)ts.tv_sec + (double)ts.tv_nsec * 1e-9;
}

static int mode_time(void)
{
    kas_state *s = fresh(0);
    kas_input in;
    kas_output o;
    double t0, t;
    uint32_t life0, start = DAY0_0000 + 10u * 3600u;

    memset(&in, 0, sizeof in);
    kas_init(s, 9, 21);
    in.unix_s = start; in.ms = 1000; in.face_lux = 150; in.back_lux = 300;
    kas_step(s, &in);
    life0 = s->clk.life_min;
    in.unix_s = start + 365u * 86400u; in.ms = 2000;
    t0 = now_s();
    o = kas_step(s, &in);
    t = now_s() - t0;
    printf("time: one step over a 365-day gap: %u minutes lived in %.3f s (%.0f ns a minute), redraw %u, valid %d\n",
           s->clk.life_min - life0, t, t * 1e9 / (s->clk.life_min - life0), o.redraw, kas_valid(s));

    /* 120 days in 300 s slices, as sim.js catches up an unseen tab */
    kas_init(s, 9, 21);
    in.unix_s = start; in.ms = 1000;
    kas_step(s, &in);
    t0 = now_s();
    for (uint32_t i = 1; i <= 120u * 288u; i++) {
        uint32_t lm;
        in.unix_s = start + i * 300u;
        lm = (in.unix_s / 60u) % 1440u;
        in.face_lux = (lm >= 420u && lm < 1380u) ? 150 : 0;
        in.back_lux = (lm >= 480u && lm < 960u) ? 300 : 0;
        kas_step(s, &in);
    }
    t = now_s() - t0;
    printf("time: 120 days in 34,560 five-minute steps: %.3f s (%.1f us a step), walk day %u\n",
           t, t * 1e6 / 34560.0, (unsigned)s->her.lit_day);

    /* a clock that jumps to the end of uint32 time */
    kas_init(s, 9, 21);
    in.unix_s = start; in.ms = 1000;
    kas_step(s, &in);
    life0 = s->clk.life_min;
    in.unix_s = 0xFFFFFFFFu; in.ms = 2000;
    t0 = now_s();
    kas_step(s, &in);
    t = now_s() - t0;
    printf("time: a clock that jumps from 2026 to 2106: %u minutes lived in one step, %.2f s\n",
           s->clk.life_min - life0, t);
    free(s);
    return 0;
}

/* ---- The books ---------------------------------------------------------------------- */
static int mode_energy(uint32_t lux)
{
    script k;
    kas_state *s = fresh(0);
    unsigned kinds[4] = { 0, 0, 0, 0 };
    size_t done = 0;

    memset(&k, 0, sizeof k);
    k.unix = DAY0_0000 + 7u * 3600u;
    k.back = lux;
    emit(&k);
    kas_init(s, 7, 21);
    printf("lux %u\n", lux);
    for (uint32_t d = 0; d < 4; d++) {
        if (d > 0) until(&k, d, 0, 0);
        /* the books are set by the step that reaches midnight; count from it */
        for (; done + 1 < k.n; done++) {
            kas_input in = to_input(&k.v[done]);
            kas_output o = kas_step(s, &in);
            kinds[o.redraw]++;
        }
        memset(kinds, 0, sizeof kinds);
        {
            kas_input in = to_input(&k.v[done++]);
            kas_output o = kas_step(s, &in);
            kinds[o.redraw]++;
        }
        printf("day %u start store %d budget %d cover %d walk %d look %d yest_in %d\n", d, s->en.store,
               s->en.budget, s->en.cover, s->en.walk, s->en.look, s->en.yest_in);
        until(&k, d, 21, 5);
        look(&k, 4000, 4000);
        until(&k, d, 23, 59);
        for (; done < k.n; done++) {
            kas_input in = to_input(&k.v[done]);
            kas_output o = kas_step(s, &in);
            kinds[o.redraw]++;
        }
        {
            kas_energy e;
            kas_energy_get(s, &e);
            printf("day %u end in %d out %d changes %u partial %u full %u flash %u store %d\n", d,
                   e.today_in_uah, e.today_out_uah, e.today_changes, kinds[1], kinds[2], kinds[3], e.store_uah);
        }
    }
    free(s); free(k.v);
    return 0;
}

/* ---- The renderer's bounds ------------------------------------------------------------ */
static uint32_t rng = 0x1234567u;
static uint32_t rnd(void) { rng ^= rng << 13; rng ^= rng >> 17; rng ^= rng << 5; return rng; }

/* sc's caption broken as scene.c's caption() does: 1 if it all fits in two lines */
static int caption_fits(const char *s)
{
    int n = 0;
    while (s && *s && n < 2) {
        const char *e = s, *brk = 0;
        while (*e && *e != '\n') {
            if (*e == ' ' && kas_text_glyphs(s, (int)(e - s)) <= 42) brk = e;
            e++;
        }
        if (kas_text_glyphs(s, (int)(e - s)) > 42) {
            if (brk && brk > s) e = brk;
            else { const char *c = s; while (*c && kas_text_glyphs(s, (int)(c - s)) < 42) c++; e = c; }
        }
        n++;
        s = e;
        while (*s == ' ' || *s == '\n') s++;
    }
    return !(s && *s);
}

static int mode_render(void)
{
    static uint8_t fb[KAS_FB_BYTES];
    static char big[600];
    kas_state *s = fresh(0);
    char cap[KAS_CAP_BYTES];
    static const uint8_t args[] = { 0, 1, 7, 21, 73, 77, 99, 100, 255 };
    unsigned bad = 0, renders = 0;
    kas_scene sc;

    kas_init(s, 1, 21);
    for (uint8_t hh = 0; hh < 24; hh++) {
        s->her.her_hour = hh;
        for (uint8_t l = 1; l < LN_COUNT; l++)
            for (size_t a = 0; a < sizeof args; a++) {
                her_caption(s, l, args[a], cap);
                CHECK(strlen(cap) < KAS_CAP_BYTES);
                if (!caption_fits(cap)) { printf("  caption needs 3 lines: \"%s\"\n", cap); bad++; }
            }
    }
    printf("render: every line, every hour word, args 0..255: %u captions would lose text\n", bad);
    /* the lines through the real renderer */
    memset(&sc, 0, sizeof sc);
    sc.view = V_DOOR; sc.place = P_WASH_ROOM;
    for (uint8_t l = 1; l < LN_COUNT; l++) {
        her_caption(s, l, 77, cap);
        sc.caption = cap;
        kas_scene_render(fb, &sc); renders++;
    }
    /* pages, and the watch book with four looks of the widest kind */
    for (uint8_t p = 1; p < PG_COUNT; p++) {
        const char *t = kas_page_text(p);
        unsigned lines = 1, col = 0, maxcol = 0;
        for (; *t; t++) { if (*t == '\n') { lines++; col = 0; } else if (++col > maxcol) maxcol = col; }
        printf("  page %u: %u lines, widest %u\n", p, lines, maxcol);
        CHECK(lines <= 6 && maxcol <= 30);
    }
    s->clk.dated = 1;
    for (int i = 0; i < 8; i++) {
        s->clk.now = 1797467100u + (uint32_t)i * 86400u;   /* 21:05 */
        rec_add(s, KAS_REC_LOOK, P_WASH_ROOM, 1, 255);
        rec_add(s, KAS_REC_CAUGHT, P_WASH_ROOM, 1, 255);
    }
    {
        kas_sv sv; char page[KAS_PAGE_BYTES], art[KAS_ART_BYTES];
        unsigned lines = 1, col = 0, maxcol = 0;
        memset(&sv, 0, sizeof sv); memset(page, 0, sizeof page); memset(art, 0, sizeof art);
        her_scene_glass(s, V_BOOK, P_WATCH_DESK, 0, 0, &sv, page, art);
        for (const char *t = page; *t; t++) { if (*t == '\n') { lines++; col = 0; } else if (++col > maxcol) maxcol = col; }
        printf("  watch book with caught looks held 255 s: %u lines, widest %u, %zu bytes of %u\n",
               lines, maxcol, strlen(page), KAS_PAGE_BYTES);
        CHECK(lines <= 6 && maxcol <= 30);
        memset(&sc, 0, sizeof sc);
        sc.view = V_BOOK; sc.place = P_WATCH_DESK; sc.page = page;
        kas_scene_render(fb, &sc); renders++;
    }
    /* random scenes, fields out of range, long and broken text */
    for (size_t i = 0; i + 1 < sizeof big; i++) big[i] = (char)(rnd() % 3u == 0u ? 0xE2 : 'A' + rnd() % 26u);
    big[sizeof big - 1] = 0;
    for (int i = 0; i < 400; i++) {
        memset(&sc, 0, sizeof sc);
        sc.view = (uint8_t)(rnd() % 9u); sc.place = (uint8_t)(rnd() % 18u);
        sc.pose = (uint8_t)(rnd() % 12u); sc.dress = (uint8_t)(rnd() % 5u);
        sc.her_x = (int16_t)(rnd() & 1u ? (int32_t)(rnd() % 65536u) - 32768 : 0);
        sc.her_y = (int16_t)(rnd() & 1u ? (int32_t)(rnd() % 65536u) - 32768 : 0);
        sc.facing = (uint8_t)(rnd() % 5u); sc.frost = (uint8_t)rnd();
        sc.fx = (uint16_t)rnd(); sc.night = (uint8_t)(rnd() & 1u); sc.tally_count = (uint8_t)rnd();
        sc.caption = rnd() & 1u ? big + rnd() % 500u : 0;
        sc.page = rnd() & 1u ? big + rnd() % 400u : 0;
        sc.stamp = rnd() % 4u == 0u ? big + rnd() % 590u : 0;
        kas_scene_render(fb, &sc); renders++;
    }
    printf("render: %u frames through the real renderer, random fields and text, no fault\n", renders);
    free(s);
    return bad ? 1 : 0;
}

/* ---- A long life ------------------------------------------------------------------------ */
static int mode_long(void)
{
    script k;
    kas_state *s = fresh(0);
    size_t done = 0;
    int32_t lo = 0x7FFFFFFF, hi = 0;

    memset(&k, 0, sizeof k);
    k.unix = DAY0_0000 + 7u * 3600u;
    k.back = 500;
    emit(&k);
    kas_init(s, 11, 21);
    for (uint32_t d = 0; d < 400; d++) {
        uint32_t m;
        k.back = d % 50u < 10u ? 65535u : d % 50u < 20u ? 0u : 200u + 100u * (d % 4u);
        k.drawer = d % 50u >= 40u;
        for (m = 0; m < 1440; m += 15) {
            uint32_t target = DAY0_0000 + d * 86400u + m * 60u;
            if (k.unix < target) { tick_ms(&k, (target - k.unix) * 1000u); emit(&k); }
            if (d % 3u == 0u && m == 21u * 60u + 15u && !k.drawer) look(&k, 3000, 5000);
        }
        for (; done < k.n; done++) {
            kas_input in = to_input(&k.v[done]);
            kas_step(s, &in);
            if (s->en.store < lo) lo = s->en.store;
            if (s->en.store > hi) hi = s->en.store;
            CHECK(s->en.store >= 0 && s->en.store <= KT->cell_cap);
        }
        k.n = 0; done = 0;
    }
    CHECK(kas_valid(s));
    printf("long: 400 days (bright 65535 lux spells, drawers, dim weeks): store %d..%d uAh, walk day %u,"
           " knowing %u, %u records (%u ever), %u partial %u full %u flash\n", lo, hi, (unsigned)s->her.lit_day,
           (unsigned)s->her.knowing, kas_record_count(s), s->rec.total, s->en.n_partial, s->en.n_full, s->en.n_flash);
    free(s); free(k.v);
    return 0;
}

/* ---- A forged blob ------------------------------------------------------------------------ */
static int mode_forge(void)
{
    kas_state *s = fresh(0);
    kas_input in;
    size_t skip = offsetof(kas_state, checksum), n = kas_state_size();
    uint32_t h = 2166136261u;

    kas_init(s, 3, 21);
    memset(&in, 0, sizeof in);
    in.unix_s = DAY0_0000 + 21u * 3600u + 300u; in.ms = 1000; in.face_lux = 150;
    kas_step(s, &in);
    s->rec.head = 60000u;            /* a blob from a build whose ring was larger */
    s->lk.state = LK_GLASS; s->lk.look_priv = 1;
    h = fnv(h, s, skip);
    h = fnv(h, (uint8_t *)s + skip + 4, n - skip - 4);
    s->checksum = h;
    printf("forge: kas_valid on a blob with rec.head 60000: %d\n", kas_valid(s));
    in.unix_s += 1; in.ms = 2000; in.lifted = 1; in.pad = 0;
    kas_step(s, &in);                /* end_look -> rec_add -> ring[60000] */
    printf("forge: stepped without a fault (no sanitizer?)\n");
    free(s);
    return 0;
}

/* ---- Power-on mid-look: ms starts again from zero ------------------------------------------ */
static int mode_msreset(void)
{
    script k;
    kas_state *s = fresh(0);
    size_t done = 0;
    kas_output o;
    kas_input in;
    uint32_t flash_ms;

    memset(&k, 0, sizeof k);
    k.unix = DAY0_0000 + 7u * 3600u;
    k.back = 500;
    emit(&k);
    until(&k, 0, 21, 5);
    k.lifted = 1; run(&k, 1000, 100);
    k.pad = 1; run(&k, 1500, 100);              /* 1.5 s into the grace flash */
    kas_init(s, 5, 21);
    for (; done < k.n; done++) { in = to_input(&k.v[done]); kas_step(s, &in); }
    CHECK(s->lk.state == LK_FLASH);
    flash_ms = s->lk.flash_ms;
    /* the cell browns out and the device restarts: same state from the journal,
     * the thumb still on the pad, ms counting from power-on again */
    in = to_input(&k.v[k.n - 1]);
    in.unix_s += 1; in.ms = 200;
    o = kas_step(s, &in);
    printf("msreset: in the flash since ms %u, restart at ms 200 with the thumb on: tick %u, look state %u (%s)\n",
           flash_ms, o.tick, s->lk.state, s->lk.state == LK_GLASS ? "the glass opened at once, no grace" : "held");
    /* the same, one second into the far glass */
    kas_init(s, 5, 21);
    for (done = 0; done < k.n; done++) { in = to_input(&k.v[done]); kas_step(s, &in); }
    for (int i = 0; i < 25; i++) { in.ms += 100; kas_step(s, &in); }   /* to 1 s into the glass */
    CHECK(s->lk.state == LK_GLASS && s->lk.nerve == NERVE_NONE);
    in.unix_s += 1; in.ms = 300;
    kas_step(s, &in);
    printf("msreset: 1 s into the far glass, restart at ms 300 with the thumb on: nerve %u after one step"
           " (%s), %u nerve seconds rolled\n", s->lk.nerve, s->lk.nerve == NERVE_PAUSE ? "she pauses at once" : "calm",
           s->lk.nerve_sec);
    free(s); free(k.v);
    return 0;
}

/* ---- A clock that comes back wrong but not zero (an RTC reset after power loss) ---------------- */
static int mode_clockback(void)
{
    script k;
    kas_state *s = fresh(0);
    kas_rec r;
    uint16_t n;

    memset(&k, 0, sizeof k);
    k.unix = DAY0_0000 + 7u * 3600u;
    k.back = 500;
    emit(&k);
    until(&k, 0, 21, 5);
    k.unix = 946684800u + 21u * 3600u;          /* 2000-01-01 21:00 */
    k.lifted = 1; run(&k, 1000, 100);
    hold(&k, 3000 + 4000);
    k.lifted = 0; run(&k, 11000, 500);
    kas_init(s, 5, 21);
    for (size_t i = 0; i < k.n; i++) { kas_input in = to_input(&k.v[i]); kas_step(s, &in); }
    n = kas_record_count(s);
    CHECK(n > 0 && kas_record_get(s, (uint16_t)(n - 1u), &r));
    printf("clockback: the clock came back as 2000-01-01: her life waits (life_min %u), and the look is"
           " written dated unix %u (kind %u, %u s)\n", s->clk.life_min, r.unix_s, r.kind, r.value);
    free(s); free(k.v);
    return 0;
}

int main(int argc, char **argv)
{
    const char *m = argc > 1 ? argv[1] : "det";
    if (!strcmp(m, "det"))    return mode_det(argc > 2 ? argv[2] : 0);
    if (!strcmp(m, "valid"))  return mode_valid();
    if (!strcmp(m, "time"))   return mode_time();
    if (!strcmp(m, "energy")) return mode_energy(argc > 2 ? (uint32_t)atoi(argv[2]) : 200u);
    if (!strcmp(m, "render")) return mode_render();
    if (!strcmp(m, "long"))   return mode_long();
    if (!strcmp(m, "forge"))  return mode_forge();
    if (!strcmp(m, "msreset")) return mode_msreset();
    if (!strcmp(m, "clockback")) return mode_clockback();
    fprintf(stderr, "modes: det [file] | valid | time | energy LUX | render | long | forge | msreset | clockback\n");
    return 2;
}
