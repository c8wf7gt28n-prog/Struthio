/* compositor.c - the strip compositor, as the firmware would run it (track "layers_system", 16 Dec 2026).
 *
 * Reads a room pack (.kroom, written by demo_room.py), composes the frame or a rectangle of it in 800 x 16
 * strips, and writes the result as a PBM so the build can check it bit for bit against the Python reference.
 * Under valgrind (callgrind) the compose call alone is counted: that instruction count is the evidence for
 * the time and energy figures in SYSTEM.md.
 *
 * RAM it uses (static, no heap in the compose path; the pack itself stands in for the NAND):
 *   strip      800 x 16 one-bit         1,600 B   (the strip being composed)
 *   screen     800 x 16 one-bit         1,600 B   (the light screen for this strip; only if the light is on)
 *   scratch    3 planes x 1,600 B       4,800 B   (one band of a layer: ink, mask, key)
 *   inbuf      one compressed band      2,048 B   (read from NAND; one NAND page; on the device only)
 *   room       layer table                876 B   (as linked for the M33)
 *   tables     light, inflate, popcount  2,008 B
 *   static total of the M33 build      10,898 B   (metrics.json); with a second strip, the NAND page buffer and
 *                                                 about 2 KB of stack for inflate: about 16,580 B (SYSTEM.md 2)
 *
 * build: cc -O2 -o compositor compositor.c -lz
 * run:   compositor ROOM.kroom OUT.pbm [x0 y0 x1 y1] [reps]
 */
#include <stdint.h>
#ifdef FREESTANDING
/* Cortex-M33 build for the instruction count (mcu_count.py): no libc; word-wise memcpy / memset as newlib's */
typedef unsigned int size_t;
void *memset(void *d, int c, size_t n) {
    uint8_t *p = d; uint32_t w = (uint8_t)c * 0x01010101u;
    while (n && ((uintptr_t)p & 3)) { *p++ = (uint8_t)c; n--; }
    while (n >= 4) { *(uint32_t *)p = w; p += 4; n -= 4; }
    while (n--) *p++ = (uint8_t)c;
    return d;
}
void *memcpy(void *d, const void *s_, size_t n) {
    uint8_t *p = d; const uint8_t *q = s_;
    if ((((uintptr_t)p | (uintptr_t)q) & 3) == 0) { while (n >= 4) { *(uint32_t *)p = *(const uint32_t *)q; p += 4; q += 4; n -= 4; } }
    while (n--) *p++ = *q++;
    return d;
}
static int memcmp(const void *a, const void *b, size_t n) { const uint8_t *x = a, *y = b; while (n--) { if (*x != *y) return *x - *y; x++; y++; } return 0; }
#else
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <zlib.h>
#endif
#ifdef USE_CALLGRIND
#include <valgrind/callgrind.h>
#else
#define CALLGRIND_START_INSTRUMENTATION
#define CALLGRIND_STOP_INSTRUMENTATION
#endif

#define W 800
#define H 480
#define STRIP 16
#define SB (W / 8)           /* bytes in a row: 100 */
#define MAXL 16

enum { OP_COPY = 0, OP_OR = 1, OP_CLEAR = 2, OP_MASK = 3, OP_CONTRAST = 4 };

typedef struct { const uint8_t *data; const uint8_t *offs; uint16_t nb; } plane_t;
typedef struct {
    uint8_t op, lit, k, np, haskey;
    uint16_t x, y, w, h;
    plane_t pl[3];
} layer_t;

static struct { int n, codec; int32_t lp[9]; layer_t L[MAXL]; } room;

static uint8_t strip[STRIP * SB];
static uint8_t screen[STRIP * SB];
static uint8_t scratch[3][STRIP * SB];
static uint8_t frame[H * SB];       /* the test harness's copy of what goes to the panel; not firmware RAM */

/* counters for the report */
static long nand_bytes, bands_decoded, out_bytes;

static uint32_t rd32(const uint8_t *p) { uint32_t v; memcpy(&v, p, 4); return v; }
static uint16_t rd16(const uint8_t *p) { uint16_t v; memcpy(&v, p, 2); return v; }

static int parse(const uint8_t *p) {
    if (memcmp(p, "KROM", 4)) return -2;
    p += 4;
    room.n = rd16(p); p += 2;
    room.codec = *p++; p++;
    for (int i = 0; i < 9; i++) { room.lp[i] = (int32_t)rd32(p); p += 4; }
    for (int i = 0; i < room.n; i++) {
        layer_t *L = &room.L[i];
        L->op = *p++; L->lit = *p++; L->k = *p++; L->np = *p++;
        L->x = rd16(p); L->y = rd16(p + 2); L->w = rd16(p + 4); L->h = rd16(p + 6); p += 8;
        L->haskey = *p++;
        for (int q = 0; q < L->np; q++) {
            L->pl[q].nb = rd16(p); p += 2;
            L->pl[q].offs = p; p += 4 * (L->pl[q].nb + 1);
            L->pl[q].data = p; p += rd32(L->pl[q].offs + 4 * L->pl[q].nb);
        }
    }
    return 0;
}

#ifndef FREESTANDING
static int load(const char *path, uint8_t **buf) {
    FILE *f = fopen(path, "rb");
    if (!f) return -1;
    fseek(f, 0, SEEK_END); long n = ftell(f); fseek(f, 0, SEEK_SET);
    *buf = malloc(n);
    if (fread(*buf, 1, n, f) != (size_t)n) return -1;
    fclose(f);
    return parse(*buf);
}
#endif

/* ------------------------------------------------------------------------------------------ codecs */
static void krle_decode(const uint8_t *src, uint8_t *out, int n, int stride, int k) {
    int j = 0;
    while (j < n) {
        uint8_t t = *src++;
        int op = t >> 6, m = t & 63;
        if (m == 63) m = 64 + *src++; else m += 1;
        if (op == 0) { memcpy(out + j, src, m); src += m; }
        else if (op == 1) { memset(out + j, *src++, m); }
        else {
            const uint8_t *r = out + j - (op == 2 ? stride : k * stride);
            for (int q = 0; q < m; q++) out[j + q] = r[q];   /* may overlap forward: byte by byte */
        }
        j += m;
    }
}

#if defined(ZLIB_INFLATE) && !defined(FREESTANDING)
/* zlib's own inflate: the fast reference (table-driven, about 2 to 4 times faster than a small decoder) */
static z_stream zs;
static void deflate_decode(const uint8_t *src, int clen, uint8_t *out, int n) {
    inflateReset(&zs);
    zs.next_in = (Bytef *)src; zs.avail_in = clen;
    zs.next_out = out; zs.avail_out = n;
    inflate(&zs, Z_FINISH);
}
#else
/* A small inflater of the kind a microcontroller carries (canonical Huffman decoded a bit at a time, after Mark
 * Adler's puff.c and the tinf/uzlib family): about 1.5 KB of code, 1.2 KB of tables on the stack, and the band
 * buffer itself as the window, so no 32 KB history. Written here from RFC 1951 for the instruction count. */
typedef struct { const uint8_t *in; int inlen, pos; uint32_t bitbuf; int bitcnt; uint8_t *out; int outlen, opos; } inf_t;
typedef struct { short count[16]; short symbol[288]; } huff_t;
static int bits(inf_t *s, int need) {
    uint32_t v = s->bitbuf;
    while (s->bitcnt < need) { v |= (uint32_t)(s->pos < s->inlen ? s->in[s->pos] : 0) << s->bitcnt; s->pos++; s->bitcnt += 8; }
    s->bitbuf = v >> need; s->bitcnt -= need;
    return (int)(v & ((1u << need) - 1));
}
static int decode(inf_t *s, const huff_t *h) {
    int code = 0, first = 0, index = 0;
    for (int len = 1; len < 16; len++) {
        code |= bits(s, 1);
        int count = h->count[len];
        if (code - count < first) return h->symbol[index + (code - first)];
        index += count; first += count; first <<= 1; code <<= 1;
    }
    return -1;
}
static void construct(huff_t *h, const short *length, int n) {
    short offs[16];
    for (int len = 0; len < 16; len++) h->count[len] = 0;
    for (int sym = 0; sym < n; sym++) h->count[length[sym]]++;
    offs[1] = 0;
    for (int len = 1; len < 15; len++) offs[len + 1] = offs[len] + h->count[len];
    for (int sym = 0; sym < n; sym++) if (length[sym]) h->symbol[offs[length[sym]]++] = sym;
}
static const short lbase[29] = {3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258};
static const short lext[29] = {0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0};
static const short dbase[30] = {1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,6145,8193,12289,16385,24577};
static const short dext[30] = {0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13};
static void codes(inf_t *s, const huff_t *lc, const huff_t *dc) {
    for (;;) {
        int sym = decode(s, lc);
        if (sym < 256) { s->out[s->opos++] = (uint8_t)sym; }
        else if (sym == 256) return;
        else {
            sym -= 257;
            int len = lbase[sym] + bits(s, lext[sym]);
            int ds = decode(s, dc);
            int dist = dbase[ds] + bits(s, dext[ds]);
            for (int i = 0; i < len; i++, s->opos++) s->out[s->opos] = s->out[s->opos - dist];
        }
    }
}
static huff_t fixl, fixd; static int fixed_ready;
static void deflate_decode(const uint8_t *src, int clen, uint8_t *out, int n) {
    inf_t s = {src, clen, 0, 0, 0, out, n, 0};
    int last;
    do {
        last = bits(&s, 1);
        int type = bits(&s, 2);
        if (type == 0) {
            s.bitbuf = 0; s.bitcnt = 0;
            int len = s.in[s.pos] | (s.in[s.pos + 1] << 8); s.pos += 4;
            memcpy(s.out + s.opos, s.in + s.pos, len); s.pos += len; s.opos += len;
        } else if (type == 1) {
            if (!fixed_ready) {
                short l[288]; int i;
                for (i = 0; i < 144; i++) l[i] = 8;
                for (; i < 256; i++) l[i] = 9;
                for (; i < 280; i++) l[i] = 7;
                for (; i < 288; i++) l[i] = 8;
                construct(&fixl, l, 288);
                for (i = 0; i < 30; i++) l[i] = 5;
                construct(&fixd, l, 30);
                fixed_ready = 1;
            }
            codes(&s, &fixl, &fixd);
        } else {
            static const short order[19] = {16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15};
            short lengths[320]; huff_t lc, dc;
            int nlen = bits(&s, 5) + 257, ndist = bits(&s, 5) + 1, ncode = bits(&s, 4) + 4, i;
            for (i = 0; i < ncode; i++) lengths[order[i]] = bits(&s, 3);
            for (; i < 19; i++) lengths[order[i]] = 0;
            construct(&lc, lengths, 19);
            i = 0;
            while (i < nlen + ndist) {
                int sym = decode(&s, &lc), len = 0, rep;
                if (sym < 16) { lengths[i++] = sym; continue; }
                if (sym == 16) { len = lengths[i - 1]; rep = 3 + bits(&s, 2); }
                else if (sym == 17) rep = 3 + bits(&s, 3);
                else rep = 11 + bits(&s, 7);
                while (rep--) lengths[i++] = len;
            }
            construct(&lc, lengths, nlen);
            construct(&dc, lengths + nlen, ndist);
            codes(&s, &lc, &dc);
        }
    } while (!last);
}
#endif

static void decode_band(const layer_t *L, int q, int b, int n, uint8_t *out) {
    const plane_t *P = &L->pl[q];
    uint32_t o0 = rd32(P->offs + 4 * b), o1 = rd32(P->offs + 4 * (b + 1));
    nand_bytes += (o1 - o0) + 8;   /* the band, plus its two offsets */
    bands_decoded++;
    if (room.codec == 1) krle_decode(P->data + o0, out, n * (L->w / 8), L->w / 8, L->k);
    else deflate_decode(P->data + o0, o1 - o0, out, n * (L->w / 8));
}

/* ------------------------------------------------------------------------------------------ light */
static const uint8_t BAYER4[4][4] = {{0, 8, 2, 10}, {12, 4, 14, 6}, {3, 11, 1, 9}, {15, 7, 13, 5}};
static uint8_t screen_byte[17][4];   /* [level][y & 3]: bits set where the light turns a pixel black */

static void light_init(void) {
    for (int lv = 0; lv <= 16; lv++)
        for (int r = 0; r < 4; r++) {
            uint8_t b = 0;
            for (int x = 0; x < 8; x++) if (BAYER4[r][x & 3] >= lv) b |= 0x80 >> x;
            screen_byte[lv][r] = b;
        }
}

static int32_t fdiv(int32_t a, int32_t b) { int32_t q = a / b; if ((a % b) && ((a < 0) != (b < 0))) q--; return q; }
static int32_t clamp15(int32_t v) { return v > 32767 ? 32767 : v < -32767 ? -32767 : v; }

static int light_active(void) { return room.lp[5] < 16 || room.lp[8] < 16; }

/* Per room light, prepared once per compose: dx2[bx] for each byte column, and dmin2[k] = the smallest squared
 * distance (8.8 fixed point, squared) at which the level falls to k or below. A byte's level is then found by
 * comparing its d2 with that table: no square root and no division per byte, all in 32 bits. Bit-identical to
 * level = 16 - (16 - floor) * clip(isqrt(d2) - 256, 0, span) / span, which the Python reference evaluates.
 * dx and dy are clamped to +-32767 (128 radii away: far past any falloff), so d2 fits an unsigned 32-bit word. */
static uint32_t dx2[SB], dmin2[17];
static void light_prepare(void) {
    int32_t cx = room.lp[0], rx = room.lp[2], fo = room.lp[4], floor_ = room.lp[5];
    int32_t span = fo - 256; if (span < 1) span = 1;
    for (int bx = 0; bx < SB; bx++) { int32_t dx = clamp15(fdiv((bx * 8 + 4 - cx) * 256, rx)); dx2[bx] = (uint32_t)(dx * dx); }
    for (int k = 0; k <= 16; k++) {
        if (k >= 16) { dmin2[k] = 0; continue; }
        if (k < floor_) { dmin2[k] = 0xffffffffu; continue; }
        /* smallest t in [0, span] with (16 - floor) * t / span >= 16 - k */
        int32_t need = 16 - k, lo = 0, hi = (fo - 256) < 0 ? 0 : (fo - 256);
        if (((16 - floor_) * hi) / span < need) { dmin2[k] = 0xffffffffu; continue; }
        while (lo < hi) { int32_t mid = (lo + hi) / 2; if (((16 - floor_) * mid) / span >= need) hi = mid; else lo = mid + 1; }
        uint32_t d = (uint32_t)(lo + 256);          /* isqrt(d2) >= d  <=>  d2 >= d * d */
        dmin2[k] = d * d;
    }
}

/* the screen for rows s..s+n-1, one level per 8-pixel byte (at the byte's centre) */
static void build_screen(int s, int n, int bx0, int bx1) {
    int32_t cy = room.lp[1], ry = room.lp[3], floor_ = room.lp[5];
    int32_t b0 = room.lp[6], b1 = room.lp[7], bl = room.lp[8];
    for (int r = 0; r < n; r++) {
        int y = s + r;
        int32_t dy = clamp15(fdiv((y - cy) * 256, ry));
        uint32_t dy2 = (uint32_t)(dy * dy);
        int cap = 16;
        if (y >= b0 && y < b1) {
            int dist = (y - b0) < (b1 - 1 - y) ? (y - b0) : (b1 - 1 - y);
            int ramp = 4 - dist; if (ramp < 0) ramp = 0;
            cap = bl + ramp * 2; if (cap > 16) cap = 16;
        }
        uint8_t *row = screen + r * SB;
        if (dy2 >= dmin2[floor_]) {                 /* the whole row is beyond the pool: one level */
            int lv = floor_ < cap ? floor_ : cap;
            memset(row + bx0, screen_byte[lv][y & 3], bx1 - bx0);
            continue;
        }
        for (int bx = bx0; bx < bx1; bx++) {
            uint32_t d2 = dx2[bx] + dy2;
            int lv = 16;
            while (lv > floor_ && d2 >= dmin2[lv - 1]) lv--;
            if (lv > cap) lv = cap;
            row[bx] = screen_byte[lv][y & 3];
        }
    }
}

/* ------------------------------------------------------------------------------------------ ops */
static uint8_t popc[256];
static inline uint8_t contrast(uint8_t g, uint8_t p) { return popc[g] >= 4 ? (g & ~p) : (g | p); }

static void compose_rect(int x0, int y0, int x1, int y1) {
    int lit_on = light_active();
    if (lit_on) light_prepare();
    int cb0 = x0 / 8, cb1 = x1 / 8;
    for (int s = (y0 / STRIP) * STRIP; s < y1; s += STRIP) {
        int n = (H - s) < STRIP ? (H - s) : STRIP;
        memset(strip, 0, sizeof strip);
        if (lit_on) build_screen(s, n, cb0, cb1);
        for (int i = 0; i < room.n; i++) {
            const layer_t *L = &room.L[i];
            int a = s > L->y ? s : L->y;
            int b = (s + n) < (L->y + L->h) ? (s + n) : (L->y + L->h);
            if (a >= b) continue;
            int lb0 = L->x / 8, lb1 = (L->x + L->w) / 8;
            int c0 = lb0 > cb0 ? lb0 : cb0, c1 = lb1 < cb1 ? lb1 : cb1;
            if (c0 >= c1) continue;
            int band = (s - (L->y & ~(STRIP - 1))) / STRIP;
            int rows = b - a, stride = L->w / 8;
            for (int q = 0; q < L->np; q++) decode_band(L, q, band, rows, scratch[q]);
            const uint8_t *ink = scratch[0], *msk = scratch[1];
            const uint8_t *key = L->haskey ? scratch[L->np - 1] : (const uint8_t *)0;
            int dolit = lit_on && L->lit && (L->op == OP_COPY || L->op == OP_MASK);
            for (int r = 0; r < rows; r++) {
                uint8_t *g = strip + (a - s + r) * SB;
                const uint8_t *sc = screen + (a - s + r) * SB;
                const uint8_t *ir = ink + r * stride - lb0, *mr = msk + r * stride - lb0;
                switch (L->op) {
                case OP_COPY:
                    if (dolit) for (int c = c0; c < c1; c++) g[c] = ir[c] | sc[c];
                    else for (int c = c0; c < c1; c++) g[c] = ir[c];
                    break;
                case OP_OR: for (int c = c0; c < c1; c++) g[c] |= ir[c]; break;
                case OP_CLEAR: for (int c = c0; c < c1; c++) g[c] &= ~ir[c]; break;
                case OP_MASK:
                    if (dolit) for (int c = c0; c < c1; c++) { uint8_t m = mr[c]; g[c] = (g[c] & ~m) | ((ir[c] | sc[c]) & m); }
                    else for (int c = c0; c < c1; c++) { uint8_t m = mr[c]; g[c] = (g[c] & ~m) | (ir[c] & m); }
                    break;
                case OP_CONTRAST: for (int c = c0; c < c1; c++) g[c] = contrast(g[c], ir[c]); break;
                }
                if (key) {
                    const uint8_t *kr = key + r * stride - lb0;
                    for (int c = c0; c < c1; c++) g[c] = contrast(g[c], kr[c]);
                }
            }
        }
        /* send the strip's rows that fall in the rectangle (in firmware: SPI to the panel, inverted) */
        int r0 = y0 > s ? y0 - s : 0, r1 = (y1 < s + n ? y1 : s + n) - s;
        for (int r = r0; r < r1; r++) {
            memcpy(frame + (s + r) * SB + cb0, strip + r * SB + cb0, cb1 - cb0);
            out_bytes += cb1 - cb0;
        }
    }
}

#ifdef FREESTANDING
/* entry for the emulator: r0 = pack, r1..r3 + stack = rectangle; returns NAND bytes read */
static int inited;
long kas_compose(const uint8_t *pack, int x0, int y0, int x1, int y1) {
    if (!inited) { for (int i = 0; i < 256; i++) { int c = 0; for (int b = i; b; b >>= 1) c += b & 1; popc[i] = c; } light_init(); inited = 1; }
    nand_bytes = bands_decoded = out_bytes = 0;
    if (parse(pack)) return -1;
    compose_rect(x0, y0, x1, y1);
    return nand_bytes;
}
long kas_stat(int which) { return which == 0 ? nand_bytes : which == 1 ? bands_decoded : out_bytes; }
uint8_t *kas_frame(void) { return frame; }
#else
int main(int argc, char **argv) {
    if (argc < 3) { fprintf(stderr, "usage: %s room.kroom out.pbm [x0 y0 x1 y1] [reps]\n", argv[0]); return 1; }
    uint8_t *buf;
    if (load(argv[1], &buf)) { fprintf(stderr, "bad pack\n"); return 1; }
    int x0 = 0, y0 = 0, x1 = W, y1 = H, reps = 1;
    if (argc >= 7) { x0 = atoi(argv[3]); y0 = atoi(argv[4]); x1 = atoi(argv[5]); y1 = atoi(argv[6]); }
    if (argc >= 8) reps = atoi(argv[7]);
    for (int i = 0; i < 256; i++) popc[i] = __builtin_popcount(i);
    light_init();
#ifdef ZLIB_INFLATE
    memset(&zs, 0, sizeof zs);
    inflateInit2(&zs, -15);
#endif
    CALLGRIND_START_INSTRUMENTATION;
    for (int r = 0; r < reps; r++) compose_rect(x0, y0, x1, y1);
    CALLGRIND_STOP_INSTRUMENTATION;
    FILE *f = fopen(argv[2], "wb");
    fprintf(f, "P4\n%d %d\n", x1 - x0, y1 - y0);
    for (int y = y0; y < y1; y++) fwrite(frame + y * SB + x0 / 8, 1, (x1 - x0) / 8, f);
    fclose(f);
    printf("{\"layers\": %d, \"codec\": %d, \"nand_bytes\": %ld, \"bands\": %ld, \"out_bytes\": %ld, \"reps\": %d}\n",
           room.n, room.codec, nand_bytes / reps, bands_decoded / reps, out_bytes / reps, reps);
    return 0;
}
#endif
