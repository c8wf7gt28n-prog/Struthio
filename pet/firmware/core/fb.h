/* 1-bit framebuffer for the 2.13" e-paper, landscape 250 x 122. 1 = ink (black), 0 = paper.
 * The panel's native order is portrait 122 x 250; the display driver rotates when it sends. */
#pragma once
#include <stdint.h>

#define FB_W 250
#define FB_H 122
#define FB_STRIDE 32 /* bytes per row: 256 bits >= 250 */

typedef struct { uint8_t px[FB_H][FB_STRIDE]; } fb_t;
typedef enum { FONT_SMALL = 0, FONT_BODY = 1 } font_id_t; /* 5x8 and 6x10 */

void fb_clear(fb_t *f, int ink);
void fb_set(fb_t *f, int x, int y, int ink);
int  fb_get(const fb_t *f, int x, int y);
void fb_hline(fb_t *f, int x0, int x1, int y, int ink);
void fb_vline(fb_t *f, int x, int y0, int y1, int ink);
void fb_line(fb_t *f, int x0, int y0, int x1, int y1, int ink);
void fb_rect(fb_t *f, int x, int y, int w, int h, int fill, int ink);
void fb_round_rect(fb_t *f, int x, int y, int w, int h, int r, int ink); /* outline, white inside */
void fb_circle(fb_t *f, int cx, int cy, int r, int fill, int ink);
void fb_ellipse(fb_t *f, int cx, int cy, int rx, int ry, int fill, int ink);
void fb_shade(fb_t *f, int x, int y, int w, int h, int level); /* ordered dither, level 0 (white) .. 16 (black) */

int  fb_char_w(font_id_t font);
int  fb_line_h(font_id_t font);
int  fb_text(fb_t *f, int x, int y, const char *s, font_id_t font, int ink); /* returns width drawn */
int  fb_text_width(const char *s, font_id_t font);
/* Word-wrap s into a box w pixels wide; draws at most max_lines lines; returns lines needed. Draws only if f != 0. */
int  fb_text_box(fb_t *f, int x, int y, int w, int max_lines, const char *s, font_id_t font);
/* Speech bubble: rounded box with a tail pointing to (tx, ty). */
void fb_bubble(fb_t *f, int x, int y, int w, int h, int tx, int ty);
