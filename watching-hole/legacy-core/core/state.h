/*
 * state.h — the whole life in one struct, and the core's internal interface.
 *
 * Only the core's own .c files (and the native tests) include this. The host
 * sees kas_state as opaque (kas.h). Every byte of the life is in struct
 * kas_state: no pointers inside, fixed size, under KAS_STATE_BYTES, with
 * magic, version and a checksum, so the host can save and restore it whole.
 *
 * Layout rule: every sub-struct is ordered 32-bit fields, then 16-bit, then
 * 8-bit, and sized to a multiple of four, so the struct has no padding holes
 * and its bytes (and so its checksum) are fully determined by the life.
 */
#ifndef KAS_STATE_H
#define KAS_STATE_H

#include <stdint.h>
#include <stddef.h>
#include "kas.h"
#include "scene.h"

/* ---- Sizes ---------------------------------------------------------------- */
#define KAS_REC_CAP     1024u   /* record details kept; counts are kept for ever */
#define KAS_REC_KINDS   8u      /* index = enum kas_rec_kind */
#define KAS_CAP_BYTES   84u     /* caption text + NUL (as kas_debug.caption) */
#define KAS_PAGE_BYTES  192u    /* V_BOOK page: 6 lines of 30 + newlines + NUL */
#define KAS_ART_BYTES   96u     /* art_slot text + NUL (as kas_debug.art_slot) */
#define KAS_DAY_STOPS   6u      /* most places her walk visits in one day */
#define KAS_PLACE_NONE  0xFFu

/* ---- Her activity (kas_debug.activity) ------------------------------------ */
enum kas_act {
    ACT_NONE = 0,
    ACT_WAKE,       /* day 1: sitting up in berth 09                        */
    ACT_SLEEP,      /* at camp, night                                       */
    ACT_DRESS,      /* at camp, after waking                                */
    ACT_CAMP,       /* at camp, evening                                     */
    ACT_EAT,        /* at camp, a meal                                      */
    ACT_WALK,       /* between places                                       */
    ACT_WORK,       /* at one of the day's stops                            */
    ACT_WASH,       /* her private hour, at the trough                      */
    ACT_MAP,        /* the map hour                                         */
    ACT_WAIT,       /* her way is shut: dark, a gate, or no energy to show it */
    ACT_COVERED,    /* after a catch: in her coat on the cot, facing the door */
    ACT_COUNT
};

/* What she knows (kas_debug.knowing). Later states are out of the proof. */
enum kas_know { KNOW_ALONE = 0, KNOW_UNEASY, KNOW_TESTING, KNOW_KNOWS };
enum kas_how  { HOW_NONE = 0, HOW_CAUGHT, HOW_TOLD, HOW_WORKED_OUT };

/* The look state machine. */
enum kas_lk {
    LK_REST = 0,    /* on the stand or the table                            */
    LK_HAND,        /* lifted: the door, or the hand view                    */
    LK_FLASH,       /* thumb held: the three-second grace flash              */
    LK_GLASS,       /* thumb still held: the far or near glass (or a lean)   */
    LK_CATCH,       /* she turned while the glass was lit: turned, covered, door */
    LK_DOWN         /* put down: waiting ten seconds before the wide view    */
};
enum kas_nerve { NERVE_NONE = 0, NERVE_PAUSE, NERVE_TURNED, NERVE_COVERED };
enum kas_question { Q_NONE = 0, Q_THIRTEEN, Q_ALIVE };

/* Energy buckets, in the order the day's budget is set aside (F21). */
enum kas_bucket { EN_WALK = 0, EN_LOOK, EN_COVER };

/* ---- Her walk's events (s->her.events) ------------------------------------ */
#define EV_WOKE    0x0001u  /* out of berth 09                                */
#define EV_COAT    0x0002u  /* took a quilted coat at the Cold Lock           */
#define EV_CHALK   0x0004u  /* chalked the Round's doors                      */
#define EV_LAMP    0x0008u  /* found the lamp she can carry                   */
#define EV_DESK    0x0010u  /* read the day-book; maps at the Watch Desk now  */
#define EV_DISC    0x0020u  /* pocketed the fifteenth disc                    */
#define EV_GATE1   0x0040u  /* the Cold Lock's outer door gave                */
#define EV_TALLY   0x0080u  /* started her own tally by the Trunk Door        */
#define EV_VALVE   0x0100u  /* closed valve 09: the Thaw                      */
#define EV_DUCT    0x0200u  /* crawled into the duct (blind beyond)           */
#define EV_WASHED  0x0400u  /* her first night at the trough has happened     */

/* ---- Place flags ----------------------------------------------------------- */
#define PL_PRIVATE 0x01u    /* a private place (trough, bed)                  */
#define PL_NEAR    0x02u    /* has a near glass as well as the far one        */
#define PL_COLD    0x04u    /* she wears her coat here once she has one       */
#define PL_CAMP    0x08u    /* her camp                                       */

/* ---- Pages (V_BOOK) -------------------------------------------------------- */
enum kas_page { PG_NONE = 0, PG_CARD, PG_TAGS, PG_LEDGER, PG_BOOK, PG_PHOTO, PG_COUNT };

/* ---- Her lines (captions). Text in berths.c. Fewer than 32 (s->her.said). -- */
enum kas_line {
    LN_NONE = 0,
    LN_HOT_WATER,     /* first lift at her hour                              */
    LN_ONE_HOUR,      /* first completed look                                */
    LN_TICKED,        /* next lift after the first completed look            */
    LN_WHO,           /* first catch                                         */
    LN_GHOSTS,        /* second catch                                        */
    LN_SALT,          /* first lift after the salt is down                   */
    LN_LAMP,          /* first lift after the lamp is left burning           */
    LN_DARK_AT,       /* next lift after the first face-down in her hour     */
    LN_GOING_DOWN,    /* first evening at the desk                           */
    LN_NOT_MINE,      /* the Trunk Door tallies                              */
    LN_PATTERN,       /* first lift in testing: a count from the record      */
    LN_EVERY_TICK,    /* the next one                                        */
    LN_THIRTEEN,      /* testing, at bedtime: a question                     */
    LN_ALIVE,         /* from lit day 21: a question                         */
    LN_DARK_DAYS,     /* back after a week or more of dark                   */
    LN_TWO,           /* a knock count said back                             */
    LN_THREE,
    LN_FIFTEENTH,     /* after "no" to the thirteen                          */
    LN_KNOWS_CAUGHT,  /* first sentence once she knows, by how               */
    LN_KNOWS_TOLD,
    LN_KNOWS_WORKED,
    LN_MANNERS,       /* knows on day 75 with an empty watch book            */
    LN_LOOKED_AWAY,   /* once she knows: next lift after face-down in her hour */
    LN_WENT_DOWN,     /* a later catch before lit day 21, once she has read the day-book */
    LN_COUNT
};

/* ---- Art phrases for the frames whose plate is not a day's stop ------------ */
enum kas_art {
    ART_NONE = 0,
    ART_CAMP_STEAM, ART_CAMP_NIGHT, ART_CAMP_COVERED,
    ART_DOOR_WASH, ART_DOOR_WASH_NOCOAT, ART_DOOR_BED,
    ART_UNDRESS_FAR, ART_UNDRESS_NEAR,
    ART_WASH_FAR, ART_WASH_FAR_TURNED, ART_WASH_NEAR_FACING, ART_WASH_NEAR_AWAY,
    ART_WASH_DRESSED, ART_WASH_CLOTH, ART_DECOY_FAR, ART_DECOY_NEAR,
    ART_PAUSE, ART_PAUSE_CLOTH, ART_TURNED, ART_COVERED,
    ART_TROUGH_EMPTY, ART_SLEEP_FAR, ART_SLEEP_NEAR, ART_BED_EMPTY,
    ART_BERTH_WAKE, ART_DRESSING, ART_EAT, ART_CAMP, ART_MAP_CAMP, ART_MAP_DESK,
    ART_WALK, ART_WAIT, ART_EMPTY, ART_DARK,
    ART_COUNT
};

/* ---- Tunables: one table, defined at the top of look.c --------------------- */
typedef struct kas_tune {
    /* the look, on real milliseconds */
    uint32_t hold_ms, putdown_ms, facedown_ms, listen_ms, knock_gap_ms, catch_beat_ms;
    uint32_t step_gap_ms;
    /* the nerve */
    uint32_t nerve_min_turn_ms, tell_ms, panel_partial_ms;
    uint32_t nerve_base, nerve_slope, nerve_haunt_div, nerve_far_div, decoy_in_8;
    /* sensing */
    uint32_t face_lit_lux, face_dark_s, lit_day_min, gap_unseen_s;
    /* her day, local minute of the day */
    uint32_t wake_min, dress_len, morning_min, lunch_min, supper_min, meal_len;
    uint32_t sleep_min, wash_len, map_len, undress_len, wash_calm, wash_fast;
    uint32_t walk_step_min, stop_event_min, berth_wake_min;
    uint32_t first_wait_min, first_day_turn;
    uint32_t drift_span, drift_min_lifts, drift_decay_days;
    /* what she knows, in lit days */
    uint32_t testing_day, knows_day, worked_out_day, pattern_need, pattern_mask;
    uint32_t haunt_per_catch, dark_line_days;
    /* energy, microamp-hours (rulings F21, BUILD.md) */
    int32_t cost_partial, cost_full, cost_flash, sleep_day, harvest_nah_luxh;
    int32_t cell_cap, ship, store_floor, loan, loan_min_store, day1_budget;
    int32_t walk_floor, look_share_div, look_entry;
    int32_t purse, purse_days, purse_look, purse_walk;
} kas_tune;

extern const kas_tune kas_tune_table;
#define KT (&kas_tune_table)

/* ---- The Berths as data (berths.c) ----------------------------------------- */
typedef struct kas_place_info {
    const char *name;     /* "Wash Room"                                     */
    const char *stamp;    /* "B2-09", stencilled on the wall in the plate    */
    uint8_t flags;        /* PL_*                                            */
    uint8_t page;         /* PG_* shown by a lean here, or PG_NONE           */
} kas_place_info;         /* her feet: the renderer's own spot (render.h)    */

typedef struct kas_stop {
    uint8_t     place;    /* enum kas_place                                  */
    uint8_t     pose;     /* enum kas_pose while she works there             */
    uint8_t     line;     /* LN_* she says in the hand here, once            */
    uint8_t     reserved;
    uint16_t    ev;       /* EV_* done after she has worked here a while     */
    const char *art;      /* the plate: what she does, one plain phrase      */
} kas_stop;

typedef struct kas_day {
    uint8_t  n;
    kas_stop stop[KAS_DAY_STOPS];
} kas_day;

const kas_place_info *kas_place(uint8_t p);
const kas_day        *kas_day_plan(uint32_t lit_day);
int                   kas_next_hop(uint32_t events, uint8_t from, uint8_t to);
const char           *kas_line_text(uint8_t line);
const char           *kas_page_text(uint8_t page);
const char           *kas_art_text(uint8_t art);
const char           *kas_page_art(uint8_t page);
const char           *kas_view_name(uint8_t view);

/* ---- The state --------------------------------------------------------------- */

/* A kas_scene held as plain values: what is in the frame buffer now. */
typedef struct kas_sv {
    int16_t  her_x, her_y;
    uint16_t fx;
    uint8_t  view, place, pose, dress;
    uint8_t  facing, frost, night, tally_count;
    uint8_t  page;          /* PG_* (text in s->page)                          */
    uint8_t  stamp;         /* place whose stamp is on the wall                */
} kas_sv;                   /* 16 bytes */

typedef struct kas_clk {
    uint32_t now;           /* unix_s of this step (last dated)                */
    uint32_t last_unix;     /* unix_s of the previous dated step, 0 = never    */
    uint32_t last_ms;
    uint32_t life_min;      /* local minutes since 1970 her life has reached   */
    uint32_t woke_min;      /* local minute her life began                     */
    uint32_t dark_since;    /* unix_s the face fell below threshold, 0 = lit   */
    uint32_t steps;
    int16_t  tz_min;
    uint16_t prev_back;     /* back_lux at the previous step                   */
    uint16_t lit_min;       /* minutes of light on the face today              */
    uint16_t reserved16;
    uint8_t  have_clock;
    uint8_t  clock_lost;    /* the last step had unix_s = 0                    */
    uint8_t  dated;         /* this step has a clock: dated writes allowed     */
    uint8_t  face_dark;     /* face below threshold for face_dark_s            */
    uint8_t  face_lit;      /* last reading at or above threshold              */
    uint8_t  need_full;     /* next stand redraw is a full cleanse             */
    uint8_t  need_cleanse;  /* a private frame was shown this visit            */
    uint8_t  reserved;
} kas_clk;                  /* 44 bytes */

typedef struct kas_books {
    int32_t  store;         /* charge in the cell                              */
    int32_t  today_in, today_out, yest_in;
    int32_t  budget;        /* set aside at the start of the day               */
    int32_t  walk, look, cover;   /* left in each bucket today                 */
    uint32_t acc;           /* harvest remainder, in nAh/60                    */
    uint32_t n_partial, n_full, n_flash;  /* lifetime redraw counts            */
    int32_t  purse;         /* day_one's starting purse still unspent          */
    uint16_t changes, day_partial, day_full, day_flash;
} kas_books;                /* 60 bytes */

typedef struct kas_look {
    uint32_t lift_ms, flash_ms, glass_ms, down_ms, fd_ms, beat_ms;
    uint32_t knock_ms, listen_ms, nerve_ms;
    uint16_t nerve_sec;     /* whole seconds of this glass already rolled      */
    uint16_t nerve_warn;    /* this glass's warning beat, ms                   */
    uint8_t  state;         /* enum kas_lk                                     */
    uint8_t  holds;         /* completed holds this visit                      */
    uint8_t  look_view;     /* V_FAR, V_NEAR or V_BOOK                         */
    uint8_t  look_place;
    uint8_t  look_priv;     /* this glass is at a private place                */
    uint8_t  pad_armed;     /* the thumb has been off since the last hold      */
    uint8_t  fd_on, fd_settled;
    uint8_t  nerve, nerve_on, knock_acc, question;
    uint8_t  listen_on, line, line_arg, looked_up;
    uint8_t  covered_visit; /* this visit's cover frames were paid at the lift */
    uint8_t  line_shown;    /* this visit's line has been on the glass         */
    uint8_t  answer_q;      /* the question a knock count answers, until she says it back */
    uint8_t  reserved;
} kas_look;                 /* 60 bytes */

typedef struct kas_her {
    uint32_t said;          /* one-time lines spoken, bit per LN_*             */
    uint16_t lit_day;       /* her walk's day, 1-based: lit days lived         */
    uint16_t visited;       /* bit per place she has entered                   */
    uint16_t events;        /* EV_*                                            */
    uint16_t moved;         /* minutes since she last went through a door      */
    uint16_t dwell;         /* minutes at this place                           */
    uint16_t nights_looked; /* nights with a completed look, ever              */
    uint16_t lift_hour[24]; /* lifts by local hour (drives the drift)          */
    uint8_t  place, act, pose, dress;
    uint8_t  facing, stop, knowing, how;
    uint8_t  haunted, her_hour, owner_hour, catches;
    uint8_t  wards, wards_due, look_nights, looked_today;
    uint8_t  hour_over, fd_tonight, decoy, tally;
    uint8_t  frost, dark_run, dark_told, morning_after;
    uint8_t  drift_days, fd_line_due, look_line_due, first_look_done;
    /* where the stand view last saw her settle (it does not follow transit) */
    uint8_t  st_place, st_act, st_pose, st_dress;
    uint8_t  st_facing, st_stop, asked_tonight, dark_back;
} kas_her;                  /* 100 bytes */

typedef struct kas_record {
    uint32_t total;                 /* ever appended                           */
    uint32_t kind[KAS_REC_KINDS];   /* ever appended, by kind: never dropped   */
    uint16_t head, count;           /* ring: next slot, details held           */
    kas_rec  ring[KAS_REC_CAP];
} kas_record;

struct kas_state {
    uint32_t   magic, version, checksum, size;
    uint32_t   rng;
    uint32_t   reserved[3];
    kas_clk    clk;
    kas_books  en;
    kas_look   lk;
    kas_her    her;
    kas_record rec;
    kas_sv     shown;                   /* the scene in fb now                 */
    char       caption[KAS_CAP_BYTES];  /* its caption ("" = none)             */
    char       page[KAS_PAGE_BYTES];    /* its page text                       */
    char       art[KAS_ART_BYTES];      /* its art_slot                        */
    uint8_t    fb[KAS_FB_BYTES];
};

/* Exact sizes: a mismatch means a padding hole crept in. */
_Static_assert(sizeof(kas_sv) == 16, "kas_sv has padding");
_Static_assert(sizeof(kas_clk) == 44, "kas_clk has padding");
_Static_assert(sizeof(kas_books) == 60, "kas_books has padding");
_Static_assert(sizeof(kas_look) == 60, "kas_look has padding");
_Static_assert(sizeof(kas_her) == 100, "kas_her has padding");
_Static_assert(sizeof(kas_rec) == 8, "kas_rec has padding");
_Static_assert(sizeof(kas_record) == 8 + 4 * KAS_REC_KINDS + 8 * KAS_REC_CAP, "kas_record has padding");
_Static_assert(sizeof(struct kas_state) == 32 + 44 + 60 + 60 + 100
               + 8 + 4 * KAS_REC_KINDS + 8 * KAS_REC_CAP + 16
               + KAS_CAP_BYTES + KAS_PAGE_BYTES + KAS_ART_BYTES + KAS_FB_BYTES,
               "kas_state has padding");
_Static_assert(sizeof(struct kas_state) <= KAS_STATE_BYTES, "state too large");

/* ---- One step's request from the look machine to the presenter ------------- */
typedef struct look_req {
    uint8_t kind;       /* enum kas_redraw, 0 = derive from context            */
    uint8_t bucket;     /* enum kas_bucket                                     */
    uint8_t must;       /* draw even if the bucket is short or nobody can see  */
    uint8_t tick;       /* play the tick                                       */
    uint8_t visit_end;  /* the visit is over: re-arm the cover after drawing   */
    uint8_t reserved[3];
} look_req;

/* ---- Internal interface ------------------------------------------------------ */
/* PRNG (kas.c) */
uint32_t kas_rand(kas_state *s);

/* record.c */
void     rec_add(kas_state *s, uint8_t kind, uint8_t place, uint8_t glass, uint8_t value);
void     rec_add_at(kas_state *s, uint32_t unix_s, uint8_t kind, uint8_t place, uint8_t glass,
                    uint8_t value);
uint32_t rec_kind_count(const kas_state *s, uint8_t kind);

/* energy.c */
void     en_init(kas_state *s);
void     en_day_start(kas_state *s, int first);
void     en_minute(kas_state *s, uint32_t back_lux);
void     en_hour(kas_state *s, uint32_t hour_started);
int      en_can(const kas_state *s, uint8_t bucket, int32_t uah);
int32_t  en_cost(uint8_t kind);
int      en_pay(kas_state *s, uint8_t bucket, uint8_t kind, int must);
int      en_cover_ready(const kas_state *s);
void     en_rearm_cover(kas_state *s);
void     en_purse(kas_state *s);

/* her.c */
void     her_init(kas_state *s, uint8_t owner_hour);
void     her_start(kas_state *s);
void     her_minute(kas_state *s, int dark);
void     her_day_end(kas_state *s);
int      her_private(const kas_state *s);
int      her_in_hour(const kas_state *s);    /* this minute is inside her hour */
uint32_t her_local_mod(const kas_state *s);
void     her_lifted(kas_state *s);
uint8_t  her_pick_line(const kas_state *s, uint8_t *arg, uint8_t *question);
void     her_line_shown(kas_state *s, uint8_t line);
void     her_look_done(kas_state *s);
void     her_caught(kas_state *s);
uint8_t  her_catch_line(const kas_state *s);
void     her_told(kas_state *s);
void     her_scene_stand(const kas_state *s, kas_sv *sv, char *art);
void     her_scene_hand(const kas_state *s, kas_sv *sv, char *art, uint8_t looked_up);
void     her_scene_glass(const kas_state *s, uint8_t view, uint8_t place, uint8_t nerve,
                         uint8_t looked_up, kas_sv *sv, char *page, char *art);
void     her_caption(const kas_state *s, uint8_t line, uint8_t arg, char *out);

/* look.c */
void     look_init(kas_state *s);
void     look_step(kas_state *s, const kas_input *in, look_req *rq);
void     look_scene(const kas_state *s, kas_sv *sv, char *cap, char *page, char *art);
int      look_listening(const kas_state *s, uint32_t ms);

#endif /* KAS_STATE_H */
