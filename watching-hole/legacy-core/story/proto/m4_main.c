/*
 * m4_main.c - the firmware-shaped harness for the Cortex-M4 build: the bank image is mapped at 0x60000000 (the
 * emulator stands it in for the NAND), the ledger is a static (it would sit in SRAM2), and m4_one(i) runs one
 * page change exactly as host_main.c's "big" mode does: wake, pick (reply to texture), body, fill, seen, then
 * the line pick. m4_run.py counts the instructions each call executes.
 */
#include "story.h"

void *memcpy(void *d, const void *s, unsigned n) { uint8_t *a = d; const uint8_t *b = s; while (n--) *a++ = *b++; return d; }
void *memset(void *d, int c, unsigned n) { uint8_t *a = d; while (n--) *a++ = (uint8_t)c; return d; }

#define BANK ((const uint8_t *)0x60000000u)
int st_nand_read(uint32_t addr, void *buf, uint32_t n)
{
    uint8_t *d = buf;
    const uint8_t *s = BANK + addr;
    while (n--) *d++ = *s++;
    return 0;
}

static st_ledger L;
static uint32_t rng = 12345;
static uint32_t rnd(uint32_t n) { rng ^= rng << 13; rng ^= rng >> 17; rng ^= rng << 5; return rng % n; }
static uint8_t raw[4096];
static char out[4096];
static st_block blk[16];
volatile uint32_t m4_result[4];

int m4_init(void)
{
    st_ledger_init(&L, 0x5EED0009u, 1);
    return st_open(0);
}

/* the same moments, in the same order, as host_main.c big() */
int m4_one(int i, int phase)
{
    uint16_t *sc = L.sc;
    st_pick_t p;
    uint8_t eff[32];
    int ne, nb = 0, m = 0;
    if (phase == 0) {
        sc[V_REGION] = 1 + rnd(10); sc[V_MINUTE] = rnd(1440); sc[V_ACT] = 1 + rnd(9); sc[V_AWARE] = rnd(6);
        sc[V_VDAY] = 1 + i / 10; sc[V_WARMTH] = rnd(8);
        sc[V_TRIGGER] = rnd(3) == 0 ? 1 + rnd(11) : 0;
        sc[V_CLOCKKIND] = rnd(10) == 0 ? 4 : 0;
        sc[V_MILESTONE] = rnd(8) == 0 ? 1 + rnd(127) : 0;
        sc[V_ROOM] = rnd(4) == 0 ? 256 + rnd(256 * 7) : 0;
        st_wake(&L);
        if (st_pick(&L, ST_REPLY, ST_TEXTURE, &p)) {
            m = st_body(&p, raw, sizeof raw, eff, &ne);
            if (m > 0) m = st_fill(&L, &p, raw, m, out, sizeof out, blk, 16, &nb);
            st_seen(&L, &p, eff, ne);
            m4_result[0] = p.unit; m4_result[1] = (uint32_t)m;
            /* lay the first block out as her hand at 3x: 41 cells, 12 lines */
            uint16_t s[32], l[32];
            int nl;
            if (nb > 0) st_layout(out + blk[0].start, blk[0].len, 41, 12, s, l, &nl);
            return 1;
        }
        return 0;
    }
    if (st_pick(&L, ST_LINE, ST_LINE, &p)) {
        m = st_body(&p, raw, sizeof raw, eff, &ne);
        if (m > 0) st_fill(&L, &p, raw, m, out, sizeof out, blk, 16, &nb);
        return 2;
    }
    return 0;
}

#ifdef ST_PAGE_DRAW
/* the three sample screens of host_main.c "page": count the engine part and the drawing part apart */
static uint8_t fb[48000];
volatile uint32_t m4_drawn;
static st_block pblk[16];
static int pnb;
int m4_page_engine(int k)
{
    static const uint16_t room[3] = {0, 2 * 256 + 9, 2 * 256 + 10}, act[3] = {7, 7, 4},
                          minute[3] = {15 * 60 + 10, 11 * 60, 18 * 60 + 40};
    uint16_t *sc = L.sc;
    st_pick_t p;
    uint8_t eff[32];
    int ne;
    st_ledger_init(&L, 0x5EED0009u, 1);
    sc[V_REGION] = 2; sc[V_VDAY] = 11; sc[V_WARMTH] = 5; sc[V_ROOM] = room[k]; sc[V_ACT] = act[k];
    sc[V_MINUTE] = minute[k];
    st_wake(&L);
    pnb = 0;
    if (!st_pick(&L, ST_REPLY, ST_TEXTURE, &p)) return -1;
    int n = st_body(&p, raw, sizeof raw, eff, &ne);
    return st_fill(&L, &p, raw, n, out, sizeof out, pblk, 16, &pnb);
}
int m4_page_draw(int k)
{
    (void)k;
    memset(fb, 0, sizeof fb);
    m4_drawn = (uint32_t)st_draw_page(fb, out, pblk, pnb, 0, 7);
    return (int)m4_drawn;
}
#endif
