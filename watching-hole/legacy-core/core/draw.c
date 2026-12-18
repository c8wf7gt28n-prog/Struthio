/*
 * draw.c — one-bit raster: pixels, lines, shapes, fill patterns, night.
 * See draw.h. Freestanding C11, integer only, no state.
 */
#include "draw.h"

#define W KAS_W
#define H KAS_H

/* ---- Small helpers ------------------------------------------------------- */

static int32_t imin(int32_t a, int32_t b) { return a < b ? a : b; }
static int32_t imax(int32_t a, int32_t b) { return a > b ? a : b; }
static int32_t iabs(int32_t a) { return a < 0 ? -a : a; }

/* floor division for a positive divisor */
static int64_t fdiv64(int64_t a, int64_t b)
{
    int64_t q = a / b;
    if ((a % b != 0) && ((a < 0) != (b < 0))) q--;
    return q;
}

uint32_t kas_isqrt(uint32_t v)
{
    uint32_t r = 0, bit = 1u << 30;
    while (bit > v) bit >>= 2;
    while (bit) {
        if (v >= r + bit) { v -= r + bit; r = (r >> 1) + bit; }
        else r >>= 1;
        bit >>= 2;
    }
    return r;
}

static const int16_t sin_q[65] = {
    0, 25, 50, 75, 100, 125, 150, 175, 200, 224, 249, 273, 297, 321, 345, 369,
    392, 415, 438, 460, 483, 505, 526, 548, 569, 590, 610, 630, 650, 669, 688, 706,
    724, 742, 759, 775, 792, 807, 822, 837, 851, 865, 878, 891, 903, 915, 926, 936,
    946, 955, 964, 972, 980, 987, 993, 999, 1004, 1009, 1013, 1016, 1019, 1021, 1023, 1024,
    1024
};

int32_t kas_isin(int32_t a)
{
    a &= 255;
    if (a < 64)  return sin_q[a];
    if (a < 128) return sin_q[128 - a];
    if (a < 192) return -sin_q[a - 128];
    return -sin_q[256 - a];
}

int32_t kas_icos(int32_t a) { return kas_isin(a + 64); }

uint32_t kas_hash2(int32_t x, int32_t y)
{
    uint32_t h = (uint32_t)x * 0x8DA6B343u ^ (uint32_t)y * 0xD8163841u;
    h ^= h >> 15; h *= 0x2C1B3C6Du;
    h ^= h >> 12; h *= 0x297A2D39u;
    h ^= h >> 15;
    return h;
}

/* ---- Patterns ------------------------------------------------------------ */

static const uint8_t bayer8[64] = {
     0, 32,  8, 40,  2, 34, 10, 42,
    48, 16, 56, 24, 50, 18, 58, 26,
    12, 44,  4, 36, 14, 46,  6, 38,
    60, 28, 52, 20, 62, 30, 54, 22,
     3, 35, 11, 43,  1, 33,  9, 41,
    51, 19, 59, 27, 49, 17, 57, 25,
    15, 47,  7, 39, 13, 45,  5, 37,
    63, 31, 55, 23, 61, 29, 53, 21
};

static int bayer(int32_t x, int32_t y) { return bayer8[((y & 7) << 3) | (x & 7)]; }

static int frost_ink(int32_t x, int32_t y, int level)
{
    /* one crystal in some 9 x 9 cells; level 0..24 sets how many */
    int32_t cx = x / 9, cy = y / 9, ox, oy, dx, dy;
    uint32_t h;
    if (level <= 0) return 0;
    h = kas_hash2(cx * 7 + 3, cy * 13 + 1);
    if ((int)(h % 24u) >= level) return 0;
    ox = cx * 9 + 2 + (int32_t)((h >> 8) % 5u);
    oy = cy * 9 + 2 + (int32_t)((h >> 12) % 5u);
    dx = x - ox; dy = y - oy;
    switch ((h >> 16) & 3u) {
    case 0:  /* plus */
        return (dx == 0 && iabs(dy) <= 2) || (dy == 0 && iabs(dx) <= 2);
    case 1:  /* small x */
        return iabs(dx) <= 1 && iabs(dx) == iabs(dy);
    case 2:  /* star */
        return (dx == 0 && iabs(dy) <= 1) || (dy == 0 && iabs(dx) <= 1) ||
               (iabs(dx) == 2 && iabs(dy) == 2);
    default: /* fleck */
        return (dy == 0 && (dx == 0 || dx == 1));
    }
}

int kas_pat_ink(int pat, int x, int y)
{
    int lv = KAS_PAT_LEVEL(pat);
    uint32_t h;
    switch (KAS_PAT_ID(pat)) {
    case KAS_PAT_PAPER: return 0;
    case KAS_PAT_INK:   return 1;
    case KAS_PAT_GREY:  return bayer(x, y) < lv;
    case KAS_PAT_CONCRETE:
        h = kas_hash2(x, y);
        if ((h & 4095u) < (uint32_t)(3 + 2 * lv)) return 1;
        h = kas_hash2(x >> 1, y + 7919);
        return (h & 8191u) < 3u;
    case KAS_PAT_FROST: return frost_ink(x, y, lv);
    case KAS_PAT_WATER: {
        int32_t row = y / 5;
        if (y % 5 != 0) return 0;
        return ((x + row * 5 + (int32_t)(kas_hash2(row, 17) & 7u)) % 13) < 6;
    }
    case KAS_PAT_SHADOW: {
        int s = lv == 1 ? 6 : lv == 3 ? 3 : lv >= 4 ? 2 : 4;
        return ((x + y) % s) == 0;
    }
    case KAS_PAT_DARK:
        return !(((x - y) & 7) == 0 && (y & 1) == 0);
    case KAS_PAT_TILE: {
        int s = lv ? lv : 8;
        return (x % s) == 0 || (y % s) == 0;
    }
    case KAS_PAT_MESH: {
        int s = lv ? lv : 8;
        return ((x + y) % s) == 0 || (((x - y) % s + s) % s) == 0;
    }
    case KAS_PAT_VSTRIPE: { int s = lv ? lv : 4; return (x % s) == 0; }
    case KAS_PAT_HSTRIPE: { int s = lv ? lv : 4; return (y % s) == 0; }
    default: return 0;
    }
}

/* ---- Pixels -------------------------------------------------------------- */

void kas_clear(uint8_t *fb, int ink)
{
    uint8_t v = ink ? 0xFF : 0x00;
    int i;
    for (i = 0; i < KAS_FB_BYTES; i++) fb[i] = v;
}

void kas_px(uint8_t *fb, int32_t x, int32_t y, int ink)
{
    uint8_t *b, m;
    if ((uint32_t)x >= (uint32_t)W || (uint32_t)y >= (uint32_t)H) return;
    b = fb + y * KAS_STRIDE + (x >> 3);
    m = (uint8_t)(0x80u >> (x & 7));
    if (ink) *b |= m; else *b &= (uint8_t)~m;
}

int kas_px_get(const uint8_t *fb, int32_t x, int32_t y)
{
    if ((uint32_t)x >= (uint32_t)W || (uint32_t)y >= (uint32_t)H) return 0;
    return (fb[y * KAS_STRIDE + (x >> 3)] >> (7 - (x & 7))) & 1;
}

void kas_px_pat(uint8_t *fb, int32_t x, int32_t y, int pat)
{
    if (kas_pat_ink(pat, x, y)) kas_px(fb, x, y, 1);
    else if (!(pat & KAS_PAT_OVER)) kas_px(fb, x, y, 0);
}

void kas_hspan(uint8_t *fb, int32_t x0, int32_t x1, int32_t y, int pat)
{
    int32_t x, t;
    int id = KAS_PAT_ID(pat);
    if ((uint32_t)y >= (uint32_t)H) return;
    if (x0 > x1) { t = x0; x0 = x1; x1 = t; }
    if (x1 < 0 || x0 >= W) return;
    x0 = imax(x0, 0); x1 = imin(x1, W - 1);
    if (id == KAS_PAT_INK || (id == KAS_PAT_PAPER && !(pat & KAS_PAT_OVER))) {
        uint8_t *row = fb + y * KAS_STRIDE;
        int ink = id == KAS_PAT_INK;
        x = x0;
        while (x <= x1 && (x & 7)) { kas_px(fb, x, y, ink); x++; }
        while (x + 7 <= x1) { row[x >> 3] = ink ? 0xFF : 0x00; x += 8; }
        while (x <= x1) { kas_px(fb, x, y, ink); x++; }
        return;
    }
    if (id == KAS_PAT_PAPER) return;   /* paper overlay draws nothing */
    for (x = x0; x <= x1; x++) kas_px_pat(fb, x, y, pat);
}

/* ---- Lines --------------------------------------------------------------- */

static int32_t clamp_big(int32_t v)
{
    const int32_t lim = 1 << 28;
    return v > lim ? lim : v < -lim ? -lim : v;
}

static int outcode(int64_t x, int64_t y, int64_t lo_x, int64_t lo_y, int64_t hi_x, int64_t hi_y)
{
    int c = 0;
    if (x < lo_x) c |= 1; else if (x > hi_x) c |= 2;
    if (y < lo_y) c |= 4; else if (y > hi_y) c |= 8;
    return c;
}

/* Cohen–Sutherland against the screen grown by m pixels. 0 = nothing left. */
static int clip_seg(int32_t *ax, int32_t *ay, int32_t *bx, int32_t *by, int32_t m)
{
    int64_t x0 = clamp_big(*ax), y0 = clamp_big(*ay), x1 = clamp_big(*bx), y1 = clamp_big(*by);
    int64_t lx = -m, ly = -m, hx = W - 1 + m, hy = H - 1 + m;
    int c0 = outcode(x0, y0, lx, ly, hx, hy), c1 = outcode(x1, y1, lx, ly, hx, hy);
    int guard = 0;
    while (guard++ < 8) {
        int c;
        int64_t x = 0, y = 0;
        if (!(c0 | c1)) {
            *ax = (int32_t)x0; *ay = (int32_t)y0; *bx = (int32_t)x1; *by = (int32_t)y1;
            return 1;
        }
        if (c0 & c1) return 0;
        c = c0 ? c0 : c1;
        if (c & 4)      { x = x0 + (x1 - x0) * (ly - y0) / (y1 - y0); y = ly; }
        else if (c & 8) { x = x0 + (x1 - x0) * (hy - y0) / (y1 - y0); y = hy; }
        else if (c & 1) { y = y0 + (y1 - y0) * (lx - x0) / (x1 - x0); x = lx; }
        else            { y = y0 + (y1 - y0) * (hx - x0) / (x1 - x0); x = hx; }
        if (c == c0) { x0 = x; y0 = y; c0 = outcode(x0, y0, lx, ly, hx, hy); }
        else         { x1 = x; y1 = y; c1 = outcode(x1, y1, lx, ly, hx, hy); }
    }
    return 0;
}

static void bres(uint8_t *fb, int32_t x0, int32_t y0, int32_t x1, int32_t y1,
                 int on, int off, int ink)
{
    int32_t dx = iabs(x1 - x0), dy = -iabs(y1 - y0);
    int32_t sx = x0 < x1 ? 1 : -1, sy = y0 < y1 ? 1 : -1;
    int32_t err = dx + dy, e2;
    int period = on + off, k = 0;
    for (;;) {
        if (!off || (k % period) < on) kas_px(fb, x0, y0, ink);
        k++;
        if (x0 == x1 && y0 == y1) break;
        e2 = 2 * err;
        if (e2 >= dy) { err += dy; x0 += sx; }
        if (e2 <= dx) { err += dx; y0 += sy; }
    }
}

void kas_line(uint8_t *fb, int32_t x0, int32_t y0, int32_t x1, int32_t y1, int ink)
{
    if (!clip_seg(&x0, &y0, &x1, &y1, 0)) return;
    bres(fb, x0, y0, x1, y1, 1, 0, ink);
}

void kas_line_dash(uint8_t *fb, int32_t x0, int32_t y0, int32_t x1, int32_t y1,
                   int on, int off, int ink)
{
    if (on < 1) on = 1;
    if (off < 0) off = 0;
    if (!clip_seg(&x0, &y0, &x1, &y1, 0)) return;
    bres(fb, x0, y0, x1, y1, on, off, ink);
}

void kas_line_taper(uint8_t *fb, int32_t x0, int32_t y0, int32_t x1, int32_t y1,
                    int32_t w0, int32_t w1, int pat)
{
    int32_t m = imax(w0, w1) + 2, dx, dy, len, h0, h1;
    kas_pt q[4];
    if (w0 < 1) w0 = 1;
    if (w1 < 1) w1 = 1;
    if (!clip_seg(&x0, &y0, &x1, &y1, m)) return;
    dx = x1 - x0; dy = y1 - y0;
    len = (int32_t)kas_isqrt((uint32_t)(dx * dx + dy * dy));
    /* end caps: discs of the stroke's radius */
    kas_disc(fb, x0, y0, w0 / 2, pat);
    kas_disc(fb, x1, y1, w1 / 2, pat);
    if (len == 0) return;
    h0 = w0 * 16 / 2; h1 = w1 * 16 / 2;   /* half widths in 1/16 px */
    {
        int32_t nx0 = (int32_t)fdiv64(-dy * h0 / len + 8, 16);
        int32_t ny0 = (int32_t)fdiv64(dx * h0 / len + 8, 16);
        int32_t nx1 = (int32_t)fdiv64(-dy * h1 / len + 8, 16);
        int32_t ny1 = (int32_t)fdiv64(dx * h1 / len + 8, 16);
        q[0].x = x0 + nx0; q[0].y = y0 + ny0;
        q[1].x = x1 + nx1; q[1].y = y1 + ny1;
        q[2].x = x1 - nx1; q[2].y = y1 - ny1;
        q[3].x = x0 - nx0; q[3].y = y0 - ny0;
    }
    kas_poly_fill(fb, q, 4, pat);
}

void kas_line_thick(uint8_t *fb, int32_t x0, int32_t y0, int32_t x1, int32_t y1,
                    int32_t w, int ink)
{
    if (w <= 1) { kas_line(fb, x0, y0, x1, y1, ink); return; }
    kas_line_taper(fb, x0, y0, x1, y1, w, w, ink ? KAS_PAT_INK : KAS_PAT_PAPER);
    kas_line(fb, x0, y0, x1, y1, ink);
}

/* ---- Shapes -------------------------------------------------------------- */

void kas_rect(uint8_t *fb, int32_t x0, int32_t y0, int32_t x1, int32_t y1, int ink)
{
    kas_line(fb, x0, y0, x1, y0, ink);
    kas_line(fb, x1, y0, x1, y1, ink);
    kas_line(fb, x1, y1, x0, y1, ink);
    kas_line(fb, x0, y1, x0, y0, ink);
}

void kas_rect_fill(uint8_t *fb, int32_t x0, int32_t y0, int32_t x1, int32_t y1, int pat)
{
    int32_t y, t;
    if (y0 > y1) { t = y0; y0 = y1; y1 = t; }
    y0 = imax(y0, 0); y1 = imin(y1, H - 1);
    for (y = y0; y <= y1; y++) kas_hspan(fb, x0, x1, y, pat);
}

void kas_circle(uint8_t *fb, int32_t cx, int32_t cy, int32_t r, int ink)
{
    int32_t x = r, y = 0, err = 1 - r;
    if (r <= 0) { kas_px(fb, cx, cy, ink); return; }
    while (x >= y) {
        kas_px(fb, cx + x, cy + y, ink); kas_px(fb, cx + y, cy + x, ink);
        kas_px(fb, cx - y, cy + x, ink); kas_px(fb, cx - x, cy + y, ink);
        kas_px(fb, cx - x, cy - y, ink); kas_px(fb, cx - y, cy - x, ink);
        kas_px(fb, cx + y, cy - x, ink); kas_px(fb, cx + x, cy - y, ink);
        y++;
        if (err < 0) err += 2 * y + 1;
        else { x--; err += 2 * (y - x) + 1; }
    }
}

void kas_disc(uint8_t *fb, int32_t cx, int32_t cy, int32_t r, int pat)
{
    int32_t dy;
    if (r < 0) return;
    if (cy + r < 0 || cy - r >= H || cx + r < 0 || cx - r >= W) return;
    for (dy = -r; dy <= r; dy++) {
        int32_t hw;
        if ((uint32_t)(cy + dy) >= (uint32_t)H) continue;
        hw = (int32_t)kas_isqrt((uint32_t)(r * r - dy * dy + r));
        kas_hspan(fb, cx - hw, cx + hw, cy + dy, pat);
    }
}

void kas_ellipse_fill(uint8_t *fb, int32_t cx, int32_t cy, int32_t rx, int32_t ry, int pat)
{
    int32_t dy;
    if (rx < 0 || ry < 0) return;
    if (ry == 0) { kas_hspan(fb, cx - rx, cx + rx, cy, pat); return; }
    for (dy = -ry; dy <= ry; dy++) {
        int32_t hw;
        if ((uint32_t)(cy + dy) >= (uint32_t)H) continue;
        hw = (int32_t)((int64_t)rx * (int64_t)kas_isqrt((uint32_t)(ry * ry - dy * dy + ry)) / ry);
        kas_hspan(fb, cx - hw, cx + hw, cy + dy, pat);
    }
}

void kas_ellipse(uint8_t *fb, int32_t cx, int32_t cy, int32_t rx, int32_t ry, int ink)
{
    kas_pt p[64];
    int i;
    for (i = 0; i < 64; i++) {
        p[i].x = cx + (rx * kas_icos(i * 4) + 512) / 1024;
        p[i].y = cy - (ry * kas_isin(i * 4) + 512) / 1024;
    }
    kas_poly(fb, p, 64, ink);
}

void kas_arc(uint8_t *fb, int32_t cx, int32_t cy, int32_t r, int32_t a0, int32_t a1,
             int32_t w, int ink)
{
    int32_t a, step, px, py, nx, ny;
    if (a1 < a0) a1 += 256;
    step = r > 160 ? 1 : r > 60 ? 2 : r > 20 ? 4 : 8;
    px = cx + (r * kas_icos(a0) + 512) / 1024;
    py = cy - (r * kas_isin(a0) + 512) / 1024;
    for (a = a0 + step; ; a += step) {
        if (a > a1) a = a1;
        nx = cx + (r * kas_icos(a) + 512) / 1024;
        ny = cy - (r * kas_isin(a) + 512) / 1024;
        kas_line_thick(fb, px, py, nx, ny, w, ink);
        px = nx; py = ny;
        if (a >= a1) break;
    }
}

void kas_poly(uint8_t *fb, const kas_pt *p, int n, int ink)
{
    int i;
    for (i = 0; i < n; i++) {
        const kas_pt *a = &p[i], *b = &p[(i + 1) % n];
        kas_line(fb, a->x, a->y, b->x, b->y, ink);
    }
}

void kas_poly_fill(uint8_t *fb, const kas_pt *p, int n, int pat)
{
    int32_t ymin, ymax, y;
    int i;
    int64_t xs[KAS_POLY_MAX];
    if (n < 3 || n > KAS_POLY_MAX) return;
    ymin = ymax = p[0].y;
    for (i = 1; i < n; i++) { ymin = imin(ymin, p[i].y); ymax = imax(ymax, p[i].y); }
    ymin = imax(ymin, 0); ymax = imin(ymax, H - 1);
    for (y = ymin; y <= ymax; y++) {
        int k = 0, j;
        for (i = 0; i < n; i++) {
            const kas_pt *a = &p[i], *b = &p[(i + 1) % n];
            if ((a->y <= y && y < b->y) || (b->y <= y && y < a->y)) {
                /* crossing x in 1/16 px */
                int64_t x = (int64_t)a->x * 16 +
                    (int64_t)(b->x - a->x) * 16 * (y - a->y) / (b->y - a->y);
                /* insertion sort */
                j = k++;
                while (j > 0 && xs[j - 1] > x) { xs[j] = xs[j - 1]; j--; }
                xs[j] = x;
            }
        }
        for (i = 0; i + 1 < k; i += 2) {
            int64_t xa = fdiv64(xs[i] + 8, 16), xb = fdiv64(xs[i + 1] + 7, 16);
            if (xb < xa) continue;
            if (xa < -1) xa = -1;
            if (xb > W) xb = W;
            kas_hspan(fb, (int32_t)xa, (int32_t)xb, y, pat);
        }
    }
}

static int64_t cross(const kas_pt *o, const kas_pt *a, const kas_pt *b)
{
    return (int64_t)(a->x - o->x) * (b->y - o->y) - (int64_t)(a->y - o->y) * (b->x - o->x);
}

int kas_hull(const kas_pt *in, int n, kas_pt *out)
{
    kas_pt s[KAS_POLY_MAX];
    kas_pt h[2 * KAS_POLY_MAX];
    int i, j, k = 0, t;
    if (n > KAS_POLY_MAX) n = KAS_POLY_MAX;
    if (n < 3) { for (i = 0; i < n; i++) out[i] = in[i]; return n; }
    for (i = 0; i < n; i++) {           /* insertion sort by x, then y */
        kas_pt v = in[i];
        j = i;
        while (j > 0 && (s[j - 1].x > v.x || (s[j - 1].x == v.x && s[j - 1].y > v.y))) {
            s[j] = s[j - 1]; j--;
        }
        s[j] = v;
    }
    for (i = 0; i < n; i++) {
        while (k >= 2 && cross(&h[k - 2], &h[k - 1], &s[i]) <= 0) k--;
        h[k++] = s[i];
    }
    for (i = n - 2, t = k + 1; i >= 0; i--) {
        while (k >= t && cross(&h[k - 2], &h[k - 1], &s[i]) <= 0) k--;
        h[k++] = s[i];
    }
    k--;
    if (k > KAS_POLY_MAX) k = KAS_POLY_MAX;
    for (i = 0; i < k; i++) out[i] = h[i];
    return k;
}

/* ---- Whole frame --------------------------------------------------------- */

void kas_invert(uint8_t *fb)
{
    int i;
    for (i = 0; i < KAS_FB_BYTES; i++) fb[i] = (uint8_t)~fb[i];
}

static uint8_t dim_mask(int row, int level)
{
    uint8_t m = 0;
    int x;
    for (x = 0; x < 8; x++)
        if (bayer8[((row & 7) << 3) | x] < level) m |= (uint8_t)(0x80u >> x);
    return m;
}

void kas_dim(uint8_t *fb, int level)
{
    int y, i;
    for (y = 0; y < H; y++) {
        uint8_t m = dim_mask(y, level);
        uint8_t *row = fb + y * KAS_STRIDE;
        for (i = 0; i < KAS_STRIDE; i++) row[i] |= m;
    }
}

void kas_dim_pool(uint8_t *fb, int32_t cx, int32_t cy, int32_t r_in, int32_t r_out, int level)
{
    int32_t y, x, band;
    if (r_out <= r_in) r_out = r_in + 1;
    band = r_out - r_in;
    for (y = 0; y < H; y++) {
        int32_t dy = y - cy;
        uint8_t full = dim_mask(y, level);
        uint8_t *row = fb + y * KAS_STRIDE;
        if (iabs(dy) >= r_out) {
            for (x = 0; x < KAS_STRIDE; x++) row[x] |= full;
            continue;
        }
        for (x = 0; x < W; x++) {
            int32_t dx = x - cx, d, lv;
            uint32_t d2 = (uint32_t)(dx * dx + dy * dy);
            if (d2 >= (uint32_t)(r_out * r_out)) lv = level;
            else if (d2 <= (uint32_t)(r_in * r_in)) continue;
            else {
                d = (int32_t)kas_isqrt(d2);
                lv = level * (d - r_in) / band;
            }
            if (bayer(x, y) < lv) row[x >> 3] |= (uint8_t)(0x80u >> (x & 7));
        }
    }
}

void kas_ghost(uint8_t *fb, int keep)
{
    int32_t x, y;
    if (keep <= 1) return;
    for (y = 0; y < H; y++)
        for (x = 0; x < W; x++)
            if (((x + y) % keep) != 0) kas_px(fb, x, y, 0);
}

void kas_lens_mask(uint8_t *fb, int32_t x0, int32_t y0, int32_t x1, int32_t y1,
                   int32_t radius, int32_t fringe)
{
    int32_t x, y;
    if (fringe < 1) fringe = 1;
    for (y = 0; y < H; y++) {
        for (x = 0; x < W; x++) {
            int32_t dx = imax(imax(x0 + radius - x, x - (x1 - radius)), 0);
            int32_t dy = imax(imax(y0 + radius - y, y - (y1 - radius)), 0);
            int32_t d;
            if (dx > 0 && dy > 0)
                d = radius - (int32_t)kas_isqrt((uint32_t)(dx * dx + dy * dy));
            else
                d = imin(imin(x - x0, x1 - x), imin(y - y0, y1 - y));
            if (d < 0) { kas_px(fb, x, y, 1); continue; }
            if (d < fringe) {
                int lv = 64 * (fringe - d) / fringe;
                if (bayer(x, y) < lv) kas_px(fb, x, y, 1);
            }
        }
    }
}
