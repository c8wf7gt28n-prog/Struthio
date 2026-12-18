/*
 * look.c — the look (rulings, "The look, the wrong and her answer"), the
 * nerve (day-one design round), and the one table of tunable numbers.
 *
 * The gesture, on real milliseconds (in->ms), whatever speed the clock runs:
 *   lift          at a private place: the door, her coat on a peg (a cover
 *                 frame, paid from the cover set aside); elsewhere the hand
 *                 view of where she is, with her line if she has one.
 *   thumb held    the frame flashes for three seconds (time to let go);
 *   at 3.0 s      one tick, then the far glass for as long as the thumb stays.
 *   thumb off     the door again. A completed look at a private place is
 *                 written: date, time, place, glass, seconds.
 *   second hold   its own flash and tick, then the near glass (holds alternate
 *                 far, near). At a place that is not private a hold leans in
 *                 on a page or the room, after the same flash but with no
 *                 tick: it is not a wrong and is not written, and the tick
 *                 means a look has been written (day_one).
 *   put down      ten seconds at rest, then the wide view: a full cleanse if a
 *                 private frame was shown, paid from the cover set aside.
 *   face-down     ten seconds at rest face to the table. Inside her hour it is
 *                 written once a night: the clean act.
 *   knocks        heard only for thirty seconds after a lift. A count of 2 or 3
 *                 after she asked a question is said back; it is written only
 *                 once a frame saying it has been drawn (her_line_shown), and
 *                 in the hand that frame must be drawn. Any other knock is a
 *                 noise: she looks up (at her hour, under a held glass, a
 *                 covered frame and the door).
 *
 * The nerve: while a glass is held at the trough in her hour, a seeded
 * schedule makes her pause (POSE_PAUSE, one partial change): the tell. It
 * holds five seconds from the moment its change has finished drawing, then
 * she turns (POSE_TURNED). The turn never comes sooner than 8 s into the
 * look, and the chance of the tell rises with every second held (and with how
 * haunted she is; the far glass halves it). Let go before the turn: nothing
 * is written but the look. Still holding at the turn: the look and
 * KAS_REC_CAUGHT are written, a covered frame follows, then the door. Every
 * turned frame is covered, and after her first catch so is the tell. On a
 * testing night she may already be facing the near glass, waiting: a near
 * look is caught at once. She does not turn in her sleep.
 *
 * Time nobody sensed: ms counts from power-on, so it starts again after a
 * restart, and a lid shut or a page closed stops the steps. When ms goes back,
 * or a held thumb goes unsensed for longer than step_gap_ms, a glass ends as of
 * the last step that sensed it (its seconds and its date), the flash and the
 * nerve are dropped to the door, and the thumb must come off before another
 * hold. When ms goes back every timer keeps the time it had sensed.
 */
#include "state.h"
#include "util.h"

/* ---- Every tunable number, in one table. Starting numbers, not measured. -- */
const kas_tune kas_tune_table = {
    /* the look, real milliseconds */
    .hold_ms            = 3000,   /* thumb held this long: tick, then the glass   */
    .putdown_ms         = 10000,  /* at rest this long: the wide view            */
    .facedown_ms        = 10000,  /* face to the table this long: face-down      */
    .listen_ms          = 30000,  /* knocks are heard this long after a lift      */
    .knock_gap_ms       = 1500,   /* knocks closer than this are one count        */
    .catch_beat_ms      = 1500,   /* turned, then covered, then the door          */
    .step_gap_ms        = 2000,   /* a held thumb is sensed far more often than this:
                                     a longer silence was not seen (a lid, a page
                                     closed, a brown-out) and nothing is counted in it */
    /* the nerve */
    .nerve_min_turn_ms  = 8000,   /* no turn sooner than this into a look         */
    .tell_ms            = 5000,   /* the warning beat holds this long ...          */
    .panel_partial_ms   = 600,    /* ... from the moment its partial change has
                                     finished drawing (kas.h: about 0.3 to 0.6 s)  */
    .nerve_base         = 8,      /* chance per second held, out of 1024 ...       */
    .nerve_slope        = 6,      /* ... plus this for every second held ...       */
    .nerve_haunt_div    = 4,      /* ... plus haunted / this                       */
    .nerve_far_div      = 2,      /* the far glass divides the chance by this      */
    .decoy_in_8         = 3,      /* testing nights she faces the near glass, of 8 */
    /* sensing */
    .face_lit_lux       = 10,     /* light on the face at or above this is lit    */
    .face_dark_s        = 600,    /* below it this long: the face is dark          */
    .lit_day_min        = 60,     /* a lit day: an hour of light on the face       */
    .gap_unseen_s       = 900,    /* a gap between steps longer than this: unseen  */
    /* her day, local minute of the day */
    .wake_min           = 420,    /* 07:00 */
    .dress_len          = 30,
    .morning_min        = 450,    /* 07:30 */
    .lunch_min          = 720,    /* 12:00 */
    .supper_min         = 1080,   /* 18:00 */
    .meal_len           = 60,
    .sleep_min          = 1380,   /* 23:00 */
    .wash_len           = 60,     /* her water runs one hour                       */
    .map_len            = 60,     /* the map hour follows                          */
    .undress_len        = 3,
    .wash_calm          = 50,     /* minutes into her hour she washes, unaware     */
    .wash_fast          = 30,     /* once haunted                                  */
    .walk_step_min      = 2,      /* minutes per doorway                           */
    .stop_event_min     = 8,      /* minutes at a stop before its event is done    */
    .berth_wake_min     = 20,     /* day 1: minutes in berth 09 before she climbs out */
    .first_wait_min     = 30,     /* her first hour, if the named one has passed that day:
                                     this long after she wakes (day_one)            */
    .first_day_turn     = 300,    /* 05:00: for "passed that day", a day runs from here,
                                     so an hour after midnight belongs to the evening before */
    .drift_span         = 3,      /* her hour drifts at most this far from the owner's */
    .drift_min_lifts    = 3,      /* lifts in an hour before it pulls her hour     */
    .drift_decay_days   = 7,      /* lift counts halve this often                  */
    /* what she knows, in lit days */
    .testing_day        = 14,
    .knows_day          = 21,
    .worked_out_day     = 75,
    .pattern_need       = 3,      /* looks on 3 ...                                */
    .pattern_mask       = 0x1F,   /* ... of the last 5 nights                      */
    .haunt_per_catch    = 48,
    .dark_line_days     = 7,      /* back after this many dark days, she says so   */
    /* energy, microamp-hours (rulings F21, BUILD.md) */
    .cost_partial       = 3,      /* a one-bit partial change                      */
    .cost_full          = 12,     /* a full cleanse                                */
    .cost_flash         = 3,      /* the look's warning flash, one change          */
    .sleep_day          = 280,    /* charged by the hour                           */
    .harvest_nah_luxh   = 190,    /* 0.19 µAh per lux-hour on the back             */
    .cell_cap           = 100000, /* a 100 mAh-class cell                          */
    .ship               = 60000,  /* charge it arrives with                        */
    .store_floor        = 840,    /* three days of sleep never budgeted            */
    .loan               = 45,     /* lent from the cell each day while it is healthy */
    .loan_min_store     = 20000,
    .day1_budget        = 150,    /* the first day, from the shipped charge        */
    .walk_floor         = 12,     /* changes kept for her walk                     */
    .look_share_div     = 3,      /* looks take at most a third of the day's changes */
    .look_entry         = 6,      /* a hold needs this left for its flash and glass */
    .purse              = 400,    /* day_one's starting purse, about 0.4 mAh ...     */
    .purse_days         = 3,      /* ... pays her hour on her first three lit days   */
    .purse_look         = 45,     /* each of those hours: looks topped up to this    */
    .purse_walk         = 9,      /* and her walk to this (her way to the trough)    */
};

static void req(look_req *rq, uint8_t kind, uint8_t bucket, uint8_t must)
{
    rq->kind = kind;
    rq->bucket = bucket;
    rq->must = must;
}

void look_init(kas_state *s)
{
    kas_memset(&s->lk, 0, sizeof s->lk);
    s->lk.state = LK_REST;
}

int look_listening(const kas_state *s, uint32_t ms)
{
    const kas_look *L = &s->lk;
    return s->clk.dated && L->listen_on && (uint32_t)(ms - L->listen_ms) < KT->listen_ms;
}

static void begin_lift(kas_state *s, uint32_t ms, uint8_t pad, look_req *rq, int fresh)
{
    kas_look *L = &s->lk;

    L->state = LK_HAND;
    L->pad_armed = pad ? 0u : 1u;   /* a thumb already on the pad is not a hold */
    L->listen_on = 1;
    L->listen_ms = ms;
    L->knock_acc = 0;
    if (!fresh)
        return;                     /* picked up again before the put-down ran out */
    L->lift_ms = ms;
    L->holds = 0;
    L->looked_up = 0;
    L->question = Q_NONE;
    L->answer_q = Q_NONE;
    L->line = LN_NONE;
    L->line_arg = 0;
    L->line_shown = 0;
    L->covered_visit = 0;
    her_lifted(s);
    L->line = her_pick_line(s, &L->line_arg, &L->question);
    if (her_private(s) && en_cover_ready(s)) {
        L->covered_visit = 1;
        req(rq, KAS_REDRAW_PARTIAL, EN_COVER, 0);   /* the door: a cover frame */
    } else if (L->line && !her_private(s) && !en_can(s, EN_LOOK, KT->cost_partial)) {
        /* a lift is not a look: when today's looks are spent (the first day
         * back from a long dark has none), a frame that carries her waiting
         * line is paid from her walk, so the line is said on the lift */
        req(rq, KAS_REDRAW_PARTIAL, EN_WALK, 0);
    } else {
        req(rq, KAS_REDRAW_PARTIAL, EN_LOOK, 0);
    }
}

static void go_down(kas_state *s, uint32_t ms)
{
    s->lk.state = LK_DOWN;
    s->lk.down_ms = ms;
}

static uint8_t held_secs(const kas_look *L, uint32_t ms)
{
    uint32_t secs = (uint32_t)(ms - L->glass_ms) / 1000u;
    return (uint8_t)(secs > 255u ? 255u : secs);
}

/* The thumb came off a glass (at ms, dated unix_s): a completed look at a
 * private place is written. */
static void end_look_at(kas_state *s, uint32_t ms, uint32_t unix_s)
{
    kas_look *L = &s->lk;
    if (L->look_priv) {
        rec_add_at(s, unix_s, KAS_REC_LOOK, L->look_place, L->look_view == V_NEAR ? 1u : 0u,
                   held_secs(L, ms));
        her_look_done(s);
    }
    L->nerve = NERVE_NONE;
    L->nerve_on = 0;
    L->look_priv = 0;
}

static void end_look(kas_state *s, uint32_t ms)
{
    end_look_at(s, ms, s->clk.now);
}

static void start_hold(kas_state *s, uint32_t ms, look_req *rq)
{
    kas_look *L = &s->lk;
    int priv = her_private(s);

    if (priv && !L->covered_visit && en_cover_ready(s))
        L->covered_visit = 1;       /* her hour began while the object was in hand */
    if (priv && !L->covered_visit)
        return;                     /* no energy for its cover frame: only the door */
    if (!en_can(s, EN_LOOK, KT->look_entry))
        return;                     /* today's looks are spent */
    L->state = LK_FLASH;
    L->flash_ms = ms;
    req(rq, KAS_REDRAW_FLASH, EN_LOOK, 0);
}

static void catch_now(kas_state *s, uint32_t ms, look_req *rq)
{
    kas_look *L = &s->lk;
    uint8_t glass = L->look_view == V_NEAR ? 1u : 0u;
    uint8_t secs = held_secs(L, ms);

    rec_add(s, KAS_REC_LOOK, L->look_place, glass, secs);
    rec_add(s, KAS_REC_CAUGHT, L->look_place, glass, secs);
    her_look_done(s);
    her_caught(s);
    {
        uint8_t cl = her_catch_line(s);
        if (cl) {
            L->line = cl;
            L->line_arg = 0;
            L->line_shown = 0;
        }
    }
    L->nerve = NERVE_TURNED;
    L->nerve_on = 0;
    L->look_priv = 0;               /* written; the release writes nothing more */
    L->state = LK_CATCH;
    L->beat_ms = ms;
    req(rq, KAS_REDRAW_PARTIAL, EN_LOOK, 1);
}

static void nerve_init(kas_state *s)
{
    kas_look *L = &s->lk;
    const kas_her *H = &s->her;
    uint32_t warn = KT->tell_ms + KT->panel_partial_ms;

    L->nerve = NERVE_NONE;
    L->nerve_sec = 0;
    /* the core cannot see the panel finish, so the tell is counted from the
     * step that asks for it plus the panel's longest partial change */
    L->nerve_warn = (uint16_t)(warn > 0xFFFFu ? 0xFFFFu : warn);
    L->nerve_on = (L->look_priv && H->place == P_WASH_ROOM && H->act == ACT_WASH) ? 1u : 0u;
}

static void nerve_step(kas_state *s, uint32_t ms, look_req *rq)
{
    kas_look *L = &s->lk;
    uint32_t el = ms - L->glass_ms;

    if (!L->nerve_on)
        return;
    if (L->nerve == NERVE_NONE) {
        uint32_t earliest = KT->nerve_min_turn_ms > L->nerve_warn
                          ? KT->nerve_min_turn_ms - L->nerve_warn : 0u;
        if (s->her.decoy && L->look_view == V_NEAR) {
            catch_now(s, ms, rq);   /* she was already facing the glass */
            return;
        }
        /* one roll for every whole second held, from the earliest pause that
         * still leaves the turn at or after nerve_min_turn_ms */
        while ((uint32_t)(L->nerve_sec + 1u) * 1000u <= el && L->nerve_sec < 0xFFFFu) {
            uint32_t hz;
            L->nerve_sec++;
            if ((uint32_t)L->nerve_sec * 1000u < earliest)
                continue;
            hz = KT->nerve_base + KT->nerve_slope * L->nerve_sec
               + (uint32_t)s->her.haunted / KT->nerve_haunt_div;
            if (L->look_view == V_FAR)
                hz /= KT->nerve_far_div;
            if (hz > 1024u)
                hz = 1024u;
            if ((kas_rand(s) & 1023u) < hz) {
                L->nerve = NERVE_PAUSE;
                L->nerve_ms = ms;
                req(rq, KAS_REDRAW_PARTIAL, EN_LOOK, 1);
                break;
            }
        }
    } else if (L->nerve == NERVE_PAUSE && (uint32_t)(ms - L->nerve_ms) >= L->nerve_warn) {
        catch_now(s, ms, rq);
    }
}

static void open_glass(kas_state *s, uint32_t ms, look_req *rq)
{
    kas_look *L = &s->lk;
    const kas_her *H = &s->her;
    const kas_place_info *pi = kas_place(H->place);
    int priv = her_private(s);

    L->look_place = H->place;
    L->look_priv = (uint8_t)(priv ? 1 : 0);
    if (priv)
        L->look_view = (L->holds % 2u == 0u || !(pi->flags & PL_NEAR)) ? V_FAR : V_NEAR;
    else
        L->look_view = pi->page ? V_BOOK : (pi->flags & PL_NEAR) ? V_NEAR : V_FAR;
    if (L->holds < 255u)
        L->holds++;
    L->state = LK_GLASS;
    L->glass_ms = ms;
    if (priv) {
        s->clk.need_cleanse = 1;
        if (!H->first_look_done && H->place == P_WASH_ROOM
            && (L->line == LN_NONE || L->line == LN_HOT_WATER)) {
            L->line = LN_ONE_HOUR;
            L->line_shown = 0;
        }
        rq->tick = 1;               /* the tick means a look is being written ... */
    }                               /* ... so leaning in on a page is silent */
    req(rq, KAS_REDRAW_PARTIAL, EN_LOOK, 1);
    nerve_init(s);
    nerve_step(s, ms, rq);
}

static void knock_heard(kas_state *s, uint8_t n, uint32_t ms, look_req *rq)
{
    kas_look *L = &s->lk;
    kas_her *H = &s->her;

    /* an answer counts only to a question that was on the glass */
    if (L->question != Q_NONE && L->line_shown && (n == 2u || n == 3u)) {
        uint8_t in_hand = L->state != LK_REST && L->state != LK_DOWN;
        L->answer_q = L->question;
        L->question = Q_NONE;
        /* she says the count back; it is written, and a yes can tell her, only
         * once a frame saying it has been drawn (her_line_shown, F6). In the
         * hand that frame is drawn whatever; put down, it may never be. */
        L->line = n == 2u ? LN_TWO : LN_THREE;
        L->line_arg = 0;
        L->line_shown = 0;
        req(rq, KAS_REDRAW_PARTIAL, EN_LOOK, in_hand);
        return;
    }
    /* a noise: she looks up */
    if (H->act == ACT_WASH && H->place == P_WASH_ROOM)
        H->hour_over = 1;           /* at her hour she covers and goes */
    if (L->state == LK_GLASS && L->look_priv) {
        end_look(s, ms);
        L->state = LK_CATCH;
        L->nerve = NERVE_COVERED;
        L->beat_ms = ms - KT->catch_beat_ms;
        req(rq, KAS_REDRAW_PARTIAL, EN_LOOK, 1);
    } else if (L->state != LK_REST && L->state != LK_CATCH) {
        L->looked_up = 1;
        req(rq, KAS_REDRAW_PARTIAL, EN_LOOK, 0);
    }
}

static void knocks(kas_state *s, const kas_input *in, look_req *rq)
{
    kas_look *L = &s->lk;
    uint32_t ms = in->ms;

    /* outside the listening window the object would not hear them */
    if (in->knocks && look_listening(s, ms)) {
        uint32_t n = (uint32_t)L->knock_acc + in->knocks;
        L->knock_acc = (uint8_t)(n > 255u ? 255u : n);
        L->knock_ms = ms;
    }
    if (L->knock_acc && (uint32_t)(ms - L->knock_ms) >= KT->knock_gap_ms) {
        uint8_t n = L->knock_acc;
        L->knock_acc = 0;
        knock_heard(s, n, ms, rq);
    }
}

/* This step follows time nobody sensed (see the top of the file). back: ms
 * went back, so ms - stamp means nothing across the restart. */
static void look_gap(kas_state *s, uint32_t ms, uint8_t lifted, int back, look_req *rq)
{
    kas_look *L = &s->lk;
    uint32_t last = s->clk.last_ms;
    uint8_t held = L->state == LK_FLASH || L->state == LK_GLASS || L->state == LK_CATCH;

    /* the glass ends where it was last sensed: its seconds and its date */
    if (L->state == LK_GLASS)
        end_look_at(s, last, s->clk.last_unix);
    if (back) {
        /* every timer keeps the time it had sensed before the restart */
        uint32_t shift = ms - last;
        L->lift_ms += shift;
        L->flash_ms += shift;
        L->glass_ms += shift;
        L->down_ms += shift;
        L->fd_ms += shift;
        L->beat_ms += shift;
        L->knock_ms += shift;
        L->listen_ms += shift;
        L->nerve_ms += shift;
    }
    if (held) {
        /* the flash, the glass or the catch drop to the door: a private frame
         * comes off at once, and the thumb must come off before another hold */
        L->nerve = NERVE_NONE;
        L->nerve_on = 0;
        L->look_priv = 0;
        L->state = LK_HAND;
        L->pad_armed = 0;
        req(rq, KAS_REDRAW_PARTIAL, EN_LOOK, 1);
        if (!lifted)
            go_down(s, ms);         /* a restore is a put-down: ten sensed seconds */
    }
}

void look_step(kas_state *s, const kas_input *in, look_req *rq)
{
    kas_look *L = &s->lk;
    uint32_t ms = in->ms;
    uint8_t at_rest_down = in->face_down ? 1u : 0u;
    uint8_t lifted = (in->lifted && !at_rest_down) ? 1u : 0u;
    uint8_t pad = (in->pad && lifted) ? 1u : 0u;

    /* time nobody sensed: a restart, or a held thumb gone unsensed */
    if (s->clk.steps > 1u) {
        uint32_t delta = ms - s->clk.last_ms;
        int back = delta >= 0x80000000u;
        int held = L->state == LK_FLASH || L->state == LK_GLASS || L->state == LK_CATCH;
        int unseen = s->clk.dated && s->clk.last_unix
                  && in->unix_s > s->clk.last_unix + KT->gap_unseen_s;
        if (back || (held && (delta > KT->step_gap_ms || unseen)))
            look_gap(s, ms, lifted, back, rq);
    }

    /* face-down: at rest, face to the table, for ten seconds */
    if (!lifted && at_rest_down) {
        if (!L->fd_on) {
            L->fd_on = 1;
            L->fd_ms = ms;
        }
        if (!L->fd_settled && (uint32_t)(ms - L->fd_ms) >= KT->facedown_ms) {
            L->fd_settled = 1;
            if (s->clk.dated && her_in_hour(s) && !s->her.fd_tonight) {
                s->her.fd_tonight = 1;
                s->her.fd_line_due = 1;
                rec_add(s, KAS_REC_FACEDOWN, s->her.place, 0, 0);
            }
        }
    } else {
        L->fd_on = 0;
        L->fd_settled = 0;
    }

    if (!s->clk.dated) {
        /* clock lost: the last frame stands and no look begins. Only a private
         * frame is taken off the glass, and nothing is written. */
        if (L->state == LK_GLASS || L->state == LK_CATCH || L->state == LK_FLASH) {
            uint8_t was_glass = L->state != LK_FLASH;
            L->nerve = NERVE_NONE;
            L->nerve_on = 0;
            L->look_priv = 0;
            L->pad_armed = 0;
            L->state = LK_HAND;
            if (was_glass)
                req(rq, KAS_REDRAW_PARTIAL, EN_LOOK, 1);
            if (!lifted)
                go_down(s, ms);
        }
        L->knock_acc = 0;
        L->listen_on = 0;
        return;
    }

    switch (L->state) {
    case LK_REST:
        if (lifted)
            begin_lift(s, ms, pad, rq, 1);
        break;

    case LK_DOWN:
        if (lifted) {
            begin_lift(s, ms, pad, rq, 0);
            break;
        }
        if ((uint32_t)(ms - L->down_ms) >= KT->putdown_ms) {
            L->state = LK_REST;
            req(rq, s->clk.need_cleanse ? KAS_REDRAW_FULL : KAS_REDRAW_PARTIAL,
                L->covered_visit ? EN_COVER : EN_LOOK, 1);
            rq->visit_end = 1;
        }
        break;

    case LK_HAND:
        if (!lifted) {
            go_down(s, ms);
            break;
        }
        if (!pad) {
            L->pad_armed = 1;
            break;
        }
        if (L->pad_armed) {
            L->pad_armed = 0;
            start_hold(s, ms, rq);
        }
        break;

    case LK_FLASH:
        if (!lifted || !pad) {
            /* let go inside the grace window: the door again, nothing written */
            L->state = LK_HAND;
            L->pad_armed = pad ? 0u : 1u;
            req(rq, KAS_REDRAW_PARTIAL, EN_LOOK, 1);
            if (!lifted)
                go_down(s, ms);
            break;
        }
        if ((uint32_t)(ms - L->flash_ms) >= KT->hold_ms)
            open_glass(s, ms, rq);
        break;

    case LK_GLASS:
        if (!lifted || !pad) {
            end_look(s, ms);
            L->state = LK_HAND;
            L->pad_armed = pad ? 0u : 1u;
            req(rq, KAS_REDRAW_PARTIAL, EN_LOOK, 1);   /* release to the door */
            if (!lifted)
                go_down(s, ms);
            break;
        }
        nerve_step(s, ms, rq);
        break;

    case LK_CATCH: {
        uint32_t el = ms - L->beat_ms;
        if (!lifted) {
            L->nerve = NERVE_NONE;
            L->state = LK_HAND;
            L->pad_armed = 0;
            req(rq, KAS_REDRAW_PARTIAL, EN_LOOK, 1);
            go_down(s, ms);
        } else if (L->nerve == NERVE_TURNED && el >= KT->catch_beat_ms) {
            L->nerve = NERVE_COVERED;
            req(rq, KAS_REDRAW_PARTIAL, EN_LOOK, 1);
        } else if (L->nerve == NERVE_COVERED && el >= 2u * KT->catch_beat_ms) {
            L->nerve = NERVE_NONE;
            L->state = LK_HAND;
            L->pad_armed = 0;       /* the thumb must come off before another hold */
            req(rq, KAS_REDRAW_PARTIAL, EN_LOOK, 1);
        }
        break;
    }
    default:
        L->state = LK_REST;
        break;
    }

    if (!lifted && L->state == LK_REST)
        L->listen_on = L->listen_on && (uint32_t)(ms - L->listen_ms) < KT->listen_ms;
    knocks(s, in, rq);
}

void look_scene(const kas_state *s, kas_sv *sv, char *cap, char *page, char *art)
{
    const kas_look *L = &s->lk;

    switch (L->state) {
    case LK_REST:
        her_scene_stand(s, sv, art);
        return;                     /* nothing of her lines stays on the stand */
    case LK_GLASS:
    case LK_CATCH:
        her_scene_glass(s, L->look_view, L->look_place, L->nerve, L->looked_up, sv, page, art);
        break;
    default:                        /* LK_HAND, LK_FLASH, LK_DOWN */
        her_scene_hand(s, sv, art, L->looked_up);
        if (L->state == LK_FLASH)
            sv->fx |= FX_INVERT;
        break;
    }
    if (L->line)
        her_caption(s, L->line, L->line_arg, cap);
}
