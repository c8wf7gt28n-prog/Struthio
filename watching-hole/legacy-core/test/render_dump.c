/*
 * render_dump.c — renders a sample of scenes to PBM files so the art can be
 * looked at: every place on the stand; the Wash Room through the door, the far
 * glass and the near glass in each pose; the flash, the cloth, night, a
 * caption, a page. Prints the ink of each frame.
 *
 * Build: cc -std=c11 -Wall -Wextra -Werror -O2 -Icore core/draw.c core/font.c
 *        core/scene.c test/render_dump.c -o render_dump
 * Run:   ./render_dump [out_dir]
 */
#define _POSIX_C_SOURCE 200809L
#include <stdio.h>
#include <string.h>
#include <sys/stat.h>
#include "kas.h"
#include "scene.h"
#include "render.h"

#define DEFAULT_DIR "/tmp/claude-0/s/733830108564/scratchpad/work/council_tmp/render"

static uint8_t fb[KAS_FB_BYTES];
static const char *out_dir = DEFAULT_DIR;
static int failures;

static const char *place_name[P_COUNT] = {
    "wake_room", "round", "cold_lock", "berth_hall", "tag_wall", "watch_desk",
    "wake_ward", "stores", "wash_room", "lockers", "lamp_room", "brine_gallery",
    "parts_cage", "stair_head", "trunk_door", "duct_mouth"
};
static const char *pose_name[POSE_COUNT] = {
    "none", "stand", "walk", "sit", "crouch", "reach", "lie", "pause", "turned", "covered"
};

static kas_scene base(uint8_t view, uint8_t place, uint8_t pose, uint8_t dress)
{
    kas_scene s;
    memset(&s, 0, sizeof s);
    s.view = view; s.place = place; s.pose = pose; s.dress = dress;
    s.facing = 0;
    return s;
}

static long ink(const uint8_t *b)
{
    long n = 0;
    int i;
    for (i = 0; i < KAS_FB_BYTES; i++) {
        uint8_t v = b[i];
        while (v) { n += v & 1u; v >>= 1; }
    }
    return n;
}

static void dump(const char *name, const kas_scene *s)
{
    char path[512];
    FILE *f;
    long n;
    kas_scene_render(fb, s);
    n = ink(fb);
    snprintf(path, sizeof path, "%s/%s.pbm", out_dir, name);
    f = fopen(path, "wb");
    if (!f) { fprintf(stderr, "cannot write %s\n", path); failures++; return; }
    fprintf(f, "P4\n%d %d\n", KAS_W, KAS_H);
    fwrite(fb, 1, KAS_FB_BYTES, f);
    fclose(f);
    printf("%-34s ink %6ld px (%4.1f%%)\n", name, n, 100.0 * (double)n / (KAS_W * KAS_H));
    if (n == 0 || n == (long)KAS_W * KAS_H) { fprintf(stderr, "%s: blank frame\n", name); failures++; }
}

int main(int argc, char **argv)
{
    char name[128];
    kas_scene s;
    int p, q;
    if (argc > 1) out_dir = argv[1];
    mkdir(out_dir, 0755);

    /* every place on the stand, her standing there in her work clothes */
    for (p = 0; p < P_COUNT; p++) {
        s = base(V_STAND, (uint8_t)p, POSE_STAND, DRESS_WORK);
        s.facing = 2;
        snprintf(name, sizeof name, "stand_%02d_%s", p + 1, place_name[p]);
        dump(name, &s);
    }
    /* and empty, as the Eye holds a place after she leaves */
    for (p = 0; p < P_COUNT; p++) {
        s = base(V_STAND, (uint8_t)p, POSE_NONE, DRESS_WORK);
        snprintf(name, sizeof name, "empty_%02d_%s", p + 1, place_name[p]);
        dump(name, &s);
    }

    /* the Wash Room: the door, then the far and near glass in each pose */
    s = base(V_DOOR, P_WASH_ROOM, POSE_CROUCH, DRESS_NONE);
    s.fx = FX_STEAM | FX_COAT_PEG;
    dump("wash_door_steam", &s);
    s.fx = FX_COAT_PEG;
    dump("wash_door_plain", &s);
    for (q = 1; q < POSE_COUNT; q++) {
        s = base(V_FAR, P_WASH_ROOM, (uint8_t)q, DRESS_NONE);
        s.facing = 0;
        s.fx = FX_WATER | FX_STEAM;
        snprintf(name, sizeof name, "wash_far_%s", pose_name[q]);
        dump(name, &s);
        s.view = V_NEAR;
        s.facing = 3;
        snprintf(name, sizeof name, "wash_near_%s", pose_name[q]);
        dump(name, &s);
    }
    /* facing and dress, side by side */
    s = base(V_NEAR, P_WASH_ROOM, POSE_STAND, DRESS_COAT); s.facing = 1;
    dump("wash_near_stand_coat_left", &s);
    s = base(V_NEAR, P_WASH_ROOM, POSE_STAND, DRESS_WORK); s.facing = 2;
    dump("wash_near_stand_work_right", &s);
    s = base(V_NEAR, P_WASH_ROOM, POSE_STAND, DRESS_UNDER); s.facing = 0;
    dump("wash_near_stand_under_away", &s);
    s = base(V_FAR, P_WASH_ROOM, POSE_CROUCH, DRESS_NONE); s.facing = 2;
    s.fx = FX_WATER;
    dump("wash_far_crouch_right", &s);

    /* the look's warning flash: the door, inverted */
    s = base(V_DOOR, P_WASH_ROOM, POSE_CROUCH, DRESS_NONE);
    s.fx = FX_STEAM | FX_COAT_PEG | FX_INVERT;
    dump("fx_invert_door", &s);
    /* cloth over the near glass: her shadow behind the weave */
    s = base(V_NEAR, P_WASH_ROOM, POSE_STAND, DRESS_UNDER);
    s.facing = 0; s.fx = FX_CLOTH;
    dump("fx_cloth_near", &s);
    /* night at camp: asleep in the dark, then her lamp left burning */
    s = base(V_STAND, P_WAKE_ROOM, POSE_LIE, DRESS_COAT);
    s.night = 1;
    dump("night_camp_asleep", &s);
    s.fx = FX_LAMP_LIT;
    dump("night_camp_lamp_left", &s);
    s = base(V_STAND, P_WAKE_ROOM, POSE_WALK, DRESS_WORK);
    s.night = 1; s.facing = 1;
    dump("night_camp_walking", &s);
    s = base(V_FAR, P_WASH_ROOM, POSE_CROUCH, DRESS_NONE);
    s.night = 1; s.fx = FX_WATER;
    dump("night_wash_far", &s);
    /* her hour on the stand: the camp, steam at the wash-room door */
    s = base(V_STAND, P_WAKE_ROOM, POSE_NONE, DRESS_NONE);
    s.fx = FX_STEAM | FX_COAT_PEG;
    dump("stand_her_hour", &s);
    /* the morning after: salt by the door, lamp burning, tallies, glow */
    s = base(V_STAND, P_WAKE_ROOM, POSE_SIT, DRESS_WORK);
    s.facing = 3;
    s.fx = FX_SALT | FX_LAMP_LIT | FX_TALLY_HERS | FX_TALLY_OTHER | FX_CHALK | FX_GLOW;
    s.tally_count = 23;
    dump("fx_morning_after", &s);
    /* a caption */
    s = base(V_STAND, P_WAKE_ROOM, POSE_SIT, DRESS_COAT);
    s.facing = 3;
    s.caption = "Somebody taught it manners. I counted the ticks: nine of the last eleven nights.";
    dump("caption_camp", &s);
    /* pages */
    s = base(V_BOOK, P_WATCH_DESK, POSE_NONE, DRESS_COAT);
    s.page = "14 Mar. 02:10 all quiet.\n09 holding. Brine low.\n12 released, 11 released.\nNo one to relieve.\n09 holding.\nGoing down to the Well.";
    dump("book_watch", &s);
    s = base(V_BOOK, P_WAKE_WARD, POSE_NONE, DRESS_COAT);
    s.page = "WAKING\nDay 1 water.\nDay 2 broth.\nDay 3 walk.\nNever alone.";
    s.caption = "Never alone.";
    dump("book_card", &s);
    /* the thaw, before and after */
    s = base(V_STAND, P_BERTH_HALL, POSE_NONE, DRESS_COAT);
    s.frost = 0;
    dump("thaw_00_berth_hall", &s);
    s.frost = 24;
    dump("thaw_24_berth_hall", &s);
    s = base(V_STAND, P_STAIR_HEAD, POSE_CROUCH, DRESS_COAT);
    s.frost = 24; s.facing = 2;
    dump("thaw_24_stair_head", &s);
    /* the dark face and the last frame */
    s = base(V_DARK, P_WAKE_ROOM, POSE_LIE, DRESS_COAT);
    dump("dark_camp", &s);
    s = base(V_LAST, P_WAKE_ROOM, POSE_LIE, DRESS_COAT);
    s.caption = "Thirty-one dark. I washed when I liked.";
    dump("last_frame", &s);
    /* the near views of the other places: leaning in */
    for (p = 0; p < P_COUNT; p++) {
        if (p == P_WASH_ROOM) continue;
        s = base(V_NEAR, (uint8_t)p, POSE_NONE, DRESS_WORK);
        snprintf(name, sizeof name, "near_%02d_%s", p + 1, place_name[p]);
        dump(name, &s);
    }
    /* explicit coordinates are honoured */
    s = base(V_STAND, P_BERTH_HALL, POSE_WALK, DRESS_COAT);
    s.her_x = 200; s.her_y = 420; s.facing = 2;
    dump("explicit_coords", &s);
    {
        int16_t x, y;
        kas_scene_spot(P_WASH_ROOM, V_NEAR, POSE_CROUCH, &x, &y);
        printf("spot wash near crouch: %d %d\n", x, y);
    }
    if (failures) { fprintf(stderr, "%d failures\n", failures); return 1; }
    return 0;
}
