/* Top level: everything the firmware does when it wakes. The board code (or the simulator) calls these and
 * owns the hardware: it reads the sensors, sends the framebuffer to the panel and goes back to Stop mode. */
#pragma once
#include <stdint.h>
#include "brain.h"
#include "energy.h"
#include "fb.h"
#include "input.h"
#include "words.h"

typedef struct {
    uint32_t now_s;     /* RTC seconds since first power-up (day 0 starts at midnight) */
    uint16_t store_mv;  /* VSTORE from VREFINT */
    uint16_t lux;       /* room light estimated from the solar cells */
    int16_t temp_c10;   /* MCU temperature sensor, tenths of a degree */
} world_t;

typedef struct {
    brain_t brain;
    input_t input;
    char line[WORDS_MAX];
    intent_t last_intent;
    mood_t shown_mood;
    uint32_t last_redraw_s;
    uint32_t redraws;
    uint8_t dirty;         /* the screen no longer matches what she should show */
    uint32_t dark_since_s; /* when the room went dark (0 = it is light) */
    uint32_t said_at[I__COUNT]; /* when each kind of line was last said unprompted */
    uint16_t said_day; uint8_t said_today;
} pet_t;

void pet_init(pet_t *p, uint32_t seed, const world_t *w);
/* A scheduled wake: returns 1 if the screen should be redrawn now. */
int pet_tick(pet_t *p, const world_t *w);
/* A gesture arrived: returns 1 if the screen should be redrawn now. */
int pet_gesture(pet_t *p, gesture_t g, const world_t *w);
void pet_draw(pet_t *p, const world_t *w, fb_t *f);   /* also records the redraw */
uint32_t pet_next_wake_s(const pet_t *p, const world_t *w);
