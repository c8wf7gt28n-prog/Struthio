/*
 * kas.h — the Kasandra core: one woman living on real time in the Berths,
 * seen through a glass, on an 800 x 480 one-bit e-paper screen.
 *
 * This is the contract every part of the build codes against. The same core
 * runs in the browser proof (compiled to WebAssembly) and, later, on the
 * object's processor. So it is freestanding C11:
 *   - no malloc, no libc, no floating point, no globals except one state
 *     struct the host owns and passes in;
 *   - deterministic: the same inputs give the same frames and the same record;
 *   - every byte of state is in struct kas_state, which the host saves and
 *     restores whole (localStorage in the browser, a flash journal on the device).
 *
 * The host (browser harness or firmware) only does three things: it feeds
 * sensor readings in, it shows the frame buffer when the core asks, and it
 * plays the tick when the core asks. All game decisions are in the core.
 */
#ifndef KAS_KAS_H   /* guard is not KAS_H: that name is the screen height below */
#define KAS_KAS_H

#include <stdint.h>
#include <stddef.h>

#ifdef __cplusplus
extern "C" {
#endif

/* ---- Screen --------------------------------------------------------------
 * 800 x 480, one bit per pixel, row-major, 100 bytes a row, most significant
 * bit is the leftmost pixel. Bit set = black ink. Bit clear = white paper. */
#define KAS_W        800
#define KAS_H        480
#define KAS_STRIDE   (KAS_W / 8)
#define KAS_FB_BYTES (KAS_STRIDE * KAS_H)          /* 48,000 */

/* ---- Inputs --------------------------------------------------------------
 * Only what the object can really sense (rulings F5, F22). The host fills one
 * of these on every step. On the device a step runs on each wake; in the
 * browser the harness steps about ten times a second. */
typedef struct kas_input {
    uint32_t unix_s;        /* wall clock, seconds since 1970 UTC (0 = clock lost) */
    int16_t  tz_min;        /* owner's local offset from UTC, minutes */
    uint32_t ms;            /* monotonic milliseconds since power-on */
    uint8_t  lifted;        /* 1 while the object is off its stand / in the hand */
    uint8_t  face_down;     /* 1 while at rest with the screen toward the table */
    uint8_t  pad;           /* 1 while a thumb is on the touch pad */
    uint8_t  knocks;        /* knocks counted since the previous step (heard only
                               within the listening window; the core ignores the
                               rest, as the device would not hear them) */
    uint16_t face_lux;      /* light on the screen side, lux */
    uint16_t back_lux;      /* light on the solar cell side, lux (drives harvest) */
} kas_input;

/* ---- Outputs ------------------------------------------------------------- */
enum kas_redraw {
    KAS_REDRAW_NONE    = 0,
    KAS_REDRAW_PARTIAL = 1, /* one-bit partial change, about 0.3–0.6 s */
    KAS_REDRAW_FULL    = 2, /* full cleanse: black/white flash, about 3 s */
    KAS_REDRAW_FLASH   = 3  /* the look's warning: the frame blinks for the
                               three-second grace window before a look */
};

typedef struct kas_output {
    uint8_t redraw;         /* enum kas_redraw; the host shows kas_fb() */
    uint8_t tick;           /* 1 = play the tick once, now */
    uint8_t listening;      /* 1 while knocks would be heard */
    uint8_t reserved;
} kas_output;

/* ---- The whole state ----------------------------------------------------
 * Opaque to the host except for its size. Fixed size, no pointers inside, so
 * it can be copied to storage and back. KAS_STATE_BYTES is an upper bound the
 * host can allocate statically; kas_state_size() gives the real size. */
#define KAS_STATE_BYTES  (64 * 1024)
#define KAS_STATE_MAGIC  0x4B303900u               /* "K09\0" */
#define KAS_STATE_VERSION 1u

typedef struct kas_state kas_state;

size_t   kas_state_size(void);

/* Start a new life. seed makes the run reproducible. owner_hour is the hour
 * (0–23, local) the owner says they are usually there; her private hour
 * starts from it (rulings, item 1). */
void     kas_init(kas_state *s, uint32_t seed, uint8_t owner_hour);

/* Check a restored blob: magic, version, checksum. 1 = good. */
int      kas_valid(const kas_state *s);

/* One step. Advances her life to in->unix_s, reads the sensors, and says what
 * the host must show or play. Safe to call with long gaps (a night in a
 * drawer): the core catches up without drawing what nobody saw. */
kas_output kas_step(kas_state *s, const kas_input *in);

/* The frame to show when a step asks for a redraw. KAS_FB_BYTES long. */
const uint8_t *kas_fb(const kas_state *s);

/* ---- Energy (rulings F21) -------------------------------------------------
 * Microamp-hours. The core keeps the books because on the device the core is
 * the governor. The host never decides what to draw. */
typedef struct kas_energy {
    int32_t store_uah;      /* charge in the cell, µAh */
    int32_t today_in_uah;   /* harvested since local midnight */
    int32_t today_out_uah;  /* spent since local midnight */
    uint16_t today_changes; /* screen changes since local midnight */
    uint16_t walk_floor;    /* changes reserved for her walk today */
    uint16_t look_cap;      /* changes looks may still take today */
    uint8_t  cover_ready;   /* 1 = the cover frames are paid for */
    uint8_t  reserved;
} kas_energy;

void     kas_energy_get(const kas_state *s, kas_energy *out);

/* ---- The record (rulings item 10, F17) ----------------------------------
 * What the object knows the owner did. Never wiped. The host may read it for
 * the proof's side panel; on the device it is only ever shown through her. */
enum kas_rec_kind {
    KAS_REC_LOOK      = 1,  /* a completed look at a private place */
    KAS_REC_KNOCK     = 2,  /* a knock count she said back */
    KAS_REC_FACEDOWN  = 3,  /* turned face-down inside her hour */
    KAS_REC_CAUGHT    = 4,  /* she turned while the glass was lit */
    KAS_REC_BETRAYAL  = 5,  /* a faked shut glass, or a look in a shut hour */
    KAS_REC_LIFT      = 6   /* a lift, counted by hour of day */
};

typedef struct kas_rec {
    uint32_t unix_s;
    uint8_t  kind;          /* enum kas_rec_kind */
    uint8_t  place;         /* place id */
    uint8_t  glass;         /* 0 far, 1 near */
    uint8_t  value;         /* seconds held (capped 255), knock count, ... */
} kas_rec;

uint16_t kas_record_count(const kas_state *s);
int      kas_record_get(const kas_state *s, uint16_t i, kas_rec *out);

/* ---- Proof-only window into the state ------------------------------------
 * For the browser side panel and the tests. Not used by the device build. */
typedef struct kas_debug {
    uint32_t local_day;     /* lit days lived */
    uint8_t  place;         /* where she is */
    uint8_t  activity;      /* enum in her.c */
    uint8_t  knowing;       /* 0 alone, 1 uneasy, 2 testing, 3 knows, 4 terms, 5 holds the Eye */
    uint8_t  view;          /* 0 stand, 1 door, 2 far glass, 3 near glass, 4 dark, 5 face-down */
    uint8_t  her_hour;      /* local hour her water runs */
    uint8_t  turning;       /* 0 none, 1 warning beat, 2 turned */
    uint8_t  haunted;       /* 0–255: how much she believes the building is haunted */
    uint8_t  reserved;
    char     caption[84];   /* the subtitle on screen now, if any (two lines of 42) */
    char     art_slot[96];  /* the authored plate this frame stands in for */
} kas_debug;

void     kas_debug_get(const kas_state *s, kas_debug *out);

#ifdef __cplusplus
}
#endif
#endif /* KAS_KAS_H */
