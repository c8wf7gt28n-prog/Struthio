/* Her "soft AI": needs that drift, a mood that follows them, a personality seeded from the chip's unique ID,
 * a small diary, and a weighted random choice of what to say. Integer-only: runs on a Cortex-M0+ with no FPU. */
#pragma once
#include <stdint.h>
#include "input.h"

typedef enum { N_SUN, N_PLAY, N_CHAT, N_REST, N__COUNT } need_t;          /* 0 = starving .. 1000 = full */
typedef enum { M_HAPPY, M_CALM, M_SLEEPY, M_LONELY, M_BORED, M_EXCITED, M_SHY, M_SAD, M_ASLEEP, M__COUNT } mood_t;

typedef enum {
    I_GREET_MORNING, I_GREET, I_THANK_SUN, I_ASK_PLAY, I_MISS_YOU, I_SLEEPY, I_SURPRISED, I_HAPPY_PLAY,
    I_DARK_WORRY, I_LOOK_LEFT, I_LOOK_RIGHT, I_GOODNIGHT, I_GOOD_MORNING_AFTER_DARK, I_LOW_ENERGY,
    I_REMEMBER, I_CHOOSE, I_IDLE_THOUGHT, I__COUNT
} intent_t;

typedef struct { uint16_t day; uint16_t sun_min; uint8_t taps, plays, chats, peak_mood; } day_rec_t;

#define BRAIN_DIARY 16

typedef struct {
    uint32_t rng;
    uint8_t curious, shy, cheer;          /* personality, 0..255, fixed from the seed */
    int16_t need[N__COUNT];
    int16_t bond;                         /* 0..1000, grows slowly with attention */
    mood_t mood;
    uint8_t asleep;
    uint32_t last_seen_s, last_tick_s;
    uint16_t today; day_rec_t day;        /* running record for today */
    day_rec_t diary[BRAIN_DIARY]; uint8_t diary_n;
    uint8_t choice;                       /* topic picked with the light "buttons" */
} brain_t;

uint32_t rng_next(uint32_t *s);
void brain_init(brain_t *b, uint32_t seed, uint32_t now_s);
/* Time passes: lux is the room light (from the solar cells), hour 0..23. */
void brain_tick(brain_t *b, uint32_t now_s, uint16_t lux, uint8_t hour);
/* She was touched/moved: returns what she wants to say about it. */
intent_t brain_gesture(brain_t *b, gesture_t g, uint32_t now_s, uint8_t hour);
/* Unprompted: is there something worth a redraw? Returns I__COUNT if not. */
intent_t brain_wants_to_say(brain_t *b, uint32_t now_s, uint16_t lux, uint8_t hour, int low_energy);
mood_t brain_mood(const brain_t *b);
const char *mood_name(mood_t m);
const char *intent_name(intent_t i);
