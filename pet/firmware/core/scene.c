#include "scene.h"
#include <stdio.h>

static void eye(fb_t *f, int x, int y, mood_t m, int left) {
    switch (m) {
    case M_HAPPY: case M_EXCITED: /* ^ ^ */
        fb_line(f, x - 4, y + 2, x, y - 2, 1); fb_line(f, x, y - 2, x + 4, y + 2, 1);
        fb_line(f, x - 4, y + 3, x, y - 1, 1); fb_line(f, x, y - 1, x + 4, y + 3, 1); break;
    case M_SLEEPY: case M_ASLEEP: /* closed, curved down */
        fb_line(f, x - 4, y, x, y + 2, 1); fb_line(f, x, y + 2, x + 4, y, 1); break;
    case M_SAD: case M_LONELY: /* open, brows slanting */
        fb_ellipse(f, x, y + 1, 3, 4, 1, 1); fb_set(f, x + 1, y - 1, 0);
        if (left) fb_line(f, x - 4, y - 6, x + 3, y - 8, 1); else fb_line(f, x - 3, y - 8, x + 4, y - 6, 1);
        break;
    case M_BORED: /* half-lidded */
        fb_hline(f, x - 4, x + 4, y - 1, 1); fb_ellipse(f, x, y + 2, 3, 2, 1, 1); break;
    default: /* calm, shy: open eyes with a highlight */
        fb_ellipse(f, x, y, 3, 5, 1, 1); fb_set(f, x + 1, y - 2, 0); fb_set(f, x + 1, y - 3, 0); break;
    }
}

void scene_face(fb_t *f, int cx, int cy, mood_t m) {
    /* cat ears */
    fb_line(f, cx - 30, cy - 18, cx - 26, cy - 46, 1); fb_line(f, cx - 26, cy - 46, cx - 10, cy - 30, 1);
    fb_line(f, cx + 30, cy - 18, cx + 26, cy - 46, 1); fb_line(f, cx + 26, cy - 46, cx + 10, cy - 30, 1);
    fb_line(f, cx - 25, cy - 38, cx - 16, cy - 30, 1); fb_line(f, cx + 25, cy - 38, cx + 16, cy - 30, 1);
    /* head */
    fb_ellipse(f, cx, cy, 33, 30, 1, 0); fb_ellipse(f, cx, cy, 33, 30, 0, 1);
    /* fringe */
    for (int i = -26; i <= 24; i += 7) { /* start each strand on the head outline */
        int y0 = 30; while (y0 > 0 && i * i * 900 + y0 * y0 * 1089 > 1089 * 900) y0--;
        fb_line(f, cx + i, cy - y0 + 1, cx + i + 4, cy - 14, 1);
    }
    fb_line(f, cx - 33, cy - 2, cx - 36, cy + 24, 1); fb_line(f, cx + 33, cy - 2, cx + 36, cy + 24, 1); /* hair at the sides */
    /* eyes */
    eye(f, cx - 12, cy + 2, m, 1); eye(f, cx + 12, cy + 2, m, 0);
    /* mouth */
    switch (m) {
    case M_HAPPY: case M_EXCITED: fb_ellipse(f, cx, cy + 14, 4, 3, 1, 1); fb_hline(f, cx - 3, cx + 3, cy + 12, 0); break;
    case M_SAD: case M_LONELY: fb_line(f, cx - 3, cy + 16, cx, cy + 14, 1); fb_line(f, cx, cy + 14, cx + 3, cy + 16, 1); break;
    case M_SLEEPY: case M_ASLEEP: fb_circle(f, cx, cy + 15, 2, 0, 1); break;
    case M_BORED: fb_hline(f, cx - 3, cx + 3, cy + 15, 1); break;
    default: fb_line(f, cx - 3, cy + 14, cx, cy + 16, 1); fb_line(f, cx, cy + 16, cx + 3, cy + 14, 1); break;
    }
    /* blush */
    if (m == M_SHY || m == M_HAPPY || m == M_EXCITED)
        for (int k = 0; k < 3; k++) { fb_line(f, cx - 24 + k * 3, cy + 11, cx - 22 + k * 3, cy + 8, 1); fb_line(f, cx + 16 + k * 3, cy + 11, cx + 18 + k * 3, cy + 8, 1); }
    if (m == M_ASLEEP) { /* z z */
        fb_text(f, cx + 28, cy - 40, "z", FONT_SMALL, 1); fb_text(f, cx + 34, cy - 48, "Z", FONT_BODY, 1);
    }
    if (m == M_EXCITED) { fb_line(f, cx - 44, cy - 10, cx - 38, cy - 6, 1); fb_line(f, cx + 44, cy - 10, cx + 38, cy - 6, 1); }
}

static void status_bar(fb_t *f, const scene_t *s) {
    /* energy: 4 bars at the left */
    fb_rect(f, 2, 2, 22, 7, 0, 1); fb_rect(f, 24, 4, 2, 3, 1, 1);
    for (int i = 0; i < s->bars && i < 4; i++) fb_rect(f, 4 + i * 5, 4, 4, 3, 1, 1);
    /* sun */
    int sx = 118, sy = 5;
    fb_circle(f, sx, sy, 2, s->sun >= 1, 1);
    if (s->sun >= 2) { fb_set(f, sx - 4, sy, 1); fb_set(f, sx + 4, sy, 1); fb_set(f, sx, sy - 4, 1); fb_set(f, sx, sy + 4, 1); }
    char buf[16];
    snprintf(buf, sizeof buf, "%dC", (s->temp_c10 + 5) / 10); fb_text(f, 126, 1, buf, FONT_SMALL, 1);
    snprintf(buf, sizeof buf, "%02u:%02u", s->hour, s->minute); fb_text(f, FB_W - 2 - fb_text_width(buf, FONT_SMALL), 1, buf, FONT_SMALL, 1);
}

void scene_draw(fb_t *f, const scene_t *s) {
    fb_clear(f, 0);
    status_bar(f, s);
    int night = s->mood == M_ASLEEP;
    if (night) fb_shade(f, 0, 11, FB_W, 3, 4);
    scene_face(f, 50, 70, s->mood);
    if (s->line && s->line[0]) {
        int bx = 104, bw = FB_W - bx - 4;
        int lines = fb_text_box(0, 0, 0, bw - 10, 6, s->line, FONT_BODY);
        if (lines > 6) lines = 6;
        int bh = lines * fb_line_h(FONT_BODY) + 10, by = 16 + (72 - bh) / 2;
        if (by < 14) by = 14;
        fb_bubble(f, bx, by, bw, bh, 86, 62);
        fb_text_box(f, bx + 6, by + 5, bw - 10, 6, s->line, FONT_BODY);
    }
    if (s->hint) {
        fb_hline(f, 0, FB_W - 1, FB_H - 11, 1);
        fb_text(f, (FB_W - fb_text_width(s->hint, FONT_SMALL)) / 2, FB_H - 9, s->hint, FONT_SMALL, 1);
    }
}
