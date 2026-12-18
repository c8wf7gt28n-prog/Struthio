/*
 * energy.c — the books (rulings F21, BUILD.md "Energy").
 *
 * Microamp-hours, integers only. Costs: a one-bit partial change 3 µAh, a
 * full cleanse 12 µAh, the look's warning flash one change (3 µAh); sleep
 * 280 µAh a day, charged by the hour. Harvest: 0.19 µAh per lux-hour on the
 * back, integrated minute by minute.
 *
 * Each local midnight the day's budget is set aside in this order:
 *   1. the cover frames for a look: the door and the wide view (3 + 12);
 *   2. her walk's floor (12 changes);
 *   3. looks, which may take at most a third of the day's changes;
 *   4. whatever is left goes to her walk as well.
 * The budget is yesterday's harvest less the day's sleep, plus a small loan
 * from the cell while the cell is healthy, and never more than the cell holds
 * above its floor. On the first day it is a fixed sum from the shipped charge.
 * Money not spent stays in the cell. Her first three hours are also paid from
 * a starting purse (en_purse), so an evening start never loses night one.
 *
 * A redraw is paid from one bucket. If that bucket is short the redraw does
 * not happen, unless it is one that must happen (taking a private frame off
 * the glass, the nerve's frames); those take the shortfall from the other
 * buckets and finally from the cell itself.
 *
 * Over a long gap (a drawer) the books run minute by minute without drawing:
 * harvest at the lesser of the light before and after the gap, sleep by the
 * hour, a new budget each midnight. Nothing is spent because nothing is drawn.
 */
#include "state.h"
#include "util.h"

static int32_t cover_need(void)
{
    return KT->cost_partial + KT->cost_full;
}

void en_init(kas_state *s)
{
    kas_memset(&s->en, 0, sizeof s->en);
    s->en.store = KT->ship;
    s->en.purse = KT->purse;
}

static void top_up(int32_t *bucket, int32_t want, int32_t *avail)
{
    int32_t t = want - *bucket;
    if (t > *avail)
        t = *avail;
    if (t <= 0)
        return;
    *bucket += t;
    *avail -= t;
}

/* day_one's starting purse (rulings F21 as changed on 15 December): it pays
 * her first evenings in full, in any light. Each minute of her hour while her
 * walk is in its first purse_days lit days, the cover frames, the looks and
 * her walk are topped up from it to what an evening needs, keeping back an
 * equal share for each of those evenings still to come. It is part of the
 * shipped charge, set aside, not extra charge; the day's own budget is set as
 * before, so a midnight inside her hour is topped up again the next minute. */
void en_purse(kas_state *s)
{
    kas_books *E = &s->en;
    uint32_t day = s->her.lit_day;
    uint32_t days = (uint32_t)KT->purse_days;
    int32_t keep, avail;

    if (E->purse <= 0 || day < 1u || day > days)
        return;
    keep = (int32_t)(days - day) * (KT->purse / KT->purse_days);
    avail = E->purse - keep;
    if (avail <= 0)
        return;
    top_up(&E->cover, cover_need(), &avail);
    top_up(&E->look, KT->purse_look, &avail);
    top_up(&E->walk, KT->purse_walk, &avail);
    E->purse = keep + avail;
}

int32_t en_cost(uint8_t kind)
{
    switch (kind) {
    case KAS_REDRAW_FULL:    return KT->cost_full;
    case KAS_REDRAW_FLASH:   return KT->cost_flash;
    case KAS_REDRAW_PARTIAL: return KT->cost_partial;
    default:                 return 0;
    }
}

void en_day_start(kas_state *s, int first)
{
    kas_books *E = &s->en;
    int32_t c = KT->cost_partial;
    int32_t b, avail, r, floor_changes, total_changes, look_changes;

    if (!first)
        E->yest_in = E->today_in;
    E->today_in = 0;
    E->today_out = 0;
    E->changes = 0;
    E->day_partial = 0;
    E->day_full = 0;
    E->day_flash = 0;

    if (first) {
        b = KT->day1_budget;
    } else {
        b = E->yest_in - KT->sleep_day;
        if (b < 0)
            b = 0;
        if (E->store >= KT->loan_min_store)
            b += KT->loan;
    }
    avail = E->store - KT->store_floor;
    if (avail < 0)
        avail = 0;
    if (b > avail)
        b = avail;
    E->budget = b;

    /* 1. the cover frames */
    E->cover = b >= cover_need() ? cover_need() : 0;
    r = b - E->cover;
    /* 2. her walk's floor */
    floor_changes = KT->walk_floor;
    if (floor_changes > r / c)
        floor_changes = r / c;
    r -= floor_changes * c;
    /* 3. looks: at most a third of the day's changes */
    total_changes = b / c;
    look_changes = total_changes / KT->look_share_div;
    if (look_changes > r / c)
        look_changes = r / c;
    E->look = look_changes * c;
    r -= E->look;
    /* 4. the rest to her walk */
    E->walk = floor_changes * c + r;
}

/* One minute of light on the back. */
void en_minute(kas_state *s, uint32_t back_lux)
{
    kas_books *E = &s->en;
    uint32_t add;

    /* 0.19 µAh per lux-hour = 190 nAh per lux-hour = 190 units of nAh/60 per
     * lux-minute; 60,000 units make one µAh. */
    E->acc += (uint32_t)KT->harvest_nah_luxh * back_lux;
    if (E->acc < 60000u)
        return;
    add = E->acc / 60000u;
    E->acc %= 60000u;
    E->today_in += (int32_t)add;
    E->store += (int32_t)add;
    if (E->store > KT->cell_cap)
        E->store = KT->cell_cap;
}

/* Sleep, charged for the hour that has just ended; 24 charges make 280. */
void en_hour(kas_state *s, uint32_t hour_started)
{
    kas_books *E = &s->en;
    uint32_t h = (hour_started + 23u) % 24u;
    int32_t cost = (KT->sleep_day * (int32_t)(h + 1u)) / 24 - (KT->sleep_day * (int32_t)h) / 24;

    E->store -= cost;
    if (E->store < 0)
        E->store = 0;
    E->today_out += cost;
}

static int32_t *bucket_ptr(kas_state *s, uint8_t bucket)
{
    switch (bucket) {
    case EN_LOOK:  return &s->en.look;
    case EN_COVER: return &s->en.cover;
    default:       return &s->en.walk;
    }
}

int en_can(const kas_state *s, uint8_t bucket, int32_t uah)
{
    int32_t have;
    switch (bucket) {
    case EN_LOOK:  have = s->en.look;  break;
    case EN_COVER: have = s->en.cover; break;
    default:       have = s->en.walk;  break;
    }
    return have >= uah && s->en.store >= uah;
}

static void take(int32_t *from, int32_t *need)
{
    int32_t t = *from < *need ? *from : *need;
    if (t <= 0)
        return;
    *from -= t;
    *need -= t;
}

int en_pay(kas_state *s, uint8_t bucket, uint8_t kind, int must)
{
    kas_books *E = &s->en;
    int32_t cost = en_cost(kind);
    int32_t *b = bucket_ptr(s, bucket);

    if (cost <= 0)
        return 1;
    if (E->store < cost)
        return 0;               /* the cell cannot pay at all */
    if (*b >= cost) {
        *b -= cost;
    } else {
        int32_t need;
        if (!must)
            return 0;
        need = cost - *b;
        *b = 0;
        take(&E->look, &need);  /* looks give way first, then the walk, */
        take(&E->walk, &need);  /* then the cover; the cell pays the rest */
        take(&E->cover, &need);
    }
    E->store -= cost;
    E->today_out += cost;
    E->changes++;
    switch (kind) {
    case KAS_REDRAW_FULL:  E->day_full++;    E->n_full++;    break;
    case KAS_REDRAW_FLASH: E->day_flash++;   E->n_flash++;   break;
    default:               E->day_partial++; E->n_partial++; break;
    }
    return 1;
}

int en_cover_ready(const kas_state *s)
{
    return s->en.cover >= cover_need();
}

/* After a covered visit, set the next visit's cover aside, from the looks. */
void en_rearm_cover(kas_state *s)
{
    kas_books *E = &s->en;
    int32_t need = cover_need() - E->cover;
    int32_t t;

    if (need <= 0)
        return;
    t = E->look < need ? E->look : need;
    if (t <= 0)
        return;
    E->look -= t;
    E->cover += t;
}

void kas_energy_get(const kas_state *s, kas_energy *out)
{
    int32_t c = KT->cost_partial;
    if (!out)
        return;
    kas_memset(out, 0, sizeof *out);
    if (!s)
        return;
    out->store_uah = s->en.store;
    out->today_in_uah = s->en.today_in;
    out->today_out_uah = s->en.today_out;
    out->today_changes = s->en.changes;
    out->walk_floor = (uint16_t)(s->en.walk > 0 ? s->en.walk / c : 0);
    out->look_cap = (uint16_t)(s->en.look > 0 ? s->en.look / c : 0);
    /* during a visit whose door was paid from the cover, what is still owed
     * is the cleanse that takes the private frame off */
    out->cover_ready = (uint8_t)(s->lk.covered_visit ? s->en.cover >= KT->cost_full
                                                     : en_cover_ready(s));
}
