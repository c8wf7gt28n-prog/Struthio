/* Unit tests for the firmware core. Build and run: make test */
#include <stdio.h>
#include <string.h>
#include "../core/pet.h"
#include "../core/scene.h"

static int fails = 0, checks = 0;
#define CHECK(c) do { checks++; if (!(c)) { fails++; printf("FAIL %s:%d: %s\n", __FILE__, __LINE__, #c); } } while (0)

static void test_fb(void) {
    static fb_t f; fb_clear(&f, 0);
    fb_set(&f, 0, 0, 1); fb_set(&f, 249, 121, 1); fb_set(&f, 250, 0, 1); fb_set(&f, -1, 5, 1);
    CHECK(fb_get(&f, 0, 0) == 1 && fb_get(&f, 249, 121) == 1 && fb_get(&f, 1, 0) == 0);
    CHECK(fb_text_width("hello", FONT_BODY) == 30);
    CHECK(fb_text_box(0, 0, 0, 60, 9, "one two three four five", FONT_BODY) == 3);  /* 10 chars a line */
    CHECK(fb_text_box(0, 0, 0, 30, 9, "abcdefghijkl", FONT_BODY) == 3);              /* hard break, 5 a line */
    int ink = 0; fb_rect(&f, 10, 10, 5, 4, 1, 1);
    for (int y = 0; y < FB_H; y++) for (int x = 0; x < FB_W; x++) ink += fb_get(&f, x, y);
    CHECK(ink == 2 + 20);
}

static void test_energy(void) {
    CHECK(energy_stored_uJ(2500) == 0);
    uint32_t e = energy_stored_uJ(3080);              /* 0.6 * (3.08^2 - 2.5^2) = 1.94 J */
    CHECK(e > 1930000 && e < 1950000);
    CHECK(energy_redraws_left(3080) == 64);
    CHECK(energy_level(3050) == EN_FULL && energy_level(2700) == EN_LOW && energy_level(2550) == EN_CRITICAL);
    CHECK(!energy_can_redraw(2600) && energy_can_redraw(2700));
    CHECK(energy_bars(3080) == 4 && energy_bars(2500) == 0);
    CHECK(energy_flash_ok(2700) && energy_flash_ok(3080) && !energy_flash_ok(2699) && !energy_flash_ok(2500));
}

static void test_input(void) {
    input_t in; input_init(&in);
    CHECK(input_accel(&in, 0, ACC_TAP) == G_TAP);
    CHECK(input_accel(&in, 100, ACC_ACTIVITY) == G_NONE);
    CHECK(input_accel(&in, 600, ACC_ACTIVITY) == G_NONE);
    CHECK(input_accel(&in, 1200, ACC_ACTIVITY) == G_SHAKE);
    CHECK(input_accel(&in, 5000, ACC_ACTIVITY) == G_NONE);          /* slow bumps are not a shake */
    CHECK(input_accel(&in, 9000, ACC_ACTIVITY) == G_NONE);
    CHECK(input_accel(&in, 13000, ACC_ACTIVITY) == G_NONE);
    /* face down must be held 2 s, then face up again reports */
    CHECK(input_accel(&in, 20000, ACC_POS_FACE_DOWN) == G_NONE);
    CHECK(input_poll(&in, 21000) == G_NONE);
    CHECK(input_poll(&in, 22100) == G_FACE_DOWN);
    CHECK(input_poll(&in, 23000) == G_NONE);
    CHECK(input_accel(&in, 24000, ACC_POS_FLAT) == G_FACE_UP);
    /* light buttons: steady room, then cover the left sensor for 1 s */
    input_t l; input_init(&l); gesture_t g = G_NONE; uint32_t t = 0;
    for (; t < 3000; t += 100) CHECK(input_light(&l, t, 800, 760) == G_NONE);
    for (; t < 4200; t += 100) { gesture_t r = input_light(&l, t, 120, 770); if (r) g = r; }
    CHECK(g == G_COVER_LEFT);
    /* a cloud dims both together: no button */
    g = G_NONE;
    for (; t < 6000; t += 100) { gesture_t r = input_light(&l, t, 200, 190); if (r) g = r; }
    CHECK(g == G_NONE);
    /* too dark to tell: no button */
    input_t d; input_init(&d); g = G_NONE;
    for (t = 0; t < 3000; t += 100) { gesture_t r = input_light(&d, t, t < 1500 ? 20 : 2, 20); if (r) g = r; }
    CHECK(g == G_NONE);
}

static void test_words_and_brain(void) {
    brain_t b; words_ctx_t c = {9, 30, 215, 500, 40}; char out[WORDS_MAX];
    for (uint32_t seed = 1; seed < 200; seed++) {
        brain_init(&b, seed, 0);
        for (int i = 0; i < I__COUNT; i++) {
            words_say(&b, (intent_t)i, &c, out);
            CHECK(out[0] != 0); CHECK(strchr(out, '{') == 0); CHECK(strlen(out) < WORDS_MAX);
            /* every line must fit the bubble: 6 lines of 23 characters */
            CHECK(fb_text_box(0, 0, 0, 23 * 6, 9, out, FONT_BODY) <= 6);
        }
    }
    /* same seed, same personality and choices */
    brain_t a, a2; brain_init(&a, 42, 0); brain_init(&a2, 42, 0);
    CHECK(a.curious == a2.curious && a.shy == a2.shy && a.cheer == a2.cheer);
    CHECK(brain_wants_to_say(&a, 3600, 500, 10, 0) == brain_wants_to_say(&a2, 3600, 500, 10, 0));
    /* needs drift: a day in the dark leaves her hungry for sun and asleep */
    brain_init(&b, 7, 0);
    for (uint32_t s = 600; s <= 86400; s += 600) brain_tick(&b, s, 0, (uint8_t)((s / 3600) % 24));
    CHECK(b.need[N_SUN] < 100); CHECK(b.asleep == 1); CHECK(b.diary_n == 1);
    /* a double tap feeds play */
    brain_init(&b, 7, 0); int16_t before = b.need[N_PLAY];
    CHECK(brain_gesture(&b, G_DOUBLE_TAP, 100, 12) == I_HAPPY_PLAY); CHECK(b.need[N_PLAY] > before);
    /* face down puts her to sleep; a gentle tap at night does not wake her */
    CHECK(brain_gesture(&b, G_FACE_DOWN, 200, 23) == I_GOODNIGHT); CHECK(b.asleep);
    CHECK(brain_gesture(&b, G_TAP, 300, 23) == I_SLEEPY); CHECK(b.asleep);
    /* light buttons cycle the topic both ways */
    brain_init(&b, 7, 0);
    brain_gesture(&b, G_COVER_RIGHT, 10, 12); CHECK(b.choice == 1);
    brain_gesture(&b, G_COVER_LEFT, 20, 12); brain_gesture(&b, G_COVER_LEFT, 30, 12); CHECK(b.choice == 3);
}

static void test_pet(void) {
    pet_t p; world_t w = {8 * 3600, 3000, 800, 210}; static fb_t f;
    pet_init(&p, 99, &w);
    CHECK(pet_gesture(&p, G_TAP, &w) == 1);
    pet_draw(&p, &w, &f);
    int ink = 0; for (int y = 0; y < FB_H; y++) for (int x = 0; x < FB_W; x++) ink += fb_get(&f, x, y);
    CHECK(ink > 800 && ink < FB_W * FB_H / 3);
    CHECK(p.redraws == 1 && !p.dirty);
    w.store_mv = 2550; CHECK(pet_gesture(&p, G_TAP, &w) == 0);   /* too low: she stays quiet */
    CHECK(pet_next_wake_s(&p, &w) == 3600);
}

int main(void) {
    test_fb(); test_energy(); test_input(); test_words_and_brain(); test_pet();
    printf("%d checks, %d failed\n", checks, fails);
    return fails != 0;
}
