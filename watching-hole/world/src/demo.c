/* Small standalone fixture for world.c. The game builds its own layout. */
#include <stdio.h>
#include "wh_world.h"

#define REQUIRE(call) do { if ((call) < 0) { \
    fprintf(stderr, "Failed at line %d, %s\n", __LINE__, #call); return 1; \
} } while (0)

enum { SYS_H3 = 0, SYS_DRAIN = 1, SYS_POWER9 = 2, SYS_EYE = 3 };
enum { WARM_WALL = 0, MANIFOLD, DRAIN_GALLERY, LISTENING_DOOR, RESERVOIR, ARCHIVE, THEATER, FALSE_EXIT };

static int layout(wh_world *w)
{
    wh_init(w, UINT32_C(0x09A37E1));
    REQUIRE(wh_room_define(w, WARM_WALL, "B5-02", "Warm Wall", 5, 5, (UINT64_C(1) << SYS_H3) | (UINT64_C(1) << SYS_DRAIN) | (UINT64_C(1) << SYS_EYE)));
    REQUIRE(wh_room_define(w, MANIFOLD, "B5-11", "Manifold", 5, 5, UINT64_C(1) << SYS_H3));
    REQUIRE(wh_room_define(w, DRAIN_GALLERY, "B5-03", "Drain Gallery", 5, 3, UINT64_C(1) << SYS_DRAIN));
    REQUIRE(wh_room_define(w, LISTENING_DOOR, "D1-04", "Listening Door", 13, 3, UINT64_C(1) << SYS_EYE));
    REQUIRE(wh_room_define(w, RESERVOIR, "B6-04", "Lower Reservoir", 6, 3, UINT64_C(1) << SYS_DRAIN));
    REQUIRE(wh_room_define(w, ARCHIVE, "C3-19", "Moving Archive", 11, 6, UINT64_C(1) << SYS_POWER9));
    REQUIRE(wh_room_define(w, THEATER, "A4-09", "Observation Theater", 4, 4, (UINT64_C(1) << SYS_POWER9) | (UINT64_C(1) << SYS_EYE)));
    REQUIRE(wh_room_define(w, FALSE_EXIT, "D2-32", "False Exit", 14, 2, UINT64_C(1) << SYS_POWER9));
    REQUIRE(wh_connect(w, WARM_WALL, DRAIN_GALLERY, WH_EDGE_DOOR, SYS_DRAIN, 1));
    REQUIRE(wh_connect(w, DRAIN_GALLERY, WARM_WALL, WH_EDGE_DOOR, SYS_DRAIN, 1));
    REQUIRE(wh_connect(w, WARM_WALL, LISTENING_DOOR, WH_EDGE_DOOR, SYS_EYE, 1));
    REQUIRE(wh_connect(w, DRAIN_GALLERY, RESERVOIR, WH_EDGE_DRAIN, SYS_DRAIN, 1));
    REQUIRE(wh_connect(w, MANIFOLD, WARM_WALL, WH_EDGE_PIPE, SYS_H3, 0));
    REQUIRE(wh_connect(w, ARCHIVE, THEATER, WH_EDGE_LIFT, SYS_POWER9, 1));
    REQUIRE(wh_connect(w, THEATER, FALSE_EXIT, WH_EDGE_DOOR, SYS_POWER9, 1));
    return 0;
}

static void print_room(const wh_world *w, uint16_t id)
{
    const wh_room_def *d = wh_room(w, id);
    const wh_room_state *s = wh_room_state_get(w, id);
    printf("%-6s %-20s temp=%4d water=%3d pressure=%4d safety=%3u memory=%3u view=%u\n",
           d->code, d->name, s->temperature, s->water, s->pressure,
           (unsigned)s->safety, (unsigned)s->memory, (unsigned)s->view);
}

static int day(wh_world *w, wh_history *h, int number, const char *caption)
{
    /* The first day starts at minute zero. */
    int rc = wh_set(w, h, WH_ROOM_NONE, WH_F_WORLD_MINUTE, (number - 1) * 1440,
                    WH_ACTOR_WORLD, WH_EVENT_CLOCK);
    if (rc >= 0) printf("\nDAY %03lu — %s\n", (unsigned long)(1 + w->minute / 1440u), caption);
    return rc;
}

int main(void)
{
    static wh_world world, replayed;
    static wh_history h;
    if (layout(&world)) return 1;

    REQUIRE(day(&world, &h, 1, "She finds the Warm Wall"));
    REQUIRE(wh_system_delta(&world, &h, SYS_H3, WH_F_TEMPERATURE, 190, WH_ACTOR_WORLD));
    REQUIRE(wh_system_delta(&world, &h, SYS_H3, WH_F_PRESSURE, 100, WH_ACTOR_WORLD));
    REQUIRE(wh_set(&world, &h, WARM_WALL, WH_F_SAFETY, 180, WH_ACTOR_KASANDRA, WH_EVENT_SET));
    REQUIRE(wh_set(&world, &h, DRAIN_GALLERY, WH_F_SAFETY, 80, WH_ACTOR_WORLD, WH_EVENT_SET));
    REQUIRE(wh_set(&world, &h, LISTENING_DOOR, WH_F_SAFETY, 100, WH_ACTOR_WORLD, WH_EVENT_SET));
    REQUIRE(wh_set(&world, &h, WH_ROOM_NONE, WH_F_KAS_ROOM, WARM_WALL, WH_ACTOR_KASANDRA, WH_EVENT_MOVE));
    print_room(&world, WARM_WALL);

    REQUIRE(day(&world, &h, 73, "Valve 4 closes. H3 loses heat and pressure."));
    REQUIRE(wh_system_delta(&world, &h, SYS_H3, WH_F_PRESSURE, -80, WH_ACTOR_MACHINE));
    REQUIRE(wh_system_delta(&world, &h, SYS_H3, WH_F_TEMPERATURE, -60, WH_ACTOR_MACHINE));
    print_room(&world, MANIFOLD);
    print_room(&world, WARM_WALL);

    REQUIRE(day(&world, &h, 79, "The drain network rises"));
    REQUIRE(wh_system_delta(&world, &h, SYS_DRAIN, WH_F_WATER, 140, WH_ACTOR_WORLD));
    REQUIRE(wh_tick(&world, &h, 60u));
    print_room(&world, WARM_WALL);
    if (world.kasandra.room != LISTENING_DOOR) return 2;
    printf("Kasandra retreats to %s.\n", world.room[world.kasandra.room].name);

    REQUIRE(day(&world, &h, 112, "The observer respects the shutter"));
    REQUIRE(wh_signal(&world, &h, WH_SIGNAL_RESPECT_PRIVACY, 12u));
    printf("Trust %u, privacy %u, observer patience %u, intrusion %u\n",
           (unsigned)world.kasandra.trust, (unsigned)world.kasandra.privacy,
           (unsigned)world.observer.patience, (unsigned)world.observer.intrusion);

    wh_clone_layout(&replayed, &world);
    REQUIRE(wh_replay(&replayed, &h));
    printf("\n%lu events. Live state %08lx. Replay %08lx.\n",
           (unsigned long)h.count, (unsigned long)wh_state_hash(&world),
           (unsigned long)wh_state_hash(&replayed));
    return wh_state_hash(&world) == wh_state_hash(&replayed) ? 0 : 3;
}

