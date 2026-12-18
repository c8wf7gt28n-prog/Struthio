/*
 * glue.c — the browser harness's side of the core, compiled into kas.wasm.
 *
 * The page owns nothing but numbers. This file holds the one state buffer
 * (statically allocated, aligned, KAS_STATE_BYTES long) and exports a few
 * functions that take and return plain integers, so the page needs no
 * knowledge of C structs beyond the fixed offsets checked below.
 *
 * Exports (names as the page sees them):
 *   init(seed, owner_hour)                       start a new life
 *   valid()                                      1 if the state buffer holds a good life
 *   step(unix_s, tz_min, ms, lifted, face_down, pad, knocks, face_lux, back_lux)
 *                                                -> redraw | tick << 8 | listening << 9
 *   fb()                                         address of the frame buffer (KAS_FB_BYTES)
 *   state(), state_size(), state_cap()           the state buffer, its real size, its capacity
 *   energy()                                     address of a kas_energy, filled now
 *   debug()                                      address of a kas_debug, filled now
 *   rec_count(), rec_get(i)                      the record; rec_get gives the address
 *                                                of a kas_rec, or 0 past the end
 *
 * The page reads the structs by the byte offsets asserted at the bottom of
 * this file; if kas.h changes shape, this file stops compiling rather than
 * the page reading the wrong bytes.
 *
 * Freestanding: stdint.h and stddef.h only, no libc, no floats. The host
 * decides nothing; it passes sensor readings in and shows what comes out.
 */
#include <stdint.h>
#include <stddef.h>
#include "../core/kas.h"

#define EXPORT(name) __attribute__((export_name(name), used))

/* The one state buffer. 16-byte aligned so any struct the core keeps in it
 * is aligned whatever its members. */
static _Alignas(16) uint8_t state_buf[KAS_STATE_BYTES];

/* What the page reads by offset. Filled on request, never between. */
static struct {
    kas_energy energy;
    kas_debug  debug;
    kas_rec    rec;
} view;

static kas_state *S(void)
{
    return (kas_state *)(void *)state_buf;
}

EXPORT("init")
void glue_init(uint32_t seed, uint32_t owner_hour)
{
    kas_init(S(), seed, (uint8_t)(owner_hour % 24u));
}

EXPORT("valid")
int glue_valid(void)
{
    return kas_valid(S());
}

EXPORT("step")
uint32_t glue_step(uint32_t unix_s, int32_t tz_min, uint32_t ms,
                   uint32_t lifted, uint32_t face_down, uint32_t pad,
                   uint32_t knocks, uint32_t face_lux, uint32_t back_lux)
{
    kas_input in;
    kas_output out;

    if (tz_min > 14 * 60)
        tz_min = 14 * 60;
    if (tz_min < -14 * 60)
        tz_min = -14 * 60;
    in.unix_s = unix_s;
    in.tz_min = (int16_t)tz_min;
    in.ms = ms;
    in.lifted = (uint8_t)(lifted ? 1u : 0u);
    in.face_down = (uint8_t)(face_down ? 1u : 0u);
    in.pad = (uint8_t)(pad ? 1u : 0u);
    in.knocks = (uint8_t)(knocks > 255u ? 255u : knocks);
    in.face_lux = (uint16_t)(face_lux > 65535u ? 65535u : face_lux);
    in.back_lux = (uint16_t)(back_lux > 65535u ? 65535u : back_lux);

    out = kas_step(S(), &in);
    return (uint32_t)out.redraw
         | (uint32_t)(out.tick ? 1u : 0u) << 8
         | (uint32_t)(out.listening ? 1u : 0u) << 9;
}

EXPORT("fb")
const uint8_t *glue_fb(void)
{
    return kas_fb(S());
}

EXPORT("state")
uint8_t *glue_state(void)
{
    return state_buf;
}

EXPORT("state_size")
uint32_t glue_state_size(void)
{
    return (uint32_t)kas_state_size();
}

EXPORT("state_cap")
uint32_t glue_state_cap(void)
{
    return (uint32_t)KAS_STATE_BYTES;
}

EXPORT("energy")
const kas_energy *glue_energy(void)
{
    kas_energy_get(S(), &view.energy);
    return &view.energy;
}

EXPORT("debug")
const kas_debug *glue_debug(void)
{
    kas_debug_get(S(), &view.debug);
    return &view.debug;
}

EXPORT("rec_count")
uint32_t glue_rec_count(void)
{
    return kas_record_count(S());
}

EXPORT("rec_get")
const kas_rec *glue_rec_get(uint32_t i)
{
    if (i > 0xFFFFu || !kas_record_get(S(), (uint16_t)i, &view.rec))
        return 0;
    return &view.rec;
}

/* ---- The offsets sim.js reads (keep in step with OFF in sim.js) ---------- */
_Static_assert(KAS_FB_BYTES == 48000, "frame size");
_Static_assert(sizeof(kas_energy) == 20, "kas_energy size");
_Static_assert(offsetof(kas_energy, store_uah) == 0, "energy.store_uah");
_Static_assert(offsetof(kas_energy, today_in_uah) == 4, "energy.today_in_uah");
_Static_assert(offsetof(kas_energy, today_out_uah) == 8, "energy.today_out_uah");
_Static_assert(offsetof(kas_energy, today_changes) == 12, "energy.today_changes");
_Static_assert(offsetof(kas_energy, walk_floor) == 14, "energy.walk_floor");
_Static_assert(offsetof(kas_energy, look_cap) == 16, "energy.look_cap");
_Static_assert(offsetof(kas_energy, cover_ready) == 18, "energy.cover_ready");
_Static_assert(sizeof(kas_debug) == 192, "kas_debug size");
_Static_assert(offsetof(kas_debug, local_day) == 0, "debug.local_day");
_Static_assert(offsetof(kas_debug, place) == 4, "debug.place");
_Static_assert(offsetof(kas_debug, activity) == 5, "debug.activity");
_Static_assert(offsetof(kas_debug, knowing) == 6, "debug.knowing");
_Static_assert(offsetof(kas_debug, view) == 7, "debug.view");
_Static_assert(offsetof(kas_debug, her_hour) == 8, "debug.her_hour");
_Static_assert(offsetof(kas_debug, turning) == 9, "debug.turning");
_Static_assert(offsetof(kas_debug, haunted) == 10, "debug.haunted");
_Static_assert(offsetof(kas_debug, caption) == 12, "debug.caption");
_Static_assert(offsetof(kas_debug, art_slot) == 96, "debug.art_slot");
_Static_assert(sizeof(kas_rec) == 8, "kas_rec size");
_Static_assert(offsetof(kas_rec, unix_s) == 0, "rec.unix_s");
_Static_assert(offsetof(kas_rec, kind) == 4, "rec.kind");
_Static_assert(offsetof(kas_rec, place) == 5, "rec.place");
_Static_assert(offsetof(kas_rec, glass) == 6, "rec.glass");
_Static_assert(offsetof(kas_rec, value) == 7, "rec.value");
