#include "pet.h"
#include "scene.h"
#include <string.h>

#define PET_UNPROMPTED_PER_DAY 8      /* she starts a conversation at most this often */
#define PET_REPEAT_GAP_S (4u * 3600u)  /* and never the same kind of line within 4 hours */

static uint8_t hour_of(uint32_t s) { return (uint8_t)((s / 3600u) % 24u); }
static uint8_t minute_of(uint32_t s) { return (uint8_t)((s / 60u) % 60u); }

static void say(pet_t *p, intent_t i, const world_t *w) {
    words_ctx_t c = {hour_of(w->now_s), minute_of(w->now_s), w->temp_c10, w->lux, energy_redraws_left(w->store_mv)};
    words_say(&p->brain, i, &c, p->line);
    p->last_intent = i;
    p->dirty = 1;
}

void pet_init(pet_t *p, uint32_t seed, const world_t *w) {
    memset(p, 0, sizeof *p);
    brain_init(&p->brain, seed, w->now_s);
    input_init(&p->input);
    p->last_intent = I__COUNT;
    p->dark_since_s = w->lux < 10 ? w->now_s : 0;
    say(p, w->lux < 10 ? I_DARK_WORRY : I_GREET, w);
}

int pet_tick(pet_t *p, const world_t *w) {
    uint8_t h = hour_of(w->now_s);
    int was_asleep = p->brain.asleep;
    brain_tick(&p->brain, w->now_s, w->lux, h);
    en_level_t lv = energy_level(w->store_mv);
    int dark = w->lux < 10;
    if (!p->brain.asleep && was_asleep) say(p, p->dark_since_s && w->now_s - p->dark_since_s > 14u * 3600u ? I_GOOD_MORNING_AFTER_DARK : I_GREET_MORNING, w);
    else if (p->brain.asleep && !was_asleep) say(p, I_GOODNIGHT, w);
    else if (p->brain.mood != p->shown_mood && w->now_s - p->last_redraw_s >= energy_min_redraw_gap_s(lv) / 2) {
        p->line[0] = 0; p->last_intent = I__COUNT; p->dirty = 1;   /* new face, no stale words */
    } else if (w->now_s - p->last_redraw_s >= energy_min_redraw_gap_s(lv)) {
        uint16_t d = (uint16_t)(w->now_s / 86400u);
        if (d != p->said_day) { p->said_day = d; p->said_today = 0; }
        intent_t i = brain_wants_to_say(&p->brain, w->now_s, w->lux, h, lv >= EN_LOW && !dark);
        if (i < I__COUNT && p->said_today < PET_UNPROMPTED_PER_DAY &&
            (!p->said_at[i] || w->now_s - p->said_at[i] >= PET_REPEAT_GAP_S)) {
            p->said_at[i] = w->now_s ? w->now_s : 1; p->said_today++; say(p, i, w);
        }
    }
    if (dark && !p->dark_since_s) p->dark_since_s = w->now_s;
    if (!dark && w->lux > 100) p->dark_since_s = 0;
    if (!p->dirty) return 0;
    if (!energy_can_redraw(w->store_mv)) return 0;  /* keep it dirty; draw when there is energy */
    /* sleeping and falling asleep are always worth showing; other redraws respect the gap */
    if (p->brain.asleep || p->last_intent == I_GOODNIGHT) return 1;
    return w->now_s - p->last_redraw_s >= 60;
}

int pet_gesture(pet_t *p, gesture_t g, const world_t *w) {
    if (g == G_NONE) return 0;
    intent_t i = brain_gesture(&p->brain, g, w->now_s, hour_of(w->now_s));
    say(p, i, w);
    return energy_can_redraw(w->store_mv);   /* she always answers a touch if she can afford it */
}

void pet_draw(pet_t *p, const world_t *w, fb_t *f) {
    mood_t m = p->brain.mood;
    scene_t s;
    s.mood = m;
    s.line = p->line;
    s.hour = hour_of(w->now_s); s.minute = minute_of(w->now_s);
    s.temp_c10 = w->temp_c10;
    s.bars = energy_bars(w->store_mv);
    s.sun = w->lux < 10 ? 0 : w->lux < 300 ? 1 : 2;
    s.hint = p->last_intent == I_CHOOSE ? "cover left / right: choose   tap: yes" :
             m == M_ASLEEP ? 0 : "tap: hi   2x tap: play   cover a corner: choose";
    scene_draw(f, &s);
    p->shown_mood = m;
    p->last_redraw_s = w->now_s;
    p->redraws++;
    p->dirty = 0;
}

uint32_t pet_next_wake_s(const pet_t *p, const world_t *w) {
    en_level_t lv = energy_level(w->store_mv);
    uint32_t t = energy_wake_period_s(lv);
    if (p->brain.asleep && t < 600) t = 600;   /* asleep: think every 10 minutes at most */
    return t;
}
