#ifndef WH_SECTION_H
#define WH_SECTION_H
#include <stdint.h>
/* One room lives in 320 × 320 × 150 world units. +X is east, +Y south,
 * +Z up. Luminance is 0 (ink) to 16 (paper). Axis 0, 1, 2 = X, Y, Z.
 * Quads are convex, with perimeter points supplied in either order. */
/* Bracket one render. A non-section frame falls through to the plate reducer. */
void section_panel(uint8_t *target);
int section_ready(void);
void draw_section(uint8_t *fb,int r,int camera);
void section_fixture(int r);
void sc_box(int x,int y,int z,int X,int Y,int Z,int shade);
void sc_line(int x,int y,int z,int X,int Y,int Z,int width,int shade);
void sc_quad(int x,int y,int z,int X,int Y,int Z,
             int a,int b,int c,int A,int B,int C,int shade);
void sc_disk(int x,int y,int z,int axis,int radius,int shade);
void sc_ring(int x,int y,int z,int axis,int radius,int width,int shade);
void sc_tube(int x,int y,int z,int axis,int length,int radius,int shade);
#endif
