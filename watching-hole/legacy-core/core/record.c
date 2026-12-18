/*
 * record.c — what the object knows the owner did (rulings item 10, F17).
 *
 * Append-only. Never wiped: there is no function that clears it, and
 * kas_init is the only thing that starts an empty one. When the ring of
 * details is full the oldest detail is dropped, but the counts (all acts
 * ever, and acts by kind) are kept for good.
 *
 * Nothing dated is written while the clock is lost: rec_add refuses unless
 * this step carries a clock.
 */
#include "state.h"

void rec_add(kas_state *s, uint8_t kind, uint8_t place, uint8_t glass, uint8_t value)
{
    rec_add_at(s, s->clk.now, kind, place, glass, value);
}

/* The same, stamped with an earlier time this life sensed: a look that ended
 * at the last step before a gap is dated by that step, not by the step after. */
void rec_add_at(kas_state *s, uint32_t unix_s, uint8_t kind, uint8_t place, uint8_t glass,
                uint8_t value)
{
    kas_record *R = &s->rec;
    kas_rec *r;

    if (!s->clk.dated || !unix_s)
        return;
    r = &R->ring[R->head];
    r->unix_s = unix_s;
    r->kind = kind;
    r->place = place;
    r->glass = glass;
    r->value = value;
    R->head = (uint16_t)((R->head + 1u) % KAS_REC_CAP);
    if (R->count < KAS_REC_CAP)
        R->count++;
    R->total++;
    if (kind < KAS_REC_KINDS)
        R->kind[kind]++;
}

uint32_t rec_kind_count(const kas_state *s, uint8_t kind)
{
    return kind < KAS_REC_KINDS ? s->rec.kind[kind] : 0u;
}

uint16_t kas_record_count(const kas_state *s)
{
    return s ? s->rec.count : 0u;
}

/* i = 0 is the oldest detail still held. */
int kas_record_get(const kas_state *s, uint16_t i, kas_rec *out)
{
    const kas_record *R;
    uint32_t at;

    if (!s || !out || i >= s->rec.count)
        return 0;
    R = &s->rec;
    at = ((uint32_t)R->head + KAS_REC_CAP - R->count + i) % KAS_REC_CAP;
    out->unix_s = R->ring[at].unix_s;
    out->kind = R->ring[at].kind;
    out->place = R->ring[at].place;
    out->glass = R->ring[at].glass;
    out->value = R->ring[at].value;
    return 1;
}
