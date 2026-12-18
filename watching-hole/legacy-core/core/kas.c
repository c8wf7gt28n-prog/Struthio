/*
 * kas.c — the contract in kas.h: init, validity, the step, the frame buffer,
 * and the proof's debug window.
 *
 * One step:
 *   1. Advance her life to in->unix_s in whole local minutes. If the step
 *      comes after a gap (no step for gap_unseen_s, or the clock was lost),
 *      the minutes in between were unseen: she enters no new place, no light
 *      on the face is counted, and harvest uses the lesser of the back light
 *      before and after. Nothing is drawn during catch-up.
 *   2. Read the face sensor: dark after face_dark_s below threshold.
 *   3. Run the look on in->ms (real milliseconds).
 *   4. Compose the frame that should be on the glass. If it differs from the
 *      one there, and someone can see it (lifted, or the face lit and not
 *      face-down), and the day's books pay for it, fill a kas_scene, call
 *      kas_scene_render, and ask the host to redraw. Frames that take a
 *      private picture off the glass, and the nerve's frames, are drawn
 *      whatever.
 *   5. Say whether to tick and whether knocks would be heard; update the
 *      checksum so the host can save the state at any time.
 * When unix_s is 0 the clock is lost: her life does not move, no look begins,
 * nothing dated is written, and the last frame stands.
 */
#include "state.h"
#include "util.h"

size_t kas_state_size(void)
{
    return sizeof(kas_state);
}

/* xorshift32: the one PRNG, seeded at init, kept in the state. */
uint32_t kas_rand(kas_state *s)
{
    uint32_t x = s->rng;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    s->rng = x;
    return x;
}

static uint32_t seed_mix(uint32_t z)
{
    z += 0x9E3779B9u;
    z = (z ^ (z >> 16)) * 0x85EBCA6Bu;
    z = (z ^ (z >> 13)) * 0xC2B2AE35u;
    z ^= z >> 16;
    return z ? z : 0x6D2B79F5u;
}

/* FNV-1a over every byte of the state except the checksum itself. */
static uint32_t kas_sum(const kas_state *s)
{
    const uint8_t *p = (const uint8_t *)s;
    size_t skip = offsetof(kas_state, checksum);
    size_t n = sizeof *s;
    uint32_t h = 2166136261u;
    size_t i;

    for (i = 0; i < skip; i++) {
        h ^= p[i];
        h *= 16777619u;
    }
    for (i = skip + sizeof s->checksum; i < n; i++) {
        h ^= p[i];
        h *= 16777619u;
    }
    return h;
}

void kas_init(kas_state *s, uint32_t seed, uint8_t owner_hour)
{
    if (!s)
        return;
    kas_memset(s, 0, sizeof *s);
    s->magic = KAS_STATE_MAGIC;
    s->version = KAS_STATE_VERSION;
    s->size = (uint32_t)sizeof *s;
    s->rng = seed_mix(seed);
    en_init(s);
    her_init(s, owner_hour);
    look_init(s);
    s->shown.view = 0xFFu;          /* nothing has been drawn */
    s->clk.need_full = 1;
    s->checksum = kas_sum(s);
}

int kas_valid(const kas_state *s)
{
    if (!s)
        return 0;
    if (s->magic != KAS_STATE_MAGIC || s->version != KAS_STATE_VERSION
        || s->size != (uint32_t)sizeof *s)
        return 0;
    return kas_sum(s) == s->checksum;
}

const uint8_t *kas_fb(const kas_state *s)
{
    return s ? s->fb : 0;
}

/* ---- 1. Her life to the input time ---------------------------------------------- */
static void advance(kas_state *s, const kas_input *in)
{
    kas_clk *C = &s->clk;
    int64_t local = (int64_t)in->unix_s + (int64_t)in->tz_min * 60;
    uint32_t target, gap;
    int unseen, dark;
    uint32_t lux;
    uint8_t lit;

    if (local < 0)
        local = 0;
    target = (uint32_t)(local / 60);

    if (!C->have_clock) {
        C->have_clock = 1;
        C->life_min = target;
        C->woke_min = target;
        her_start(s);
        en_day_start(s, 1);
        return;
    }
    if (target <= C->life_min)
        return;                     /* the clock went back: she waits for it */

    gap = (C->last_unix && in->unix_s > C->last_unix) ? in->unix_s - C->last_unix : 0u;
    unseen = C->clock_lost || !C->last_unix || gap > KT->gap_unseen_s;
    dark = unseen || C->face_dark;
    lux = in->back_lux;
    if (unseen && C->prev_back < lux)
        lux = C->prev_back;
    lit = (uint8_t)(!unseen && C->face_lit);

    while (C->life_min < target) {
        uint32_t mod;
        C->life_min++;
        mod = C->life_min % 1440u;
        en_minute(s, lux);
        if (lit && C->lit_min < 0xFFFFu)
            C->lit_min++;
        if (mod % 60u == 0u)
            en_hour(s, mod / 60u);
        if (mod == 0u) {
            her_day_end(s);
            en_day_start(s, 0);
        }
        her_minute(s, dark);
    }
}

/* ---- 2. The face sensor ------------------------------------------------------------ */
static void sense(kas_state *s, const kas_input *in)
{
    kas_clk *C = &s->clk;
    uint8_t lit = in->face_lux >= KT->face_lit_lux ? 1u : 0u;

    C->face_lit = lit;
    if (lit) {
        C->dark_since = 0;
        C->face_dark = 0;
    } else if (in->unix_s) {
        if (!C->dark_since)
            C->dark_since = in->unix_s;
        else if (in->unix_s - C->dark_since >= KT->face_dark_s)
            C->face_dark = 1;
    }
}

/* ---- 4. Compose, decide, draw ------------------------------------------------------- */
static void render(kas_state *s)
{
    kas_scene sc;
    const kas_sv *v = &s->shown;

    kas_memset(&sc, 0, sizeof sc);
    sc.view = v->view;
    sc.place = v->place;
    sc.pose = v->pose;
    sc.dress = v->dress;
    sc.her_x = v->her_x;
    sc.her_y = v->her_y;
    sc.facing = v->facing;
    sc.frost = v->frost;
    sc.fx = v->fx;
    sc.night = v->night;
    sc.tally_count = v->tally_count;
    sc.caption = s->caption[0] ? s->caption : 0;
    sc.page = (v->view == V_BOOK && s->page[0]) ? s->page : 0;
    sc.stamp = kas_place(v->stamp)->stamp;
    kas_scene_render(s->fb, &sc);
}

static void after_visit(kas_state *s)
{
    s->clk.need_cleanse = 0;
    if (s->lk.covered_visit)
        en_rearm_cover(s);
    s->lk.covered_visit = 0;
    s->lk.line = LN_NONE;
    s->lk.looked_up = 0;
}

static void present(kas_state *s, const kas_input *in, const look_req *rq, kas_output *out)
{
    kas_sv want;
    char cap[KAS_CAP_BYTES];
    char page[KAS_PAGE_BYTES];
    char art[KAS_ART_BYTES];
    uint8_t kind, bucket, must;
    int visible;

    if (!s->clk.have_clock)
        return;                     /* no life yet: nothing to show */
    if (rq->tick && s->clk.dated)
        out->tick = 1;

    kas_memset(&want, 0, sizeof want);
    kas_memset(cap, 0, sizeof cap);
    kas_memset(page, 0, sizeof page);
    kas_memset(art, 0, sizeof art);
    look_scene(s, &want, cap, page, art);

    if (kas_memcmp(&want, &s->shown, sizeof want) == 0 && kas_streq(cap, s->caption)
        && kas_streq(page, s->page) && kas_streq(art, s->art)) {
        if (rq->visit_end)
            after_visit(s);
        return;
    }

    if (rq->kind) {
        kind = rq->kind;
        bucket = rq->bucket;
        must = rq->must;
    } else if (s->lk.state == LK_REST) {
        kind = s->clk.need_full ? KAS_REDRAW_FULL : KAS_REDRAW_PARTIAL;
        bucket = EN_WALK;
        must = 0;
    } else {
        kind = KAS_REDRAW_PARTIAL;
        bucket = EN_LOOK;
        must = 0;
    }
    visible = (in->lifted && !in->face_down) || (!s->clk.face_dark && !s->lk.fd_settled);
    if (!must && (!visible || !s->clk.dated))
        return;                     /* the last frame stands */
    if (!en_pay(s, bucket, kind, must))
        return;

    kas_memcpy(&s->shown, &want, sizeof want);
    kas_memcpy(s->caption, cap, sizeof cap);
    kas_memcpy(s->page, page, sizeof page);
    kas_memcpy(s->art, art, sizeof art);
    render(s);
    /* An unpaid frame, an undated redraw or a silent return to the stand
     * cannot consume dialogue. A line can survive several redraws. */
    if (s->clk.dated && cap[0] && !s->lk.line_shown) {
        s->lk.line_shown = 1;
        her_line_shown(s, s->lk.line);
    }
    out->redraw = kind;
    if (kind == KAS_REDRAW_FULL)
        s->clk.need_full = 0;
    if (rq->visit_end)
        after_visit(s);
}

/* ---- The step ------------------------------------------------------------------------ */
kas_output kas_step(kas_state *s, const kas_input *in)
{
    kas_output out;
    look_req rq;

    out.redraw = 0;
    out.tick = 0;
    out.listening = 0;
    out.reserved = 0;
    if (!s || !in || s->magic != KAS_STATE_MAGIC)
        return out;
    kas_memset(&rq, 0, sizeof rq);

    s->clk.steps++;
    s->clk.dated = in->unix_s ? 1u : 0u;
    if (s->clk.dated) {
        s->clk.tz_min = in->tz_min;
        advance(s, in);
        s->clk.now = in->unix_s;
    }
    sense(s, in);
    look_step(s, in, &rq);
    present(s, in, &rq, &out);
    out.listening = (uint8_t)look_listening(s, in->ms);

    s->clk.last_ms = in->ms;
    if (s->clk.dated) {
        s->clk.last_unix = in->unix_s;
        s->clk.clock_lost = 0;
    } else {
        s->clk.clock_lost = 1;
    }
    s->clk.prev_back = in->back_lux;
    s->checksum = kas_sum(s);
    return out;
}

/* ---- The proof's window ------------------------------------------------------------- */
void kas_debug_get(const kas_state *s, kas_debug *o)
{
    if (!o)
        return;
    kas_memset(o, 0, sizeof *o);
    if (!s)
        return;
    o->local_day = s->her.lit_day;
    o->place = s->her.place;
    o->activity = s->her.act;
    o->knowing = s->her.knowing;
    if (s->lk.fd_settled)
        o->view = 5;
    else if (s->clk.face_dark && s->lk.state == LK_REST)
        o->view = 4;
    else
        switch (s->shown.view) {
        case V_DOOR: o->view = 1; break;
        case V_FAR:  o->view = 2; break;
        case V_NEAR:
        case V_BOOK: o->view = 3; break;    /* a lean is reported as the close view */
        default:     o->view = 0; break;
        }
    o->her_hour = s->her.her_hour;
    o->turning = s->lk.state == LK_GLASS && s->lk.nerve == NERVE_PAUSE ? 1u
               : s->lk.state == LK_CATCH ? 2u : 0u;
    o->haunted = s->her.haunted;
    kas_strcpy(o->caption, sizeof o->caption, s->caption);
    kas_strcpy(o->art_slot, sizeof o->art_slot, s->art);
}
