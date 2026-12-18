#ifndef WH_WORLD_H
#define WH_WORLD_H

#include <stddef.h>
#include <stdint.h>

#define WH_MAGIC 0x57484F4Cu /* WHOL */
#define WH_VERSION 2u
#define WH_MAX_ROOMS 2048u
#define WH_MAX_EDGES 6144u
#define WH_MAX_VIEWS 8u
#ifndef WH_HISTORY_CAP
#define WH_HISTORY_CAP 8192u
#endif
#define WH_ROOM_NONE 0xFFFFu

enum wh_edge_kind {
    WH_EDGE_DOOR = 1,
    WH_EDGE_LADDER,
    WH_EDGE_CRAWL,
    WH_EDGE_LIFT,
    WH_EDGE_PIPE,
    WH_EDGE_DRAIN,
    WH_EDGE_SOUND,
    WH_EDGE_OBSERVE,
    WH_EDGE_MEMORY
};

enum wh_event_type {
    WH_EVENT_SET = 1,
    WH_EVENT_SYSTEM,
    WH_EVENT_SIGNAL,
    WH_EVENT_MOVE,
    WH_EVENT_CLOCK
};

enum wh_actor {
    WH_ACTOR_WORLD = 1,
    WH_ACTOR_KASANDRA,
    WH_ACTOR_OBSERVER,
    WH_ACTOR_MACHINE,
    WH_ACTOR_HISTORY
};

enum wh_field {
    WH_F_WORLD_MINUTE = 1,
    WH_F_TEMPERATURE = 8,
    WH_F_WATER,
    WH_F_PRESSURE,
    WH_F_POWER,
    WH_F_DOOR,
    WH_F_DAMAGE,
    WH_F_MEMORY,
    WH_F_OBSERVATION,
    WH_F_SAFETY,
    WH_F_VIEW,
    WH_F_EPOCH,          /* 0..255 */
    WH_F_OBJECT_BITS,    /* bits 0..30, leaving the sign bit free */
    WH_F_TREAD, WH_F_VISITED, WH_F_CAT_TIME, WH_F_MADE, WH_F_FURNITURE, WH_F_SURVEY, WH_F_PATINA, WH_F_ANNUAL,
    WH_F_KAS_ROOM = 32,
    WH_F_KAS_TRUST,
    WH_F_KAS_FEAR,
    WH_F_KAS_AUTONOMY,
    WH_F_KAS_CONTINUITY,
    WH_F_KAS_PRIVACY,
    WH_F_KAS_FATIGUE,
    WH_F_OBS_PATIENCE = 48,
    WH_F_OBS_RELIABILITY,
    WH_F_OBS_PROTECTIVE,
    WH_F_OBS_INTRUSION,
    WH_F_OBS_RITUAL,
    WH_F_OBS_ABSENCE,
    WH_F_OBS_LAST_SIGNAL
};

enum wh_signal {
    WH_SIGNAL_TAP = 1,
    WH_SIGNAL_LOOK,
    WH_SIGNAL_RETURNED,
    WH_SIGNAL_RESPECT_PRIVACY,
    WH_SIGNAL_BREACH_PRIVACY
};

typedef struct wh_room_def {
    char code[8];
    char name[24];
    uint64_t systems;
    uint16_t id;
    uint8_t sector;
    uint8_t view_count;
    uint8_t active;
    uint8_t reserved[3];
} wh_room_def;

typedef struct wh_room_state {
    int16_t temperature;
    int16_t water;
    int16_t pressure;
    uint8_t power;
    uint8_t door;
    uint8_t damage;
    uint8_t memory;
    uint8_t observation;
    uint8_t safety;
    uint8_t view;
    uint8_t epoch;
    uint8_t reserved[2];
    uint32_t object_bits;
    uint32_t tread,visited,cat_time,made,furniture,survey,patina,annual;
} wh_room_state;

typedef struct wh_edge {
    uint16_t from;
    uint16_t to;
    uint8_t kind;
    uint8_t system;
    uint8_t open;
    uint8_t reserved;
} wh_edge;

typedef struct wh_kasandra {
    uint16_t room;
    uint8_t trust;
    uint8_t fear;
    uint8_t autonomy;
    uint8_t continuity;
    uint8_t privacy;
    uint8_t fatigue;
    uint8_t active_version;
    uint8_t reserved;
} wh_kasandra;

typedef struct wh_observer {
    uint8_t patience;
    uint8_t reliability;
    uint8_t protective;
    uint8_t intrusion;
    uint8_t ritual;
    uint8_t absence;
    uint8_t last_signal;
    uint8_t reserved;
} wh_observer;

typedef struct wh_event {
    uint32_t sequence;
    uint32_t minute;
    uint16_t room;
    uint8_t type;
    uint8_t field;
    int32_t before;
    int32_t after;
    uint8_t actor;
    uint8_t reserved;
    uint16_t crc16;
} wh_event;

typedef struct wh_history {
    wh_event event[WH_HISTORY_CAP];
    uint32_t count;
    uint32_t rejected;
} wh_history;

typedef struct wh_world {
    uint32_t magic;
    uint32_t version;
    uint32_t minute;
    uint32_t seed;
    uint32_t next_sequence;
    uint16_t room_count;
    uint16_t edge_count;
    wh_room_def room[WH_MAX_ROOMS];
    wh_room_state state[WH_MAX_ROOMS];
    wh_edge edge[WH_MAX_EDGES];
    wh_kasandra kasandra;
    wh_observer observer;
} wh_world;

/* Define the layout before the first change. The layout is immutable during play. */
void wh_init(wh_world *world, uint32_t seed);
int wh_room_define(wh_world *world, uint16_t id, const char *code, const char *name,
                   uint8_t sector, uint8_t views, uint64_t systems);
int wh_connect(wh_world *world, uint16_t from, uint16_t to, uint8_t kind,
               uint8_t system, uint8_t open);
/* Use WH_ROOM_NONE for global fields. A set returns 1 on change, 0 for no
 * change or a negative error. Values must fit the field. The clock can only
 * advance and is limited to INT32_MAX minutes. A location set is an explicit
 * placement. Hosts must check walkable edges for player-issued movement. */
int wh_set(wh_world *world, wh_history *history, uint16_t room, uint8_t field,
           int32_t value, uint8_t actor, uint8_t type);
/* Multi-field changes either commit completely or leave the world and all
 * committed records intact. The rejected counter tracks capacity failures.
 * Deltas saturate numeric room fields and return the count actually changed.
 * Signals and ticks return 0 on success. */
int wh_system_delta(wh_world *world, wh_history *history, uint8_t system,
                    uint8_t field, int32_t delta, uint8_t actor);
int wh_signal(wh_world *world, wh_history *history, uint8_t signal, uint8_t strength);
int wh_tick(wh_world *world, wh_history *history, uint32_t minutes);
/* Apply checks sequence, time, actor, checksum, old value and new value.
 * Replay expects the layout or checkpoint immediately before its first
 * event. A bad record rolls back the entire replay. */
int wh_apply(wh_world *world, const wh_event *event);
void wh_clone_layout(wh_world *target, const wh_world *source);
int wh_replay(wh_world *target, const wh_history *history);
uint32_t wh_legacy_hash(const wh_world *world);
int wh_cancel_turn(wh_world *world, wh_history *history, uint32_t start);
uint32_t wh_state_hash(const wh_world *world);
const wh_room_def *wh_room(const wh_world *world, uint16_t id);
const wh_room_state *wh_room_state_get(const wh_world *world, uint16_t id);

#endif

