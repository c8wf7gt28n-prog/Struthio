#include <stdio.h>
#include <string.h>
#include "wh_world.h"

static int failures;
#define CHECK(x) do { if (!(x)) { printf("FAIL %s:%d: %s\n", __FILE__, __LINE__, #x); ++failures; } } while (0)

static void small_layout(wh_world *w)
{
    wh_init(w, 9u);
    CHECK(wh_room_define(w, 0, "B5-02", "Warm Wall", 5, 5, UINT64_C(1) << 0) == 0);
    CHECK(wh_room_define(w, 1, "B5-11", "Manifold", 5, 4, UINT64_C(1) << 0) == 0);
    CHECK(wh_room_define(w, 2, "B5-03", "Drain", 5, 2, UINT64_C(1) << 1) == 0);
    CHECK(wh_connect(w, 0, 2, WH_EDGE_DOOR, 1, 1) == 0);
    CHECK(wh_connect(w, 2, 0, WH_EDGE_DOOR, 1, 1) == 0);
}

static void test_history_and_replay(void)
{
    static wh_world a, b;
    static wh_history h;
    small_layout(&a);
    CHECK(wh_set(&a, &h, 0, WH_F_TEMPERATURE, 190, WH_ACTOR_WORLD, WH_EVENT_SET) == 1);
    CHECK(wh_set(&a, &h, 0, WH_F_WATER, 70, WH_ACTOR_WORLD, WH_EVENT_SET) == 1);
    CHECK(wh_set(&a, &h, WH_ROOM_NONE, WH_F_KAS_ROOM, 0, WH_ACTOR_KASANDRA, WH_EVENT_MOVE) == 1);
    CHECK(wh_tick(&a, &h, 30u) == 0);
    CHECK(h.count >= 4u);
    CHECK(h.event[0].before == 0 && h.event[0].after == 190);
    CHECK(h.event[0].actor == WH_ACTOR_WORLD);
    CHECK(h.event[2].actor == WH_ACTOR_KASANDRA && h.event[2].sequence == 3);
    CHECK(h.event[3].minute == 30 && h.event[3].type == WH_EVENT_CLOCK);
    wh_clone_layout(&b, &a);
    CHECK(wh_replay(&b, &h) == 0);
    CHECK(wh_state_hash(&a) == wh_state_hash(&b));
    CHECK(memcmp(&a, &b, sizeof a) == 0);
}

static void test_system_propagation(void)
{
    static wh_world w;
    static wh_history h;
    small_layout(&w);
    CHECK(wh_system_delta(&w, &h, 0, WH_F_PRESSURE, 100, WH_ACTOR_MACHINE) == 2);
    CHECK(w.state[0].pressure == 100);
    CHECK(w.state[1].pressure == 100);
    CHECK(w.state[2].pressure == 0);
}

static void test_learning(void)
{
    static wh_world w;
    static wh_history h;
    small_layout(&w);
    CHECK(wh_signal(&w, &h, WH_SIGNAL_RESPECT_PRIVACY, 10u) == 0);
    CHECK(w.observer.patience == 10u);
    CHECK(w.observer.protective == 10u);
    CHECK(w.kasandra.trust == 10u);
    CHECK(w.kasandra.privacy == 10u);
    CHECK(wh_signal(&w, &h, WH_SIGNAL_BREACH_PRIVACY, 4u) == 0);
    CHECK(w.observer.intrusion == 8u);
    CHECK(w.kasandra.trust == 2u);
    CHECK(w.kasandra.fear == 4u);
}

static void test_hazard_move(void)
{
    static wh_world w;
    static wh_history h;
    small_layout(&w);
    (void)wh_set(&w, &h, WH_ROOM_NONE, WH_F_KAS_ROOM, 0, WH_ACTOR_KASANDRA, WH_EVENT_MOVE);
    (void)wh_set(&w, &h, 0, WH_F_WATER, 160, WH_ACTOR_WORLD, WH_EVENT_SET);
    (void)wh_set(&w, &h, 2, WH_F_SAFETY, 180, WH_ACTOR_WORLD, WH_EVENT_SET);
    CHECK(wh_tick(&w, &h, 15u) == 0);
    CHECK(w.kasandra.room == 2u);
}

static void test_invalid_changes(void)
{
    static wh_world w;
    static wh_history h;
    small_layout(&w);
    CHECK(wh_room_define(&w, 0, "NEW", "Duplicate id", 1, 1, 0) < 0);
    CHECK(wh_room_define(&w, 3, "B5-02", "Duplicate code", 1, 1, 0) < 0);
    CHECK(wh_room_define(&w, 3, "12345678", "Long code", 1, 1, 0) < 0);
    CHECK(wh_room_define(&w, 3, NULL, "No code", 1, 1, 0) < 0);
    CHECK(wh_room_define(&w, 3, "V", "Extra views", 1, WH_MAX_VIEWS + 1, 0) < 0);
    CHECK(wh_room_define(&w, WH_MAX_ROOMS, "R", "Extra room", 1, 1, 0) < 0);
    CHECK(wh_connect(&w, 1, 2, 0, 0, 1) < 0);
    CHECK(wh_connect(&w, 1, 2, WH_EDGE_LADDER, 64, 1) < 0);
    CHECK(wh_connect(&w, 1, 3, WH_EDGE_LADDER, 0, 1) < 0);
    CHECK(wh_connect(&w, 1, 2, WH_EDGE_LADDER, 0, 2) < 0);
    CHECK(w.room_count == 3 && w.edge_count == 2);
    uint32_t initial = wh_state_hash(&w);
    CHECK(wh_signal(&w, &h, 255, 4) < 0);
    CHECK(wh_system_delta(&w, &h, 64, WH_F_PRESSURE, 1, WH_ACTOR_MACHINE) < 0);
    CHECK(wh_system_delta(&w, &h, 0, WH_F_KAS_TRUST, 1, WH_ACTOR_MACHINE) < 0);
    CHECK(wh_set(&w, &h, WH_ROOM_NONE, WH_F_KAS_ROOM, 999, WH_ACTOR_WORLD, WH_EVENT_SET) < 0);
    CHECK(wh_set(&w, &h, WH_ROOM_NONE, WH_F_KAS_ROOM, 3, WH_ACTOR_WORLD, WH_EVENT_SET) < 0);
    CHECK(wh_set(&w, &h, WH_ROOM_NONE, WH_F_WATER, 1, WH_ACTOR_WORLD, WH_EVENT_SET) < 0);
    CHECK(wh_set(&w, &h, 3, WH_F_WATER, 1, WH_ACTOR_WORLD, WH_EVENT_SET) < 0);
    CHECK(wh_set(&w, &h, 2, WH_F_WATER, -1, WH_ACTOR_WORLD, WH_EVENT_SET) < 0);
    CHECK(wh_set(&w, &h, 2, WH_F_POWER, 256, WH_ACTOR_WORLD, WH_EVENT_SET) < 0);
    CHECK(wh_set(&w, &h, 2, WH_F_VIEW, 2, WH_ACTOR_WORLD, WH_EVENT_SET) < 0);
    CHECK(wh_set(&w, &h, 2, WH_F_WATER, 1, 0, WH_EVENT_SET) < 0);
    CHECK(wh_set(&w, &h, 2, WH_F_WATER, 1, WH_ACTOR_WORLD, WH_EVENT_MOVE) < 0);
    CHECK(wh_set(&w, &h, 2, WH_F_WATER, 1, WH_ACTOR_WORLD, 0) < 0);
    CHECK(wh_set(&w, &h, 2, WH_F_WORLD_MINUTE, 1, WH_ACTOR_WORLD, WH_EVENT_SET) < 0);
    CHECK(wh_set(&w, &h, 2, WH_F_EPOCH, 256, WH_ACTOR_WORLD, WH_EVENT_SET) < 0);
    CHECK(wh_set(&w, &h, 2, WH_F_OBJECT_BITS, -1, WH_ACTOR_WORLD, WH_EVENT_SET) < 0);
    CHECK(wh_tick(&w, &h, UINT32_MAX) < 0);
    CHECK(h.count == 0 && wh_state_hash(&w) == initial);
    CHECK(wh_set(&w, &h, 2, WH_F_EPOCH, 255, WH_ACTOR_WORLD, WH_EVENT_SET) == 1);
    CHECK(wh_set(&w, &h, 2, WH_F_OBJECT_BITS, INT32_MAX, WH_ACTOR_WORLD, WH_EVENT_SET) == 1);
    CHECK(wh_set(&w, &h, 2, WH_F_VIEW, 1, WH_ACTOR_WORLD, WH_EVENT_SET) == 1);
    CHECK(wh_room_define(&w, 3, "Z", "Late room", 1, 1, 0) < 0);
    CHECK(wh_connect(&w, 1, 2, WH_EDGE_LADDER, 0, 1) < 0);
    CHECK(wh_tick(&w, &h, INT32_MAX) == 0);
    CHECK(wh_tick(&w, &h, 1) < 0);
    CHECK(wh_set(&w, &h, WH_ROOM_NONE, WH_F_WORLD_MINUTE, 0, WH_ACTOR_WORLD, WH_EVENT_CLOCK) < 0);
    CHECK(w.minute == INT32_MAX);
}

static void test_hazard_routes(void)
{
    static wh_world w;
    static wh_history h;
    wh_init(&w, 7);
    CHECK(wh_room_define(&w, 0, "A", "Start", 0, 1, 0) == 0);
    CHECK(wh_room_define(&w, 1, "B", "Dry", 0, 1, 0) == 0);
    CHECK(wh_room_define(&w, 2, "C", "Flooded", 0, 1, 0) == 0);
    CHECK(wh_connect(&w, 0, 1, WH_EDGE_DOOR, 0, 0) == 0);
    for (unsigned k = WH_EDGE_PIPE; k <= WH_EDGE_MEMORY; ++k)
        CHECK(wh_connect(&w, 0, 1, (uint8_t)k, 0, 1) == 0);
    CHECK(wh_connect(&w, 0, 2, WH_EDGE_LADDER, 0, 1) == 0);
    CHECK(wh_set(&w, &h, WH_ROOM_NONE, WH_F_KAS_ROOM, 0, WH_ACTOR_WORLD, WH_EVENT_MOVE) == 1);
    CHECK(wh_set(&w, &h, 0, WH_F_WATER, 180, WH_ACTOR_WORLD, WH_EVENT_SET) == 1);
    CHECK(wh_set(&w, &h, 2, WH_F_WATER, 181, WH_ACTOR_WORLD, WH_EVENT_SET) == 1);
    CHECK(wh_tick(&w, &h, 10) == 0);
    CHECK(w.kasandra.room == 0);
    CHECK(wh_set(&w, &h, 2, WH_F_WATER, 0, WH_ACTOR_WORLD, WH_EVENT_SET) == 1);
    CHECK(wh_tick(&w, &h, 5) == 0);
    CHECK(w.kasandra.room == 2 && w.kasandra.fatigue == 1);
}

static void test_replay_rejection(void)
{
    static wh_world a, b, original;
    static wh_history h;
    small_layout(&a);
    wh_clone_layout(&original, &a);
    CHECK(wh_tick(&a, &h, 30) == 0);
    CHECK(wh_signal(&a, &h, WH_SIGNAL_TAP, 3) == 0);
    CHECK(wh_set(&a, &h, 2, WH_F_VIEW, 1, WH_ACTOR_KASANDRA, WH_EVENT_SET) == 1);
    wh_clone_layout(&b, &a);
    uint32_t count = h.count;
    h.count = WH_HISTORY_CAP + 1;
    CHECK(wh_replay(&b, &h) < 0);
    h.count = count;
    CHECK(wh_apply(&b, &h.event[1]) < 0);
    CHECK(memcmp(&b, &original, sizeof b) == 0);
    /* Every single-bit error in the final record must be detected and all
     * earlier writes including the clock and next sequence number undone. */
    unsigned char *p = (unsigned char *)&h.event[h.count - 1];
    for (size_t bit = 0; bit < sizeof(wh_event) * 8; ++bit) {
        p[bit / 8] ^= (unsigned char)(1u << (bit % 8));
        CHECK(wh_replay(&b, &h) < 0);
        CHECK(memcmp(&b, &original, sizeof b) == 0);
        p[bit / 8] ^= (unsigned char)(1u << (bit % 8));
    }
    /* Even valid records cannot be applied to a conflicting checkpoint. */
    b.kasandra.trust = 200;
    CHECK(wh_replay(&b, &h) < 0);
    CHECK(b.kasandra.trust == 200 && b.minute == 0 && b.next_sequence == 1);
    b.kasandra.trust = 0;
    CHECK(wh_replay(&b, &h) == 0);
    CHECK(wh_replay(&b, &h) < 0);
    CHECK(memcmp(&b, &a, sizeof a) == 0);
}

static void test_capacity(void)
{
    static wh_world w, replay;
    static wh_history h;
    small_layout(&w);
    CHECK(wh_set(&w, &h, WH_ROOM_NONE, WH_F_KAS_ROOM, 0, WH_ACTOR_KASANDRA, WH_EVENT_MOVE) == 1);
    for (uint32_t i = 1; i < WH_HISTORY_CAP - 1; ++i)
        CHECK(wh_set(&w, &h, 0, WH_F_POWER, (int32_t)(i & 1u), WH_ACTOR_WORLD, WH_EVENT_SET) == 1);
    uint32_t before = wh_state_hash(&w);
    CHECK(wh_signal(&w, &h, WH_SIGNAL_RESPECT_PRIVACY, 3) < 0);
    CHECK(wh_state_hash(&w) == before);
    CHECK(wh_tick(&w, &h, 15) < 0);
    CHECK(wh_state_hash(&w) == before);
    CHECK(wh_system_delta(&w, &h, 0, WH_F_PRESSURE, 100, WH_ACTOR_MACHINE) < 0);
    CHECK(wh_state_hash(&w) == before);
    CHECK(h.count == WH_HISTORY_CAP - 1 && h.rejected == 3);
    CHECK(wh_set(&w, &h, 0, WH_F_MEMORY, 255, WH_ACTOR_KASANDRA, WH_EVENT_SET) == 1);
    CHECK(wh_set(&w, &h, 0, WH_F_MEMORY, 255, WH_ACTOR_KASANDRA, WH_EVENT_SET) == 0);
    CHECK(wh_set(&w, &h, 0, WH_F_MEMORY, 1, WH_ACTOR_KASANDRA, WH_EVENT_SET) < 0);
    CHECK(h.count == WH_HISTORY_CAP && h.rejected == 4 && w.state[0].memory == 255);
    wh_clone_layout(&replay, &w);
    CHECK(wh_replay(&replay, &h) == 0);
    CHECK(memcmp(&w, &replay, sizeof w) == 0);
}

static void test_limits(void)
{
    static wh_world w, replay;
    static wh_history h;
    char code[8];
    wh_init(&w, 9);
    for (unsigned i = 0; i < WH_MAX_ROOMS; ++i) {
        snprintf(code, sizeof code, "T%03u", i);
        CHECK(wh_room_define(&w, (uint16_t)i, code, "Spillway", 0, WH_MAX_VIEWS,
                             UINT64_C(1) << 63) == 0);
    }
    for (unsigned i = 0; i < WH_MAX_EDGES; ++i)
        CHECK(wh_connect(&w, i % WH_MAX_ROOMS, (i + 1 + i / WH_MAX_ROOMS) % WH_MAX_ROOMS,
                         WH_EDGE_DOOR, 63, 1) == 0);
    CHECK(wh_connect(&w, 0, 1, WH_EDGE_DOOR, 63, 1) < 0);
    if (WH_HISTORY_CAP >= WH_MAX_ROOMS * 3u) {
        CHECK(wh_system_delta(&w, &h, 63, WH_F_TEMPERATURE, INT32_MIN, WH_ACTOR_MACHINE) == WH_MAX_ROOMS);
        CHECK(wh_system_delta(&w, &h, 63, WH_F_TEMPERATURE, INT32_MIN, WH_ACTOR_MACHINE) == 0);
        CHECK(w.state[WH_MAX_ROOMS-1].temperature == INT16_MIN);
        CHECK(wh_system_delta(&w, &h, 63, WH_F_WATER, INT32_MAX, WH_ACTOR_MACHINE) == WH_MAX_ROOMS);
        CHECK(wh_system_delta(&w, &h, 63, WH_F_WATER, INT32_MAX, WH_ACTOR_MACHINE) == 0);
        CHECK(w.state[0].water == INT16_MAX);
        CHECK(wh_system_delta(&w, &h, 63, WH_F_WATER, INT32_MIN, WH_ACTOR_MACHINE) == WH_MAX_ROOMS);
        CHECK(w.state[0].water == 0);
        CHECK(h.count == WH_MAX_ROOMS * 3u);
    }
    wh_clone_layout(&replay, &w);
    CHECK(wh_replay(&replay, &h) == 0);
    CHECK(memcmp(&w, &replay, sizeof w) == 0);
}

int main(void)
{
    test_history_and_replay();
    test_system_propagation();
    test_learning();
    test_hazard_move();
    test_invalid_changes();
    test_hazard_routes();
    test_replay_rejection();
    test_capacity();
    test_limits();
    if (failures != 0) {
        printf("%d world tests failed\n", failures);
        return 1;
    }
    printf("9 world tests passed. %u rooms, %u edges, %u events. Replay, overflow, actor, "
           "corruption, hazard and rollback checks passed.\n",
           WH_MAX_ROOMS, WH_MAX_EDGES, WH_HISTORY_CAP);
    return 0;
}

