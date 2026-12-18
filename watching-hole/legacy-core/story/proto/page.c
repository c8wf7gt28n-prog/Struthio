/*
 * page.c - draw a filled passage onto the 800 x 480 glass with the core's font (core/font.c), using the
 * engine's layout. Used by host_main.c (writes a PBM) and m4_main.c (counts the instructions of drawing).
 *
 *   SHE SAYS        the subtitle: 2x, two lines of 42 in the lower third (font.h), centred
 *   SHE WRITES      her hand: 3x, HAND style, 36 px lines (the hand wobbles), 24 px margins: 41 x 12
 *   BUILDING TYPES  print: 2x, 24 px lines, 24 px margins: 62 cells x 18 lines
 *   STENCIL         3x, STENCIL style, near the top
 * The real firmware draws text strip by strip inside the compositor; this draws into a whole frame, which is
 * the same work without the clipping.
 */
#include "story.h"
#include "../../core/font.h"

int st_draw_page(uint8_t *fb, const char *out, const st_block *blk, int nb, int page, uint32_t seed)
{
    int drawn = 0, y_top = 24;
    for (int b = 0; b < nb; b++) {
        if (blk[b].page != page) continue;
        uint16_t st[32], ln[32];
        int nl, cols, rows, scale, pitch, style = KAS_TEXT_PLAIN, x0 = 24, y0;
        switch (blk[b].kind) {
        case M_SAYS:    cols = 42; rows = 2; scale = 2; pitch = 22; y0 = 480 - 24 - 2 * 22; break;
        case M_WRITES:  cols = 41; rows = 12; scale = 3; pitch = 36; y0 = y_top; style = KAS_TEXT_HAND; break;
        case M_TYPES:   cols = 62; rows = 18; scale = 2; pitch = 24; y0 = y_top; break;
        default:        cols = 41; rows = 2; scale = 3; pitch = 32; y0 = y_top; style = KAS_TEXT_STENCIL; break;
        }
        st_layout(out + blk[b].start, blk[b].len, cols, rows, st, ln, &nl);
        for (int i = 0; i < nl; i++) {
            int x = x0;
            if (blk[b].kind == M_SAYS) x = (800 - kas_text_width(out + blk[b].start + st[i], ln[i], scale)) / 2;
            kas_text(fb, x, y0 + i * pitch, out + blk[b].start + st[i], ln[i], scale, 1, style, seed + (uint32_t)i);
            drawn += ln[i];
        }
        if (blk[b].kind != M_SAYS) y_top = y0 + nl * pitch + pitch / 2;
    }
    return drawn;
}
