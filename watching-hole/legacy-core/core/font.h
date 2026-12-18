/*
 * font.h — the caption and lettering font.
 *
 * One bitmap face: printable ASCII in a 6 x 10 cell (5 x 7 capitals, two rows of
 * descender). Drawn at any whole scale: 2x for captions (two lines of 42 fit the
 * lower third: 42 x 12 = 504 px), 1x for small marks, 3x for pages and stamps.
 * A few UTF-8 marks (curly quotes, dashes, the ellipsis) are drawn as their ASCII
 * look-alikes; anything else outside ASCII is drawn as '?'.
 *
 * Styles: PLAIN; HAND, which wobbles the baseline, leans the strokes and lets
 * the pen skip, for the watch book and her chalk; STENCIL, which cuts the
 * bridges a stencil leaves in closed strokes, for the room stamps.
 */
#ifndef KAS_FONT_H
#define KAS_FONT_H

#include <stdint.h>

#define KAS_FONT_CW    6   /* cell width at 1x, spacing included */
#define KAS_FONT_CH    10  /* cell height at 1x, line gap included */
#define KAS_FONT_BASE  8   /* rows from the cell top to just under the baseline */

enum kas_text_style {
    KAS_TEXT_PLAIN   = 0,
    KAS_TEXT_HAND    = 1,
    KAS_TEXT_STENCIL = 2
};

/* Glyphs in s up to the first '\n' or NUL (or nbytes bytes if nbytes >= 0). */
int  kas_text_glyphs(const char *s, int nbytes);
/* Width in pixels of that run at a scale (no trailing spacing). */
int  kas_text_width(const char *s, int nbytes, int scale);
/* Draw one glyph with its cell's top-left at (x, y). Returns the advance. */
int  kas_glyph(uint8_t *fb, int32_t x, int32_t y, int c, int scale, int ink,
               int style, uint32_t seed);
/* Draw a run (up to '\n', NUL or nbytes) with the first cell's top-left at
 * (x, y). Returns the number of bytes consumed. seed varies the HAND style. */
int  kas_text(uint8_t *fb, int32_t x, int32_t y, const char *s, int nbytes,
              int scale, int ink, int style, uint32_t seed);

#endif /* KAS_FONT_H */
