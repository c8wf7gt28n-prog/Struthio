/*
 * test_core.c — native tests for the Kasandra core (the life, not the drawing).
 *
 * Built with the host compiler and linked with test/stub_render.c in place of
 * the renderer. Plain checks: the first failure prints where and exits 1.
 *
 *   make test        (or see the Makefile for the exact command)
 */
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include "../core/kas.h"
#include "../core/scene.h"
#include "../core/state.h"
#include "../core/util.h"

extern kas_scene stub_last;
extern char      stub_caption[];
extern unsigned  stub_calls;

#define CHECK(c) do { \
    if (!(c)) { fprintf(stderr, "FAIL %s:%d: %s\n", __FILE__, __LINE__, #c); exit(1); } \
} while (0)

#define DAY0_0000 1797379200u   /* 2026-12-16 00:00:00 UTC */
#define DAY0_0700 1797404400u   /* 2026-12-16 07:00:00 UTC: the first step */

/* ---- A small simulated room ---------------------------------------------------- */
typedef struct sim {
    kas_state *s;
    uint64_t   ms;          /* real milliseconds since the first step */
    uint32_t   base;        /* unix_s at ms 0 */
    int16_t    tz;
    uint16_t   back;        /* back lux from 08:00 to 16:00 */
    int        drawer, lifted, face_down, pad, knocks, clock_lost;
    unsigned   partial, full, flash, ticks;
    kas_output out;
} sim;

static kas_state *new_state(void)
{
    kas_state *s = malloc(kas_state_size());
    CHECK(s != NULL);
    return s;
}

static uint32_t sim_unix(const sim *m)
{
    return m->base + (uint32_t)(m->ms / 1000u);
}

static uint32_t sim_local_min(const sim *m)
{
    return (uint32_t)((((int64_t)sim_unix(m) + m->tz * 60) / 60) % 1440);
}

static kas_input sim_input(const sim *m)
{
    kas_input in;
    uint32_t lm = sim_local_min(m);
    memset(&in, 0, sizeof in);
    in.unix_s = m->clock_lost ? 0u : sim_unix(m);
    in.tz_min = m->tz;
    in.ms = (uint32_t)m->ms;
    in.lifted = (uint8_t)m->lifted;
    in.face_down = (uint8_t)m->face_down;
    in.pad = (uint8_t)m->pad;
    in.knocks = (uint8_t)m->knocks;
    /* the face is lit 07:00 to 23:00 by the room; the back 08:00 to 16:00 */
    in.face_lux = (uint16_t)((!m->drawer && !m->face_down && lm >= 420 && lm < 1380) ? 150 : 0);
    in.back_lux = (uint16_t)((!m->drawer && lm >= 480 && lm < 960) ? m->back : 0);
    return in;
}

static kas_output sim_step(sim *m)
{
    kas_input in = sim_input(m);
    m->knocks = 0;
    m->out = kas_step(m->s, &in);
    switch (m->out.redraw) {
    case KAS_REDRAW_PARTIAL: m->partial++; break;
    case KAS_REDRAW_FULL:    m->full++;    break;
    case KAS_REDRAW_FLASH:   m->flash++;   break;
    default: break;
    }
    if (m->out.tick)
        m->ticks++;
    return m->out;
}

/* Step every dt ms for total ms; returns how many steps asked for a redraw. */
static unsigned sim_run(sim *m, uint64_t total, uint32_t dt)
{
    uint64_t end = m->ms + total;
    unsigned n = 0;
    while (m->ms < end) {
        m->ms += dt;
        if (m->ms > end)
            m->ms = end;
        if (sim_step(m).redraw)
            n++;
    }
    return n;
}

/* Step once a minute until local hh:mm on day d (0 = the first day). */
static void sim_until(sim *m, uint32_t d, uint32_t hh, uint32_t mm)
{
    uint32_t target = DAY0_0000 + d * 86400u + hh * 3600u + mm * 60u - (uint32_t)(m->tz * 60);
    while (sim_unix(m) + 60u <= target) {
        m->ms += 60000u;
        sim_step(m);
    }
    if (sim_unix(m) < target) {
        m->ms += (uint64_t)(target - sim_unix(m)) * 1000u;
        sim_step(m);
    }
}

static void sim_init(sim *m, uint32_t seed, uint16_t back)
{
    memset(m, 0, sizeof *m);
    m->s = new_state();
    kas_init(m->s, seed, 21);
    m->base = DAY0_0700;
    m->back = back;
    CHECK(kas_valid(m->s));
    CHECK(sim_step(m).redraw == KAS_REDRAW_FULL);     /* the first frame */
}

static unsigned changes(const sim *m)
{
    return m->partial + m->full + m->flash;
}

/* Hold the thumb until the tick; returns the ms the glass opened. */
static uint64_t hold_to_glass(sim *m)
{
    m->pad = 1;
    for (int i = 0; i < 60; i++) {
        m->ms += 100;
        if (sim_step(m).tick)
            return m->ms;
    }
    CHECK(!"no tick within six seconds");
    return 0;
}

static void evening(sim *m, uint32_t hold_ms)
{
    m->lifted = 1;
    sim_run(m, 1000, 100);
    for (int h = 0; h < 2; h++) {
        m->pad = 1;
        sim_run(m, 3000 + hold_ms, 100);
        m->pad = 0;
        sim_run(m, 1000, 100);
    }
    m->lifted = 0;
    sim_run(m, 11000, 100);
}

static int last_rec(const kas_state *s, int back, kas_rec *r)
{
    uint16_t n = kas_record_count(s);
    if ((int)n <= back)
        return 0;
    return kas_record_get(s, (uint16_t)(n - 1 - back), r);
}

/* ---- Tests ----------------------------------------------------------------------- */

static void test_init_valid(void)
{
    kas_state *s = new_state();
    kas_input in;
    kas_output o;
    unsigned char *raw = (unsigned char *)s;

    CHECK(kas_state_size() == sizeof(kas_state));
    CHECK(kas_state_size() <= KAS_STATE_BYTES);

    memset(s, 0, kas_state_size());
    CHECK(!kas_valid(s));
    memset(&in, 0, sizeof in);
    in.unix_s = DAY0_0700;
    o = kas_step(s, &in);               /* a blank blob does nothing */
    CHECK(o.redraw == 0 && o.tick == 0);

    kas_init(s, 1, 21);
    CHECK(kas_valid(s));
    raw[5000] ^= 0x10;
    CHECK(!kas_valid(s));
    raw[5000] ^= 0x10;
    CHECK(kas_valid(s));
    s->version = 99;
    CHECK(!kas_valid(s));
    kas_init(s, 1, 21);

    in.face_lux = 150;
    o = kas_step(s, &in);
    CHECK(o.redraw == KAS_REDRAW_FULL);
    CHECK(stub_last.view == V_STAND && stub_last.place == P_BERTH_HALL);
    CHECK(kas_valid(s));
    CHECK(kas_record_count(s) == 0);
    {
        kas_debug d;
        kas_debug_get(s, &d);
        CHECK(d.local_day == 1 && d.her_hour == 21 && d.knowing == 0 && d.view == 0);
        CHECK(strstr(d.art_slot, "berth 09") != NULL);
    }
    printf("init and validity: state is %zu bytes of %u; frame buffer %u bytes\n",
           kas_state_size(), (unsigned)KAS_STATE_BYTES, (unsigned)KAS_FB_BYTES);
    free(s);
}

static void test_strings_fit(void)
{
    char cap[KAS_CAP_BYTES];
    kas_state *s = new_state();
    kas_init(s, 1, 21);
    for (uint8_t l = 1; l < LN_COUNT; l++) {
        CHECK(strlen(kas_line_text(l)) <= 83);
        her_caption(s, l, 77, cap);                 /* "Seventy-seven" */
        CHECK(strlen(cap) <= 83);
        CHECK(strlen(cap) > 0);
    }
    for (uint32_t d = 1; d <= 22; d++) {
        const kas_day *p = kas_day_plan(d);
        CHECK(p->n >= 1 && p->n <= KAS_DAY_STOPS);
        for (unsigned i = 0; i < p->n; i++) {
            size_t n = strlen(kas_place(p->stop[i].place)->name) + strlen(", near glass: ")
                     + strlen(p->stop[i].art);
            CHECK(n < KAS_ART_BYTES);
            CHECK(p->stop[i].place < P_COUNT);
        }
    }
    for (uint8_t a = 1; a < ART_COUNT; a++)
        CHECK(strlen("Brine Gallery, near glass: ") + strlen(kas_art_text(a)) < KAS_ART_BYTES);
    /* every place can be reached from camp once the first gate is open */
    for (uint8_t p = 0; p < P_COUNT; p++)
        CHECK(kas_next_hop(0xFFFFu, P_WAKE_ROOM, p) >= 0);
    /* and the far side of the Cold Lock cannot before it */
    CHECK(kas_next_hop(0, P_WAKE_ROOM, P_BRINE_GALLERY) < 0);
    free(s);
    printf("strings fit their buffers; the walk graph is connected behind its gate\n");
}

static void test_day_one(void)
{
    sim m;
    kas_debug d;
    uint16_t want = (uint16_t)((1u << P_WAKE_ROOM) | (1u << P_COLD_LOCK) | (1u << P_ROUND)
                             | (1u << P_LOCKERS) | (1u << P_WAKE_WARD) | (1u << P_WASH_ROOM));

    sim_init(&m, 5, 500);
    printf("day one on the stand (500 lux), each redraw:\n");
    while (sim_unix(&m) < DAY0_0000 + 86400u + 60u) {
        m.ms += 60000;
        if (sim_step(&m).redraw) {
            uint32_t lm = sim_local_min(&m);
            kas_debug_get(m.s, &d);
            printf("  %02u:%02u %s %s\n", lm / 60, lm % 60,
                   m.out.redraw == KAS_REDRAW_FULL ? "full   " : "partial", d.art_slot);
        }
    }
    CHECK((m.s->her.visited & want) == want);
    CHECK((m.s->her.events & (EV_COAT | EV_CHALK | EV_LAMP | EV_WASHED))
          == (EV_COAT | EV_CHALK | EV_LAMP | EV_WASHED));
    kas_debug_get(m.s, &d);
    CHECK(d.local_day == 2);
    CHECK(d.place == P_WAKE_ROOM && d.activity == ACT_SLEEP);
    CHECK(kas_valid(m.s));
    free(m.s);
}

static kas_energy day_energy(uint16_t lux)
{
    sim m;
    kas_energy e;
    unsigned c0 = 0, t0 = 0, p0 = 0, f0 = 0, fl0 = 0;
    int32_t purse = 0;

    sim_init(&m, 7, lux);
    for (uint32_t d = 0; d < 3; d++) {
        if (d > 0)
            sim_until(&m, d, 0, 0);
        if (d == 2) {
            c0 = changes(&m);
            t0 = m.ticks;
            p0 = m.partial;
            f0 = m.full;
            fl0 = m.flash;
            purse = m.s->en.purse;
        }
        sim_until(&m, d, 21, 5);
        evening(&m, 4000);
        sim_until(&m, d, 23, 59);
    }
    kas_energy_get(m.s, &e);
    printf("  %3u lux on the back, 8 h: day 3 redraws %2u (partial %2u, full %u, flash %u),"
           " ticks %u; in %3d uAh, out %3d uAh through 23:59, budget %3d, store %d;"
           " left: walk %u changes, looks %u changes, cover %s\n",
           lux, changes(&m) - c0, m.partial - p0, m.full - f0, m.flash - fl0, m.ticks - t0,
           e.today_in_uah, e.today_out_uah, m.s->en.budget, e.store_uah,
           e.walk_floor, e.look_cap, e.cover_ready ? "ready" : "spent");
    CHECK(e.today_changes == changes(&m) - c0);
    CHECK(m.ticks - t0 == 2);                       /* both holds of the evening */
    CHECK(e.today_in_uah >= (int32_t)(19u * lux * 8u / 100u) - 1);
    CHECK(e.today_in_uah <= (int32_t)(19u * lux * 8u / 100u) + 1);
    CHECK(e.store_uah > 0);
    /* F21 reserves her first three evenings. Dim light should draw on
     * the shipped purse and full light should leave that purse untouched. */
    CHECK(m.s->en.budget == e.today_in_uah - KT->sleep_day + KT->loan);
    /* At 23:59 only 23 hours of sleep have been billed. Check the last
     * charge separately as the counters roll over to the fourth day. */
    CHECK(e.today_out_uah == KT->sleep_day * 23 / 24
        + (int32_t)(m.partial - p0) * KT->cost_partial
        + (int32_t)(m.full - f0) * KT->cost_full
        + (int32_t)(m.flash - fl0) * KT->cost_flash);
    CHECK(e.cover_ready);
    CHECK(lux == 200 ? m.s->en.purse < purse : m.s->en.purse == purse);
    sim_until(&m, 3, 0, 0);
    CHECK(m.s->en.today_out == 0);
    CHECK(e.store_uah - m.s->en.store == KT->sleep_day - KT->sleep_day * 23 / 24);
    free(m.s);
    return e;
}

static void test_energy_days(void)
{
    kas_energy dim, bright;
    printf("a full simulated day (the third), owner looks once at 21:05 (far 4 s, near 4 s):\n");
    dim = day_energy(200);
    bright = day_energy(500);
    CHECK(dim.today_changes == 18 && bright.today_changes == dim.today_changes);
    CHECK(dim.today_in_uah < dim.today_out_uah && bright.today_in_uah > bright.today_out_uah);
    CHECK(dim.store_uah < KT->ship && bright.store_uah > KT->ship);
    CHECK(bright.walk_floor > dim.walk_floor && bright.look_cap > dim.look_cap);
}

static void test_gesture(void)
{
    sim m;
    kas_output o;
    uint64_t f0;
    kas_rec r;
    uint16_t n0;

    sim_init(&m, 9, 500);
    sim_until(&m, 0, 21, 10);
    {
        kas_debug d;
        kas_debug_get(m.s, &d);
        CHECK(d.place == P_WASH_ROOM && d.activity == ACT_WASH);
        CHECK(stub_last.view == V_STAND && stub_last.place == P_WAKE_ROOM
              && (stub_last.fx & FX_STEAM) && stub_last.pose == POSE_NONE);   /* camp, steam */
    }
    n0 = kas_record_count(m.s);

    /* lift: the door, her coat on a peg */
    m.lifted = 1;
    m.ms += 100;
    o = sim_step(&m);
    CHECK(o.redraw == KAS_REDRAW_PARTIAL);
    CHECK(stub_last.view == V_DOOR && (stub_last.fx & FX_COAT_PEG) && (stub_last.fx & FX_STEAM));
    CHECK(o.listening);
    CHECK(sim_run(&m, 1000, 100) == 0);

    /* release at 2.9 s: no tick, the door again, nothing written */
    m.pad = 1;
    m.ms += 100;
    o = sim_step(&m);
    CHECK(o.redraw == KAS_REDRAW_FLASH && (stub_last.fx & FX_INVERT));
    f0 = m.ms;
    while (m.ms < f0 + 2800) {
        m.ms += 100;
        o = sim_step(&m);
        CHECK(!o.tick && !o.redraw);
    }
    m.ms = f0 + 2900;
    m.pad = 0;
    o = sim_step(&m);
    CHECK(!o.tick);
    CHECK(o.redraw == KAS_REDRAW_PARTIAL && stub_last.view == V_DOOR && !(stub_last.fx & FX_INVERT));
    CHECK(kas_record_count(m.s) == n0);
    sim_run(&m, 1000, 100);

    /* 3.0 s: a tick and the far glass */
    m.pad = 1;
    m.ms += 100;
    CHECK(sim_step(&m).redraw == KAS_REDRAW_FLASH);
    f0 = m.ms;
    while (m.ms < f0 + 2900) {
        m.ms += 100;
        CHECK(!sim_step(&m).tick);
    }
    m.ms = f0 + 3000;
    o = sim_step(&m);
    CHECK(o.tick);
    CHECK(o.redraw == KAS_REDRAW_PARTIAL && stub_last.view == V_FAR && stub_last.place == P_WASH_ROOM);
    CHECK(stub_last.dress == DRESS_NONE && stub_last.facing == 0);  /* her back to the far glass */
    sim_run(&m, 2000, 100);
    m.pad = 0;
    m.ms += 100;
    o = sim_step(&m);
    CHECK(o.redraw == KAS_REDRAW_PARTIAL && stub_last.view == V_DOOR);
    CHECK(kas_record_count(m.s) == n0 + 1);
    CHECK(last_rec(m.s, 0, &r) && r.kind == KAS_REC_LOOK && r.glass == 0 && r.value == 2
          && r.place == P_WASH_ROOM && r.unix_s == sim_unix(&m));
    sim_run(&m, 1000, 100);

    /* a second hold: its own flash and tick, the near glass. The first night
     * she washes at the trough facing it. */
    m.pad = 1;
    m.ms += 100;
    CHECK(sim_step(&m).redraw == KAS_REDRAW_FLASH);
    f0 = m.ms;
    /* Report the held thumb continuously. A 3 s sampling gap cancels it. */
    CHECK(sim_run(&m, 2900, 100) == 0);
    CHECK(m.ticks == 1);
    m.ms = f0 + 3000;
    o = sim_step(&m);
    CHECK(o.tick && stub_last.view == V_NEAR);
    CHECK(stub_last.dress == DRESS_NONE && stub_last.facing == 3);
    {
        kas_debug d;
        kas_debug_get(m.s, &d);
        CHECK(d.view == 3);
        CHECK(strstr(d.art_slot, "Wash Room, near glass:") == d.art_slot);
        CHECK(strstr(d.art_slot, "facing the glass") != NULL);
        printf("gesture: first night, near glass art_slot: \"%s\"; caption: \"%s\"\n",
               d.art_slot, d.caption);
    }
    sim_run(&m, 3000, 100);
    m.pad = 0;
    m.ms += 100;
    sim_step(&m);
    CHECK(last_rec(m.s, 0, &r) && r.kind == KAS_REC_LOOK && r.glass == 1 && r.value == 3);
    CHECK(m.s->her.knowing == KNOW_UNEASY);

    /* put down: nothing for ten seconds, then the wide view, a full cleanse */
    m.lifted = 0;
    m.ms += 100;
    CHECK(sim_step(&m).redraw == 0);    /* at rest from this step */
    f0 = m.ms;
    CHECK(sim_run(&m, 9900, 100) == 0);
    m.ms = f0 + 10000;
    o = sim_step(&m);
    CHECK(o.redraw == KAS_REDRAW_FULL);
    CHECK(stub_last.view == V_STAND && stub_last.place == P_WAKE_ROOM && stub_last.caption == NULL);
    CHECK(m.s->en.cover == 15 || !en_cover_ready(m.s));
    printf("gesture: release at 2.9 s gave no tick; 3.0 s gave the tick and the far glass;"
           " the second hold went near; put down gave a full cleanse to the stand\n");
    free(m.s);
}

static void test_caught(void)
{
    sim m;
    kas_output o;
    uint64_t g0, pause_at = 0, turn_at = 0;
    int seen_cover = 0, seen_door = 0;
    kas_rec r;

    sim_init(&m, 13, 500);
    sim_until(&m, 0, 21, 10);
    m.lifted = 1;
    sim_run(&m, 1000, 100);
    hold_to_glass(&m);                  /* far, briefly */
    sim_run(&m, 1000, 100);
    m.pad = 0;
    sim_run(&m, 500, 100);
    g0 = hold_to_glass(&m);             /* near, and hold on */
    CHECK(stub_last.view == V_NEAR);
    for (int i = 0; i < 3000 && !seen_door; i++) {
        kas_debug d;
        m.ms += 100;
        o = sim_step(&m);
        kas_debug_get(m.s, &d);
        if (!o.redraw)
            continue;
        if (stub_last.pose == POSE_PAUSE && !pause_at) {
            pause_at = m.ms;
            CHECK(d.turning == 1);
            CHECK(kas_record_count(m.s) == 1);
        } else if (stub_last.pose == POSE_TURNED && !turn_at) {
            turn_at = m.ms;
            CHECK(d.turning == 2);
            CHECK(strcmp(d.caption, "Who's there?") == 0);
        } else if (stub_last.pose == POSE_COVERED) {
            seen_cover = 1;
            CHECK(turn_at && stub_last.view == V_NEAR);
        } else if (stub_last.view == V_DOOR && turn_at) {
            seen_door = 1;
        }
    }
    CHECK(pause_at && turn_at && seen_cover && seen_door);
    CHECK(turn_at - g0 >= 8000);
    CHECK(KT->tell_ms == 5000);
    CHECK(turn_at - pause_at == KT->tell_ms + KT->panel_partial_ms);
    CHECK(!(stub_last.fx & FX_COAT_PEG));       /* the coat is gone */
    CHECK(kas_record_count(m.s) == 3);
    CHECK(last_rec(m.s, 1, &r) && r.kind == KAS_REC_LOOK && r.glass == 1);
    CHECK(last_rec(m.s, 0, &r) && r.kind == KAS_REC_CAUGHT && r.glass == 1 && r.place == P_WASH_ROOM);
    printf("caught: pause %.1f s into the near look, turn %.1f s later; written LOOK then CAUGHT;"
           " covered frame, then the door\n",
           (double)(pause_at - g0) / 1000.0, (double)(turn_at - pause_at) / 1000.0);

    /* still holding: no new look until the thumb comes off */
    CHECK(sim_run(&m, 5000, 100) == 0 && m.out.tick == 0);
    CHECK(m.s->her.haunted > 0 && m.s->her.catches == 1);
    CHECK(m.s->her.knowing == KNOW_UNEASY);
    m.pad = 0;
    m.lifted = 0;
    sim_run(&m, 12000, 100);

    /* her hour is over: she goes back to camp in her coat */
    sim_until(&m, 0, 21, 20);
    CHECK(m.s->her.act == ACT_COVERED && m.s->her.place == P_WAKE_ROOM);

    /* the next morning the stand view shows the salt by the door */
    sim_until(&m, 1, 7, 5);
    CHECK(stub_last.view == V_STAND && stub_last.place == P_WAKE_ROOM);
    CHECK(stub_last.fx & FX_SALT);
    m.lifted = 1;
    m.ms += 100;
    sim_step(&m);
    {
        kas_debug d;
        kas_debug_get(m.s, &d);
        CHECK(strcmp(d.caption, "Salt by the door. Gran swore by it.") == 0);
        printf("caught: next morning the stand shows FX_SALT; lifted she says \"%s\"\n", d.caption);
    }
    free(m.s);

    /* before lit day 21 a catch never takes her past testing; from 21 it ends it */
    {
        kas_state *s = new_state();
        kas_init(s, 1, 21);
        s->her.knowing = KNOW_TESTING;
        s->her.lit_day = 20;
        her_caught(s);
        CHECK(s->her.knowing == KNOW_TESTING && s->her.haunted == 48);
        CHECK(s->her.wards_due & FX_SALT);
        her_caught(s);
        CHECK(s->her.wards_due & FX_LAMP_LIT);
        s->her.lit_day = 21;
        her_caught(s);
        CHECK(s->her.knowing == KNOW_KNOWS && s->her.how == HOW_CAUGHT);
        free(s);
    }
}

static void test_sample_gap(void)
{
    sim m;
    kas_rec r;
    uint32_t seen;
    sim_init(&m, 9, 500);
    sim_until(&m, 0, 21, 10);
    m.lifted = 1;
    sim_run(&m, 1000, 100);
    m.pad = 1;
    m.ms += 100;
    CHECK(sim_step(&m).redraw == KAS_REDRAW_FLASH);
    m.ms += 3000;                  /* no input samples during the grace period */
    CHECK(!sim_step(&m).tick && stub_last.view == V_DOOR);
    CHECK(sim_run(&m, 4000, 100) == 0);
    CHECK(!m.ticks && !kas_record_count(m.s));
    m.pad = 0;
    sim_run(&m, 100, 100);
    hold_to_glass(&m);
    CHECK(m.ticks == 1 && stub_last.view == V_FAR);
    sim_run(&m, 1200, 100);
    seen = sim_unix(&m);
    m.ms += 20000;                 /* a second gap, this time after a tick */
    CHECK(!sim_step(&m).tick && stub_last.view == V_DOOR);
    CHECK(kas_record_count(m.s) == 1 && last_rec(m.s, 0, &r));
    CHECK(r.kind == KAS_REC_LOOK && r.unix_s == seen && r.value == 1);
    CHECK(kas_valid(m.s));
    free(m.s);
}

static void test_release_before_turn(void)
{
    sim m;
    int paused = 0;
    kas_rec r;

    sim_init(&m, 21, 500);
    sim_until(&m, 0, 21, 10);
    m.lifted = 1;
    sim_run(&m, 1000, 100);
    hold_to_glass(&m);
    for (int i = 0; i < 4000 && !paused; i++) {
        m.ms += 100;
        if (sim_step(&m).redraw && stub_last.pose == POSE_PAUSE)
            paused = 1;
    }
    CHECK(paused);
    m.pad = 0;                          /* let go on the stillness */
    m.ms += 100;
    CHECK(sim_step(&m).redraw == KAS_REDRAW_PARTIAL);
    CHECK(stub_last.view == V_DOOR && (stub_last.fx & FX_COAT_PEG));
    sim_run(&m, 5000, 100);
    CHECK(kas_record_count(m.s) == 1);
    CHECK(last_rec(m.s, 0, &r) && r.kind == KAS_REC_LOOK);
    CHECK(rec_kind_count(m.s, KAS_REC_CAUGHT) == 0);
    CHECK(m.s->her.haunted == 0 && m.s->her.catches == 0);
    printf("release before the turn: only the look is written (held %u s); not haunted\n",
           (unsigned)r.value);
    free(m.s);
}

static void test_knocks(void)
{
    sim m;
    uint16_t n0;
    kas_output o;

    sim_init(&m, 4, 500);
    sim_until(&m, 0, 12, 30);
    n0 = kas_record_count(m.s);
    m.lifted = 1;
    m.ms += 100;
    CHECK(sim_step(&m).listening);
    sim_run(&m, 30500, 500);
    CHECK(!m.out.listening);
    m.knocks = 1;                       /* 30.6 s after the lift: not heard */
    m.ms += 100;
    o = sim_step(&m);
    CHECK(!o.redraw && !o.listening);
    CHECK(sim_run(&m, 3000, 100) == 0);
    CHECK(m.s->lk.looked_up == 0 && m.s->lk.knock_acc == 0);

    m.lifted = 0;
    sim_run(&m, 11000, 500);
    m.lifted = 1;
    m.ms += 100;
    sim_step(&m);
    m.knocks = 1;                       /* inside the window: a noise, she looks up */
    m.ms += 100;
    o = sim_step(&m);
    CHECK(o.listening);
    CHECK(sim_run(&m, 2000, 100) == 1);
    CHECK(stub_last.facing == 3 && stub_last.pose == POSE_STAND);
    CHECK(kas_record_count(m.s) == n0);  /* a noise is not written */
    printf("knocks: one knock 30.6 s after the lift was ignored; one inside the window made her look up\n");
    free(m.s);
}

static void test_facedown(void)
{
    sim m;
    uint16_t n0;
    kas_rec r;
    kas_debug d;

    sim_init(&m, 6, 500);
    sim_until(&m, 0, 21, 20);
    n0 = kas_record_count(m.s);
    m.face_down = 1;
    sim_run(&m, 9500, 500);
    CHECK(kas_record_count(m.s) == n0);
    sim_run(&m, 1000, 500);
    CHECK(kas_record_count(m.s) == n0 + 1);
    CHECK(last_rec(m.s, 0, &r) && r.kind == KAS_REC_FACEDOWN && r.place == P_WASH_ROOM);
    kas_debug_get(m.s, &d);
    CHECK(d.view == 5);
    sim_run(&m, 120000, 1000);
    CHECK(kas_record_count(m.s) == n0 + 1);    /* once a night */
    m.face_down = 0;
    sim_until(&m, 1, 15, 0);
    m.face_down = 1;
    sim_run(&m, 30000, 1000);
    CHECK(kas_record_count(m.s) == n0 + 1);    /* outside her hour: nothing */
    m.face_down = 0;
    m.lifted = 1;
    m.ms += 100;
    sim_step(&m);
    kas_debug_get(m.s, &d);
    CHECK(strcmp(d.caption, "The glass went dark at nine.") == 0);
    printf("face-down inside her hour written once; outside it nothing; next lift: \"%s\"\n", d.caption);
    free(m.s);
}

/* Start at the day-21 question. The reply is written once, only if it
 * made it onto a frame. The second path defers the answer until energy returns. */
static void test_answer_drawn(void)
{
    for (int dim = 0; dim <= 1; dim++) {
        sim m;
        kas_rec r;
        sim_init(&m, 5, 500);
        sim_until(&m, 0, 22, 10);
        CHECK(m.s->her.act == ACT_MAP);
        m.s->her.knowing = KNOW_TESTING;
        m.s->her.lit_day = KT->knows_day;
        m.s->her.said |= (1u << LN_PATTERN) | (1u << LN_EVERY_TICK);
        m.lifted = 1;
        m.ms += 100;
        CHECK(sim_step(&m).redraw && m.s->lk.line_shown);
        CHECK(stub_last.caption && strcmp(stub_last.caption, kas_line_text(LN_ALIVE)) == 0);
        CHECK(m.s->lk.question == Q_ALIVE && m.s->her.asked_tonight);
        if (dim) {
            m.lifted = 0;
            m.s->en.look = 0;
        }
        m.knocks = 2;
        sim_run(&m, 1500, 100);
        CHECK(kas_record_count(m.s) == 0 && m.s->her.knowing == KNOW_TESTING);
        m.ms += 100;
        sim_step(&m);
        if (dim) {
            CHECK(!m.out.redraw && !m.s->lk.line_shown);
            CHECK(kas_record_count(m.s) == 0 && m.s->her.knowing == KNOW_TESTING);
            m.lifted = 1;
            m.s->en.look = 15;
            m.ms += 100;
            sim_step(&m);
        }
        CHECK(m.out.redraw && m.s->lk.line_shown);
        CHECK(stub_last.caption && strcmp(stub_last.caption, "Two.") == 0);
        CHECK(m.s->her.knowing == KNOW_KNOWS && m.s->her.how == HOW_TOLD);
        m.pad = 1;
        m.ms += 100;
        CHECK(sim_step(&m).redraw == KAS_REDRAW_FLASH);
        CHECK(kas_record_count(m.s) == 1 && last_rec(m.s, 0, &r));
        CHECK(r.kind == KAS_REC_KNOCK && r.value == 2);
        CHECK(kas_valid(m.s));
        free(m.s);
    }
}

static void test_drawer(void)
{
    sim m;
    uint16_t visited0;
    uint32_t lit0, life0;
    int32_t store0;
    unsigned before;
    kas_debug d;
    kas_output o;

    sim_init(&m, 3, 500);
    sim_until(&m, 1, 10, 0);
    kas_debug_get(m.s, &d);
    visited0 = m.s->her.visited;
    lit0 = d.local_day;
    life0 = m.s->clk.life_min;
    store0 = m.s->en.store;

    m.drawer = 1;
    sim_run(&m, 15u * 60000u, 60000);
    CHECK(m.s->clk.face_dark);
    before = changes(&m);
    m.ms += 31ull * 86400ull * 1000ull;
    o = sim_step(&m);
    CHECK(o.redraw == 0);
    sim_run(&m, 60u * 60000u, 60000);
    CHECK(changes(&m) == before);
    CHECK(m.s->her.visited == visited0);       /* no new place in the dark */
    kas_debug_get(m.s, &d);
    CHECK(d.local_day <= lit0 + 1);            /* only the day she went in was lit */
    CHECK(d.view == 4);
    CHECK(m.s->clk.life_min - life0 >= 31u * 1440u);
    CHECK(m.s->en.store < store0 && m.s->en.store > store0 - 32 * 280);
    printf("drawer: 31 days caught up with no redraw; no new place; walk day %u -> %u;"
           " store %d -> %d uAh\n", (unsigned)lit0, (unsigned)d.local_day, store0, m.s->en.store);

    m.drawer = 0;
    m.lifted = 1;
    m.ms += 100;
    sim_step(&m);
    kas_debug_get(m.s, &d);
    if (!strstr(d.caption, " dark. I washed when I liked.")) {
        /* today's books were set from a dark yesterday: no change for a line.
         * The line is kept, not spent, until a day can show it. */
        CHECK(m.s->en.look < KT->cost_partial);
        CHECK(!m.s->her.dark_told);
        printf("drawer: on the return day the books had nothing for looks (budget %d uAh);"
               " her line waits\n", m.s->en.budget);
        m.lifted = 0;
        sim_run(&m, 12000, 1000);
        sim_until(&m, 33, 10, 0);
        m.lifted = 1;
        m.ms += 100;
        sim_step(&m);
        kas_debug_get(m.s, &d);
    }
    CHECK(strstr(d.caption, " dark. I washed when I liked.") != NULL);
    CHECK(m.s->her.dark_told);
    printf("drawer: lifted after the return she says \"%s\"\n", d.caption);
    free(m.s);
}

static void test_save_restore(void)
{
    sim a, b;
    unsigned char *blob;
    size_t n = kas_state_size();

    sim_init(&a, 11, 500);
    sim_until(&a, 0, 21, 8);
    blob = malloc(n);
    CHECK(blob != NULL);
    memcpy(blob, a.s, n);                       /* save */
    b = a;
    b.s = new_state();
    memcpy(b.s, blob, n);                       /* restore */
    CHECK(kas_valid(b.s));
    free(blob);

    /* the same inputs to both: lift, a short hold, a long hold, put down, an hour */
    for (int phase = 0; phase < 6; phase++) {
        int steps = phase == 5 ? 60 : 400;
        uint32_t dt = phase == 5 ? 60000u : 100u;
        a.lifted = b.lifted = phase < 4;
        a.pad = b.pad = (phase == 1 || phase == 3);
        for (int i = 0; i < steps; i++) {
            kas_output oa, ob;
            kas_debug da, db;
            if (phase == 2 && i == 10)
                a.knocks = b.knocks = 1;
            a.ms += dt;
            b.ms += dt;
            oa = sim_step(&a);
            ob = sim_step(&b);
            CHECK(memcmp(&oa, &ob, sizeof oa) == 0);
            CHECK(memcmp(kas_fb(a.s), kas_fb(b.s), KAS_FB_BYTES) == 0);
            kas_debug_get(a.s, &da);
            kas_debug_get(b.s, &db);
            CHECK(memcmp(&da, &db, sizeof da) == 0);
            CHECK(a.s->checksum == b.s->checksum);
        }
    }
    CHECK(memcmp(a.s, b.s, n) == 0);
    printf("save and restore: %u redraws after the copy, frames identical byte for byte\n",
           changes(&a));
    free(a.s);
    free(b.s);
}

static void test_clock_lost(void)
{
    sim m;
    uint16_t n0;
    uint32_t life0;
    kas_output o;

    sim_init(&m, 8, 500);
    sim_until(&m, 0, 21, 10);
    m.lifted = 1;
    sim_run(&m, 1000, 100);
    hold_to_glass(&m);
    CHECK(stub_last.view == V_FAR);
    n0 = kas_record_count(m.s);
    life0 = m.s->clk.life_min;

    m.clock_lost = 1;
    m.ms += 100;
    o = sim_step(&m);       /* the private frame comes off; nothing is written */
    CHECK(o.redraw == KAS_REDRAW_PARTIAL && stub_last.view == V_DOOR);
    CHECK(!o.listening);
    CHECK(sim_run(&m, 5000, 100) == 0);
    m.pad = 0;
    sim_run(&m, 500, 100);
    m.pad = 1;                          /* no look begins without a clock */
    CHECK(sim_run(&m, 5000, 100) == 0 && m.ticks == 1);
    m.pad = 0;
    m.lifted = 0;
    CHECK(sim_run(&m, 20u * 60000u, 1000) == 0);    /* the last frame stands */
    CHECK(kas_record_count(m.s) == n0);
    CHECK(m.s->clk.life_min == life0);
    m.face_down = 1;                    /* face-down in her hour: not written either */
    CHECK(sim_run(&m, 20000, 1000) == 0);
    CHECK(kas_record_count(m.s) == n0);
    m.face_down = 0;

    m.clock_lost = 0;
    sim_step(&m);
    CHECK(m.s->clk.life_min > life0);
    CHECK(kas_record_count(m.s) == n0);
    printf("clock lost: the private frame came off, then nothing drawn, ticked or written;"
           " her life resumed when the clock came back\n");
    free(m.s);
}

static void test_record_ring(void)
{
    kas_state *s = new_state();
    kas_rec r;

    kas_init(s, 1, 21);
    s->clk.dated = 1;
    for (uint32_t i = 0; i < KAS_REC_CAP + 76u; i++) {
        s->clk.now = 1000u + i;
        rec_add(s, (uint8_t)(i % 3u ? KAS_REC_LOOK : KAS_REC_CAUGHT), P_WASH_ROOM, 1, (uint8_t)i);
    }
    CHECK(kas_record_count(s) == KAS_REC_CAP);
    CHECK(s->rec.total == KAS_REC_CAP + 76u);
    CHECK(rec_kind_count(s, KAS_REC_LOOK) + rec_kind_count(s, KAS_REC_CAUGHT) == KAS_REC_CAP + 76u);
    CHECK(kas_record_get(s, 0, &r) && r.unix_s == 1000u + 76u);       /* oldest kept */
    CHECK(kas_record_get(s, KAS_REC_CAP - 1, &r) && r.unix_s == 1000u + KAS_REC_CAP + 75u);
    CHECK(!kas_record_get(s, KAS_REC_CAP, &r));
    s->clk.dated = 0;                   /* no clock: nothing written */
    rec_add(s, KAS_REC_LOOK, 0, 0, 0);
    CHECK(s->rec.total == KAS_REC_CAP + 76u);
    printf("record: full ring keeps %u details, drops only the oldest, counts all %u\n",
           (unsigned)kas_record_count(s), (unsigned)s->rec.total);
    free(s);
}

static int cmp_u32(const void *a, const void *b)
{
    uint32_t x = *(const uint32_t *)a, y = *(const uint32_t *)b;
    return x < y ? -1 : x > y;
}

/* Each 250 ms poll sees the turn on the first sample after the panel
 * allowance and full five seconds of visible warning. */
static void nerve_runs(sim *base, int near, uint32_t *turns, int n)
{
    size_t sz = kas_state_size();
    for (int i = 0; i < n; i++) {
        sim m = *base;
        uint64_t g0, pause_at = 0, turn_at = 0;
        m.s = new_state();
        memcpy(m.s, base->s, sz);
        m.s->rng = 0x9E3779B9u * (uint32_t)(i + 1) | 1u;
        if (near) {
            hold_to_glass(&m);          /* far first */
            m.pad = 0;
            sim_run(&m, 500, 250);
        }
        g0 = hold_to_glass(&m);
        CHECK(stub_last.view == (near ? V_NEAR : V_FAR));
        for (int k = 0; k < 2400 && !turn_at; k++) {
            m.ms += 250;
            if (sim_step(&m).redraw) {
                if (stub_last.pose == POSE_PAUSE)
                    pause_at = m.ms;
                else if (stub_last.pose == POSE_TURNED)
                    turn_at = m.ms;
            }
        }
        CHECK(pause_at && turn_at);
        CHECK(turn_at - g0 >= 8000);
        CHECK(turn_at - pause_at == (KT->tell_ms + KT->panel_partial_ms + 249u) / 250u * 250u);
        turns[i] = (uint32_t)(turn_at - g0);
        free(m.s);
    }
    qsort(turns, (size_t)n, sizeof turns[0], cmp_u32);
}

static void test_nerve_spread(void)
{
    enum { N = 40 };
    sim base;
    uint32_t nt[N], ft[N];

    sim_init(&base, 2, 500);
    sim_until(&base, 0, 21, 6);
    base.lifted = 1;
    sim_run(&base, 1000, 250);
    nerve_runs(&base, 1, nt, N);
    nerve_runs(&base, 0, ft, N);
    printf("nerve over %d seeds, seconds into the look when she turns:"
           " near min %.1f median %.1f max %.1f; far min %.1f median %.1f max %.1f\n", N,
           nt[0] / 1000.0, nt[N / 2] / 1000.0, nt[N - 1] / 1000.0,
           ft[0] / 1000.0, ft[N / 2] / 1000.0, ft[N - 1] / 1000.0);
    CHECK(nt[0] >= 8000 && ft[0] >= 8000);
    CHECK(ft[N / 2] > nt[N / 2]);
    free(base.s);
}

/* Her first three weeks, with a look every evening at her hour. */
static void three_weeks(uint16_t lux, int verbose)
{
    sim m;
    kas_debug d;
    int knows_line_ok = 0;

    sim_init(&m, 17, lux);
    if (verbose)
        printf("three weeks at %u lux, a far and a near look (4 s each) every evening:\n"
               "  day walk-day places know haunt frost tally catches store\n", lux);
    for (uint32_t day = 0; day < 22; day++) {
        if (day)
            sim_until(&m, day, 0, 0);
        sim_until(&m, day, 21, 5);
        if (day == 20) {
            /* lit day 21: hold the near glass until she turns */
            m.lifted = 1;
            sim_run(&m, 1000, 250);
            hold_to_glass(&m);
            m.pad = 0;
            sim_run(&m, 500, 250);
            hold_to_glass(&m);
            for (int k = 0; k < 2400 && m.s->lk.state != LK_HAND; k++) {
                m.ms += 250;
                sim_step(&m);
            }
            m.pad = 0;
            m.lifted = 0;
            sim_run(&m, 12000, 1000);
        } else {
            if (day == 21) {
                /* the morning after she knows: her first sentence on the next lift */
                sim_until(&m, day, 10, 0);
                m.lifted = 1;
                sim_run(&m, 1000, 250);
                kas_debug_get(m.s, &d);
                knows_line_ok = strstr(d.caption, "The glass was lit.") == d.caption;
                if (verbose)
                    printf("  lit day 22, 10:00, lifted: \"%s\"\n", d.caption);
                m.lifted = 0;
                sim_run(&m, 12000, 1000);
                sim_until(&m, day, 21, 5);
            }
            evening(&m, 4000);
        }
        sim_until(&m, day, 23, 59);
        kas_debug_get(m.s, &d);
        if (verbose)
            printf("  %3u %8u %6u %4u %5u %5u %5u %7u %5d\n", day + 1, (unsigned)d.local_day,
                   kas_popcount(m.s->her.visited), d.knowing, d.haunted, m.s->her.frost,
                   m.s->her.tally, m.s->her.catches, m.s->en.store);
        if (day == 0)
            CHECK(d.knowing == KNOW_UNEASY);
        if (day == 12)
            CHECK(d.knowing == KNOW_UNEASY);    /* not testing before lit day 14 */
        if (day >= 13 && day < 20)
            CHECK(d.knowing == KNOW_TESTING);
    }
    if (lux >= 500) {
        CHECK(m.s->her.visited == 0xFFFFu);     /* all sixteen places */
        CHECK(m.s->her.frost == 24);            /* the Thaw is done */
        CHECK(d.knowing == KNOW_KNOWS && m.s->her.how == HOW_CAUGHT);
        CHECK(knows_line_ok);
    } else {
        printf("  at %u lux by lit day 22: %u of 16 places, knowing %u, frost %u\n", lux,
               kas_popcount(m.s->her.visited), d.knowing, m.s->her.frost);
    }
    CHECK(kas_valid(m.s));
    free(m.s);
}

static void test_three_weeks(void)
{
    three_weeks(500, 1);
    three_weeks(200, 0);
}

/* Testing nights she sometimes waits for the owner dressed, facing the near
 * glass. The tell: no coat on the peg at the door; the far glass shows her
 * waiting. Skip it and the near glass walks into her at once. */
static void test_decoy(void)
{
    sim m;
    kas_rec r;
    kas_debug d;
    char door[96];
    uint32_t day;
    int found = 0, coat_nights = 0;

    sim_init(&m, 23, 500);
    for (day = 0; day < 14; day++) {
        sim_until(&m, day, 21, 5);
        evening(&m, 4000);
    }
    for (; day < 40 && !found; day++) {
        sim_until(&m, day, 21, 5);
        CHECK(m.s->her.knowing == KNOW_TESTING);
        m.lifted = 1;
        sim_run(&m, 1000, 100);
        CHECK(stub_last.view == V_DOOR);
        if (!m.s->her.decoy) {
            CHECK(stub_last.fx & FX_COAT_PEG);
            coat_nights++;
            m.lifted = 0;
            sim_run(&m, 12000, 1000);
            evening(&m, 4000);
            continue;
        }
        found = 1;
        kas_debug_get(m.s, &d);
        strcpy(door, d.art_slot);
        CHECK(!(stub_last.fx & FX_COAT_PEG));
        CHECK(strstr(d.art_slot, "the peg empty") != NULL);
        hold_to_glass(&m);
        CHECK(stub_last.view == V_FAR);
        CHECK(stub_last.dress == DRESS_WORK && stub_last.facing == 0);
        kas_debug_get(m.s, &d);
        CHECK(strstr(d.art_slot, "watching the near glass") != NULL);
        sim_run(&m, 2000, 100);
        CHECK(stub_last.pose != POSE_TURNED);
        m.pad = 0;
        sim_run(&m, 500, 100);
        hold_to_glass(&m);
        CHECK(stub_last.view == V_NEAR);
        CHECK(stub_last.pose == POSE_TURNED && stub_last.dress == DRESS_WORK);
        CHECK(last_rec(m.s, 0, &r) && r.kind == KAS_REC_CAUGHT && r.glass == 1);
        kas_debug_get(m.s, &d);
        CHECK(strstr(d.art_slot, "already watching") != NULL);
        printf("decoy: lit day %u (%d coat nights before it); door: \"%s\"; near glass, caught at once: \"%s\"\n",
               (unsigned)m.s->her.lit_day, coat_nights, door, d.art_slot);
        m.pad = 0;
        m.lifted = 0;
        sim_run(&m, 15000, 500);
        CHECK(stub_last.view == V_STAND);
    }
    CHECK(found);
    CHECK(kas_valid(m.s));
    free(m.s);
}

static void test_determinism(void)
{
    sim a, b;
    sim_init(&a, 42, 300);
    sim_init(&b, 42, 300);
    sim_until(&a, 1, 22, 0);
    sim_until(&b, 1, 22, 0);
    CHECK(memcmp(a.s, b.s, kas_state_size()) == 0);
    free(a.s);
    free(b.s);
    printf("determinism: two runs with the same seed and inputs give the same state\n");
}

int main(void)
{
    test_init_valid();
    test_strings_fit();
    test_record_ring();
    test_day_one();
    test_energy_days();
    test_gesture();
    test_sample_gap();
    test_caught();
    test_release_before_turn();
    test_knocks();
    test_answer_drawn();
    test_facedown();
    test_drawer();
    test_save_restore();
    test_clock_lost();
    test_nerve_spread();
    test_three_weeks();
    test_decoy();
    test_determinism();
    printf("all core tests passed (%u renders)\n", stub_calls);
    return 0;
}
