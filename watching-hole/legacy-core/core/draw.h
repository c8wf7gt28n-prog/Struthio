/*
 * draw.h — the one-bit raster under the renderer.
 *
 * The frame buffer is the one in kas.h: 800 x 480, 100 bytes a row, most
 * significant bit is the leftmost pixel, bit set = black ink. Every function
 * clips to the screen, so callers may pass coordinates far outside it.
 *
 * Freestanding C11, integer only, no state of its own: everything it touches
 * is the buffer passed in.
 */
#ifndef KAS_DRAW_H
#define KAS_DRAW_H

#include <stdint.h>
#include "kas.h"

#define KAS_INK    1
#define KAS_PAPER  0

typedef struct kas_pt { int32_t x, y; } kas_pt;

/* ---- Fill patterns ---------------------------------------------------------
 * A pattern says, for each screen pixel, ink or paper. Patterns are fixed to
 * the screen, so neighbouring faces filled with the same pattern join up.
 * A pattern value is KAS_PAT(id, level), optionally or-ed with KAS_PAT_OVER,
 * which lays only the ink down and leaves paper pixels as they were. */
enum kas_pat_id {
    KAS_PAT_PAPER = 0,  /* white                                            */
    KAS_PAT_INK,        /* black                                            */
    KAS_PAT_GREY,       /* ordered dither, level 0 (white) .. 64 (black)    */
    KAS_PAT_CONCRETE,   /* sparse pits and pores on white                   */
    KAS_PAT_FROST,      /* scattered crystals; level 0..24 = how much frost */
    KAS_PAT_WATER,      /* broken ripple dashes                             */
    KAS_PAT_SHADOW,     /* diagonal hatch; level 1..4 = denser              */
    KAS_PAT_DARK,       /* near-black with a faint diagonal grain           */
    KAS_PAT_TILE,       /* small square tiles, level = tile size in px      */
    KAS_PAT_MESH,       /* diamond wire mesh, level = cell size in px       */
    KAS_PAT_VSTRIPE,    /* vertical lines, level = spacing                  */
    KAS_PAT_HSTRIPE,    /* horizontal lines, level = spacing                */
    KAS_PAT_COUNT
};
#define KAS_PAT(id, level)  ((int)(id) | ((int)(level) << 8))
#define KAS_PAT_OVER        0x80
#define KAS_PAT_ID(p)       ((p) & 0x7F)
#define KAS_PAT_LEVEL(p)    (((p) >> 8) & 0xFF)

/* 1 = ink at (x, y) for this pattern. */
int  kas_pat_ink(int pat, int x, int y);

/* A cheap deterministic hash of a pixel position, used by the patterns and by
 * the renderer for hand-made irregularity. */
uint32_t kas_hash2(int32_t x, int32_t y);

/* ---- Integer trigonometry ---------------------------------------------------
 * Angles in 1/256 of a turn, 0 = east, counter-clockwise on screen (y up).
 * Results scaled by 1024. */
int32_t kas_isin(int32_t a);
int32_t kas_icos(int32_t a);
uint32_t kas_isqrt(uint32_t v);

/* ---- Pixels ---------------------------------------------------------------- */
void kas_clear(uint8_t *fb, int ink);
void kas_px(uint8_t *fb, int32_t x, int32_t y, int ink);
int  kas_px_get(const uint8_t *fb, int32_t x, int32_t y);
void kas_px_pat(uint8_t *fb, int32_t x, int32_t y, int pat);
void kas_hspan(uint8_t *fb, int32_t x0, int32_t x1, int32_t y, int pat);

/* ---- Lines ----------------------------------------------------------------- */
void kas_line(uint8_t *fb, int32_t x0, int32_t y0, int32_t x1, int32_t y1, int ink);
/* on/off in pixels along the major axis */
void kas_line_dash(uint8_t *fb, int32_t x0, int32_t y0, int32_t x1, int32_t y1,
                   int on, int off, int ink);
/* w = width in pixels; round ends */
void kas_line_thick(uint8_t *fb, int32_t x0, int32_t y0, int32_t x1, int32_t y1,
                    int32_t w, int ink);
/* a tapered stroke: width w0 at the start, w1 at the end, round ends */
void kas_line_taper(uint8_t *fb, int32_t x0, int32_t y0, int32_t x1, int32_t y1,
                    int32_t w0, int32_t w1, int pat);

/* ---- Shapes ------------------------------------------------------------------
 * Rectangles take inclusive corners in any order. */
void kas_rect(uint8_t *fb, int32_t x0, int32_t y0, int32_t x1, int32_t y1, int ink);
void kas_rect_fill(uint8_t *fb, int32_t x0, int32_t y0, int32_t x1, int32_t y1, int pat);
void kas_circle(uint8_t *fb, int32_t cx, int32_t cy, int32_t r, int ink);
void kas_disc(uint8_t *fb, int32_t cx, int32_t cy, int32_t r, int pat);
void kas_ellipse(uint8_t *fb, int32_t cx, int32_t cy, int32_t rx, int32_t ry, int ink);
void kas_ellipse_fill(uint8_t *fb, int32_t cx, int32_t cy, int32_t rx, int32_t ry, int pat);
/* arc from angle a0 to a1 (1/256 turn, counter-clockwise), thickness w >= 1 */
void kas_arc(uint8_t *fb, int32_t cx, int32_t cy, int32_t r, int32_t a0, int32_t a1,
             int32_t w, int ink);
/* closed outline and even-odd scanline fill; n up to KAS_POLY_MAX */
#define KAS_POLY_MAX 64
void kas_poly(uint8_t *fb, const kas_pt *p, int n, int ink);
void kas_poly_fill(uint8_t *fb, const kas_pt *p, int n, int pat);
/* convex hull of up to KAS_POLY_MAX points; writes the hull into out, returns
 * its vertex count */
int  kas_hull(const kas_pt *in, int n, kas_pt *out);

/* ---- Whole-frame operations -------------------------------------------------- */
void kas_invert(uint8_t *fb);
/* Dim to night: paper turns to ink on an ordered dither, level 0..64. Ink stays
 * ink, so line work still reads through the dark as solid strokes. */
void kas_dim(uint8_t *fb, int level);
/* Night with a lamp: inside r_in nothing changes; from r_in to r_out the dim
 * rises to `level`; beyond r_out the frame is dimmed to `level`. */
void kas_dim_pool(uint8_t *fb, int32_t cx, int32_t cy, int32_t r_in, int32_t r_out, int level);
/* Thin all ink to a ghost: keeps one ink pixel in `keep` along a diagonal grain. */
void kas_ghost(uint8_t *fb, int keep);
/* Mask everything outside a rounded rectangle to ink, with a dithered fringe of
 * `fringe` pixels: the frame of a glass. */
void kas_lens_mask(uint8_t *fb, int32_t x0, int32_t y0, int32_t x1, int32_t y1,
                   int32_t radius, int32_t fringe);

#endif /* KAS_DRAW_H */
