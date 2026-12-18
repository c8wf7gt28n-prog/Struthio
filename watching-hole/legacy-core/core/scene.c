/*
 * scene.c — kas_scene_render: placeholder line art for the Berths.
 *
 * Each place is a small kit of boxes, cylinders and quads in centimetres, seen
 * through a pinhole camera that may turn left or right but never tilts: it
 * looks down by shifting its lens (the horizon sits high in the frame), so
 * walls stay upright, as in an architect's drawing from a high corner. Faces
 * are painted back to front and outlined; "line plus two tones".
 *
 * She is a plain silhouette built from a few tapered strokes. Dress changes only
 * how thick the strokes are. No body detail is ever drawn.
 *
 * The renderer reads only the kas_scene. It decides nothing about the story.
 */
#include "scene.h"
#include "kas.h"
#include "draw.h"
#include "font.h"
#include "render.h"

/* ---- Small helpers ------------------------------------------------------- */

static int32_t imax(int32_t a, int32_t b) { return a > b ? a : b; }
static int32_t iclamp(int32_t v, int32_t lo, int32_t hi) { return v < lo ? lo : v > hi ? hi : v; }
static int32_t iabs(int32_t a) { return a < 0 ? -a : a; }

/* patterns used by the rooms */
#define P_NONE    (-1)
#define P_WHITE   KAS_PAT_PAPER
#define P_BLACK   KAS_PAT_INK
#define P_WALL    KAS_PAT(KAS_PAT_CONCRETE, 0)
#define P_FLOOR   KAS_PAT(KAS_PAT_CONCRETE, 1)
#define P_CEIL    KAS_PAT(KAS_PAT_GREY, 40)
#define P_SIDE    KAS_PAT(KAS_PAT_GREY, 8)
#define P_MID     KAS_PAT(KAS_PAT_GREY, 22)
#define P_DOOR    KAS_PAT(KAS_PAT_GREY, 42)
#define P_DEEP    KAS_PAT(KAS_PAT_GREY, 54)
#define P_DARK    KAS_PAT(KAS_PAT_DARK, 0)
#define P_WATER   KAS_PAT(KAS_PAT_WATER, 0)
#define P_SHADOW  (KAS_PAT(KAS_PAT_SHADOW, 2) | KAS_PAT_OVER)
#define P_MESH    (KAS_PAT(KAS_PAT_MESH, 7) | KAS_PAT_OVER)

/* ---- The camera ------------------------------------------------------------ */

typedef struct v3 { int32_t x, y, z; } v3;

static v3 V(int32_t x, int32_t y, int32_t z) { v3 v; v.x = x; v.y = y; v.z = z; return v; }

typedef struct cam {
    int32_t x, y, z;     /* eye, cm; y is height above the floor              */
    int32_t c, s;        /* turn: cos and sin x1024; looks along (s, 0, c)    */
    int32_t f;           /* focal length, px                                  */
    int32_t cx, cy;      /* where the eye's own axis meets the frame          */
    int32_t near;        /* nothing closer than this is drawn, cm             */
} cam;

static void cam_set(cam *k, int32_t x, int32_t y, int32_t z, int32_t turn,
                    int32_t f, int32_t cx, int32_t cy)
{
    k->x = x; k->y = y; k->z = z;
    k->c = kas_icos(turn); k->s = kas_isin(turn);
    k->f = f; k->cx = cx; k->cy = cy; k->near = 10;
}

static v3 to_cam(const cam *k, v3 p)
{
    int32_t dx = p.x - k->x, dy = p.y - k->y, dz = p.z - k->z;
    return V((dx * k->c - dz * k->s) / 1024, dy, (dx * k->s + dz * k->c) / 1024);
}

static kas_pt proj_c(const cam *k, v3 c)
{
    kas_pt p;
    p.x = k->cx + (int32_t)((int64_t)k->f * c.x / c.z);
    p.y = k->cy - (int32_t)((int64_t)k->f * c.y / c.z);
    return p;
}

static int proj(const cam *k, v3 w, kas_pt *out, int32_t *depth)
{
    v3 c = to_cam(k, w);
    if (c.z < k->near) return 0;
    *out = proj_c(k, c);
    if (depth) *depth = c.z;
    return 1;
}

/* Zoom the camera by num/den about world point p, putting p at (tx, ty). */
static void cam_zoom(cam *k, v3 p, int32_t num, int32_t den, int32_t tx, int32_t ty)
{
    kas_pt q;
    if (!proj(k, p, &q, 0)) return;
    k->f = k->f * num / den;
    k->cx = tx - (q.x - k->cx) * num / den;
    k->cy = ty - (q.y - k->cy) * num / den;
}

/* ---- Render context ---------------------------------------------------------- */

typedef struct anchors {
    v3 door;          /* bottom centre of the door that matters               */
    int32_t door_w;   /* its width, cm                                        */
    v3 peg;           /* coat peg                                             */
    v3 stamp;         /* room stamp centre                                    */
    v3 tally;         /* her tallies (left end)                               */
    v3 tally_o;       /* the tallies that are not hers                        */
    v3 glass;         /* the glass in the room                                */
    v3 lamp;          /* where her lamp is left                               */
    v3 tap;           /* where running water comes from                       */
    int32_t tap_to;   /* height where it lands                                */
    v3 spot;          /* her feet, standing                                   */
    v3 crouch;        /* her feet, crouching at the room's work               */
    v3 seat;          /* sitting: x, seat height, z                           */
    int32_t lie_dx, lie_dz;  /* lying: feet to head, x1024                    */
    v3 focus;         /* what the glass leans in on                           */
    uint8_t her_face; /* default facing when the scene's is meaningless (unused) */
    uint8_t has_near; /* the place has its own near camera                    */
} anchors;

typedef struct rc {
    uint8_t *fb;
    const kas_scene *sc;
    cam k;
    anchors a;
    int32_t frost;    /* 0..24: how much frost is left                        */
    int32_t wet;      /* 0..24: how far the thaw has gone                     */
    uint8_t view;     /* the view used for geometry                           */
    uint8_t place;
} rc;

/* ---- 3D drawing ------------------------------------------------------------ */

static int clip_near(int32_t near, const v3 *in, int n, v3 *out)
{
    int i, m = 0;
    for (i = 0; i < n; i++) {
        v3 a = in[i], b = in[(i + 1) % n];
        int ain = a.z >= near, bin = b.z >= near;
        if (ain) out[m++] = a;
        if (ain != bin) {
            int32_t tn = near - a.z, td = b.z - a.z;
            v3 p;
            p.x = a.x + (int32_t)((int64_t)(b.x - a.x) * tn / td);
            p.y = a.y + (int32_t)((int64_t)(b.y - a.y) * tn / td);
            p.z = near;
            out[m++] = p;
        }
    }
    return m;
}

static void edge_line(uint8_t *fb, kas_pt a, kas_pt b, int w)
{
    if (w <= 1) kas_line(fb, a.x, a.y, b.x, b.y, 1);
    else kas_line_thick(fb, a.x, a.y, b.x, b.y, w, 1);
}

/* A flat polygon in the world: filled with pat (P_NONE = not filled), edged
 * with lines `edge` pixels wide (0 = none). */
static void poly3(rc *r, const v3 *w, int n, int pat, int edge)
{
    v3 c[16], cc[32];
    kas_pt p[32];
    int i, m;
    if (n > 16) n = 16;
    for (i = 0; i < n; i++) c[i] = to_cam(&r->k, w[i]);
    m = clip_near(r->k.near, c, n, cc);
    if (m < 3) return;
    for (i = 0; i < m; i++) p[i] = proj_c(&r->k, cc[i]);
    if (pat != P_NONE) kas_poly_fill(r->fb, p, m, pat);
    if (edge)
        for (i = 0; i < m; i++) {
            int j = (i + 1) % m;
            if (cc[i].z == r->k.near && cc[j].z == r->k.near) continue;
            edge_line(r->fb, p[i], p[j], edge);
        }
}

static void quad3(rc *r, v3 a, v3 b, v3 c, v3 d, int pat, int edge)
{
    v3 q[4];
    q[0] = a; q[1] = b; q[2] = c; q[3] = d;
    poly3(r, q, 4, pat, edge);
}

static void line3(rc *r, v3 a, v3 b, int w)
{
    v3 ca = to_cam(&r->k, a), cb = to_cam(&r->k, b);
    int32_t n = r->k.near;
    if (ca.z < n && cb.z < n) return;
    if (ca.z < n || cb.z < n) {
        v3 *lo = ca.z < n ? &ca : &cb, *hi = ca.z < n ? &cb : &ca;
        int32_t tn = n - lo->z, td = hi->z - lo->z;
        lo->x += (int32_t)((int64_t)(hi->x - lo->x) * tn / td);
        lo->y += (int32_t)((int64_t)(hi->y - lo->y) * tn / td);
        lo->z = n;
    }
    edge_line(r->fb, proj_c(&r->k, ca), proj_c(&r->k, cb), w);
}

static void dash3(rc *r, v3 a, v3 b, int on, int off)
{
    kas_pt pa, pb;
    if (!proj(&r->k, a, &pa, 0) || !proj(&r->k, b, &pb, 0)) return;
    kas_line_dash(r->fb, pa.x, pa.y, pb.x, pb.y, on, off, 1);
}

/* An upright box turned by `turn` (1/256) about its centre (cx, cz), half sizes
 * hx and hz. Faces: top ptop, the face toward -z (before turning) pfront, the
 * others pside. Only faces the eye can see are drawn. */
static void obox(rc *r, int32_t cx, int32_t cz, int32_t hx, int32_t hz, int32_t y0, int32_t y1,
                 int32_t turn, int ptop, int pside, int pfront, int edge)
{
    int32_t c = kas_icos(turn), s = kas_isin(turn);
    v3 b[4], t[4];
    int i;
    /* corners: local (-hx,-hz) (hx,-hz) (hx,hz) (-hx,hz) */
    static const int8_t sx[4] = { -1, 1, 1, -1 }, sz[4] = { -1, -1, 1, 1 };
    for (i = 0; i < 4; i++) {
        int32_t lx = sx[i] * hx, lz = sz[i] * hz;
        int32_t x = cx + (lx * c - lz * s) / 1024, z = cz + (lx * s + lz * c) / 1024;
        b[i] = V(x, y0, z); t[i] = V(x, y1, z);
    }
    /* side faces: i -> i+1; outward normal of face i */
    for (i = 0; i < 4; i++) {
        int j = (i + 1) % 4;
        int32_t mx = (b[i].x + b[j].x) / 2, mz = (b[i].z + b[j].z) / 2;
        int32_t nx = mx - cx, nz = mz - cz;
        int64_t dot = (int64_t)nx * (r->k.x - mx) + (int64_t)nz * (r->k.z - mz);
        if (dot > 0) quad3(r, b[i], b[j], t[j], t[i], i == 0 ? pfront : pside, edge);
    }
    if (r->k.y > y1) quad3(r, t[0], t[1], t[2], t[3], ptop, edge);
    else if (r->k.y < y0) quad3(r, b[0], b[1], b[2], b[3], ptop, edge);
}

static void box(rc *r, int32_t x0, int32_t y0, int32_t z0, int32_t x1, int32_t y1, int32_t z1,
                int ptop, int pside, int pfront, int edge)
{
    obox(r, (x0 + x1) / 2, (z0 + z1) / 2, (x1 - x0) / 2, (z1 - z0) / 2, y0, y1, 0,
         ptop, pside, pfront, edge);
}

/* A ring of 32 points about c in the plane across `axis` (0 x, 1 y, 2 z). */
static void ring(v3 c, int axis, int32_t rad, v3 *out)
{
    int i;
    for (i = 0; i < 32; i++) {
        int32_t u = rad * kas_icos(i * 8) / 1024, v = rad * kas_isin(i * 8) / 1024;
        if (axis == 0) out[i] = V(c.x, c.y + v, c.z + u);
        else if (axis == 1) out[i] = V(c.x + u, c.y, c.z + v);
        else out[i] = V(c.x + u, c.y + v, c.z);
    }
}

static void disc3(rc *r, v3 c, int axis, int32_t rad, int pat, int edge)
{
    v3 p[32], q[16];
    int i;
    ring(c, axis, rad, p);
    for (i = 0; i < 16; i++) q[i] = p[i * 2];
    poly3(r, q, 16, pat, edge);
}

/* A cylinder from c along axis (0 x, 1 y, 2 z) for len cm. */
static void cyl(rc *r, v3 c, int axis, int32_t len, int32_t rad, int pside, int pcap, int edge)
{
    v3 a[32], b[32], e = c;
    kas_pt pts[64], hull[64];
    int i, n;
    if (axis == 0) e.x += len; else if (axis == 1) e.y += len; else e.z += len;
    ring(c, axis, rad, a);
    ring(e, axis, rad, b);
    for (i = 0; i < 32; i++) {
        if (!proj(&r->k, a[i], &pts[i], 0)) return;
        if (!proj(&r->k, b[i], &pts[32 + i], 0)) return;
    }
    n = kas_hull(pts, 64, hull);
    if (n < 3) return;
    if (pside != P_NONE) kas_poly_fill(r->fb, hull, n, pside);
    if (edge) for (i = 0; i < n; i++) edge_line(r->fb, hull[i], hull[(i + 1) % n], edge);
    {
        int32_t lo = axis == 0 ? c.x : axis == 1 ? c.y : c.z;
        int32_t hi = axis == 0 ? e.x : axis == 1 ? e.y : e.z;
        int32_t me = axis == 0 ? r->k.x : axis == 1 ? r->k.y : r->k.z;
        if (me > hi) disc3(r, e, axis, rad, pcap, edge);
        else if (me < lo) disc3(r, c, axis, rad, pcap, edge);
    }
}

/* ---- Wall marks and things she leaves ------------------------------------ */

static void stamp3(rc *r, v3 at, const char *s)
{
    kas_pt p;
    int32_t d, px, sc, w;
    if (!s || !*s || !proj(&r->k, at, &p, &d)) return;
    px = r->k.f * 24 / d;             /* letters about 24 cm tall */
    sc = iclamp((px + 3) / 7, 1, 5);
    w = kas_text_width(s, -1, sc);
    kas_rect_fill(r->fb, p.x - w / 2 - sc * 2, p.y - 5 * sc, p.x + w / 2 + sc * 2,
                  p.y + 5 * sc, P_WHITE);
    kas_text(r->fb, p.x - w / 2, p.y - 5 * sc, s, -1, sc, 1, KAS_TEXT_STENCIL, 0);
    kas_rect_fill(r->fb, p.x - w / 2, p.y + 4 * sc + 1, p.x + w / 2, p.y + 4 * sc + 1 + (sc + 1) / 2,
                  P_BLACK);
}

/* Her tallies: groups of four strokes and a slash. Theirs: rows of six,
 * struck through, in a heavier hand. */
static void tallies(rc *r, v3 at, int count, int theirs)
{
    /* Scratched into the wall itself: strokes 14 cm tall, 3 cm apart, running
     * along the wall the anchor sits on (along z on a side wall, at x 0 or at
     * the room's right wall, which the anchor marks with an odd x). */
    int32_t d, s = 0, row = 0, i, w, along_z = at.x <= 2 || (at.x & 1);
    kas_pt p;
    if (count <= 0 || !proj(&r->k, at, &p, &d)) return;
    w = theirs ? 2 : (r->k.f * 14 / d > 18 ? 2 : 1);
#define TP(u, v) (along_z ? V(at.x, at.y - (v) - row * 22, at.z + (u)) \
                          : V(at.x + (u), at.y - (v) - row * 22, at.z))
    for (i = 0; i < count; i++) {
        int g = theirs ? 6 : 5, in = i % g;
        if (!theirs && in == 4) {
            line3(r, TP(s - 13, 12), TP(s + 1, 2), w);
            s += 6;
        } else {
            int32_t lean = theirs ? (int32_t)(kas_hash2(i, 3) % 3u) - 1 : 0;
            line3(r, TP(s, 0), TP(s + lean, 14), w);
            s += 3;
            if (theirs && in == g - 1) {
                line3(r, TP(s - 20, 8), TP(s + 1, 6), 2);
                s += 6;
            }
        }
        if (s > 110) { s = 0; row++; }
    }
#undef TP
}

/* chalk: a ring and an arrow, in white strokes over whatever is there */
static void chalk(rc *r, v3 at)
{
    kas_pt p;
    int32_t d, u;
    if (!proj(&r->k, at, &p, &d)) return;
    u = imax(r->k.f * 10 / d, 4);        /* 10 cm */
    kas_arc(r->fb, p.x, p.y, u * 2, 10, 250, imax(u / 3, 2), 0);
    kas_line_thick(r->fb, p.x - u * 3, p.y + u * 4, p.x + u * 3, p.y + u * 4, imax(u / 3, 2), 0);
    kas_line_thick(r->fb, p.x + u * 3, p.y + u * 4, p.x + u * 2, p.y + u * 3, imax(u / 3, 2), 0);
    kas_line_thick(r->fb, p.x + u * 3, p.y + u * 4, p.x + u * 2, p.y + u * 5, imax(u / 3, 2), 0);
    kas_line_thick(r->fb, p.x - u, p.y - u, p.x + u, p.y + u, imax(u / 3, 2), 0);
    kas_line_thick(r->fb, p.x - u, p.y + u, p.x + u, p.y - u, imax(u / 3, 2), 0);
}

/* A quilted coat hanging from a peg at `at`. */
static void coat_on_peg(uint8_t *fb, int32_t x, int32_t y, int32_t u /* px per 100 cm */)
{
    kas_pt c[10];
    int32_t i;
#define CU(v) ((v) * u / 100)
    c[0].x = x - CU(8);  c[0].y = y + CU(4);
    c[1].x = x - CU(21); c[1].y = y + CU(16);
    c[2].x = x - CU(27); c[2].y = y + CU(70);
    c[3].x = x - CU(25); c[3].y = y + CU(106);
    c[4].x = x - CU(4);  c[4].y = y + CU(110);
    c[5].x = x + CU(5);  c[5].y = y + CU(110);
    c[6].x = x + CU(26); c[6].y = y + CU(106);
    c[7].x = x + CU(27); c[7].y = y + CU(70);
    c[8].x = x + CU(21); c[8].y = y + CU(16);
    c[9].x = x + CU(8);  c[9].y = y + CU(4);
    kas_poly_fill(fb, c, 10, KAS_PAT(KAS_PAT_GREY, 30));
    kas_poly(fb, c, 10, 1);
    /* quilting */
    for (i = 1; i <= 6; i++) {
        int32_t yy = y + CU(14 + i * 14), hw = CU(20 + i);
        kas_line(fb, x - hw, yy, x + hw, yy, 0);
    }
    /* hood folded at the collar, front edge, sleeves */
    kas_ellipse_fill(fb, x, y + CU(8), CU(11), CU(7), P_BLACK);
    kas_line_thick(fb, x, y + CU(14), x, y + CU(110), imax(CU(2), 1), 1);
    kas_line_thick(fb, x - CU(22), y + CU(20), x - CU(19), y + CU(86), imax(CU(3), 1), 1);
    kas_line_thick(fb, x + CU(22), y + CU(20), x + CU(19), y + CU(86), imax(CU(3), 1), 1);
    /* the peg */
    kas_disc(fb, x, y, imax(CU(3), 2), P_BLACK);
#undef CU
}

static void coat3(rc *r, v3 peg)
{
    kas_pt p;
    int32_t d;
    if (!proj(&r->k, peg, &p, &d)) return;
    coat_on_peg(r->fb, p.x, p.y, r->k.f * 100 / d);
}

static void peg3(rc *r, v3 peg)
{
    kas_pt p;
    int32_t d;
    if (!proj(&r->k, peg, &p, &d)) return;
    kas_disc(r->fb, p.x, p.y, imax(r->k.f * 3 / d, 2), P_BLACK);
}

/* a cup of salt standing at 'at', drawn at pct per cent of a real cup's size */
static void salt_cup(rc *r, v3 at, int32_t pct)
{
    kas_pt p, q[4];
    int32_t d, u, i;
    if (!proj(&r->k, at, &p, &d)) return;
    u = r->k.f * pct / d;
#define CU(v) ((v) * u / 100)
    q[0].x = p.x - CU(6); q[0].y = p.y - CU(12);
    q[1].x = p.x + CU(6); q[1].y = p.y - CU(12);
    q[2].x = p.x + CU(4); q[2].y = p.y;
    q[3].x = p.x - CU(4); q[3].y = p.y;
    kas_ellipse_fill(r->fb, p.x + CU(4), p.y, CU(10), imax(CU(2), 1), P_SHADOW);
    kas_ellipse_fill(r->fb, p.x, p.y - CU(13), CU(6), imax(CU(5), 2), P_WHITE);
    kas_ellipse(r->fb, p.x, p.y - CU(13), CU(6), imax(CU(5), 2), 1);
    kas_rect_fill(r->fb, p.x - CU(7), p.y - CU(13), p.x + CU(7), p.y - CU(12), P_WHITE);
    kas_poly_fill(r->fb, q, 4, KAS_PAT(KAS_PAT_GREY, 28));
    kas_poly(r->fb, q, 4, 1);
    /* grains */
    for (i = 0; i < 6; i++) {
        uint32_t h = kas_hash2(i, 77);
        kas_px(r->fb, p.x - CU(5) + (int32_t)(h % (uint32_t)imax(CU(10), 1)),
               p.y - CU(13) - (int32_t)((h >> 8) % (uint32_t)imax(CU(4), 1)), 1);
    }
#undef CU
}

/* The ward after a catch: a line of salt across the threshold of the door and
 * the cup it came from on the floor in front of it, large enough to read on
 * the wide view from the stand. */
static void salt_ward(rc *r)
{
    v3 dr = r->a.door;
    int32_t half = r->a.door_w / 2, x;
    for (x = -half; x <= half; x += 3) {
        uint32_t h = kas_hash2(x + 101, 31);
        kas_pt p;
        int32_t d;
        if (proj(&r->k, V(dr.x + x, 0, dr.z - 8 - (int32_t)(h % 5u)), &p, &d)) {
            kas_px(r->fb, p.x, p.y, 1);
            kas_px(r->fb, p.x + 1, p.y, 1);
        }
    }
    salt_cup(r, V(dr.x - half / 2, 0, dr.z - 34), 220);
}

/* her carried lamp, its foot at (x, y); u px per 100 cm */
static void lamp_px(uint8_t *fb, int32_t x, int32_t y, int32_t u, int lit)
{
    int32_t i;
#define CU(v) ((v) * u / 100)
    if (lit) {
        for (i = 0; i < 16; i++) {
            int32_t a = i * 16 + 8, r0 = CU(16), r1 = CU(i & 1 ? 26 : 34);
            kas_line(fb, x + r0 * kas_icos(a) / 1024, y - CU(12) - r0 * kas_isin(a) / 1024,
                     x + r1 * kas_icos(a) / 1024, y - CU(12) - r1 * kas_isin(a) / 1024, 1);
        }
    }
    kas_rect_fill(fb, x - CU(7), y - CU(3), x + CU(7), y, P_BLACK);
    kas_rect_fill(fb, x - CU(5), y - CU(19), x + CU(5), y - CU(3), lit ? P_WHITE : P_MID);
    kas_rect(fb, x - CU(5), y - CU(19), x + CU(5), y - CU(3), 1);
    if (lit) kas_ellipse_fill(fb, x, y - CU(10), imax(CU(2), 1), imax(CU(4), 1), P_BLACK);
    kas_rect_fill(fb, x - CU(6), y - CU(22), x + CU(6), y - CU(19), P_BLACK);
    kas_arc(fb, x, y - CU(22), imax(CU(6), 2), 0, 128, 1, 1);
#undef CU
}

static void lamp3(rc *r, v3 at, int lit)
{
    kas_pt p;
    int32_t d;
    if (!proj(&r->k, at, &p, &d)) return;
    lamp_px(r->fb, p.x, p.y, r->k.f * 100 / d, lit);
}

/* The glass: a lens in a square housing on the wall. Lit = warm from the
 * owner's side: white with rays. */
static void glass3(rc *r, v3 at, int lit)
{
    kas_pt p;
    int32_t d, u, i;
    if (!proj(&r->k, at, &p, &d)) return;
    u = r->k.f * 100 / d;
#define CU(v) ((v) * u / 100)
    kas_rect_fill(r->fb, p.x - CU(14), p.y - CU(14), p.x + CU(14), p.y + CU(14), P_MID);
    kas_rect(r->fb, p.x - CU(14), p.y - CU(14), p.x + CU(14), p.y + CU(14), 1);
    kas_disc(r->fb, p.x, p.y, CU(10) + 1, P_BLACK);
    if (lit) {
        kas_disc(r->fb, p.x, p.y, CU(10) * 3, KAS_PAT(KAS_PAT_GREY, 0));
        for (i = 0; i < 12; i++) {
            int32_t a = i * 21 + 5, r0 = CU(16), r1 = CU(i & 1 ? 28 : 40);
            kas_line(r->fb, p.x + r0 * kas_icos(a) / 1024, p.y - r0 * kas_isin(a) / 1024,
                     p.x + r1 * kas_icos(a) / 1024, p.y - r1 * kas_isin(a) / 1024, 1);
        }
        kas_disc(r->fb, p.x, p.y, CU(14), P_BLACK);
        kas_disc(r->fb, p.x, p.y, CU(11), P_WHITE);
    } else {
        kas_disc(r->fb, p.x, p.y, CU(9), P_DARK);
        kas_disc(r->fb, p.x - CU(3), p.y - CU(3), imax(CU(2), 1), P_WHITE);
    }
#undef CU
}

/* Steam: soft wisps rising from a line `w` cm wide centred at `at`. Each wisp
 * is a band of light dither (it pales dark things and greys white ones) with
 * a dotted edge, widening and thinning as it rises. */
static void steam3(rc *r, v3 at, int32_t w, int32_t rise)
{
    kas_pt p;
    int32_t d, u, i, t;
    if (!proj(&r->k, at, &p, &d)) return;
    u = r->k.f * 100 / d;
#define CU(v) ((v) * u / 100)
    for (i = 0; i < 5; i++) {
        int32_t x0 = p.x + CU((i * 2 - 4) * w / 10), y0 = p.y - CU(2);
        int32_t ph = (int32_t)(kas_hash2(i, 5) & 255u);
        int32_t len = CU(rise) * (65 + (int32_t)(kas_hash2(i, 9) % 35u)) / 100;
        int32_t steps = 12, px = x0, py = y0, pw = iclamp(CU(1), 2, 8);
        for (t = 1; t <= steps; t++) {
            int32_t yy = y0 - len * t / steps;
            int32_t amp = iclamp(CU(2) + CU(7) * t / steps, 1, len / 6 + 2);
            int32_t xx = x0 + amp * kas_isin(ph + t * 21) / 1024;
            int32_t ww = iclamp(CU(1) + CU(3) * t / steps, 2, 9);
            kas_line_taper(r->fb, px, py, xx, yy, pw, ww, KAS_PAT(KAS_PAT_GREY, 3 + 6 * t / steps));
            if (t & 1) kas_line_dash(r->fb, px + pw / 2, py, xx + ww / 2, yy, 1, 2, 1);
            else kas_line_dash(r->fb, px - pw / 2, py, xx - ww / 2, yy, 1, 2, 1);
            px = xx; py = yy; pw = ww;
        }
    }
#undef CU
}

/* Running water from `at` straight down to height `to`, with a splash. */
static void water3(rc *r, v3 at, int32_t to)
{
    kas_pt a, b;
    int32_t d, u, i;
    if (!proj(&r->k, at, &a, &d) || !proj(&r->k, V(at.x, to, at.z), &b, 0)) return;
    u = r->k.f * 100 / d;
#define CU(v) ((v) * u / 100)
    kas_rect_fill(r->fb, a.x - CU(2), a.y, a.x + CU(2), b.y, P_WHITE);
    kas_line(r->fb, a.x - CU(2), a.y, a.x - CU(2) + 1, b.y, 1);
    kas_line(r->fb, a.x + CU(2), a.y, a.x + CU(2) - 1, b.y, 1);
    for (i = 0; i < 4; i++) {
        int32_t yy = a.y + (b.y - a.y) * (i * 2 + 1) / 8;
        kas_line(r->fb, a.x, yy, a.x, yy + imax(CU(3), 2), 1);
    }
    kas_ellipse(r->fb, b.x, b.y, CU(10), imax(CU(3), 1), 1);
    kas_ellipse(r->fb, b.x, b.y, CU(18), imax(CU(5), 2), 1);
    for (i = 0; i < 6; i++) {
        int32_t a0 = 20 + i * 18;
        kas_line(r->fb, b.x + CU(5) * kas_icos(a0) / 1024, b.y - CU(3) * kas_isin(a0) / 1024,
                 b.x + CU(9) * kas_icos(a0) / 1024, b.y - CU(9) * kas_isin(a0) / 1024, 1);
    }
#undef CU
}

static void puddle3(rc *r, v3 c, int32_t rad)
{
    if (rad <= 0) return;
    disc3(r, c, 1, rad, P_WATER, 1);
}

static void floor_shadow(rc *r, int32_t x0, int32_t z0, int32_t x1, int32_t z1)
{
    quad3(r, V(x0, 0, z0), V(x1, 0, z0), V(x1, 0, z1), V(x0, 0, z1), P_SHADOW, 0);
}

/* ---- Her silhouette --------------------------------------------------------
 * Joints in units of 1/100 of her height (168 cm), feet at the origin, y up.
 * Front poses are seen from behind or in front; side poses face right and are
 * mirrored for left. Every stroke is solid ink: a plain silhouette. */

enum { J_H, J_N, J_P, J_S1, J_E1, J_W1, J_S2, J_E2, J_W2,
       J_HP1, J_K1, J_F1, J_HP2, J_K2, J_F2, J_COUNT };

typedef struct pose_def {
    int8_t j[J_COUNT][2];
    int16_t wn, ww, wp;      /* torso half width: shoulders, waist, hips (1/10 unit) */
    uint8_t toes;            /* 1 = feet point the way she faces (side views)      */
} pose_def;

/* Seen from behind (facing 0) or in front (facing 3). */
static const pose_def pose_front[POSE_COUNT] = {
    /* NONE */   {{{0,0}}, 0, 0, 0, 0},
    /* STAND */  {{{0,93},{0,82},{0,50},{-9,80},{-12,63},{-13,48},{9,80},{12,63},{13,48},
                   {-4,49},{-4,27},{-4,2},{4,49},{4,27},{4,2}}, 90, 72, 84, 0},
    /* WALK */   {{{0,93},{0,82},{0,50},{-9,80},{-12,64},{-12,49},{9,80},{12,62},{14,48},
                   {-4,49},{-4,26},{-4,2},{4,49},{5,29},{5,8}}, 90, 72, 84, 0},
    /* SIT */    {{{0,70},{0,59},{0,30},{-9,57},{-12,42},{-7,31},{9,57},{12,42},{7,31},
                   {-5,29},{-6,25},{-6,2},{5,29},{6,25},{6,2}}, 90, 74, 92, 0},
    /* CROUCH: kneeling, leaning to the work, hands forward */
    /* CROUCH */ {{{0,64},{0,54},{0,26},{-9,52},{-11,40},{-6,33},{9,52},{11,40},{6,33},
                   {-5,25},{-6,6},{-6,2},{5,25},{6,6},{6,2}}, 90, 74, 88, 0},
    /* REACH */  {{{0,93},{0,82},{0,50},{-9,80},{-12,63},{-13,48},{9,80},{12,97},{13,112},
                   {-4,49},{-4,27},{-4,2},{4,49},{4,27},{4,2}}, 90, 72, 84, 0},
    /* LIE */    {{{0,0}}, 0, 0, 0, 0},
    /* PAUSE: risen to her knees, head lifting, one hand stopped mid-air */
    /* PAUSE */  {{{0,77},{0,65},{0,34},{-9,63},{-12,50},{-11,38},{9,63},{12,53},{7,60},
                   {-5,33},{-6,6},{-6,2},{5,33},{6,6},{6,2}}, 90, 74, 86, 0},
    /* TURNED: on her feet, facing the glass, a hand come up */
    /* TURNED */ {{{0,93},{0,82},{0,50},{-9,80},{-12,64},{-13,49},{9,80},{12,65},{6,72},
                   {-4,49},{-4,27},{-4,2},{4,49},{4,27},{4,2}}, 90, 72, 84, 0},
    /* COVERED: back to the glass, hunched, wrapped */
    /* COVERED */{{{0,84},{0,75},{0,47},{-8,74},{-12,62},{-4,66},{8,74},{12,62},{4,66},
                   {-3,46},{-3,26},{-3,2},{3,46},{3,26},{3,2}}, 85, 72, 80, 0},
};

/* Three-quarter views facing right (mirrored for left). Joint 1 is the far side. */
static const pose_def pose_side[POSE_COUNT] = {
    /* NONE */   {{{0,0}}, 0, 0, 0, 0},
    /* STAND */  {{{2,93},{1,82},{0,50},{-5,79},{-8,63},{-7,49},{6,79},{10,63},{11,49},
                   {-2,49},{-2,27},{-3,2},{2,49},{3,27},{3,2}}, 64, 52, 62, 1},
    /* WALK */   {{{4,92},{2,81},{0,49},{-4,79},{-9,64},{-13,51},{6,79},{11,64},{16,53},
                   {-1,48},{6,27},{12,2},{1,48},{-3,26},{-10,5}}, 64, 52, 62, 1},
    /* SIT */    {{{2,70},{0,59},{-2,29},{-3,57},{1,43},{11,34},{3,57},{5,43},{15,33},
                   {-3,29},{15,29},{15,2},{0,29},{17,28},{18,2}}, 70, 60, 72, 1},
    /* CROUCH */ {{{13,62},{8,53},{-2,27},{5,52},{12,42},{20,40},{8,52},{15,44},{23,43},
                   {-2,27},{14,5},{-11,2},{0,27},{15,4},{-10,2}}, 70, 58, 72, 0},
    /* REACH */  {{{2,93},{1,82},{0,50},{-5,79},{-8,63},{-7,49},{6,79},{9,97},{11,112},
                   {-2,49},{-2,27},{-3,2},{2,49},{3,27},{3,2}}, 64, 52, 62, 1},
    /* LIE: u along the body (feet 0, head 93), v up from the floor, bench at 26 */
    /* LIE */    {{{93,33},{82,32},{50,31},{81,34},{70,38},{60,36},{81,30},{71,28},{62,29},
                   {50,32},{27,36},{4,31},{50,30},{28,33},{3,29}}, 55, 50, 65, 0},
    /* PAUSE */  {{{0,77},{1,65},{-1,34},{-2,63},{2,50},{5,40},{3,63},{8,53},{11,60},
                   {-2,34},{12,5},{-12,2},{0,34},{13,4},{-11,2}}, 70, 58, 70, 0},
    /* TURNED */ {{{0,0}}, 0, 0, 0, 0},
    /* COVERED */{{{0,0}}, 0, 0, 0, 0},
};

typedef struct fig {
    int32_t ox, oy;          /* feet on screen                                    */
    int32_t axx, axy;        /* screen vector for +100 units along the body's x    */
    int32_t k;               /* px per 100 units, vertical                          */
} fig;

/* u, v in tenths of a unit */
static kas_pt fpt10(const fig *g, int32_t u, int32_t v)
{
    kas_pt p;
    p.x = g->ox + (u * g->axx) / 1000;
    p.y = g->oy + (u * g->axy) / 1000 - (v * g->k) / 1000;
    return p;
}

/* one tapered stroke; points and widths in tenths of a unit */
static void stroke10(uint8_t *fb, const fig *g, int32_t ux, int32_t uy, int32_t vx, int32_t vy,
                     int32_t w0, int32_t w1, int32_t halo)
{
    kas_pt p = fpt10(g, ux, uy), q = fpt10(g, vx, vy);
    int32_t pw0 = imax(w0 * g->k / 1000, 1) + 2 * halo;
    int32_t pw1 = imax(w1 * g->k / 1000, 1) + 2 * halo;
    kas_line_taper(fb, p.x, p.y, q.x, q.y, pw0, pw1, halo ? KAS_PAT_PAPER : KAS_PAT_INK);
}

static void stroke(uint8_t *fb, const fig *g, const int8_t *a, const int8_t *b,
                   int32_t w0, int32_t w1, int32_t halo)
{
    stroke10(fb, g, a[0] * 10, a[1] * 10, b[0] * 10, b[1] * 10, w0, w1, halo);
}

static void blob10(uint8_t *fb, const fig *g, int32_t u, int32_t v, int32_t rx, int32_t ry,
                   int32_t halo, int pat)
{
    kas_pt c = fpt10(g, u, v);
    kas_ellipse_fill(fb, c.x, c.y, imax(rx * g->k / 1000, 1) + halo, imax(ry * g->k / 1000, 1) + halo,
                     halo ? KAS_PAT_PAPER : pat);
}

static void figure(uint8_t *fb, const fig *g, int pose, int dress, int facing)
{
    const pose_def *pd;
    int front, pass, i;
    int32_t tb, ab, lb, halo, hx, hy, wx, wy;
    int8_t jl[J_COUNT][2];
    if (pose <= POSE_NONE || pose >= POSE_COUNT) return;
    if (pose == POSE_TURNED) facing = 3;
    if (pose == POSE_COVERED) facing = 0;
    /* kneeling with her back to us reads as standing short, so it is drawn
     * three-quarter instead */
    if ((pose == POSE_CROUCH || pose == POSE_PAUSE) && facing == 0) facing = 2;
    front = pose == POSE_TURNED || pose == POSE_COVERED ||
            (pose != POSE_LIE && (facing == 0 || facing == 3));
    pd = front ? &pose_front[pose] : &pose_side[pose];
    for (i = 0; i < J_COUNT; i++) { jl[i][0] = pd->j[i][0]; jl[i][1] = pd->j[i][1]; }
    if (front && (pose == POSE_CROUCH || pose == POSE_PAUSE)) {
        /* kneeling toward us: the shins go away behind the thighs */
        jl[J_F1][0] = jl[J_K1][0]; jl[J_F1][1] = jl[J_K1][1];
        jl[J_F2][0] = jl[J_K2][0]; jl[J_F2][1] = jl[J_K2][1];
    }
    /* clothing bulk, 1/10 unit: torso, arms, legs. The only thing dress changes. */
    switch (dress) {
    case DRESS_COAT:  tb = 30; ab = 20; lb = 15; break;
    case DRESS_WORK:  tb = 15; ab = 12; lb = 18; break;
    case DRESS_UNDER: tb = 4;  ab = 2;  lb = 2;  break;
    default:          tb = 0;  ab = 0;  lb = 0;  break;
    }
    halo = g->k >= 160 ? 3 : g->k >= 70 ? 2 : 1;
    hx = pd->j[J_H][0] * 10; hy = pd->j[J_H][1] * 10;
    /* the waist, a little over halfway from the neck to the hips */
    wx = pd->j[J_N][0] * 10 + (pd->j[J_P][0] - pd->j[J_N][0]) * 10 * 55 / 100;
    wy = pd->j[J_N][1] * 10 + (pd->j[J_P][1] - pd->j[J_N][1]) * 10 * 55 / 100;
    /* soft ground shadow */
    if (pose != POSE_LIE) {
        kas_pt f = fpt10(g, 0, 0);
        int32_t rx = g->k * 16 / 100;
        kas_ellipse_fill(fb, f.x + rx / 3, f.y, rx, imax(rx / 4, 1), P_SHADOW);
    }
    for (pass = 0; pass < 2; pass++) {
        int32_t h = pass == 0 ? halo : 0;
        const int8_t (*j)[2] = (const int8_t (*)[2])jl;
        /* hair, behind the head, to the shoulders */
        if (pose == POSE_LIE)
            stroke10(fb, g, hx, hy, hx + 60, hy - 20, 120, 100, h);
        else if (front && facing == 3)      /* toward: hair to the jaw, the face clear */
            stroke10(fb, g, hx, hy + 5, hx, hy - 30, 114, 110, h);
        else if (front)                     /* from behind: hair to the nape */
            stroke10(fb, g, hx, hy + 5, hx, j[J_N][1] * 10 + 25, 112, 100, h);
        else
            stroke10(fb, g, hx - 12, hy + 5, hx - 24, j[J_N][1] * 10 + 25, 104, 84, h);
        /* legs */
        stroke(fb, g, j[J_HP1], j[J_K1], 72 + lb, 48 + lb, h);
        stroke(fb, g, j[J_K1], j[J_F1], 48 + lb, 32 + lb, h);
        stroke(fb, g, j[J_HP2], j[J_K2], 72 + lb, 48 + lb, h);
        stroke(fb, g, j[J_K2], j[J_F2], 48 + lb, 32 + lb, h);
        if (!front && pd->toes) {
            stroke10(fb, g, j[J_F1][0] * 10, j[J_F1][1] * 10, j[J_F1][0] * 10 + 45, 10, 34 + lb, 28, h);
            stroke10(fb, g, j[J_F2][0] * 10, j[J_F2][1] * 10, j[J_F2][0] * 10 + 45, 10, 34 + lb, 28, h);
        }
        /* torso: shoulders to waist, waist to hips */
        stroke10(fb, g, j[J_N][0] * 10, j[J_N][1] * 10, wx, wy, 2 * (pd->wn + tb), 2 * (pd->ww + tb), h);
        stroke10(fb, g, wx, wy, j[J_P][0] * 10, j[J_P][1] * 10, 2 * (pd->ww + tb), 2 * (pd->wp + tb), h);
        if (dress == DRESS_COAT) {            /* the coat's skirt, toward the knee */
            int32_t kx = (j[J_K1][0] + j[J_K2][0]) * 5, ky = (j[J_K1][1] + j[J_K2][1]) * 5;
            int32_t ex = j[J_P][0] * 10 + (kx - j[J_P][0] * 10) * 3 / 4;
            int32_t ey = j[J_P][1] * 10 + (ky - j[J_P][1] * 10) * 3 / 4;
            stroke10(fb, g, wx, wy, ex, ey, 2 * (pd->ww + 30), 2 * (pd->wp + 42), h);
        }
        if (pose == POSE_COVERED)             /* cloth wrapped close */
            stroke10(fb, g, j[J_N][0] * 10, j[J_N][1] * 10 - 10, j[J_P][0] * 10, 300, 230, 210, h);
        /* arms and hands */
        stroke(fb, g, j[J_S1], j[J_E1], 42 + ab, 34 + ab, h);
        stroke(fb, g, j[J_E1], j[J_W1], 34 + ab, 26 + ab / 2, h);
        stroke(fb, g, j[J_S2], j[J_E2], 42 + ab, 34 + ab, h);
        stroke(fb, g, j[J_E2], j[J_W2], 34 + ab, 26 + ab / 2, h);
        blob10(fb, g, j[J_W1][0] * 10, j[J_W1][1] * 10, 18, 22, h, KAS_PAT_INK);
        blob10(fb, g, j[J_W2][0] * 10, j[J_W2][1] * 10, 18, 22, h, KAS_PAT_INK);
        /* neck and head */
        stroke10(fb, g, j[J_N][0] * 10, j[J_N][1] * 10, hx, hy, dress == DRESS_COAT ? 80 : 36, 36, h);
        if (pose == POSE_LIE) blob10(fb, g, hx, hy, 62, 50, h, KAS_PAT_INK);
        else blob10(fb, g, hx, hy, 50, 62, h, KAS_PAT_INK);
    }
    /* Toward the glass: a pale oval for her face, nothing in it. Three-quarter:
     * a sliver of it on the side she faces. */
    if (pose != POSE_LIE && g->k >= 60) {
        if (facing == 3) blob10(fb, g, hx, hy - 16, 40, 50, 0, KAS_PAT_PAPER);
        else if (!front && g->k >= 110) blob10(fb, g, hx + 24, hy - 10, 20, 42, 0, KAS_PAT_PAPER);
    } else if (pose == POSE_LIE && facing == 3 && g->k >= 60) {
        blob10(fb, g, hx + 6, hy - 10, 40, 30, 0, KAS_PAT_PAPER);
    }
    /* the wrap's folds */
    if (pose == POSE_COVERED && g->k >= 80) {
        kas_pt a = fpt10(g, -100, 700), b = fpt10(g, 90, 560), c = fpt10(g, -90, 520), d = fpt10(g, 80, 400);
        kas_line(fb, a.x, a.y, b.x, b.y, 0);
        kas_line(fb, c.x, c.y, d.x, d.y, 0);
    }
}

/* ---- Rooms ----------------------------------------------------------------- */

static int32_t frost_pat(const rc *r)
{
    return KAS_PAT(KAS_PAT_FROST, r->frost) | KAS_PAT_OVER;
}

/* concrete formwork: joints and tie holes on a wall plane */
static void formwork_z(rc *r, int32_t x0, int32_t x1, int32_t h, int32_t z)
{
    int32_t x, y, pw = h > 400 ? 240 : 120;
    for (y = 100; y < h; y += 100) line3(r, V(x0, y, z), V(x1, y, z), 1);
    for (x = x0 + pw; x < x1; x += pw) line3(r, V(x, 0, z), V(x, h, z), 1);
    if (h > 400) return;
    for (x = x0 + 30; x < x1; x += 60)
        for (y = 50; y < h; y += 100) {
            kas_pt p;
            if (proj(&r->k, V(x, y, z), &p, 0)) kas_disc(r->fb, p.x, p.y, 1, P_BLACK);
        }
}

static void formwork_x(rc *r, int32_t z0, int32_t z1, int32_t h, int32_t x)
{
    int32_t z, y, pw = h > 400 ? 240 : 120;
    for (y = 100; y < h; y += 100) line3(r, V(x, y, z0), V(x, y, z1), 1);
    for (z = z0 + pw; z < z1; z += pw) line3(r, V(x, 0, z), V(x, h, z), 1);
    if (h > 400) return;
    for (z = z0 + 30; z < z1; z += 60)
        for (y = 50; y < h; y += 100) {
            kas_pt p;
            if (proj(&r->k, V(x, y, z), &p, 0)) kas_disc(r->fb, p.x, p.y, 1, P_BLACK);
        }
}

static void tiles_z(rc *r, int32_t x0, int32_t x1, int32_t top, int32_t z)
{
    int32_t x, y;
    for (y = 20; y < top; y += 20) line3(r, V(x0, y, z), V(x1, y, z), 1);
    for (x = x0 + 20; x < x1; x += 20) line3(r, V(x, 0, z), V(x, top, z), 1);
    line3(r, V(x0, top, z), V(x1, top, z), 2);
}

static void tiles_x(rc *r, int32_t z0, int32_t z1, int32_t top, int32_t x)
{
    int32_t z, y;
    for (y = 20; y < top; y += 20) line3(r, V(x, y, z0), V(x, y, z1), 1);
    for (z = z0 + 20; z < z1; z += 20) line3(r, V(x, 0, z), V(x, top, z), 1);
    line3(r, V(x, top, z0), V(x, top, z1), 2);
}

/* A box room 0..w, 0..h, 0..d with its walls culled by which side the eye is
 * on. When the eye is outside the front wall (a lens set back in it) the room
 * runs on past it, so the side walls and floor reach the frame's edges.
 * tiled: walls tiled to that height (0 = bare formwork concrete). */
static void shell(rc *r, int32_t w, int32_t h, int32_t d, int32_t tiled)
{
    const cam *k = &r->k;
    int32_t x, z, z0 = k->z < 0 ? k->z - 400 : 0;
    int32_t j = (w > 500 || d > 600) ? 300 : 150;   /* floor slab joints; fewer in big rooms */
    if (k->y < h) quad3(r, V(0, h, z0), V(w, h, z0), V(w, h, d), V(0, h, d), P_CEIL, 2);
    if (k->z < d) {
        quad3(r, V(0, 0, d), V(w, 0, d), V(w, h, d), V(0, h, d), P_WALL, 2);
        if (tiled) tiles_z(r, 0, w, tiled, d); else formwork_z(r, 0, w, h, d);
    }
    if (k->z > 0) {
        quad3(r, V(0, 0, 0), V(w, 0, 0), V(w, h, 0), V(0, h, 0), P_WALL, 2);
        if (tiled) tiles_z(r, 0, w, tiled, 0); else formwork_z(r, 0, w, h, 0);
    }
    if (k->x > 0) {
        quad3(r, V(0, 0, z0), V(0, 0, d), V(0, h, d), V(0, h, z0), P_WALL, 2);
        if (tiled) tiles_x(r, z0, d, tiled, 0); else formwork_x(r, z0, d, h, 0);
    }
    if (k->x < w) {
        quad3(r, V(w, 0, z0), V(w, 0, d), V(w, h, d), V(w, h, z0), P_WALL, 2);
        if (tiled) tiles_x(r, z0, d, tiled, w); else formwork_x(r, z0, d, h, w);
    }
    quad3(r, V(0, 0, z0), V(w, 0, z0), V(w, 0, d), V(0, 0, d), P_FLOOR, 2);
    for (x = j; x < w; x += j) line3(r, V(x, 0, z0), V(x, 0, d), 1);
    for (z = j; z < d; z += j) line3(r, V(0, 0, z), V(w, 0, z), 1);
}

/* A door in a wall facing -z (in the back wall at z), x0..x1, height hgt. */
static void door_z(rc *r, int32_t x0, int32_t x1, int32_t hgt, int32_t z, int pat)
{
    quad3(r, V(x0 - 8, 0, z), V(x1 + 8, 0, z), V(x1 + 8, hgt + 8, z), V(x0 - 8, hgt + 8, z), P_WHITE, 2);
    quad3(r, V(x0, 0, z), V(x1, 0, z), V(x1, hgt, z), V(x0, hgt, z), pat, 2);
    line3(r, V(x1 - 14, hgt / 2 - 6, z), V(x1 - 14, hgt / 2 + 14, z), 3);
}

/* A door in a wall facing +x (the left wall, x = xw), z0..z1. */
static void door_x(rc *r, int32_t z0, int32_t z1, int32_t hgt, int32_t xw, int pat)
{
    quad3(r, V(xw, 0, z0 - 8), V(xw, 0, z1 + 8), V(xw, hgt + 8, z1 + 8), V(xw, hgt + 8, z0 - 8), P_WHITE, 2);
    quad3(r, V(xw, 0, z0), V(xw, 0, z1), V(xw, hgt, z1), V(xw, hgt, z0), pat, 2);
    line3(r, V(xw, hgt / 2 - 6, z0 + 14), V(xw, hgt / 2 + 14, z0 + 14), 3);
}

static void pipe_run(rc *r, v3 a, v3 b, int32_t rad)
{
    /* a pipe drawn as two edge lines and a few collars, for runs along walls */
    line3(r, V(a.x, a.y + rad, a.z), V(b.x, b.y + rad, b.z), 1);
    line3(r, V(a.x, a.y - rad, a.z), V(b.x, b.y - rad, b.z), 1);
    line3(r, a, b, 1);
}

/* ---- The sixteen places: anchors and cameras ---------------------------------- */

static void anchors_default(anchors *a)
{
    a->door = V(0, 0, 0); a->door_w = 80;
    a->peg = a->stamp = a->tally = a->tally_o = a->glass = a->lamp = a->tap = V(0, 0, 0);
    a->tap_to = 0;
    a->spot = a->crouch = a->seat = a->focus = V(0, 0, 0);
    a->lie_dx = 1024; a->lie_dz = 0;
    a->her_face = 0; a->has_near = 0;
}

/* Sets the stand camera (the wide view from a high corner) and the anchors. */
static void place_setup(rc *r, int place)
{
    anchors *a = &r->a;
    cam *k = &r->k;
    anchors_default(a);
    switch (place) {
    case P_WAKE_ROOM:
        cam_set(k, 50, 250, -70, 10, 400, 310, -10);
        a->door = V(85, 0, 420); a->door_w = 76;
        a->peg = V(152, 160, 419);
        a->stamp = V(250, 205, 419);   /* low enough that the stand view does not clip it */
        a->tally = V(200, 128, 419);
        a->tally_o = V(1, 120, 120);
        a->glass = V(360, 170, 419);
        a->lamp = V(150, 38, 392);
        a->tap = V(399, 120, 300); a->tap_to = 0;
        a->spot = V(230, 0, 260);
        a->crouch = V(300, 0, 300);
        a->seat = V(255, 46, 382);
        a->lie_dx = 1024; a->lie_dz = 0;
        a->focus = V(290, 50, 382);
        break;
    case P_ROUND:
        cam_set(k, 760, 235, -160, 10, 360, 330, 60);
        a->door = V(0, 0, 0); a->door_w = 90;   /* set by the corridor below */
        a->stamp = V(0, 0, 0);
        a->spot = V(737, 0, 165);   /* between doors 02 and 03, clear of the chalk */
        a->crouch = V(700, 0, 200);
        a->seat = V(700, 0, 240);
        a->focus = V(740, 90, 300);
        a->lamp = V(760, 0, 240);
        a->tap = V(900, 240, 380); a->tap_to = 0;
        break;
    case P_COLD_LOCK:
        cam_set(k, 30, 240, -80, 8, 400, 330, 0);
        a->door = V(170, 0, 440); a->door_w = 140;
        a->peg = V(359, 170, 130);
        a->stamp = V(60, 225, 439);
        a->tally = V(300, 125, 439);
        a->tally_o = V(40, 110, 439);
        a->glass = V(330, 235, 439);
        a->lamp = V(260, 0, 300);
        a->tap = V(250, 250, 300); a->tap_to = 0;
        a->spot = V(200, 0, 280);
        a->crouch = V(170, 0, 360);
        a->seat = V(320, 45, 250); a->lie_dx = 0; a->lie_dz = 1024;
        a->focus = V(170, 110, 420);
        break;
    case P_BERTH_HALL:
        cam_set(k, 40, 380, -80, 16, 380, 260, -10);
        a->door = V(1000, 0, 999); a->door_w = 120;
        a->stamp = V(200, 330, 999);
        a->tally = V(860, 130, 999);
        a->tally_o = V(1, 140, 500);
        a->glass = V(1100, 330, 999);
        a->lamp = V(480, 0, 480);
        a->tap = V(700, 40, 700); a->tap_to = 0;
        a->spot = V(470, 0, 470);
        a->crouch = V(520, 0, 500);
        a->seat = V(590, 112, 640); a->lie_dx = 0; a->lie_dz = 1024;
        a->focus = V(590, 100, 640);
        break;
    case P_TAG_WALL:
        cam_set(k, 120, 220, -120, 6, 440, 360, 60);
        a->door = V(560, 0, 0); a->door_w = 90;
        a->stamp = V(80, 230, 359);
        a->tally = V(520, 120, 359);
        a->tally_o = V(30, 100, 359);
        a->glass = V(560, 245, 359);
        a->lamp = V(470, 0, 260);
        a->tap = V(500, 250, 300); a->tap_to = 0;
        a->spot = V(300, 0, 230);
        a->crouch = V(300, 0, 280);
        a->seat = V(120, 40, 220);
        a->focus = V(300, 150, 359);
        break;
    case P_WATCH_DESK:
        cam_set(k, 30, 235, -90, 10, 400, 330, 10);
        a->door = V(1, 0, 150); a->door_w = 80;
        a->stamp = V(1, 225, 260);
        a->tally = V(380, 110, 200);
        a->tally_o = V(1, 120, 60);
        a->glass = V(390, 240, 340);
        a->lamp = V(300, 80, 315);
        a->tap = V(350, 250, 200); a->tap_to = 0;
        a->spot = V(200, 0, 210);
        a->crouch = V(200, 0, 240);
        a->seat = V(200, 48, 225);
        a->focus = V(200, 90, 310);
        break;
    case P_WAKE_WARD:
        cam_set(k, 30, 245, -80, 10, 400, 330, 0);
        a->door = V(1, 0, 120); a->door_w = 90;
        a->stamp = V(250, 230, 449);
        a->tally = V(20, 100, 449);
        a->tally_o = V(1, 120, 300);
        a->glass = V(400, 235, 449);
        a->lamp = V(190, 0, 300);
        a->tap = V(430, 160, 330); a->tap_to = 0;
        a->spot = V(200, 0, 260);
        a->crouch = V(180, 0, 320);
        a->seat = V(105, 52, 300); a->lie_dx = 0; a->lie_dz = 1024;
        a->focus = V(250, 150, 449);
        break;
    case P_STORES:
        cam_set(k, 40, 270, -100, 12, 380, 320, 10);
        a->door = V(1, 0, 100); a->door_w = 90;
        a->stamp = V(300, 260, 699);
        a->tally = V(470, 150, 699);
        a->tally_o = V(1, 150, 400);
        a->glass = V(560, 270, 699);
        a->lamp = V(220, 0, 300);
        a->tap = V(560, 280, 300); a->tap_to = 0;
        a->spot = V(210, 0, 330);
        a->crouch = V(210, 0, 400);
        a->seat = V(140, 50, 160);
        a->focus = V(130, 100, 150);
        break;
    case P_WASH_ROOM:
        cam_set(k, 320, 240, -40, -10, 420, 470, -20);
        a->door = V(1, 0, 100); a->door_w = 80;
        a->peg = V(1, 160, 170);
        a->stamp = V(255, 186, 399);
        a->tally = V(310, 120, 399);
        a->tally_o = V(1, 120, 260);
        a->glass = V(200, 135, 399);
        a->lamp = V(40, 42, 190);
        a->tap = V(110, 98, 356); a->tap_to = 54;
        a->spot = V(170, 0, 305);
        a->crouch = V(170, 0, 312);
        a->seat = V(40, 42, 230); a->lie_dx = 0; a->lie_dz = 1024;
        a->focus = V(170, 90, 330);
        a->has_near = 1;
        break;
    case P_LOCKERS:
        cam_set(k, 30, 240, -90, 10, 400, 320, 0);
        a->door = V(1, 0, 120); a->door_w = 80;
        a->stamp = V(470, 225, 349);
        a->tally = V(450, 120, 349);
        a->tally_o = V(1, 120, 250);
        a->glass = V(30, 230, 349);
        a->lamp = V(260, 45, 200);
        a->tap = V(500, 250, 200); a->tap_to = 0;
        a->spot = V(230, 0, 260);
        a->crouch = V(330, 0, 270);
        a->seat = V(230, 45, 190);
        a->focus = V(330, 100, 320);
        break;
    case P_LAMP_ROOM:
        cam_set(k, 40, 230, -90, 12, 400, 320, 0);
        a->door = V(200, 0, 0); a->door_w = 90;
        a->stamp = V(390, 200, 449);
        a->tally = V(60, 120, 449);
        a->tally_o = V(1, 120, 200);
        a->glass = V(440, 215, 449);
        a->lamp = V(150, 0, 200);
        a->tap = V(250, 250, 250); a->tap_to = 0;
        a->spot = V(170, 0, 190);
        a->crouch = V(200, 0, 220);
        a->seat = V(160, 20, 120);
        a->focus = V(250, 110, 280);
        break;
    case P_BRINE_GALLERY:
        cam_set(k, 260, 240, -100, -4, 380, 400, 20);
        a->door = V(200, 0, 1599); a->door_w = 90;
        a->stamp = V(300, 230, 200);
        a->tally = V(399, 120, 120);
        a->tally_o = V(399, 140, 300);
        a->glass = V(200, 250, 1599);
        a->lamp = V(190, 0, 360);
        a->tap = V(62, 40, 700); a->tap_to = 0;
        a->spot = V(180, 0, 520);
        a->crouch = V(120, 0, 740);
        a->seat = V(200, 0, 300);
        a->focus = V(60, 90, 800);
        break;
    case P_PARTS_CAGE:
        cam_set(k, 30, 240, -90, 12, 400, 320, 0);
        a->door = V(1, 0, 120); a->door_w = 80;
        a->stamp = V(120, 225, 449);
        a->tally = V(30, 120, 449);
        a->tally_o = V(1, 120, 300);
        a->glass = V(60, 245, 449);
        a->lamp = V(170, 0, 260);
        a->tap = V(420, 250, 200); a->tap_to = 0;
        a->spot = V(170, 0, 260);
        a->crouch = V(200, 0, 300);
        a->seat = V(150, 40, 200);
        a->focus = V(380, 120, 330);
        break;
    case P_STAIR_HEAD:
        cam_set(k, 60, 330, -40, 10, 400, 320, -170);
        a->door = V(1, 0, 120); a->door_w = 80;
        a->stamp = V(120, 200, 499);
        a->tally = V(380, 120, 499);
        a->tally_o = V(1, 120, 300);
        a->glass = V(440, 215, 499);
        a->lamp = V(110, 0, 200);
        a->tap = V(240, 0, 300); a->tap_to = -150;
        a->spot = V(110, 0, 260);
        a->crouch = V(240, -132, 294);   /* down on the sixth step, at the plug */
        a->seat = V(110, 0, 200);
        a->focus = V(240, -120, 340);
        break;
    case P_TRUNK_DOOR:
        cam_set(k, 40, 230, -100, 8, 420, 330, 10);
        a->door = V(250, 0, 399); a->door_w = 200;
        a->stamp = V(60, 225, 399);
        a->tally = V(390, 120, 399);
        a->tally_o = V(400, 110, 399);
        a->glass = V(430, 240, 399);
        a->lamp = V(170, 0, 250);
        a->tap = V(150, 250, 250); a->tap_to = 0;
        a->spot = V(230, 0, 300);
        a->crouch = V(250, 0, 350);
        a->seat = V(180, 0, 240);
        a->focus = V(250, 140, 399);
        break;
    case P_DUCT_MOUTH:
    default:
        cam_set(k, 40, 210, -40, 4, 420, 300, 30);
        a->door = V(130, 0, 419); a->door_w = 150;
        a->stamp = V(230, 150, 419);
        a->tally = V(20, 120, 419);
        a->tally_o = V(279, 110, 300);
        a->glass = V(240, 195, 419);
        a->lamp = V(170, 0, 300);
        a->tap = V(200, 220, 300); a->tap_to = 0;
        a->spot = V(150, 0, 270);
        a->crouch = V(130, 0, 330);
        a->seat = V(130, 0, 300);
        a->focus = V(130, 50, 410);
        break;
    }
}

/* the near glass, for places that have one of their own */
static void place_near(rc *r, int place)
{
    if (place == P_WASH_ROOM) {
        /* set into the tiles above the trough, looking back across it at her */
        cam_set(&r->k, 190, 130, 440, 128, 380, 400, 150);
        r->k.near = 44;
    }
}

/* ---- The places' furniture ------------------------------------------------------ */

static void wake_room(rc *r, int layer)
{
    if (layer) return;
    shell(r, 420, 270, 420, 140);
    door_z(r, 47, 123, 200, 419, P_DOOR);                 /* the wash-room door */
    /* louvres in the wash-room door */
    {
        int32_t y;
        for (y = 18; y < 58; y += 9) line3(r, V(57, y, 418), V(113, y, 418), 1);
    }
    door_x(r, 150, 236, 205, 1, P_DOOR);                  /* to the Round */
    /* the bench she sleeps on, along the back wall */
    floor_shadow(r, 170, 330, 410, 345);
    box(r, 170, 0, 345, 418, 44, 419, P_WHITE, P_SIDE, P_MID, 2);
    box(r, 176, 44, 350, 412, 54, 415, P_WHITE, P_SIDE, P_WHITE, 1);    /* mattress */
    box(r, 360, 54, 352, 408, 66, 412, P_WHITE, P_SIDE, P_WHITE, 1);    /* folded blanket */
    /* locker on the right wall */
    floor_shadow(r, 330, 100, 360, 200);
    box(r, 360, 0, 110, 419, 190, 200, P_SIDE, P_SIDE, P_MID, 2);
    {
        int32_t y;
        for (y = 150; y < 180; y += 8) line3(r, V(359, y, 130), V(359, y, 180), 1);
        line3(r, V(359, 90, 186), V(359, 115, 186), 3);
    }
    /* crate by the bench foot */
    box(r, 120, 0, 372, 165, 36, 416, P_WHITE, P_SIDE, P_SIDE, 2);
    /* floor drain */
    disc3(r, V(220, 0, 230), 1, 22, P_MID, 2);
    {
        int32_t x;
        for (x = 204; x <= 236; x += 8) line3(r, V(x, 0, 214), V(x, 0, 246), 1);
    }
    /* a mug on the crate */
    cyl(r, V(132, 36, 388), 1, 10, 4, P_WHITE, P_MID, 1);
}

/* the Round: a corridor bending right around the Trunk */
static v3 round_pt(int32_t rad, int32_t ang, int32_t y)
{
    /* circle centre at (760 + 750, 0, 0): the corridor starts along +z at x 760 */
    return V(1510 - rad * kas_icos(ang) / 1024, y, rad * kas_isin(ang) / 1024);
}

static void the_round(rc *r, int layer)
{
    int32_t i, ri = 600, ro = 900, h = 260;
    if (layer) return;
    for (i = 13; i >= -4; i--) {
        int32_t a0 = i * 6, a1 = i * 6 + 6;
        v3 i0 = round_pt(ri, a0, 0), i1 = round_pt(ri, a1, 0);
        v3 o0 = round_pt(ro, a0, 0), o1 = round_pt(ro, a1, 0);
        v3 i0h = round_pt(ri, a0, h), i1h = round_pt(ri, a1, h);
        v3 o0h = round_pt(ro, a0, h), o1h = round_pt(ro, a1, h);
        quad3(r, i0h, i1h, o1h, o0h, P_CEIL, 1);
        quad3(r, o0, o1, o1h, o0h, P_WALL, 2);         /* outer wall, doors in it */
        quad3(r, i0, i1, i1h, i0h, P_WALL, 2);         /* the Trunk's curved wall */
        line3(r, round_pt(ri, a0, 120), round_pt(ri, a1, 120), 1);
        line3(r, round_pt(ri, a0, 40), round_pt(ri, a1, 40), 1);
        line3(r, round_pt(ri - 1, a0 + 3, 0), round_pt(ri - 1, a0 + 3, h), 1);
        quad3(r, i0, i1, o1, o0, P_FLOOR, 2);
        dash3(r, round_pt(750, a0, 0), round_pt(750, a1, 0), 6, 6);
        /* pipe along the outer wall top */
        line3(r, round_pt(ro - 15, a0, 235), round_pt(ro - 15, a1, 235), 3);
        line3(r, round_pt(ro - 15, a0, 215), round_pt(ro - 15, a1, 215), 2);
        if (i % 2 == 1 && i >= 1 && i <= 11) {
            int32_t ad = i * 6 + 3;
            char num[3];
            v3 d0 = round_pt(ro - 2, ad - 2, 0), d1 = round_pt(ro - 2, ad + 2, 0);
            v3 d1h = round_pt(ro - 2, ad + 2, 205), d0h = round_pt(ro - 2, ad - 2, 205);
            quad3(r, d0, d1, d1h, d0h, P_DOOR, 2);
            line3(r, round_pt(ro - 3, ad + 1, 95), round_pt(ro - 3, ad + 1, 120), 3);
            num[0] = '0'; num[1] = (char)('2' + (i - 1) / 2); num[2] = 0;
            stamp3(r, round_pt(ro - 3, ad, 232), num);
            if (r->sc->fx & FX_CHALK) chalk(r, round_pt(ro - 3, ad, 140));
        }
    }
    /* the door nearest is the one that matters */
    r->a.door = round_pt(ro - 6, 21, 0);
    r->a.stamp = round_pt(ri + 3, 27, 200);
    r->a.tally = round_pt(ri + 3, 15, 130);
    r->a.tally_o = round_pt(ri + 3, 36, 120);
    r->a.glass = round_pt(ro - 3, 50, 240);
    r->a.peg = round_pt(ro - 3, 26, 165);
}

static void cold_lock(rc *r, int layer)
{
    int32_t i;
    if (layer) return;
    shell(r, 360, 270, 440, 0);
    /* hazard bands round the inner door */
    quad3(r, V(70, 0, 439), V(270, 0, 439), V(270, 240, 439), V(70, 240, 439),
          KAS_PAT(KAS_PAT_SHADOW, 4), 2);
    /* the inner door: round-cornered, thick, a wheel */
    {
        v3 d[8];
        d[0] = V(105, 10, 438); d[1] = V(235, 10, 438); d[2] = V(245, 20, 438);
        d[3] = V(245, 200, 438); d[4] = V(235, 215, 438); d[5] = V(105, 215, 438);
        d[6] = V(95, 200, 438); d[7] = V(95, 20, 438);
        poly3(r, d, 8, P_DOOR, 3);
    }
    disc3(r, V(170, 112, 437), 2, 38, P_WHITE, 3);
    disc3(r, V(170, 112, 436), 2, 9, P_BLACK, 1);
    for (i = 0; i < 6; i++) {
        int32_t a = i * 43;
        line3(r, V(170, 112, 436), V(170 + 36 * kas_icos(a) / 1024, 112 + 36 * kas_isin(a) / 1024, 436), 3);
    }
    quad3(r, V(95, 20, 437), V(245, 20, 437), V(245, 34, 437), V(95, 34, 437), frost_pat(r), 0);
    /* the outer door, open against the left wall, very thick */
    box(r, 1, 0, 40, 34, 215, 170, P_WHITE, P_DOOR, P_SIDE, 2);
    /* fourteen pegs on the right wall, a bench under them */
    box(r, 300, 0, 60, 359, 44, 400, P_WHITE, P_SIDE, P_MID, 2);
    for (i = 0; i < 14; i++) {
        v3 peg = V(359, 170, 70 + i * 24);
        if (i == 0 || i == 1 || i == 3 || i == 6 || i == 7 || i == 10) {
            kas_pt p;
            int32_t d;
            if (proj(&r->k, peg, &p, &d)) coat_on_peg(r->fb, p.x, p.y, r->k.f * 70 / d);
        } else peg3(r, peg);
    }
    /* floor grating */
    {
        int32_t z;
        for (z = 60; z < 430; z += 12) line3(r, V(80, 1, z), V(260, 1, z), 1);
        quad3(r, V(80, 1, 60), V(260, 1, 60), V(260, 1, 430), V(80, 1, 430), P_NONE, 2);
    }
    r->a.peg = V(359, 170, 70 + 2 * 24);
}

/* a berth: plinth, capsule with a window in its lid; open (gutted, the lid
 * standing up) or, for hers, the lid ajar */
static void berth(rc *r, int32_t cx, int32_t cz, int32_t turn, int open, int hers, int num)
{
    int32_t c = kas_icos(turn), s = kas_isin(turn);
    char tag[3];
    obox(r, cx, cz, 62, 118, 0, 45, turn, P_WHITE, P_SIDE, P_MID, 2);
    /* frosted, the shell is white under the frost; bare, a light grey */
    obox(r, cx, cz, 56, 110, 45, 112, turn, open ? P_DARK : P_WHITE, r->frost > 6 ? P_WHITE : P_SIDE,
         P_WHITE, 3);
    if (r->frost > 0)
        obox(r, cx, cz, 56, 110, 45, 112, turn, frost_pat(r), frost_pat(r), frost_pat(r), 0);
    /* a band round the capsule */
    {
        v3 q[2];
        q[0] = V(cx + (-56 * c - (-110) * s) / 1024, 80, cz + (-56 * s + (-110) * c) / 1024);
        q[1] = V(cx + (56 * c - (-110) * s) / 1024, 80, cz + (56 * s + (-110) * c) / 1024);
        line3(r, q[0], q[1], 1);
    }
    if (open) {
        /* the lid stands up at the head end (local z = +116) */
        obox(r, cx - (116 * s) / 1024, cz + (116 * c) / 1024, 56, 6, 112, 230, turn,
             P_WHITE, P_SIDE, P_SIDE, 2);
        disc3(r, V(cx - (116 * s) / 1024, 175, cz + (110 * c) / 1024), 2, 18, P_MID, 1);
    } else if (hers) {
        /* ajar: the lid lifted a hand's width along one side */
        v3 q[4];
        int32_t lx[4] = { -58, 58, 58, -58 }, lz[4] = { -112, -112, 112, 112 };
        int32_t ly[4] = { 114, 146, 146, 114 };
        int i;
        for (i = 0; i < 4; i++)
            q[i] = V(cx + (lx[i] * c - lz[i] * s) / 1024, ly[i], cz + (lx[i] * s + lz[i] * c) / 1024);
        poly3(r, q, 4, P_WHITE, 3);
        line3(r, q[0], q[3], 4);
        disc3(r, V(cx, 131, cz), 1, 26, P_MID, 1);
        if (r->frost > 0) poly3(r, q, 4, frost_pat(r), 0);
    }
    /* the brass disc on the plinth's face */
    {
        v3 f = V(cx + (119 * s) / 1024, 24, cz - (119 * c) / 1024);
        kas_pt p;
        int32_t d;
        if (proj(&r->k, f, &p, &d)) {
            int32_t rr = imax(r->k.f * 9 / d, 3);
            kas_disc(r->fb, p.x, p.y, rr, KAS_PAT(KAS_PAT_GREY, 22));
            kas_circle(r->fb, p.x, p.y, rr, 1);
            if (rr >= 8) {
                tag[0] = (char)('0' + num / 10); tag[1] = (char)('0' + num % 10); tag[2] = 0;
                kas_text(r->fb, p.x - 5, p.y - 5, tag, -1, 1, 1, KAS_TEXT_PLAIN, 0);
            }
        }
    }
}

static void berth_hall(rc *r, int layer)
{
    int32_t i;
    if (layer) return;
    shell(r, 1200, 480, 1000, 0);
    /* ribs across the ceiling */
    for (i = 100; i < 1000; i += 220) {
        line3(r, V(0, 470, i), V(1200, 470, i), 3);
        line3(r, V(1200, 470, i), V(1200, 0, i), 2);
    }
    /* the watch desk's glass, high in the back wall */
    quad3(r, V(420, 280, 999), V(800, 280, 999), V(800, 380, 999), V(420, 380, 999), P_DEEP, 3);
    line3(r, V(460, 290, 998), V(520, 370, 998), 1);
    line3(r, V(480, 290, 998), V(540, 370, 998), 1);
    line3(r, V(610, 280, 998), V(610, 380, 998), 3);
    /* five berths of the fourteen, on a curve that recedes to the right */
    for (i = 0; i < 5; i++) {
        static const int16_t bx[5] = { 1040, 810, 590, 380, 180 };
        static const int16_t bz[5] = { 760, 720, 640, 520, 370 };
        static const int8_t bt[5] = { 10, 5, 0, -6, -12 };
        static const int8_t bn[5] = { 13, 11, 9, 7, 5 };
        int hers = bn[i] == 9;
        floor_shadow(r, bx[i] - 70, bz[i] + 110, bx[i] + 70, bz[i] + 190);
        line3(r, V(bx[i], 1, bz[i] + 120), V(bx[i], 1, 999), 2);
        berth(r, bx[i], bz[i], bt[i], !hers, hers, bn[i]);
        if (r->wet > 0) puddle3(r, V(bx[i] + 80, 0, bz[i] - 150), r->wet * 3);
    }
}

static void tag_wall(rc *r, int layer)
{
    int32_t i;
    if (layer) return;
    shell(r, 640, 280, 360, 0);
    /* the board */
    quad3(r, V(120, 40, 358), V(520, 40, 358), V(520, 240, 358), V(120, 240, 358), P_WHITE, 3);
    line3(r, V(250, 50, 357), V(250, 230, 357), 2);
    stamp3(r, V(185, 218, 357), "HELD");
    stamp3(r, V(385, 218, 357), "RELEASED");
    /* hooks and discs: 09 held, thirteen released, a fifteenth hook apart */
    for (i = 0; i < 14; i++) {
        int32_t x, y, held = i == 8;
        v3 hook;
        kas_pt p;
        int32_t d;
        if (held) { x = 185; y = 165; }
        else {
            int32_t k = i < 8 ? i : i - 1;
            x = 290 + (k % 5) * 46; y = 175 - (k / 5) * 48;
        }
        hook = V(x, y, 357);
        if (!proj(&r->k, hook, &p, &d)) continue;
        {
            int32_t u = r->k.f * 100 / d;
            int32_t rr = imax(u * 11 / 100, 3);
            kas_line_thick(r->fb, p.x, p.y, p.x, p.y + rr / 2, 2, 1);
            kas_disc(r->fb, p.x, p.y + rr + rr / 2, rr, KAS_PAT(KAS_PAT_GREY, held ? 40 : 18));
            kas_circle(r->fb, p.x, p.y + rr + rr / 2, rr, 1);
            kas_disc(r->fb, p.x, p.y + rr / 2 + 2, imax(rr / 5, 1), P_WHITE);
        }
    }
    /* empty hooks in HELD */
    for (i = 0; i < 4; i++) {
        kas_pt p;
        if (proj(&r->k, V(160 + (i % 2) * 50, 115 - (i / 2) * 40, 357), &p, 0))
            kas_line_thick(r->fb, p.x, p.y, p.x, p.y + 5, 2, 1);
    }
    /* the fifteenth hook, unlabelled, below the board */
    {
        kas_pt p;
        int32_t d;
        if (proj(&r->k, V(320, 26, 357), &p, &d)) {
            int32_t rr = imax(r->k.f * 11 / d, 3);
            kas_line_thick(r->fb, p.x - rr * 2, p.y - rr, p.x + rr * 2, p.y - rr, 2, 1);
            kas_line_thick(r->fb, p.x, p.y - rr, p.x, p.y, 2, 1);
            kas_disc(r->fb, p.x, p.y + rr, rr, KAS_PAT(KAS_PAT_GREY, 30));
            kas_circle(r->fb, p.x, p.y + rr, rr, 1);
        }
    }
    /* a bench along the left */
    box(r, 40, 0, 180, 200, 40, 260, P_WHITE, P_SIDE, P_MID, 2);
}

static void watch_desk(rc *r, int layer)
{
    if (layer) return;
    shell(r, 420, 260, 360, 0);
    /* the glass onto the hall, the berths small beyond it */
    quad3(r, V(30, 100, 359), V(390, 100, 359), V(390, 235, 359), V(30, 235, 359), P_DEEP, 4);
    {
        int32_t i;
        for (i = 0; i < 5; i++) {
            kas_pt p;
            if (proj(&r->k, V(70 + i * 70, 128 + (i % 2) * 6, 359), &p, 0)) {
                int32_t u = r->k.f * 100 / 470;
                kas_rect_fill(r->fb, p.x - u * 22 / 100, p.y - u * 8 / 100, p.x + u * 22 / 100,
                              p.y + u * 6 / 100, P_WHITE);
                kas_rect_fill(r->fb, p.x - u * 25 / 100, p.y + u * 6 / 100, p.x + u * 25 / 100,
                              p.y + u * 14 / 100, KAS_PAT(KAS_PAT_GREY, 20));
            }
        }
        line3(r, V(60, 225, 358), V(140, 110, 358), 1);
        line3(r, V(80, 225, 358), V(160, 110, 358), 1);
        line3(r, V(210, 100, 358), V(210, 235, 358), 3);    /* mullion */
    }
    /* the desk */
    floor_shadow(r, 50, 340, 370, 358);
    box(r, 50, 70, 270, 370, 80, 358, P_WHITE, P_SIDE, P_SIDE, 2);
    box(r, 55, 0, 300, 75, 70, 350, P_NONE, P_MID, P_MID, 2);
    box(r, 345, 0, 300, 365, 70, 350, P_NONE, P_MID, P_MID, 2);
    /* the watch book, open */
    quad3(r, V(150, 81, 285), V(200, 82, 283), V(200, 82, 320), V(150, 81, 322), P_WHITE, 1);
    quad3(r, V(200, 82, 283), V(250, 81, 285), V(250, 81, 322), V(200, 82, 320), P_WHITE, 1);
    {
        int32_t z;
        for (z = 292; z < 318; z += 6) {
            line3(r, V(156, 81, z), V(195, 82, z), 1);
            line3(r, V(205, 82, z), V(244, 81, z), 1);
        }
    }
    /* desk lamp */
    cyl(r, V(320, 80, 320), 1, 4, 10, P_MID, P_MID, 1);
    line3(r, V(320, 84, 320), V(300, 130, 320), 3);
    line3(r, V(300, 130, 320), V(270, 120, 315), 3);
    /* the chair */
    box(r, 170, 44, 190, 230, 50, 245, P_WHITE, P_SIDE, P_SIDE, 2);
    box(r, 170, 50, 186, 230, 105, 192, P_WHITE, P_SIDE, P_MID, 2);
    line3(r, V(175, 0, 194), V(175, 44, 194), 2);
    line3(r, V(225, 0, 194), V(225, 44, 194), 2);
    line3(r, V(175, 0, 240), V(175, 44, 240), 2);
    line3(r, V(225, 0, 240), V(225, 44, 240), 2);
    door_x(r, 110, 190, 205, 1, P_DOOR);
}

static void cot(rc *r, int32_t x0, int32_t z0)
{
    int32_t x1 = x0 + 90, z1 = z0 + 200;
    line3(r, V(x0 + 5, 0, z0 + 5), V(x0 + 5, 45, z0 + 5), 2);
    line3(r, V(x1 - 5, 0, z0 + 5), V(x1 - 5, 45, z0 + 5), 2);
    line3(r, V(x0 + 5, 0, z1 - 5), V(x0 + 5, 45, z1 - 5), 2);
    line3(r, V(x1 - 5, 0, z1 - 5), V(x1 - 5, 45, z1 - 5), 2);
    box(r, x0, 45, z0, x1, 55, z1, P_WHITE, P_SIDE, P_SIDE, 2);
    box(r, x0 + 10, 55, z1 - 50, x1 - 10, 65, z1 - 8, P_WHITE, P_SIDE, P_WHITE, 1);   /* pillow */
    box(r, x0, 45, z1 - 4, x1, 100, z1, P_WHITE, P_SIDE, P_SIDE, 2);                  /* head rail */
}

static void wake_ward(rc *r, int layer)
{
    if (layer) return;
    shell(r, 500, 270, 450, 150);
    floor_shadow(r, 40, 230, 140, 450);
    cot(r, 50, 240);
    floor_shadow(r, 230, 230, 330, 450);
    cot(r, 240, 240);
    /* the steriliser on its stand by the right wall */
    line3(r, V(405, 0, 320), V(405, 70, 320), 2);
    line3(r, V(475, 0, 320), V(475, 70, 320), 2);
    line3(r, V(405, 0, 400), V(405, 70, 400), 2);
    box(r, 400, 70, 315, 480, 150, 405, P_WHITE, P_SIDE, P_MID, 2);
    disc3(r, V(399, 110, 360), 0, 24, P_DEEP, 2);
    disc3(r, V(398, 110, 360), 0, 7, P_WHITE, 1);
    /* the drip stand */
    line3(r, V(200, 0, 380), V(200, 190, 380), 2);
    line3(r, V(185, 190, 380), V(215, 190, 380), 2);
    /* the waking card on the wall */
    quad3(r, V(170, 140, 449), V(220, 140, 449), V(220, 195, 449), V(170, 195, 449), P_WHITE, 2);
    {
        int32_t y;
        for (y = 150; y < 190; y += 9) line3(r, V(176, y, 448), V(214, y, 448), 1);
        disc3(r, V(195, 192, 448), 2, 2, P_BLACK, 0);
    }
    door_x(r, 80, 160, 205, 1, P_DOOR);
}

static void rack(rc *r, int32_t x0, int32_t z0, int32_t z1, int tins)
{
    int32_t y, z, i;
    for (y = 40; y <= 200; y += 80)
        box(r, x0, y, z0, x0 + 60, y + 4, z1, P_WHITE, P_WHITE, P_WHITE, 1);
    for (z = z0; z <= z1; z += (z1 - z0) / 2) {
        line3(r, V(x0, 0, z), V(x0, 230, z), 2);
        line3(r, V(x0 + 60, 0, z), V(x0 + 60, 230, z), 2);
    }
    for (i = 0; i < tins; i++)
        cyl(r, V(x0 + 18 + (i % 2) * 22, 124, z0 + 40 + i * 26), 1, 14, 7, P_WHITE, P_SIDE, 1);
}

static void stores(rc *r, int layer)
{
    if (layer) return;
    shell(r, 640, 300, 700, 0);
    floor_shadow(r, 70, 150, 150, 640);
    rack(r, 80, 150, 610, 0);
    floor_shadow(r, 270, 150, 350, 640);
    rack(r, 280, 150, 610, 5);
    floor_shadow(r, 470, 150, 550, 640);
    rack(r, 480, 150, 610, 2);
    /* the ledger on a lectern near the door */
    line3(r, V(130, 0, 150), V(130, 95, 150), 3);
    quad3(r, V(105, 95, 135), V(155, 95, 135), V(155, 110, 170), V(105, 110, 170), P_WHITE, 2);
    line3(r, V(130, 95, 135), V(130, 110, 170), 1);
    door_x(r, 60, 140, 210, 1, P_DOOR);
}

static void wash_room(rc *r, int layer)
{
    if (layer == 0) {
        shell(r, 340, 260, 400, 160);
        /* a gutter along the front of the trough */
        quad3(r, V(40, 1, 300), V(300, 1, 300), V(300, 1, 318), V(40, 1, 318), P_DEEP, 1);
        /* the tap: a pipe down the back wall, a wheel, a spout */
        line3(r, V(110, 260, 399), V(110, 112, 399), 4);
        line3(r, V(110, 112, 399), V(110, 112, 356), 4);
        line3(r, V(110, 112, 356), V(110, 98, 356), 4);
        disc3(r, V(110, 150, 396), 2, 11, P_WHITE, 2);
        line3(r, V(99, 150, 395), V(121, 150, 395), 2);
        /* the near glass above the trough's end */
        if (r->view != V_NEAR) glass3(r, r->a.glass, 0);
        /* a low bench by the door, her things on it */
        box(r, 4, 0, 190, 64, 42, 300, P_WHITE, P_SIDE, P_MID, 2);
        door_x(r, 60, 140, 200, 1, P_DOOR);
        /* hook and cloth */
        line3(r, V(1, 160, 250), V(1, 160, 262), 3);
        quad3(r, V(2, 160, 246), V(2, 160, 266), V(2, 90, 270), V(2, 92, 242), P_SIDE, 1);
    }
    /* the trough: in front of her in the near glass, behind her otherwise */
    if (layer == (r->view == V_NEAR ? 1 : 0)) {
        floor_shadow(r, 40, 318, 300, 330);
        box(r, 40, 0, 330, 300, 60, 399, P_WHITE, P_SIDE, P_SIDE, 3);
        quad3(r, V(52, 60, 342), V(288, 60, 342), V(288, 60, 388), V(52, 60, 388), P_WATER, 2);
        line3(r, V(52, 52, 342), V(288, 52, 342), 1);   /* inner lip, for depth */
    }
}

static void lockers(rc *r, int layer)
{
    int32_t i;
    if (layer) return;
    shell(r, 560, 260, 350, 0);
    floor_shadow(r, 60, 290, 430, 300);
    for (i = 0; i < 6; i++) {
        int32_t x0 = 70 + i * 60, x1 = x0 + 58;
        int welded = i == 4;
        box(r, x0, 0, 290, x1, 195, 349, P_SIDE, P_SIDE, welded ? P_MID : P_DARK, 2);
        if (welded) {
            int32_t y;
            for (y = 10; y < 190; y += 10) {
                line3(r, V(x1 - 2, y, 289), V(x1 - 8, y + 5, 289), 2);
                line3(r, V(x1 - 8, y + 5, 289), V(x1 - 2, y + 10, 289), 2);
            }
            line3(r, V(x0 + 10, 160, 289), V(x0 + 45, 160, 289), 1);
            line3(r, V(x0 + 10, 165, 289), V(x0 + 45, 165, 289), 1);
        } else {
            /* the door swung open on its left hinge */
            quad3(r, V(x0, 2, 289), V(x0 - 30, 2, 240), V(x0 - 30, 192, 240), V(x0, 192, 289),
                  KAS_PAT(KAS_PAT_GREY, 30), 2);
            line3(r, V(x0 + 15, 140, 330), V(x0 + 45, 140, 330), 1);    /* a shelf inside */
        }
    }
    /* the bench in front */
    floor_shadow(r, 100, 190, 440, 230);
    box(r, 100, 0, 190, 440, 45, 225, P_WHITE, P_SIDE, P_MID, 2);
}

static void lamp_room(rc *r, int layer)
{
    int32_t i, lit, w = 500, h = 260, d = 450;
    int32_t z0 = r->k.z < 0 ? r->k.z - 400 : 0;
    int dark = KAS_PAT(KAS_PAT_GREY, 46);
    if (layer) return;
    /* no light of its own: dark walls, a dim floor */
    quad3(r, V(0, h, z0), V(w, h, z0), V(w, h, d), V(0, h, d), P_DEEP, 2);
    quad3(r, V(0, 0, d), V(w, 0, d), V(w, h, d), V(0, h, d), dark, 2);
    quad3(r, V(0, 0, z0), V(0, 0, d), V(0, h, d), V(0, h, z0), dark, 2);
    quad3(r, V(w, 0, z0), V(w, 0, d), V(w, h, d), V(w, h, z0), dark, 2);
    quad3(r, V(0, 0, z0), V(w, 0, z0), V(w, 0, d), V(0, 0, d), KAS_PAT(KAS_PAT_GREY, 28), 2);
    /* a different rod each time she steps over the sill */
    lit = (int32_t)(kas_hash2(r->sc->her_x + r->sc->tally_count, r->sc->pose) % 7u);
    for (i = 0; i < 7; i++) {
        int32_t a = 18 + i * 15;
        v3 from = V(250 + 50 * kas_icos(a) / 1024, 110 + (i % 2) * 20, 270 + 50 * kas_isin(a) / 1024);
        v3 to = V(250 + 520 * kas_icos(a) / 1024, 150 + (i % 3) * 30, 270 + 520 * kas_isin(a) / 1024);
        kas_pt p, q;
        to.x = iclamp(to.x, 0, w); to.z = iclamp(to.z, 0, d - 1);
        if (!proj(&r->k, from, &p, 0) || !proj(&r->k, to, &q, 0)) continue;
        if (i == lit) {
            kas_disc(r->fb, q.x, q.y, 34, KAS_PAT(KAS_PAT_GREY, 8));
            kas_line_thick(r->fb, p.x, p.y, q.x, q.y, 11, 0);
            kas_line(r->fb, p.x, p.y - 5, q.x, q.y - 5, 1);
            kas_line(r->fb, p.x, p.y + 5, q.x, q.y + 5, 1);
            kas_disc(r->fb, q.x, q.y, 14, P_WHITE);
            kas_circle(r->fb, q.x, q.y, 14, 1);
        } else {
            kas_line_thick(r->fb, p.x, p.y, q.x, q.y, 5, 0);
            kas_line(r->fb, p.x, p.y - 2, q.x, q.y - 2, 1);
            kas_line(r->fb, p.x, p.y + 2, q.x, q.y + 2, 1);
            kas_disc(r->fb, q.x, q.y, 5, P_WHITE);
            kas_circle(r->fb, q.x, q.y, 5, 1);
        }
    }
    /* the drum */
    cyl(r, V(250, 0, 270), 1, 160, 50, P_WHITE, P_SIDE, 3);
    for (i = 40; i < 160; i += 40) {
        v3 q[16], ring32[32];
        int k;
        ring(V(250, i, 270), 1, 50, ring32);
        for (k = 0; k < 16; k++) q[k] = ring32[k];   /* the front half */
        for (k = 0; k + 1 < 16; k++) line3(r, q[k], q[k + 1], 1);
    }
    /* the sill at the door */
    box(r, 60, 0, 20, 440, 18, 50, P_WHITE, P_SIDE, P_SIDE, 2);
}

static void brine_gallery(rc *r, int layer)
{
    int32_t i;
    if (layer) return;
    shell(r, 400, 280, 1600, 0);
    /* the main along the left wall */
    cyl(r, V(60, 60, 20), 2, 1570, 30, P_SIDE, P_MID, 2);
    for (i = 0; i < 14; i++) {
        int32_t z = 1500 - i * 105;
        int num = 14 - i;
        if (z < 60) continue;
        /* station: a riser and either a cap or the live valve */
        cyl(r, V(60, 90, z), 1, 50, 9, P_WHITE, P_SIDE, 1);
        if (num == 9) {
            disc3(r, V(60, 142, z), 1, 26, P_WHITE, 3);
            line3(r, V(34, 142, z), V(86, 142, z), 2);
            line3(r, V(60, 142, z - 26), V(60, 142, z + 26), 2);
            if (r->frost > 0) {
                kas_pt p;
                int32_t d;
                if (proj(&r->k, V(60, 120, z), &p, &d)) {
                    int32_t u = r->k.f * 100 / d;
                    kas_ellipse_fill(r->fb, p.x, p.y, u * (20 + r->frost) / 100, u * (30 + r->frost) / 100,
                                     KAS_PAT(KAS_PAT_FROST, 24) | KAS_PAT_OVER);
                    /* the hum */
                    kas_arc(r->fb, p.x, p.y - u * 30 / 100, u * 40 / 100, 224, 32, 1, 1);
                    kas_arc(r->fb, p.x, p.y - u * 30 / 100, u * 55 / 100, 224, 32, 1, 1);
                }
            }
        } else {
            box(r, 50, 140, z - 10, 70, 152, z + 10, P_MID, P_MID, P_MID, 1);
        }
        {
            char n[3];
            n[0] = (char)('0' + num / 10); n[1] = (char)('0' + num % 10); n[2] = 0;
            if (z < 900) stamp3(r, V(2, 200, z), n);
        }
    }
    /* drain channel down the middle */
    quad3(r, V(230, 1, 20), V(260, 1, 20), V(260, 1, 1590), V(230, 1, 1590), KAS_PAT(KAS_PAT_HSTRIPE, 3), 1);
    if (r->wet > 0) {
        puddle3(r, V(110, 0, 740), r->wet * 3);
        puddle3(r, V(130, 0, 420), r->wet * 2);
    }
}

static void parts_cage(rc *r, int layer)
{
    int32_t i, y;
    if (layer) return;
    shell(r, 560, 270, 450, 0);
    /* shelves inside the cage */
    for (y = 40; y <= 200; y += 60)
        box(r, 300, y, 300, 540, y + 4, 440, P_WHITE, P_SIDE, P_SIDE, 1);
    for (i = 0; i < 5; i++) {
        int32_t x = 310 + i * 46;
        box(r, x, 44, 330, x + 30, 70, 380, P_WHITE, P_SIDE, P_MID, 1);
        disc3(r, V(x + 15, 104, 360), 1, 16, P_NONE, 2);
        disc3(r, V(x + 15, 104, 360), 1, 8, P_NONE, 1);
        if (i % 2 == 0) cyl(r, V(x + 6, 164, 350), 0, 26, 14, P_WHITE, P_SIDE, 1);
        quad3(r, V(x + 4, 50, 329), V(x + 22, 50, 329), V(x + 22, 60, 329), V(x + 4, 60, 329), P_WHITE, 1);
    }
    /* the cage: mesh on posts, a door ajar */
    quad3(r, V(280, 0, 280), V(560, 0, 280), V(560, 240, 280), V(280, 240, 280), P_MESH, 2);
    quad3(r, V(280, 0, 280), V(280, 0, 449), V(280, 240, 449), V(280, 240, 280), P_MESH, 2);
    line3(r, V(280, 0, 280), V(280, 240, 280), 3);
    line3(r, V(560, 0, 280), V(560, 240, 280), 3);
    quad3(r, V(380, 0, 279), V(330, 0, 210), V(330, 200, 210), V(380, 200, 279), P_MESH, 2);
    /* a heap of parts outside */
    box(r, 120, 0, 330, 190, 30, 380, P_WHITE, P_SIDE, P_MID, 2);
    cyl(r, V(140, 30, 355), 0, 40, 12, P_WHITE, P_SIDE, 1);
}

static void stair_head(rc *r, int layer)
{
    int32_t i, w = 500, h = 300, d = 500;
    int32_t x0 = 160, x1 = 320, z0 = 150, z1 = 430;
    int32_t zf = r->k.z < 0 ? r->k.z - 400 : 0;
    if (layer) {
        /* the rail, in front of her when she is down on the steps */
        line3(r, V(x0, 100, z0), V(x1, 100, z0), 3);
        line3(r, V(x0, 100, z0), V(x0, 100, d), 3);
        line3(r, V(x1, 100, z0), V(x1, 100, d), 3);
        line3(r, V(x0, 50, z0), V(x1, 50, z0), 1);
        for (i = 0; i <= 2; i++) {
            line3(r, V(x0, 0, z0 + i * 130), V(x0, 100, z0 + i * 130), 3);
            line3(r, V(x1, 0, z0 + i * 130), V(x1, 100, z0 + i * 130), 3);
        }
        return;
    }
    /* walls and ceiling as usual; the floor has a hole for the stair */
    if (r->k.y < h) quad3(r, V(0, h, zf), V(w, h, zf), V(w, h, d), V(0, h, d), P_CEIL, 2);
    quad3(r, V(0, 0, d), V(w, 0, d), V(w, h, d), V(0, h, d), P_WALL, 2);
    formwork_z(r, 0, w, h, d);
    quad3(r, V(0, 0, zf), V(0, 0, d), V(0, h, d), V(0, h, zf), P_WALL, 2);
    formwork_x(r, zf, d, h, 0);
    quad3(r, V(w, 0, zf), V(w, 0, d), V(w, h, d), V(w, h, zf), P_WALL, 2);
    formwork_x(r, zf, d, h, w);
    /* the well: dark walls going down to the ice */
    quad3(r, V(x0, -320, z1), V(x1, -320, z1), V(x1, 0, z1), V(x0, 0, z1), P_DEEP, 1);
    quad3(r, V(x1, -320, z0), V(x1, -320, z1), V(x1, 0, z1), V(x1, 0, z0), P_DOOR, 1);
    quad3(r, V(x0, -320, z0), V(x0, -320, z1), V(x0, 0, z1), V(x0, 0, z0), P_DOOR, 1);
    /* ten steps down, the deepest first; ice fills the lowest while frost lasts */
    for (i = 9; i >= 0; i--) {
        int32_t y = -(i + 1) * 22, z = z0 + i * 26;
        int iced = i >= 10 - (r->frost + 3) / 4;
        quad3(r, V(x0, y, z), V(x1, y, z), V(x1, y + 22, z), V(x0, y + 22, z), iced ? P_WHITE : P_MID, 2);
        quad3(r, V(x0, y, z), V(x1, y, z), V(x1, y, z + 26), V(x0, y, z + 26), P_WHITE, 2);
        if (iced) {
            quad3(r, V(x0, y, z), V(x1, y, z), V(x1, y + 22, z), V(x0, y + 22, z),
                  KAS_PAT(KAS_PAT_FROST, 24) | KAS_PAT_OVER, 0);
            quad3(r, V(x0, y, z), V(x1, y, z), V(x1, y, z + 26), V(x0, y, z + 26),
                  KAS_PAT(KAS_PAT_FROST, 24) | KAS_PAT_OVER, 0);
        }
    }
    /* the plug of ice, and the tool bag frozen in it; thawed, a pool */
    if (r->frost > 0) {
        int32_t top = -200 + r->frost * 2;
        quad3(r, V(x0 + 2, top, z0 + 170), V(x1 - 2, top, z0 + 170), V(x1 - 2, top, z1 - 2),
              V(x0 + 2, top, z1 - 2), P_WHITE, 3);
        quad3(r, V(x0 + 2, top, z0 + 170), V(x1 - 2, top, z0 + 170), V(x1 - 2, top, z1 - 2),
              V(x0 + 2, top, z1 - 2), KAS_PAT(KAS_PAT_FROST, 24) | KAS_PAT_OVER, 0);
        line3(r, V(x0 + 20, top, z0 + 190), V(x0 + 70, top, z0 + 220), 2);
        line3(r, V(x0 + 70, top, z0 + 220), V(x0 + 55, top, z0 + 260), 2);
        line3(r, V(x0 + 90, top, z0 + 200), V(x1 - 10, top, z0 + 240), 1);
        box(r, x0 + 75, top - 10, z0 + 225, x0 + 120, top + 10, z0 + 255, P_DARK, P_DARK, P_DARK, 1);
        line3(r, V(x0 + 80, top + 10, z0 + 240), V(x0 + 115, top + 18, z0 + 240), 2);
    } else {
        quad3(r, V(x0 + 2, -196, z0 + 170), V(x1 - 2, -196, z0 + 170), V(x1 - 2, -196, z1 - 2),
              V(x0 + 2, -196, z1 - 2), P_WATER, 2);
    }
    /* the floor round the hole */
    quad3(r, V(0, 0, zf), V(w, 0, zf), V(w, 0, z0), V(0, 0, z0), P_FLOOR, 2);
    quad3(r, V(0, 0, z0), V(x0, 0, z0), V(x0, 0, d), V(0, 0, d), P_FLOOR, 2);
    quad3(r, V(x1, 0, z0), V(w, 0, z0), V(w, 0, d), V(x1, 0, d), P_FLOOR, 2);
    for (i = 150; i < w; i += 150) line3(r, V(i, 0, zf), V(i, 0, z0), 1);
    door_x(r, 80, 160, 205, 1, P_DOOR);
}

static void trunk_door(rc *r, int layer)
{
    int32_t i;
    if (layer) return;
    shell(r, 500, 270, 400, 0);
    quad3(r, V(110, 0, 399), V(390, 0, 399), V(390, 260, 399), V(110, 260, 399),
          KAS_PAT(KAS_PAT_SHADOW, 4), 2);
    {
        v3 d[8];
        d[0] = V(170, 6, 398); d[1] = V(330, 6, 398); d[2] = V(350, 26, 398); d[3] = V(350, 210, 398);
        d[4] = V(330, 232, 398); d[5] = V(170, 232, 398); d[6] = V(150, 210, 398); d[7] = V(150, 26, 398);
        poly3(r, d, 8, P_DOOR, 4);
    }
    /* rivets round the frame */
    for (i = 0; i < 12; i++) {
        kas_pt p;
        if (proj(&r->k, V(160 + (i % 2) * 180, 30 + (i / 2) * 34, 397), &p, 0))
            kas_disc(r->fb, p.x, p.y, 2, P_WHITE);
    }
    /* dogs */
    line3(r, V(140, 120, 397), V(160, 120, 397), 4);
    line3(r, V(340, 120, 397), V(360, 120, 397), 4);
    line3(r, V(240, 241, 397), V(260, 241, 397), 4);
    /* the porthole: a void with a stair going up and down */
    disc3(r, V(250, 160, 397), 2, 34, P_WHITE, 4);
    disc3(r, V(250, 160, 396), 2, 27, P_BLACK, 0);
    {
        kas_pt p;
        int32_t d;
        if (proj(&r->k, V(250, 160, 396), &p, &d)) {
            int32_t u = r->k.f * 27 / d, j;
            for (j = -3; j <= 3; j++) {
                int32_t sx = p.x + j * u / 4, sy = p.y - j * u / 4;
                kas_line(r->fb, sx, sy, sx + u / 4, sy, 0);
                kas_line(r->fb, sx + u / 4, sy, sx + u / 4, sy - u / 4, 0);
            }
        }
    }
    /* frost along the seam */
    if (r->frost > 0) {
        quad3(r, V(140, 0, 396), V(360, 0, 396), V(360, 245, 396), V(140, 245, 396), frost_pat(r), 0);
    }
    if (r->wet > 0) puddle3(r, V(250, 0, 330), r->wet * 3);
}

static void duct_mouth(rc *r, int layer)
{
    int32_t i;
    if (layer) return;
    shell(r, 280, 220, 420, 0);
    /* pipes along the ceiling */
    pipe_run(r, V(40, 200, -300), V(40, 200, 420), 8);
    pipe_run(r, V(80, 205, -300), V(80, 205, 420), 6);
    /* the grille, low in the end wall, the dark beyond it */
    quad3(r, V(50, 0, 419), V(210, 0, 419), V(210, 85, 419), V(50, 85, 419), P_BLACK, 4);
    for (i = 10; i < 85; i += 12)
        quad3(r, V(54, i, 418), V(206, i, 418), V(206, i + 5, 418), V(54, i + 5, 418), P_WHITE, 1);
    for (i = 0; i < 4; i++) {
        kas_pt p;
        if (proj(&r->k, V(58 + (i % 2) * 144, 5 + (i / 2) * 74, 417), &p, 0))
            kas_disc(r->fb, p.x, p.y, 3, P_WHITE);
    }
    /* warm air shimmering up from it */
    {
        kas_pt p;
        int32_t dd;
        if (proj(&r->k, V(130, 95, 418), &p, &dd)) {
            int32_t u = r->k.f * 100 / dd, j, t;
            for (j = -1; j <= 1; j++)
                for (t = 0; t < 6; t++) {
                    int32_t x = p.x + j * u * 30 / 100 + (t & 1 ? u * 3 / 100 : -u * 3 / 100);
                    int32_t y = p.y - t * u * 8 / 100;
                    kas_line_thick(r->fb, x, y, x + (t & 1 ? -u * 6 / 100 : u * 6 / 100), y - u * 8 / 100, 2, 1);
                }
        }
    }
    /* an arrow stencilled on the floor pointing in */
    line3(r, V(130, 1, 200), V(130, 1, 360), 4);
    line3(r, V(130, 1, 360), V(105, 1, 325), 4);
    line3(r, V(130, 1, 360), V(155, 1, 325), 4);
}

static void place_draw(rc *r, int place, int layer)
{
    switch (place) {
    case P_WAKE_ROOM:     wake_room(r, layer); break;
    case P_ROUND:         the_round(r, layer); break;
    case P_COLD_LOCK:     cold_lock(r, layer); break;
    case P_BERTH_HALL:    berth_hall(r, layer); break;
    case P_TAG_WALL:      tag_wall(r, layer); break;
    case P_WATCH_DESK:    watch_desk(r, layer); break;
    case P_WAKE_WARD:     wake_ward(r, layer); break;
    case P_STORES:        stores(r, layer); break;
    case P_WASH_ROOM:     wash_room(r, layer); break;
    case P_LOCKERS:       lockers(r, layer); break;
    case P_LAMP_ROOM:     lamp_room(r, layer); break;
    case P_BRINE_GALLERY: brine_gallery(r, layer); break;
    case P_PARTS_CAGE:    parts_cage(r, layer); break;
    case P_STAIR_HEAD:    stair_head(r, layer); break;
    case P_TRUNK_DOOR:    trunk_door(r, layer); break;
    default:              duct_mouth(r, layer); break;
    }
}

/* ---- Where she stands --------------------------------------------------------- */

static v3 her_world(const rc *r, int pose)
{
    switch (pose) {
    case POSE_SIT: case POSE_LIE: return r->a.seat;
    case POSE_CROUCH: case POSE_PAUSE: return r->a.crouch;
    default: return r->a.spot;
    }
}

/* Her feet on screen and her height in px for this scene and camera. */
static int her_place(const rc *r, int32_t *x, int32_t *y, int32_t *k, int32_t *axx, int32_t *axy)
{
    const kas_scene *sc = r->sc;
    int pose = sc->pose;
    /* Sitting, lying, kneeling at the work: these belong to a seat, a bed or a
     * trough the core cannot see, so they always go on the place's own anchor.
     * Explicit coordinates place her standing poses only. */
    int tied = pose == POSE_SIT || pose == POSE_LIE || pose == POSE_CROUCH || pose == POSE_PAUSE;
    if (sc->her_y > 0 && !tied) {
        int32_t dy = sc->her_y - r->k.cy;
        *x = sc->her_x; *y = sc->her_y;
        *k = dy > 0 ? (int32_t)(168 * dy / imax(r->k.y, 1)) : 30;
        *k = iclamp(*k, 16, 600);
        *axx = (sc->facing == 1 ? -*k : *k); *axy = 0;
        return 1;
    }
    {
        v3 w = her_world(r, pose), f = w;
        kas_pt p, q;
        int32_t d, d2;
        if (pose == POSE_SIT || pose == POSE_LIE) f.y = 0;   /* seat height is applied below */
        if (!proj(&r->k, f, &p, &d)) return 0;
        *x = p.x; *y = p.y;
        *k = r->k.f * 168 / d;
        *axx = (sc->facing == 1 ? -*k : *k); *axy = 0;
        if (pose == POSE_LIE) {
            v3 hd = V(f.x + 168 * r->a.lie_dx / 1024, 0, f.z + 168 * r->a.lie_dz / 1024);
            if (proj(&r->k, hd, &q, &d2)) {
                *axx = q.x - p.x; *axy = q.y - p.y;
                *k = r->k.f * 168 * 2 / (d + d2);
                if (iabs(*axy) * 3 > iabs(*axx) * 2 || iabs(*axx) < *k / 2) {
                    *axx = *axx >= 0 ? *k : -*k; *axy = 0;
                }
            }
        }
        if (pose == POSE_SIT || pose == POSE_LIE) {
            /* the seat is w.y high: the figure's own seat is at 26 units */
            *y += (int32_t)((26 * 168 / 100 - w.y) * *k / 168);
        }
        return 1;
    }
}

/* ---- Views ------------------------------------------------------------------- */

static void setup_view(rc *r, int place, int view)
{
    place_setup(r, place);
    r->view = (uint8_t)view;
    if (view == V_FAR) {
        /* the far glass is fixed: the same corner, drawn closer, whatever she does */
        cam_zoom(&r->k, r->a.focus, 9, 8, 400, 250);
    } else if (view == V_NEAR) {
        if (r->a.has_near) place_near(r, place);
        else cam_zoom(&r->k, r->a.focus, 9, 4, 400, 240);
    }
}

/* the door with her coat on a peg, from the passage outside */
static void door_view(rc *r)
{
    const kas_scene *sc = r->sc;
    int32_t i;
    cam_set(&r->k, 40, 150, -260, -6, 520, 360, 120);
    /* passage: back wall with the door, floor, a pipe */
    quad3(r, V(-400, 0, 0), V(400, 0, 0), V(400, 0, 60), V(-400, 0, 60), P_FLOOR, 0);
    quad3(r, V(-400, 0, 60), V(400, 0, 60), V(400, 300, 60), V(-400, 300, 60), P_WALL, 2);
    formwork_z(r, -400, 400, 300, 60);
    line3(r, V(-400, 260, 58), V(400, 260, 58), 4);
    line3(r, V(-400, 248, 58), V(400, 248, 58), 2);
    /* the floor near the door is wet and dark; light spills under it */
    quad3(r, V(-130, 0, 0), V(110, 0, 0), V(110, 0, 59), V(-130, 0, 59), KAS_PAT(KAS_PAT_GREY, 30), 0);
    /* the door and its frame */
    quad3(r, V(-60, 0, 59), V(60, 0, 59), V(60, 222, 59), V(-60, 222, 59), P_WHITE, 3);
    quad3(r, V(-48, 3, 58), V(48, 3, 58), V(48, 210, 58), V(-48, 210, 58), P_DOOR, 3);
    for (i = 18; i <= 62; i += 8) line3(r, V(-36, i, 57), V(36, i, 57), 2);   /* louvres */
    quad3(r, V(-38, 14, 57), V(38, 14, 57), V(38, 66, 57), V(-38, 66, 57), P_NONE, 2);
    line3(r, V(36, 100, 57), V(36, 128, 57), 5);                             /* handle */
    quad3(r, V(-48, 0, 58), V(48, 0, 58), V(48, 4, 58), V(-48, 4, 58), P_WHITE, 0); /* the gap */
    /* light from her room spills under the door */
    quad3(r, V(-48, 0, 58), V(48, 0, 58), V(80, 0, 4), V(-84, 0, 4), KAS_PAT(KAS_PAT_GREY, 3), 0);
    /* the stamp */
    stamp3(r, V(-170, 190, 59), sc->stamp ? sc->stamp : kas_scene_stamp(r->place));
    /* her coat on the peg and her boots under it, the thing the owner sees;
     * without FX_COAT_PEG the peg is bare (she kept her coat on, or has gone) */
    if (sc->fx & FX_COAT_PEG) {
        coat3(r, V(118, 170, 58));
        box(r, 100, 0, 30, 118, 22, 52, P_BLACK, P_BLACK, P_BLACK, 1);
        box(r, 124, 0, 30, 142, 22, 52, P_BLACK, P_BLACK, P_BLACK, 1);
    } else {
        peg3(r, V(118, 170, 58));
    }
    r->a.door = V(0, 0, 57); r->a.door_w = 96;
    r->a.tally = V(-300, 120, 59);
    r->a.tally_o = V(-330, 80, 59);
    r->a.lamp = V(-110, 0, 30);
    r->a.glass = V(250, 230, 59);
    r->a.peg = V(118, 170, 58);
}

/* Up to 6 lines of 30 characters, '\n'-separated, hand-lettered on a page. */
static void book_view(rc *r)
{
    const kas_scene *sc = r->sc;
    const char *p = sc->page;
    int place = r->place, line;
    int book = place == P_WATCH_DESK || place == P_STORES;
    int card = place == P_WAKE_WARD || place == P_TAG_WALL;
    int32_t x0 = book ? 130 : 110, x1 = book ? 740 : 690, y0 = 26, y1 = 372;
    /* what it lies on: the desk, or a wall */
    if (card) {
        kas_clear(r->fb, 0);
        {
            int32_t x, y;
            for (y = 0; y < KAS_H; y += 40) kas_line(r->fb, 0, y, KAS_W - 1, y, 1);
            for (x = 0; x < KAS_W; x += 40) kas_line(r->fb, x, 0, x, KAS_H - 1, 1);
        }
    } else {
        kas_rect_fill(r->fb, 0, 0, KAS_W - 1, KAS_H - 1, KAS_PAT(KAS_PAT_GREY, 44));
        {
            int32_t y;
            for (y = 7; y < KAS_H; y += 13) kas_line_dash(r->fb, 0, y, KAS_W - 1, y + 4, 40, 9, 0);
        }
    }
    /* shadow, then the page */
    kas_rect_fill(r->fb, x0 + 8, y0 + 8, x1 + 8, y1 + 8, P_BLACK);
    if (book) {
        kas_rect_fill(r->fb, 20, y0 + 6, x0, y1 + 4, P_WHITE);
        kas_rect(r->fb, 20, y0 + 6, x0, y1 + 4, 1);
        kas_rect_fill(r->fb, x0 - 22, y0 + 6, x0, y1 + 4, KAS_PAT(KAS_PAT_GREY, 20));
        {
            int32_t y;
            for (y = y0 + 52; y < y1; y += 44) kas_line_dash(r->fb, 34, y, x0 - 30, y, 2, 3, 1);
        }
    }
    kas_rect_fill(r->fb, x0, y0, x1, y1, P_WHITE);
    kas_rect(r->fb, x0, y0, x1, y1, 1);
    kas_rect(r->fb, x0 + 1, y0 + 1, x1 - 1, y1 - 1, 1);
    if (book) kas_rect_fill(r->fb, x0, y0, x0 + 14, y1, KAS_PAT(KAS_PAT_GREY, 12));
    if (card) {
        kas_disc(r->fb, (x0 + x1) / 2, y0 + 12, 7, P_BLACK);
        kas_disc(r->fb, (x0 + x1) / 2 - 2, y0 + 10, 2, P_WHITE);
    }
    /* ruled lines and the hand */
    for (line = 0; line < 6; line++) {
        int32_t ty = y0 + 26 + line * 54;
        kas_line_dash(r->fb, x0 + 24, ty + 33, x1 - 24, ty + 33, 2, 2, 1);
        if (p && *p) {
            const char *e = p;
            int n = 0;
            while (*e && *e != '\n') e++;
            n = (int)(e - p);
            if (n > 0) {
                int32_t sc3 = kas_text_width(p, n, 3) <= (x1 - x0 - 50) ? 3 : 2;
                kas_text(r->fb, x0 + 28, ty + (sc3 == 3 ? 0 : 8), p, n, sc3, 1, KAS_TEXT_HAND,
                         (uint32_t)(line * 7 + 3));
            }
            p = *e ? e + 1 : e;
        }
    }
}

/* Cloth hung over the glass: the room softens behind a weave. */
static void cloth_weave(uint8_t *fb)
{
    int32_t x, y;
    for (y = 0; y < KAS_H; y++)
        for (x = 0; x < KAS_W; x++) {
            int cell = ((x / 6) + (y / 6)) & 1;
            int xm = x % 6, ym = y % 6, ink;
            /* soften what is behind: keep one ink pixel in two */
            if (((x + y) & 1) && kas_px_get(fb, x, y)) kas_px(fb, x, y, 0);
            if (xm == 0 && !(cell && (ym == 2 || ym == 3))) ink = 1;
            else if (ym == 0 && !(!cell && (xm == 2 || xm == 3))) ink = 1;
            else ink = 0;
            if (ink) kas_px(fb, x, y, 1);
        }
}

/* The caption: white text on a black bar in the lower third, two lines of 42 at
 * most, broken at spaces. */
static void caption(uint8_t *fb, const char *s, int white_ground)
{
    const char *ls[2];
    int ln[2], n = 0, i;
    int32_t w = 0, bh, by, bx0, bx1;
    while (s && *s && n < 2) {
        const char *e = s, *brk = 0;
        int g = 0;
        while (*e && *e != '\n') {
            if (*e == ' ' && kas_text_glyphs(s, (int)(e - s)) <= 42) brk = e;
            e++;
        }
        g = kas_text_glyphs(s, (int)(e - s));
        if (g > 42) {
            if (brk && brk > s) e = brk;
            else {   /* no space: cut at 42 glyphs */
                const char *c = s;
                while (*c && kas_text_glyphs(s, (int)(c - s)) < 42) c++;
                e = c;
            }
        }
        ls[n] = s; ln[n] = (int)(e - s); n++;
        s = e;
        while (*s == ' ' || *s == '\n') s++;
    }
    if (!n) return;
    for (i = 0; i < n; i++) w = imax(w, kas_text_width(ls[i], ln[i], 2));
    bh = n * 22 + 14;
    by = KAS_H - 14 - bh;
    bx0 = (KAS_W - w) / 2 - 16; bx1 = (KAS_W + w) / 2 + 16;
    if (!white_ground) kas_rect_fill(fb, bx0, by, bx1, by + bh, P_BLACK);
    for (i = 0; i < n; i++) {
        int32_t tw = kas_text_width(ls[i], ln[i], 2);
        kas_text(fb, (KAS_W - tw) / 2, by + 6 + i * 22, ls[i], ln[i], 2, white_ground, KAS_TEXT_PLAIN, 0);
    }
}

/* ---- Public ------------------------------------------------------------------- */

static const char *const stamps[P_COUNT] = {
    "B2-01", "B2-02", "B2-03", "B2-04", "B2-05", "B2-06", "B2-07", "B2-08",
    "B2-09", "B2-10", "B2-11", "B2-12", "B2-13", "B2-14", "B2-15", "B2-16"
};

const char *kas_scene_stamp(uint8_t place)
{
    return stamps[place < P_COUNT ? place : 0];
}

static void rc_init(rc *r, uint8_t *fb, const kas_scene *sc)
{
    r->fb = fb;
    r->sc = sc;
    r->place = sc->place < P_COUNT ? sc->place : P_WAKE_ROOM;
    r->wet = iclamp(sc->frost, 0, 24);
    r->frost = 24 - r->wet;
    r->view = V_STAND;
}

void kas_scene_spot(uint8_t place, uint8_t view, uint8_t pose, int16_t *x, int16_t *y)
{
    kas_scene sc;
    rc r;
    int32_t fx = 400, fy = 400, k, ax, ay;
    sc.view = view; sc.place = place; sc.pose = pose; sc.dress = 0;
    sc.her_x = 0; sc.her_y = 0; sc.facing = 0; sc.frost = 0; sc.fx = 0;
    sc.night = 0; sc.tally_count = 0; sc.caption = 0; sc.page = 0; sc.stamp = 0;
    rc_init(&r, 0, &sc);
    setup_view(&r, r.place, view == V_DARK || view == V_LAST || view >= V_COUNT ? V_STAND : view);
    her_place(&r, &fx, &fy, &k, &ax, &ay);
    *x = (int16_t)iclamp(fx, 0, KAS_W - 1);
    *y = (int16_t)iclamp(fy, 1, KAS_H - 1);
}

void kas_scene_render(uint8_t *fb, const kas_scene *sc)
{
    rc r;
    int view, pose;
    uint16_t fx;
    int32_t hx = 0, hy = 0, hk = 0, hax = 0, hay = 0, have_her = 0;
    if (!fb || !sc) return;
    kas_clear(fb, 0);
    rc_init(&r, fb, sc);
    view = sc->view < V_COUNT ? sc->view : V_STAND;
    pose = sc->pose < POSE_COUNT ? sc->pose : POSE_NONE;
    fx = sc->fx;

    if (view == V_BOOK) {
        book_view(&r);
    } else if (view == V_DOOR) {
        door_view(&r);
        if (fx & FX_TALLY_HERS) tallies(&r, r.a.tally, sc->tally_count, 0);
        if (fx & FX_TALLY_OTHER) tallies(&r, r.a.tally_o, 26, 1);
        if (fx & FX_CHALK) chalk(&r, V(0, 150, 57));
        if (fx & FX_GLOW) glass3(&r, r.a.glass, 1);
        if (fx & FX_STEAM) {
            steam3(&r, V(0, 2, 50), 90, 110);
            steam3(&r, V(0, 40, 56), 60, 120);
        }
        if (fx & FX_SALT) salt_cup(&r, V(-82, 0, 40), 160);
        if (fx & FX_LAMP_LIT) lamp3(&r, r.a.lamp, 1);
        if (fx & FX_WATER) puddle3(&r, V(20, 0, 30), 40);
    } else {
        int geo = (view == V_DARK || view == V_LAST) ? V_STAND : view;
        setup_view(&r, r.place, geo);
        place_draw(&r, r.place, 0);
        /* wall marks first: she may stand in front of them */
        stamp3(&r, r.a.stamp, sc->stamp ? sc->stamp : kas_scene_stamp(r.place));
        if (fx & FX_TALLY_HERS) tallies(&r, r.a.tally, sc->tally_count, 0);
        if (fx & FX_TALLY_OTHER) tallies(&r, r.a.tally_o, 26, 1);
        if ((fx & FX_CHALK) && r.place != P_ROUND) chalk(&r, V(r.a.door.x, 140, r.a.door.z));
        if (r.place != P_WASH_ROOM || geo == V_STAND) {
            if (!(fx & FX_GLOW)) glass3(&r, r.a.glass, 0);
        }
        if (fx & FX_COAT_PEG) coat3(&r, r.a.peg);
        if (fx & FX_SALT) salt_ward(&r);
        if (fx & FX_LAMP_LIT) lamp3(&r, r.a.lamp, 1);
        /* her, unless the stand would show her undressed: it never shows a
         * private frame (the core should not ask; this is a second lock) */
        if (pose != POSE_NONE && !(geo == V_STAND && sc->dress == DRESS_NONE)) {
            have_her = her_place(&r, &hx, &hy, &hk, &hax, &hay);
            if (have_her) {
                fig g;
                g.ox = hx; g.oy = hy; g.k = hk; g.axx = hax; g.axy = hay;
                figure(fb, &g, pose, sc->dress, sc->facing);
            }
        }
        place_draw(&r, r.place, 1);
        if (fx & FX_WATER) {
            if (r.place == P_WASH_ROOM) water3(&r, r.a.tap, r.a.tap_to);
            else { water3(&r, r.a.tap, r.a.tap_to); puddle3(&r, V(r.a.tap.x, r.a.tap_to, r.a.tap.z), 30); }
        }
        if (fx & FX_STEAM) {
            if (r.place == P_WASH_ROOM)
                steam3(&r, V(170, 62, 365), view == V_NEAR ? 90 : 200, view == V_NEAR ? 60 : 110);
            else steam3(&r, r.a.door, r.a.door_w, 110);
        }
        /* night: the room goes dark; her lamp makes a pool */
        if (sc->night && view != V_DARK && view != V_LAST) {
            int lamp = 0;
            int32_t lx = 0, ly = 0, lu = 0;
            if (have_her && pose != POSE_LIE) {
                lx = hx + (hax >= 0 ? hk / 4 : -hk / 4); ly = hy; lu = hk * 100 / 168; lamp = 1;
            } else if (fx & FX_LAMP_LIT) {
                kas_pt p;
                int32_t d;
                if (proj(&r.k, r.a.lamp, &p, &d)) { lx = p.x; ly = p.y; lu = r.k.f * 100 / d; lamp = 1; }
            }
            if (lamp) {
                int32_t rin = imax(lu * 70 / 100, 40);
                kas_dim_pool(fb, lx, ly - lu * 30 / 100, rin, rin * 5 / 2, 56);
                lamp_px(fb, lx, ly, lu, 1);
            } else {
                kas_dim(fb, 56);
            }
        }
        if (fx & FX_GLOW) glass3(&r, r.a.glass, 1);
        if (view == V_FAR) kas_lens_mask(fb, 24, 12, KAS_W - 25, KAS_H - 13, 120, 36);
        if (view == V_NEAR) kas_lens_mask(fb, 6, 4, KAS_W - 7, KAS_H - 5, 70, 28);
        if (view == V_DARK) kas_dim(fb, 52);
        if (view == V_LAST) kas_ghost(fb, 5);
    }
    if (fx & FX_CLOTH) cloth_weave(fb);
    if (sc->caption && *sc->caption) caption(fb, sc->caption, view == V_LAST);
    if (fx & FX_INVERT) kas_invert(fb);
}
