/*
 * her.c — Kasandra's life on the real clock.
 *
 * Her day (local time; the numbers are in the tunables table in look.c):
 *   07:00 wake and dress at camp; 07:30 to 12:00 the morning's places;
 *   12:00 a meal at camp; 13:00 to 18:00 the afternoon's places; 18:00 a meal;
 *   then camp until her private hour, which starts at the hour the owner named
 *   (default 21:00) and drifts toward the hour the object is most often lifted
 *   until she knows; then the map hour (at the Watch Desk once she has found
 *   it); sleep at 23:00. Her hour wins over everything; the map hour over sleep.
 *   Her first hour is the named one if it is still ahead on the day she wakes;
 *   otherwise it starts half an hour after she wakes (day_one), so a life begun
 *   in the evening still washes on its first night.
 *
 * Her walk runs on lit days: the day's places come from the schedule in
 * berths.c, indexed by lit days lived. A day with less than an hour of light
 * on the face does not advance her walk. She enters no new place while the
 * face is dark (or while nobody was there to see, during a gap), nor when the
 * day's walk money cannot show her arriving: she waits.
 *
 * What she knows: alone; uneasy after the first completed look; testing after
 * a pattern (looks on 3 of the last 5 nights, not before lit day 14); knows
 * not before lit day 21, when caught while testing, or told by a knock count
 * she said back, or on lit day 75 when she works it out.
 *
 * The haunting: until she knows, a catch is a ghost. Each catch raises how
 * haunted she believes the place is, ends her wash for the night, and leaves
 * a ward at camp the next morning (salt by the door, then the lamp left
 * burning, then chalk). Once haunted she washes faster, half-turned from the
 * near glass, and sleeps dressed. Every turned frame is covered, and after
 * her first catch her tell is too.
 *
 * This file also composes the frames from her state (the stand view, the
 * hand view or door, the glasses), and names each plate in the art_slot.
 * Code never draws a body: the renderer draws a plain silhouette.
 */
#include "state.h"
#include "util.h"

#define SAID(H, l) ((H)->said & (1u << (l)))
#define SAY(H, l)  ((H)->said |= (1u << (l)))

static int in_win(uint32_t mod, uint32_t start, uint32_t len)
{
    start %= 1440u;
    return ((mod + 1440u - start) % 1440u) < len;
}

uint32_t her_local_mod(const kas_state *s)
{
    return s->clk.life_min % 1440u;
}

static uint32_t hour_start(const kas_her *H)
{
    return ((uint32_t)H->her_hour * 60u) % 1440u;
}

/* Her first hour (day_one): the owner's named hour if it is still ahead on the
 * day she wakes; otherwise half an hour after she wakes. For "that day" a day
 * runs from first_day_turn (05:00), so an hour after midnight belongs to the
 * evening before it. Returns the local minute (since 1970) her first hour
 * starts when it is not the named one, else 0. */
static uint32_t first_hour_min(const kas_state *s)
{
    uint32_t turn = KT->first_day_turn % 1440u;
    uint32_t woke = s->clk.woke_min % 1440u;
    uint32_t named = ((uint32_t)s->her.owner_hour * 60u) % 1440u;

    if ((named + 1440u - turn) % 1440u >= (woke + 1440u - turn) % 1440u)
        return 0;
    return s->clk.woke_min + KT->first_wait_min;
}

#define NOT_IN_HOUR 0xFFFFFFFFu

/* Minutes into her hour at this minute of her life, or NOT_IN_HOUR. Until her
 * first hour is over, only the first hour counts. */
static uint32_t hour_into(const kas_state *s)
{
    uint32_t life = s->clk.life_min;
    uint32_t f = first_hour_min(s);
    uint32_t mod = life % 1440u, hh = hour_start(&s->her);

    if (f && life < f + KT->wash_len)
        return life >= f ? life - f : NOT_IN_HOUR;
    if (!in_win(mod, hh, KT->wash_len))
        return NOT_IN_HOUR;
    return (mod + 1440u - hh) % 1440u;
}

int her_in_hour(const kas_state *s)
{
    return hour_into(s) != NOT_IN_HOUR;
}

/* ---- Where she wants to be at this minute ---------------------------------- */
static void her_want(const kas_state *s, uint32_t mod, uint8_t *pl, uint8_t *act, uint8_t *stop)
{
    const kas_her *H = &s->her;
    uint32_t hh = hour_start(H);
    const kas_day *d;
    uint32_t w0, w1, base, k;

    *stop = KAS_PLACE_NONE;
    if (!(H->events & EV_WOKE)) {
        *pl = P_BERTH_HALL;
        *act = ACT_WAKE;
        return;
    }
    if (her_in_hour(s)) {
        if (H->hour_over) {
            *pl = P_WAKE_ROOM;
            *act = ACT_COVERED;
        } else {
            *pl = P_WASH_ROOM;
            *act = ACT_WASH;
        }
        return;
    }
    if (in_win(mod, hh + KT->wash_len, KT->map_len)) {
        *pl = (H->events & EV_DESK) ? P_WATCH_DESK : P_WAKE_ROOM;
        *act = ACT_MAP;
        return;
    }
    *pl = P_WAKE_ROOM;
    if (in_win(mod, KT->sleep_min, (KT->wake_min + 1440u - KT->sleep_min) % 1440u)) {
        *act = ACT_SLEEP;
        return;
    }
    if (in_win(mod, KT->wake_min, KT->dress_len)) {
        *act = ACT_DRESS;
        return;
    }
    if (in_win(mod, KT->lunch_min, KT->meal_len) || in_win(mod, KT->supper_min, KT->meal_len)) {
        *act = ACT_EAT;
        return;
    }
    *act = ACT_CAMP;

    /* the day's places */
    d = kas_day_plan(H->lit_day);
    if (!d->n)
        return;
    {
        uint32_t woke_mod = s->clk.woke_min % 1440u;
        int first_day = (s->clk.life_min / 1440u) == (s->clk.woke_min / 1440u);
        if (first_day && woke_mod + KT->berth_wake_min > KT->morning_min) {
            /* she woke late on her first day: the day's places in what is left
             * of it, before her hour */
            w0 = woke_mod + KT->berth_wake_min;
            w1 = hh > 10u ? hh - 10u : 0u;
            if (w1 <= w0 || mod < w0 || mod >= w1)
                return;
            base = 0;
            k = d->n;
        } else if (mod >= KT->morning_min && mod < KT->lunch_min) {
            w0 = KT->morning_min;
            w1 = KT->lunch_min;
            base = 0;
            k = (d->n + 1u) / 2u;
        } else if (mod >= KT->lunch_min + KT->meal_len && mod < KT->supper_min) {
            w0 = KT->lunch_min + KT->meal_len;
            w1 = KT->supper_min;
            base = (d->n + 1u) / 2u;
            k = d->n - base;
        } else {
            return;
        }
    }
    if (!k)
        return;
    {
        uint32_t i = base + (mod - w0) * k / (w1 - w0);
        if (i >= d->n)
            i = d->n - 1u;
        *pl = d->stop[i].place;
        *act = ACT_WORK;
        *stop = (uint8_t)i;
    }
}

/* ---- How she stands and what she wears, from what she is doing -------------- */
static void her_pose(kas_state *s)
{
    kas_her *H = &s->her;
    const kas_place_info *pi = kas_place(H->place);
    uint8_t coat = (H->events & EV_COAT) ? 1u : 0u;
    uint8_t out = (coat && (pi->flags & PL_COLD)) ? DRESS_COAT : DRESS_WORK;
    uint8_t warm = coat ? DRESS_COAT : DRESS_WORK;

    H->facing = 2;
    switch (H->act) {
    case ACT_WAKE:
        H->pose = POSE_SIT;
        H->dress = DRESS_UNDER;
        break;
    case ACT_SLEEP:
        H->pose = POSE_LIE;
        /* after a night light she sleeps dressed */
        H->dress = (H->haunted || H->knowing >= KNOW_UNEASY) ? DRESS_WORK : DRESS_UNDER;
        H->facing = 1;
        break;
    case ACT_DRESS:
        H->pose = POSE_STAND;
        H->dress = DRESS_WORK;
        break;
    case ACT_CAMP:
    case ACT_EAT:
        H->pose = POSE_SIT;
        H->dress = DRESS_WORK;
        H->facing = 1;
        break;
    case ACT_WALK:
        H->pose = POSE_WALK;
        H->dress = out;
        H->facing = (H->place & 1u) ? 1 : 2;
        break;
    case ACT_WORK: {
        const kas_day *d = kas_day_plan(H->lit_day);
        H->pose = (H->stop < d->n) ? d->stop[H->stop].pose : POSE_STAND;
        H->dress = out;
        break;
    }
    case ACT_WASH: {
        static const uint8_t cyc[4] = { POSE_STAND, POSE_CROUCH, POSE_REACH, POSE_CROUCH };
        uint32_t m = hour_into(s);
        uint32_t end = H->haunted ? KT->wash_fast : KT->wash_calm;
        /* the trough faces the near glass; once haunted she keeps half-turned */
        uint8_t trough = H->haunted ? 1u : 3u;
        if (H->decoy) {
            /* testing: tonight she waits dressed by the trough, watching the near glass */
            H->pose = POSE_STAND;
            H->dress = DRESS_WORK;
            H->facing = 3;
        } else if (m < KT->undress_len) {
            H->pose = POSE_STAND;
            H->dress = DRESS_UNDER;
            H->facing = trough;
        } else if (m < end) {
            H->pose = cyc[(m / 4u) % 4u];   /* a new still every few minutes */
            H->dress = DRESS_NONE;
            H->facing = trough;
        } else {
            H->pose = POSE_STAND;
            H->dress = DRESS_WORK;
            H->facing = 1;
        }
        break;
    }
    case ACT_MAP:
        H->pose = POSE_SIT;
        H->dress = warm;
        break;
    case ACT_COVERED:
        H->pose = POSE_SIT;
        H->dress = warm;
        H->facing = 3;
        break;
    case ACT_WAIT:
    default:
        H->pose = POSE_STAND;
        H->dress = out;
        break;
    }
}

static void settle(kas_her *H)
{
    H->st_place = H->place;
    H->st_act = H->act;
    H->st_pose = H->pose;
    H->st_dress = H->dress;
    H->st_facing = H->facing;
    H->st_stop = H->stop;
}

/* ---- Life ----------------------------------------------------------------------- */
void her_init(kas_state *s, uint8_t owner_hour)
{
    kas_her *H = &s->her;
    kas_memset(H, 0, sizeof *H);
    if (owner_hour > 23u)
        owner_hour = 21u;
    H->owner_hour = owner_hour;
    H->her_hour = owner_hour;
    H->lit_day = 1;
    H->place = P_BERTH_HALL;
    H->stop = KAS_PLACE_NONE;
    H->st_place = P_BERTH_HALL;
    H->st_stop = KAS_PLACE_NONE;
}

/* The first dated step: berth 09's lid lifts. */
void her_start(kas_state *s)
{
    kas_her *H = &s->her;
    H->place = P_BERTH_HALL;
    H->visited = (uint16_t)(1u << P_BERTH_HALL);
    H->act = ACT_WAKE;
    H->stop = KAS_PLACE_NONE;
    her_pose(s);
    settle(H);
}

void her_minute(kas_state *s, int dark)
{
    kas_her *H = &s->her;
    uint32_t mod = her_local_mod(s);
    uint8_t want, wact, wstop, act;
    uint32_t into = hour_into(s);
    int waiting = 0;

    if (!(H->events & EV_WOKE) && s->clk.life_min - s->clk.woke_min >= KT->berth_wake_min)
        H->events |= EV_WOKE;
    if (mod == KT->wake_min) {
        /* the morning after a catch: the ward is down */
        if (H->wards_due) {
            H->wards |= H->wards_due;
            H->wards_due = 0;
            H->morning_after = 1;
        }
        s->clk.need_full = 1;   /* the day's first frame is a full cleanse */
    }
    if (into == 0u) {
        H->hour_over = 0;
        H->asked_tonight = 0;
        H->fd_line_due = 0;
        /* testing: some nights she faces the near glass, waiting, with no tell */
        H->decoy = (H->knowing == KNOW_TESTING && (kas_rand(s) % 8u) < KT->decoy_in_8) ? 1u : 0u;
    }
    if (into != NOT_IN_HOUR)
        en_purse(s);            /* her first evenings are paid in full, in any light */

    her_want(s, mod, &want, &wact, &wstop);
    act = wact;
    if (H->place != want) {
        if (H->moved < 0xFFFFu)
            H->moved++;
        if (H->moved >= KT->walk_step_min) {
            int nx = kas_next_hop(H->events, H->place, want);
            if (nx < 0) {
                waiting = 1;            /* a gate */
            } else {
                uint16_t bit = (uint16_t)(1u << (uint32_t)nx);
                if (!(H->visited & bit) && (dark || !en_can(s, EN_WALK, KT->cost_partial))) {
                    waiting = 1;        /* no new place in the dark, or unshown */
                } else {
                    H->place = (uint8_t)nx;
                    H->visited |= bit;
                    H->moved = 0;
                    H->dwell = 0;
                }
            }
        }
        if (H->place != want)
            act = waiting ? ACT_WAIT : ACT_WALK;
    } else {
        if (H->dwell < 0xFFFFu)
            H->dwell++;
        if (H->moved < 0xFFFFu)
            H->moved++;
    }
    H->act = act;
    H->stop = (H->place == want && act == ACT_WORK) ? wstop : KAS_PLACE_NONE;

    if (act == ACT_WORK && H->stop != KAS_PLACE_NONE && H->dwell >= KT->stop_event_min) {
        const kas_day *d = kas_day_plan(H->lit_day);
        if (H->stop < d->n)
            H->events |= d->stop[H->stop].ev;
    }
    if (act == ACT_WASH && H->place == P_WASH_ROOM)
        H->events |= EV_WASHED;

    her_pose(s);
    if (H->place == want || act == ACT_WAIT)
        settle(H);
}

/* The building moves her hour toward the hour the object is most often lifted,
 * one hour a night, within drift_span of the hour the owner named. */
static void drift(kas_her *H)
{
    uint32_t best = H->her_hour;
    uint32_t bestc = H->lift_hour[H->her_hour % 24u];
    int span = (int)KT->drift_span;

    for (int d = -span; d <= span; d++) {
        uint32_t h = (uint32_t)((int)H->owner_hour + d + 24) % 24u;
        if (H->lift_hour[h] > bestc) {
            best = h;
            bestc = H->lift_hour[h];
        }
    }
    if (bestc < KT->drift_min_lifts || best == H->her_hour)
        return;
    {
        uint32_t fwd = (best + 24u - H->her_hour) % 24u;
        H->her_hour = (uint8_t)((H->her_hour + (fwd <= 12u ? 1u : 23u)) % 24u);
    }
}

/* Local midnight. */
void her_day_end(kas_state *s)
{
    kas_her *H = &s->her;
    int lit = s->clk.lit_min >= KT->lit_day_min;

    s->clk.lit_min = 0;
    if (lit) {
        /* her walk advances on lit days; day 1 holds until her first night */
        if ((H->lit_day > 1u || (H->events & EV_WASHED)) && H->lit_day < 0xFFFFu)
            H->lit_day++;
        if (H->events & EV_VALVE)
            H->frost = (uint8_t)(H->frost + 4u > 24u ? 24u : H->frost + 4u);
        /* a long dark just ended: keep it to say until she has said it */
        if (H->dark_run >= KT->dark_line_days && !H->dark_told)
            H->dark_back = H->dark_run;
        H->dark_run = 0;
    } else {
        if (H->dark_run == 0u)
            H->dark_told = 0;       /* a new dark begins */
        if (H->dark_run < 255u)
            H->dark_run++;
    }

    H->look_nights = (uint8_t)((H->look_nights << 1) | (H->looked_today ? 1u : 0u));
    if (H->looked_today) {
        if (H->nights_looked < 0xFFFFu)
            H->nights_looked++;
        if ((H->events & EV_TALLY) && H->tally < 40u)
            H->tally++;
    }

    if (H->knowing == KNOW_UNEASY && H->lit_day >= KT->testing_day
        && kas_popcount(H->look_nights & KT->pattern_mask) >= KT->pattern_need)
        H->knowing = KNOW_TESTING;
    if (H->knowing < KNOW_KNOWS && H->lit_day >= KT->worked_out_day) {
        H->knowing = KNOW_KNOWS;
        H->how = HOW_WORKED_OUT;
    }

    if (++H->drift_days >= KT->drift_decay_days) {
        H->drift_days = 0;
        for (unsigned h = 0; h < 24u; h++)
            H->lift_hour[h] = (uint16_t)(H->lift_hour[h] >> 1);
    }
    if (H->knowing < KNOW_KNOWS)
        drift(H);

    H->looked_today = 0;
    H->fd_tonight = 0;
    H->morning_after = 0;
}

int her_private(const kas_state *s)
{
    const kas_her *H = &s->her;
    return (H->place == P_WASH_ROOM && H->act == ACT_WASH)
        || (H->place == P_WAKE_ROOM && H->act == ACT_SLEEP);
}

void her_lifted(kas_state *s)
{
    uint32_t h = her_local_mod(s) / 60u;
    if (s->her.lift_hour[h] < 0xFFFFu)
        s->her.lift_hour[h]++;
}

/* A completed look at a private place. */
void her_look_done(kas_state *s)
{
    kas_her *H = &s->her;
    H->looked_today = 1;
    if (!H->first_look_done) {
        H->first_look_done = 1;
        H->look_line_due = 1;
    }
    if (H->knowing == KNOW_ALONE)
        H->knowing = KNOW_UNEASY;   /* the tick sounds in her room too */
}

/* She turned while the glass was lit. */
void her_caught(kas_state *s)
{
    kas_her *H = &s->her;
    uint32_t h;
    if (H->catches < 255u)
        H->catches++;
    h = (uint32_t)H->haunted + KT->haunt_per_catch;
    H->haunted = (uint8_t)(h > 255u ? 255u : h);
    /* a ward for good, down by the next morning */
    H->wards_due |= (uint8_t)(H->catches == 1u ? FX_SALT
                            : H->catches == 2u ? FX_LAMP_LIT : FX_CHALK);
    H->hour_over = 1;               /* she covers; her hour is over */
    if (H->knowing == KNOW_ALONE)
        H->knowing = KNOW_UNEASY;
    /* before lit day 21 a catch is a ghost; never past testing */
    if (H->knowing == KNOW_TESTING && H->lit_day >= KT->knows_day) {
        H->knowing = KNOW_KNOWS;
        H->how = HOW_CAUGHT;
    }
}

/* Her line at a catch (said on the turned frame), or LN_NONE. The first catch
 * is "Who's there?". Before lit day 21 a later catch is still a ghost to her:
 * once she has read the day-book, the man who went down; before that,
 * nothing. "Ghosts are cold. This glass is warm." argues that it is no ghost,
 * so it waits for the first catch from lit day 21 on. */
uint8_t her_catch_line(const kas_state *s)
{
    const kas_her *H = &s->her;

    if (H->catches <= 1u)
        return LN_WHO;
    if (H->lit_day >= KT->knows_day)
        return SAID(H, LN_GHOSTS) ? LN_NONE : LN_GHOSTS;
    if ((H->events & EV_DESK) && !SAID(H, LN_WENT_DOWN))
        return LN_WENT_DOWN;
    return LN_NONE;
}

/* She asked "Are you alive?" and said back two knocks. */
void her_told(kas_state *s)
{
    kas_her *H = &s->her;
    if (H->knowing == KNOW_TESTING && H->lit_day >= KT->knows_day) {
        H->knowing = KNOW_KNOWS;
        H->how = HOW_TOLD;
    }
}

/* ---- Her line for this visit: at most one spoken fact ----------------------
 * Choosing a line changes nothing: a line counts as said only once a frame
 * carrying it has been drawn (her_line_shown), so a lift the day's books
 * cannot show does not spend it. */
uint8_t her_pick_line(const kas_state *s, uint8_t *arg, uint8_t *question)
{
    const kas_her *H = &s->her;
    int at_hour = her_in_hour(s);

    *arg = 0;
    *question = Q_NONE;

    if ((H->dark_run >= KT->dark_line_days || H->dark_back) && !H->dark_told) {
        *arg = H->dark_run > H->dark_back ? H->dark_run : H->dark_back;
        return LN_DARK_DAYS;
    }
    if (H->knowing >= KNOW_KNOWS) {
        if (!(SAID(H, LN_KNOWS_CAUGHT) || SAID(H, LN_KNOWS_TOLD)
              || SAID(H, LN_KNOWS_WORKED) || SAID(H, LN_MANNERS))) {
            *arg = (uint8_t)(H->nights_looked > 255u ? 255u : H->nights_looked);
            return H->how == HOW_CAUGHT ? LN_KNOWS_CAUGHT
                 : H->how == HOW_TOLD ? LN_KNOWS_TOLD
                 : rec_kind_count(s, KAS_REC_LOOK) ? LN_KNOWS_WORKED : LN_MANNERS;
        }
        if (H->fd_line_due)
            return LN_LOOKED_AWAY;
    }
    if (H->morning_after && H->place == P_WAKE_ROOM) {
        if ((H->wards & FX_SALT) && !SAID(H, LN_SALT))
            return LN_SALT;
        if ((H->wards & FX_LAMP_LIT) && !SAID(H, LN_LAMP))
            return LN_LAMP;
    }
    if (H->fd_line_due && !SAID(H, LN_DARK_AT))
        return LN_DARK_AT;
    if (H->look_line_due && !at_hour)
        return LN_TICKED;
    if (at_hour && !SAID(H, LN_HOT_WATER))
        return LN_HOT_WATER;
    if (H->knowing == KNOW_TESTING) {
        if (!SAID(H, LN_PATTERN)) {
            uint32_t n = (uint32_t)H->nights_looked + H->looked_today;
            *arg = (uint8_t)(n > 255u ? 255u : n);
            return LN_PATTERN;
        }
        if (!SAID(H, LN_EVERY_TICK))
            return LN_EVERY_TICK;
        if ((H->act == ACT_SLEEP || H->act == ACT_MAP) && !H->asked_tonight) {
            if (H->lit_day >= KT->knows_day) {
                *question = Q_ALIVE;
                return LN_ALIVE;
            }
            if (!SAID(H, LN_THIRTEEN)) {
                *question = Q_THIRTEEN;
                return LN_THIRTEEN;
            }
        }
    }
    if (H->act == ACT_WORK && H->stop < KAS_DAY_STOPS) {
        const kas_day *d = kas_day_plan(H->lit_day);
        uint8_t l = H->stop < d->n ? d->stop[H->stop].line : LN_NONE;
        if (l && !SAID(H, l))
            return l;
    }
    return LN_NONE;
}

/* A frame carrying this line has been drawn: it has been said. */
void her_line_shown(kas_state *s, uint8_t line)
{
    kas_her *H = &s->her;

    switch (line) {
    case LN_DARK_DAYS:
        H->dark_told = 1;
        H->dark_back = 0;
        return;                     /* said again after another long dark */
    case LN_LOOKED_AWAY:
        H->fd_line_due = 0;
        return;
    case LN_ALIVE:
        H->asked_tonight = 1;       /* asked again on later nights */
        return;
    case LN_TWO:
    case LN_THREE:
        /* the count is said back: only now is it written (F6), and only now
         * can a yes to "Are you alive?" tell her */
        rec_add(s, KAS_REC_KNOCK, H->place, 0, line == LN_TWO ? 2u : 3u);
        if (line == LN_TWO && s->lk.answer_q == Q_ALIVE)
            her_told(s);
        s->lk.answer_q = Q_NONE;
        return;
    case LN_DARK_AT:
        H->fd_line_due = 0;
        break;
    case LN_TICKED:
        H->look_line_due = 0;
        break;
    case LN_THIRTEEN:
        H->asked_tonight = 1;
        break;
    default:
        break;
    }
    if (line > LN_NONE && line < LN_COUNT)
        SAY(H, line);
}

/* Expand a line: %N / %n a number in words, %h her hour in words. */
void her_caption(const kas_state *s, uint8_t line, uint8_t arg, char *out)
{
    const char *t = kas_line_text(line);
    char w[24];

    out[0] = 0;
    for (; *t; t++) {
        if (t[0] == '%' && t[1]) {
            t++;
            if (*t == 'N' || *t == 'n')
                kas_numword(w, sizeof w, arg, *t == 'N');
            else if (*t == 'h')
                kas_hourword(w, sizeof w, s->her.her_hour, 0);
            else {
                w[0] = *t;
                w[1] = 0;
            }
        } else {
            w[0] = *t;
            w[1] = 0;
        }
        kas_strcat(out, KAS_CAP_BYTES, w);
    }
}

/* ---- Frames --------------------------------------------------------------------- */
static void art_set(char *art, uint8_t place, uint8_t view, const char *phrase)
{
    art[0] = 0;
    kas_strcat(art, KAS_ART_BYTES, kas_place(place)->name);
    kas_strcat(art, KAS_ART_BYTES, ", ");
    kas_strcat(art, KAS_ART_BYTES, kas_view_name(view));
    kas_strcat(art, KAS_ART_BYTES, ": ");
    kas_strcat(art, KAS_ART_BYTES, phrase);
}

static const char *act_phrase(const kas_state *s, uint8_t act, uint8_t place, uint8_t stop)
{
    switch (act) {
    case ACT_WAKE:    return kas_art_text(ART_BERTH_WAKE);
    case ACT_SLEEP:   return kas_art_text(ART_SLEEP_FAR);
    case ACT_DRESS:   return kas_art_text(ART_DRESSING);
    case ACT_EAT:     return kas_art_text(ART_EAT);
    case ACT_CAMP:    return kas_art_text(ART_CAMP);
    case ACT_MAP:     return kas_art_text(place == P_WATCH_DESK ? ART_MAP_DESK : ART_MAP_CAMP);
    case ACT_WALK:    return kas_art_text(ART_WALK);
    case ACT_WAIT:    return kas_art_text(ART_WAIT);
    case ACT_COVERED: return kas_art_text(ART_CAMP_COVERED);
    case ACT_WASH:    return kas_art_text(ART_WASH_DRESSED);
    case ACT_WORK: {
        const kas_day *d = kas_day_plan(s->her.lit_day);
        if (stop < d->n && d->stop[stop].place == place)
            return d->stop[stop].art;
        return kas_art_text(ART_WAIT);
    }
    default:          return kas_art_text(ART_EMPTY);
    }
}

/* Marks in a place that do not depend on where she is. */
static uint16_t place_fx(const kas_state *s, uint8_t place, uint8_t act)
{
    const kas_her *H = &s->her;
    uint16_t fx = 0;

    if (place == P_WAKE_ROOM) {
        fx |= H->wards;
        if (act == ACT_SLEEP && (H->events & EV_LAMP) && (H->haunted || H->knowing >= KNOW_UNEASY))
            fx |= FX_LAMP_LIT;  /* she sleeps with the lamp on */
        if (act == ACT_COVERED && (H->events & EV_LAMP))
            fx |= FX_LAMP_LIT;  /* after a catch she sits up by her lamp */
    }
    if (place == P_TRUNK_DOOR)
        fx |= FX_TALLY_OTHER | ((H->events & EV_TALLY) ? FX_TALLY_HERS : 0u);
    if (place == P_ROUND && (H->events & EV_CHALK))
        fx |= FX_CHALK;
    if (place == P_COLD_LOCK)
        fx |= FX_COAT_PEG;
    if (place == P_WASH_ROOM && her_in_hour(s))
        fx |= FX_WATER | FX_STEAM;
    return fx;
}

/* Her feet: 0, 0 asks the renderer to put her on the place's own spot for the
 * view and pose (core/render.h). Only the renderer knows where the floor, the
 * bench and the trough are drawn, so the core sends no screen coordinates. */
static void spot(kas_sv *sv)
{
    sv->her_x = 0;
    sv->her_y = 0;
}

/* On the stand: the wide view of wherever she settled. Never private. */
void her_scene_stand(const kas_state *s, kas_sv *sv, char *art)
{
    const kas_her *H = &s->her;

    sv->view = V_STAND;
    sv->frost = H->frost;
    sv->tally_count = H->tally;
    if (H->st_act == ACT_WASH) {
        /* her hour: her camp, empty, steam at the wash-room door */
        sv->place = P_WAKE_ROOM;
        sv->pose = POSE_NONE;
        sv->fx = (uint16_t)(FX_STEAM | H->wards);
        art_set(art, P_WAKE_ROOM, V_STAND, kas_art_text(ART_CAMP_STEAM));
    } else {
        sv->place = H->st_place;
        sv->pose = H->st_pose;
        sv->dress = H->st_dress;
        sv->facing = H->st_facing;
        sv->fx = place_fx(s, H->st_place, H->st_act);
        sv->night = H->st_act == ACT_SLEEP ? 1u : 0u;
        if (sv->pose != POSE_NONE)
            spot(sv);
        if (H->st_act == ACT_SLEEP)
            art_set(art, H->st_place, V_STAND, kas_art_text(ART_CAMP_NIGHT));
        else
            art_set(art, H->st_place, V_STAND, act_phrase(s, H->st_act, H->st_place, H->st_stop));
    }
    sv->stamp = sv->place;
}

/* Lifted: at a private place the door; anywhere else the wide view of where
 * she is now (the hand view, where her lines are drawn). */
void her_scene_hand(const kas_state *s, kas_sv *sv, char *art, uint8_t looked_up)
{
    const kas_her *H = &s->her;

    sv->frost = H->frost;
    sv->tally_count = H->tally;
    sv->place = H->place;
    sv->stamp = H->place;
    if (her_private(s)) {
        sv->view = V_DOOR;
        sv->pose = POSE_NONE;
        if (H->place == P_WASH_ROOM) {
            /* the peg is empty when she has left her hour early, and on decoy
             * nights (she kept her coat on: the tell) */
            uint8_t no_coat = (H->hour_over || H->decoy) ? 1u : 0u;
            sv->fx = FX_STEAM | (no_coat ? 0u : FX_COAT_PEG);
            art_set(art, H->place, V_DOOR,
                    kas_art_text(no_coat ? ART_DOOR_WASH_NOCOAT : ART_DOOR_WASH));
        } else {
            sv->fx = place_fx(s, H->place, H->act) & (uint16_t)FX_LAMP_LIT;
            sv->night = 1;
            art_set(art, H->place, V_DOOR, kas_art_text(ART_DOOR_BED));
        }
        return;
    }
    sv->view = V_STAND;
    sv->pose = H->pose;
    sv->dress = H->dress;
    sv->facing = H->facing;
    sv->fx = place_fx(s, H->place, H->act);
    sv->night = H->act == ACT_SLEEP ? 1u : 0u;
    if (looked_up && sv->pose != POSE_NONE) {
        sv->pose = POSE_STAND;      /* a knock: she looks up */
        sv->facing = 3;
    }
    if (sv->pose != POSE_NONE)
        spot(sv);
    art_set(art, H->place, V_STAND, act_phrase(s, H->act, H->place, H->stop));
}

/* The watch book: his last line, then the owner's last looks, stamped. */
static void watch_book(const kas_state *s, char *out)
{
    uint16_t idx[4];
    unsigned n = 0;
    uint16_t count = s->rec.count;

    kas_strcpy(out, KAS_PAGE_BYTES, kas_page_text(PG_BOOK));
    for (uint32_t i = count; i > 0u && n < 4u; i--) {
        kas_rec r;
        if (kas_record_get(s, (uint16_t)(i - 1u), &r) && r.kind == KAS_REC_LOOK)
            idx[n++] = (uint16_t)(i - 1u);
    }
    while (n > 0u) {
        kas_rec r, nx;
        char line[32];
        int64_t local;
        int caught = 0;
        size_t k;

        n--;
        kas_record_get(s, idx[n], &r);
        if (kas_record_get(s, (uint16_t)(idx[n] + 1u), &nx) && nx.kind == KAS_REC_CAUGHT
            && nx.unix_s == r.unix_s)
            caught = 1;
        local = (int64_t)r.unix_s + (int64_t)s->clk.tz_min * 60;
        if (local < 0)
            local = 0;
        kas_fmt_mmdd(line, (int32_t)(local / 86400));
        line[5] = ' ';
        kas_fmt_hhmm(line + 6, (uint32_t)((local / 60) % 1440));
        line[11] = 0;
        kas_strcat(line, sizeof line, " ");
        kas_strcat(line, sizeof line, kas_place(r.place)->stamp);
        kas_strcat(line, sizeof line, r.glass ? " NEAR " : " FAR ");
        k = kas_strlen(line);
        kas_fmt_uint(line + k, sizeof line - k, r.value);
        if (caught)
            kas_strcat(line, sizeof line, " (O)");
        kas_strcat(out, KAS_PAGE_BYTES, "\n");
        kas_strcat(out, KAS_PAGE_BYTES, line);
    }
}

/* Under the thumb: the far or near glass of a place, or a lean over its page. */
void her_scene_glass(const kas_state *s, uint8_t view, uint8_t place, uint8_t nerve,
                     uint8_t looked_up, kas_sv *sv, char *page, char *art)
{
    const kas_her *H = &s->her;
    int here = H->place == place;
    uint8_t far = view == V_FAR;
    uint8_t a = ART_NONE;

    sv->view = view;
    sv->place = place;
    sv->stamp = place;
    sv->frost = H->frost;
    sv->tally_count = H->tally;
    sv->fx = place_fx(s, place, here ? H->act : ACT_NONE);

    if (view == V_BOOK) {
        uint8_t pg = kas_place(place)->page;
        sv->page = pg;
        if (pg == PG_BOOK)
            watch_book(s, page);
        else
            kas_strcpy(page, KAS_PAGE_BYTES, kas_page_text(pg));
        art_set(art, place, V_BOOK, kas_page_art(pg));
        return;
    }

    if (!here) {
        sv->pose = POSE_NONE;
        a = place == P_WASH_ROOM ? ART_TROUGH_EMPTY : place == P_WAKE_ROOM ? ART_BED_EMPTY : ART_EMPTY;
        art_set(art, place, view, kas_art_text(a));
        return;
    }

    sv->pose = H->pose;
    sv->dress = H->dress;
    sv->facing = H->facing;
    sv->night = H->act == ACT_SLEEP ? 1u : 0u;
    spot(sv);

    if (place == P_WASH_ROOM && H->act == ACT_WASH) {
        uint32_t m = hour_into(s);
        uint32_t end = H->haunted ? KT->wash_fast : KT->wash_calm;
        /* the far glass is high behind her: facing the near glass is her back to the far */
        if (far)
            sv->facing = H->facing == 3u ? 0u : 2u;
        if (H->decoy)
            a = far ? ART_DECOY_FAR : ART_DECOY_NEAR;
        else if (m < KT->undress_len)
            a = far ? ART_UNDRESS_FAR : ART_UNDRESS_NEAR;
        else if (m < end)
            a = far ? (H->facing == 3u ? ART_WASH_FAR : ART_WASH_FAR_TURNED)
                    : (H->facing == 3u ? ART_WASH_NEAR_FACING : ART_WASH_NEAR_AWAY);
        else
            a = ART_WASH_DRESSED;
        if (!far && H->knowing >= KNOW_KNOWS) {
            sv->fx |= FX_CLOTH;     /* cloth over the near glass, her shadow behind */
            a = ART_WASH_CLOTH;
        }
    } else if (place == P_WAKE_ROOM && H->act == ACT_SLEEP) {
        a = far ? ART_SLEEP_FAR : ART_SLEEP_NEAR;
    } else if (looked_up && sv->pose != POSE_NONE) {
        sv->pose = POSE_STAND;
        sv->facing = 3;
    }

    /* Covered means the cloth from chest to thigh (day_one): every turned and
     * covered frame, and the tell once she has been caught, so her fear and
     * her bare body never share a frame. Dressed, she stays dressed. */
    switch (nerve) {
    case NERVE_PAUSE:
        sv->pose = POSE_PAUSE;      /* the warning beat: she stops, head lifting */
        a = ART_PAUSE;
        if (H->catches && (sv->dress == DRESS_NONE || sv->dress == DRESS_UNDER)) {
            sv->dress = DRESS_CLOTH;    /* after her first catch the tell is the cloth */
            a = ART_PAUSE_CLOTH;
        }
        break;
    case NERVE_TURNED:
        sv->pose = POSE_TURNED;     /* facing the lit glass */
        sv->facing = 3;
        sv->fx |= FX_GLOW;
        if (sv->dress == DRESS_NONE || sv->dress == DRESS_UNDER)
            sv->dress = DRESS_CLOTH;
        a = (H->decoy && place == P_WASH_ROOM) ? ART_DECOY_NEAR : ART_TURNED;
        break;
    case NERVE_COVERED:
        sv->pose = POSE_COVERED;    /* a covered frame */
        sv->facing = 0;
        if (sv->dress == DRESS_NONE || sv->dress == DRESS_UNDER)
            sv->dress = DRESS_CLOTH;
        a = ART_COVERED;
        break;
    default:
        break;
    }
    if (a != ART_NONE)
        art_set(art, place, view, kas_art_text(a));
    else
        art_set(art, place, view, act_phrase(s, H->act, place, H->stop));
}
