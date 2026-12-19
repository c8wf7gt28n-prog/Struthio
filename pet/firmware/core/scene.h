/* Draws one full screen. Her face here is a simple placeholder drawn in code (head, cat ears, eyes, mouth);
 * the owner's line-art poses replace it later as 1-bit sprites loaded from flash. */
#pragma once
#include "fb.h"
#include "brain.h"

typedef struct {
    mood_t mood;
    const char *line;      /* what she says; empty = no bubble */
    uint8_t hour, minute;
    int16_t temp_c10;
    uint8_t bars;          /* energy 0..4 */
    uint8_t sun;           /* 0 dark, 1 dim, 2 bright */
    const char *hint;      /* bottom line; 0 = none */
} scene_t;

void scene_draw(fb_t *f, const scene_t *s);
void scene_face(fb_t *f, int cx, int cy, mood_t m);
