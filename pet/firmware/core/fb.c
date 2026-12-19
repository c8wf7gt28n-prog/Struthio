#include "fb.h"
#include "font5x8.h"
#include "font6x10.h"
#include <string.h>

void fb_clear(fb_t *f, int ink) { memset(f->px, ink ? 0xff : 0x00, sizeof f->px); }

void fb_set(fb_t *f, int x, int y, int ink) {
    if (x < 0 || y < 0 || x >= FB_W || y >= FB_H) return;
    uint8_t m = (uint8_t)(0x80 >> (x & 7));
    if (ink) f->px[y][x >> 3] |= m; else f->px[y][x >> 3] &= (uint8_t)~m;
}

int fb_get(const fb_t *f, int x, int y) {
    if (x < 0 || y < 0 || x >= FB_W || y >= FB_H) return 0;
    return (f->px[y][x >> 3] >> (7 - (x & 7))) & 1;
}

void fb_hline(fb_t *f, int x0, int x1, int y, int ink) {
    if (x0 > x1) { int t = x0; x0 = x1; x1 = t; }
    for (int x = x0; x <= x1; x++) fb_set(f, x, y, ink);
}

void fb_vline(fb_t *f, int x, int y0, int y1, int ink) {
    if (y0 > y1) { int t = y0; y0 = y1; y1 = t; }
    for (int y = y0; y <= y1; y++) fb_set(f, x, y, ink);
}

void fb_line(fb_t *f, int x0, int y0, int x1, int y1, int ink) {
    int dx = x1 > x0 ? x1 - x0 : x0 - x1, sx = x0 < x1 ? 1 : -1;
    int dy = y1 > y0 ? y0 - y1 : y1 - y0, sy = y0 < y1 ? 1 : -1;
    int err = dx + dy;
    for (;;) {
        fb_set(f, x0, y0, ink);
        if (x0 == x1 && y0 == y1) break;
        int e2 = 2 * err;
        if (e2 >= dy) { err += dy; x0 += sx; }
        if (e2 <= dx) { err += dx; y0 += sy; }
    }
}

void fb_rect(fb_t *f, int x, int y, int w, int h, int fill, int ink) {
    if (w <= 0 || h <= 0) return;
    if (fill) { for (int j = y; j < y + h; j++) fb_hline(f, x, x + w - 1, j, ink); return; }
    fb_hline(f, x, x + w - 1, y, ink); fb_hline(f, x, x + w - 1, y + h - 1, ink);
    fb_vline(f, x, y, y + h - 1, ink); fb_vline(f, x + w - 1, y, y + h - 1, ink);
}

void fb_ellipse(fb_t *f, int cx, int cy, int rx, int ry, int fill, int ink) {
    if (rx < 0 || ry < 0) return;
    long rx2 = (long)rx * rx, ry2 = (long)ry * ry;
    for (int y = -ry; y <= ry; y++) {
        /* widest x with x^2/rx^2 + y^2/ry^2 <= 1 */
        int x = rx;
        while (x > 0 && (long)x * x * ry2 + (long)y * y * rx2 > rx2 * ry2) x--;
        if (fill) fb_hline(f, cx - x, cx + x, cy + y, ink);
        else { fb_set(f, cx - x, cy + y, ink); fb_set(f, cx + x, cy + y, ink); }
    }
    if (!fill) { /* fill gaps on steep parts by also scanning columns */
        for (int x = -rx; x <= rx; x++) {
            int y = ry;
            while (y > 0 && (long)x * x * ry2 + (long)y * y * rx2 > rx2 * ry2) y--;
            fb_set(f, cx + x, cy - y, ink); fb_set(f, cx + x, cy + y, ink);
        }
    }
}

void fb_circle(fb_t *f, int cx, int cy, int r, int fill, int ink) { fb_ellipse(f, cx, cy, r, r, fill, ink); }

void fb_round_rect(fb_t *f, int x, int y, int w, int h, int r, int ink) {
    fb_rect(f, x + 1, y + 1, w - 2, h - 2, 1, !ink);
    fb_hline(f, x + r, x + w - 1 - r, y, ink); fb_hline(f, x + r, x + w - 1 - r, y + h - 1, ink);
    fb_vline(f, x, y + r, y + h - 1 - r, ink); fb_vline(f, x + w - 1, y + r, y + h - 1 - r, ink);
    /* quarter circles */
    for (int i = 0; i <= r; i++) {
        int j = r;
        while (j > 0 && i * i + j * j > r * r + r) j--;
        int ax = r - i, ay = r - j;
        fb_set(f, x + ax, y + ay, ink); fb_set(f, x + w - 1 - ax, y + ay, ink);
        fb_set(f, x + ax, y + h - 1 - ay, ink); fb_set(f, x + w - 1 - ax, y + h - 1 - ay, ink);
        fb_set(f, x + ay, y + ax, ink); fb_set(f, x + w - 1 - ay, y + ax, ink);
        fb_set(f, x + ay, y + h - 1 - ax, ink); fb_set(f, x + w - 1 - ay, y + h - 1 - ax, ink);
    }
}

static const uint8_t BAYER4[4][4] = {{0, 8, 2, 10}, {12, 4, 14, 6}, {3, 11, 1, 9}, {15, 7, 13, 5}};
void fb_shade(fb_t *f, int x, int y, int w, int h, int level) {
    for (int j = y; j < y + h; j++)
        for (int i = x; i < x + w; i++)
            fb_set(f, i, j, BAYER4[j & 3][i & 3] < level);
}

int fb_char_w(font_id_t font) { return font == FONT_SMALL ? FONT5X8_W : FONT6X10_W; }
int fb_line_h(font_id_t font) { return font == FONT_SMALL ? FONT5X8_H + 1 : FONT6X10_H + 1; }

static void draw_char(fb_t *f, int x, int y, char ch, font_id_t font, int ink) {
    if (ch < 32 || ch > 126) ch = '?';
    const uint8_t *g = font == FONT_SMALL ? font5x8[ch - 32] : font6x10[ch - 32];
    int h = font == FONT_SMALL ? FONT5X8_H : FONT6X10_H, w = fb_char_w(font);
    for (int r = 0; r < h; r++)
        for (int c = 0; c < w; c++)
            if (g[r] & (0x80 >> c)) fb_set(f, x + c, y + r, ink);
}

int fb_text(fb_t *f, int x, int y, const char *s, font_id_t font, int ink) {
    int x0 = x;
    for (; *s; s++) { draw_char(f, x, y, *s, font, ink); x += fb_char_w(font); }
    return x - x0;
}

int fb_text_width(const char *s, font_id_t font) { return (int)strlen(s) * fb_char_w(font); }

int fb_text_box(fb_t *f, int x, int y, int w, int max_lines, const char *s, font_id_t font) {
    int per = w / fb_char_w(font), lines = 0;
    if (per < 1) return 0;
    while (*s) {
        while (*s == ' ') s++;
        if (!*s) break;
        int n = (int)strlen(s), take = n;
        if (n > per) { /* break at the last space that fits, else hard-break */
            take = per;
            for (int i = per; i > 0; i--) if (s[i] == ' ') { take = i; break; }
        }
        if (f && lines < max_lines) {
            char buf[64]; int k = take < 63 ? take : 63;
            memcpy(buf, s, (size_t)k); buf[k] = 0;
            fb_text(f, x, y + lines * fb_line_h(font), buf, font, 1);
        }
        lines++; s += take;
    }
    return lines;
}

void fb_bubble(fb_t *f, int x, int y, int w, int h, int tx, int ty) {
    fb_round_rect(f, x, y, w, h, 5, 1);
    /* tail from the left edge, about a third of the way down, to (tx, ty) */
    int by0 = y + h / 3, by1 = by0 + 8;
    for (int j = by0 + 1; j < by1; j++) fb_set(f, x, j, 0); /* open the edge */
    fb_line(f, x, by0, tx, ty, 1); fb_line(f, x, by1, tx, ty, 1);
    for (int j = by0 + 1; j < by1; j++) fb_line(f, x + 1, j, tx + 1, ty, 0); /* white inside the tail */
    fb_line(f, x, by0, tx, ty, 1); fb_line(f, x, by1, tx, ty, 1);
}
