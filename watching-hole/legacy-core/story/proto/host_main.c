/*
 * host_main.c - run the chip code on the desktop against a bank image, and measure.
 *
 *   ./build/story_host sample build/bank.bin        the scripted moments on the sample bank, printed
 *   ./build/story_host big build/bank_big.bin N     N random moments on the full-size bank: NAND reads,
 *                                                  page opens, bytes, host time per page change
 *   ./build/story_host page build/bank.bin OUT.pbm  one page laid out with the core's font (core/font.c)
 *
 * The NAND model: a read opens each 2 KB page it touches (tRD) unless that page is still in the chip's cache
 * register from the read before; bytes move at 40 MHz on one wire. Numbers in the chip memo, section 5.
 */
#define _POSIX_C_SOURCE 200809L
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>
#include "story.h"
#include "bank_names.h"

static uint8_t *img;
static long img_len;
static uint32_t last_page = 0xFFFFFFFFu;
static uint32_t opens, cmds, moved;

int st_nand_read(uint32_t addr, void *buf, uint32_t n)
{
    if ((long)addr + n > img_len) return -1;
    for (uint32_t p = addr / 2048; p <= (addr + n - 1) / 2048; p++) {
        if (p != last_page) opens++;
        last_page = p;
    }
    cmds++;
    moved += n;
    memcpy(buf, img + addr, n);
    return 0;
}

static void load(const char *path)
{
    FILE *f = fopen(path, "rb");
    if (!f) { perror(path); exit(1); }
    fseek(f, 0, SEEK_END);
    img_len = ftell(f);
    fseek(f, 0, SEEK_SET);
    img = malloc(img_len);
    if (fread(img, 1, img_len, f) != (size_t)img_len) exit(1);
    fclose(f);
}

static const char *kind_name(int k)
{
    return k == M_SAYS ? "SHE SAYS" : k == M_WRITES ? "SHE WRITES" : k == M_TYPES ? "BUILDING TYPES" :
           k == M_STENCIL ? "STENCIL" : "?";
}

/* Layout boxes on the 800 x 480 glass with the 6 x 10 font (core/font.h), margins 24 px */
static void box(int kind, int *cols, int *rows)
{
    switch (kind) {
    case M_SAYS:    *cols = 42; *rows = 2; break;                    /* 2x, the lower third: 504 px */
    case M_WRITES:  *cols = (800 - 48) / 18; *rows = (480 - 48) / 36; break;   /* 3x, her hand, 36 px */
    case M_TYPES:   *cols = (800 - 48) / 12; *rows = (480 - 48) / 24; break;   /* 2x, 24 px lines */
    default:        *cols = (800 - 48) / 18; *rows = 2; break;       /* 3x stencil */
    }
}

static const char *band_name[] = {"reply", "clock", "beat", "thread", "routine", "texture", "line", "frag"};

/* one page change: pick (bands reply..texture), read the body, fill, lay out; optionally the line pick */
static int page_change(st_ledger *L, int print, int seen)
{
    st_pick_t p;
    uint8_t raw[4096], eff[32];
    char out[4096];
    st_block blk[16];
    int ne, nb;
    if (!st_pick(L, ST_REPLY, ST_TEXTURE, &p)) { if (print) printf("  (no passage: the plain picture)\n"); return 0; }
    int n = st_body(&p, raw, sizeof raw, eff, &ne);
    if (n < 0) { printf("  body error\n"); return 0; }
    int len = st_fill(L, &p, raw, n, out, sizeof out, blk, 16, &nb);
    if (print) {
        printf("  picked unit %u (%s band, %s, specificity %u, fresh+bias %u, tested %u)\n", p.unit,
               band_name[p.band], p.rule == ST_ONCE ? "once" : p.rule == ST_DECK ? "deck" : "habit", p.spec,
               p.rank2, p.tried);
        for (int b = 0; b < nb; b++) {
            int cols, rows, nl;
            uint16_t st[64], ln[64];
            box(blk[b].kind, &cols, &rows);
            int used = st_layout(out + blk[b].start, blk[b].len, cols, rows, st, ln, &nl);
            printf("  %s (page %d, %d of %d lines, %d cols%s):\n", kind_name(blk[b].kind), blk[b].page, nl, rows,
                   cols, used < blk[b].len ? ", MORE ON NEXT PAGE" : "");
            for (int i = 0; i < nl; i++) printf("    | %.*s\n", ln[i], out + blk[b].start + st[i]);
        }
    }
    (void)len;
    if (seen) st_seen(L, &p, eff, ne);
    return 1;
}

static void moment(st_ledger *L, const char *title, int print)
{
    if (print) printf("\n== %s\n", title);
    st_wake(L);
    opens = cmds = moved = 0;
    page_change(L, print, 1);
    if (print) printf("  NAND: %u reads, %u page opens, %u bytes\n", cmds, opens, moved);
}

static void set_fact(st_ledger *L, int f) { L->facts[f >> 3] |= (uint8_t)(1u << (f & 7)); }
static void give(st_ledger *L, int i) { L->items[i >> 3] |= (uint8_t)(1u << (i & 7)); }

static void scripted(void)
{
    st_ledger L;
    st_ledger_init(&L, 0x5EED0009u, 1);
    uint16_t *sc = L.sc;
    sc[V_REGION] = REGION_COLD_WORKS; sc[V_ACT] = ACT_WORK; sc[V_MINUTE] = 15 * 60 + 10; sc[V_VDAY] = 12;
    sc[V_WARMTH] = 5; sc[V_AWARE] = AWARE_ALONE;
    printf("ledger: %u bytes (kept in SRAM2 through sleep)\n", (unsigned)sizeof L);
    for (int i = 0; i < 4; i++) { char t[80]; snprintf(t, sizeof t, "Cold Works, 15:10, at work, page %d of the deck", i + 1); moment(&L, t, 1); }
    sc[V_WARMTH] = 2; give(&L, ITEM_LAMP);
    moment(&L, "The same, but she is cold and has the lamp: the sharper card wins", 1);
    sc[V_VDAY] = 13;
    set_fact(&L, FACT_THAW_RUNNING);
    moment(&L, "Next day, the Thaw is running (a weight-3 condition)", 1);
    sc[V_ACT] = ACT_CAMP; sc[V_MINUTE] = 19 * 60 + 30; sc[V_AWARE] = AWARE_HAUNTED;
    for (int i = 0; i < 3; i++) moment(&L, "Evening at camp, haunted", 1);
    sc[V_TRIGGER] = TRIG_RETURN; L.now_local = 100u * 86400u; L.last_down = 91u * 86400u;
    moment(&L, "A lift after nine days away", 1);
    sc[V_TRIGGER] = 0;
    sc[V_CLOCKKIND] = CLOCK_BREACH_NIGHT; sc[V_MINUTE] = 2 * 60 + 41; sc[V_ACT] = ACT_SLEEP; L.ctr[1] = 6;
    moment(&L, "The Witching Hour: turned up at 02:41 (the building's night)", 1);
    sc[V_CLOCKKIND] = 0; sc[V_MINUTE] = 7 * 60 + 20; sc[V_ACT] = ACT_WAKE; sc[V_TRIGGER] = TRIG_MORNING_AFTER_BREACH;
    sc[V_AWARE] = AWARE_KNOWS; L.nights[0] = N_WH_BREACH; L.nights[2] = N_WH_BREACH; L.nights[5] = N_WH_BREACH;
    moment(&L, "The morning after, she knows, three breaches this week", 1);
    sc[V_AWARE] = AWARE_ALONE;
    moment(&L, "The same morning, if she were still alone", 1);
    sc[V_TRIGGER] = 0; sc[V_MILESTONE] = 3;
    moment(&L, "A beat falls due: milestone 3", 1);
    sc[V_MILESTONE] = 0; sc[V_ROOM] = 2 * 256 + 8; sc[V_ACT] = ACT_WORK; sc[V_MINUTE] = 11 * 60;
    moment(&L, "In B2-08 (a thread)", 1);
    moment(&L, "In B2-08 again", 1);
    sc[V_ROOM] = 0; sc[V_ACT] = ACT_WALK; sc[V_MINUTE] = 16 * 60 + 5;
    moment(&L, "Walking at 16:05: no routine card here, the texture deck is in the recent ring: no words", 1);
    /* the line band: her one unprompted line */
    sc[V_AWARE] = AWARE_KNOWS;
    for (int i = 0; i < 11; i++) L.nights[i] |= (i % 5) ? N_LOOKED : 0;
    st_wake(&L);
    st_pick_t p;
    uint8_t raw[512], eff[32];
    char out[512];
    st_block blk[4];
    int ne, nb;
    printf("\n== Her one unprompted line (line band), she knows, the record has the count\n");
    if (st_pick(&L, ST_LINE, ST_LINE, &p)) {
        int n = st_body(&p, raw, sizeof raw, eff, &ne);
        st_fill(&L, &p, raw, n, out, sizeof out, blk, 4, &nb);
        printf("  picked unit %u, specificity %u: \"%s\"\n", p.unit, p.spec, out);
    }
}

static uint32_t rng = 12345;
static uint32_t rnd(uint32_t n) { rng ^= rng << 13; rng ^= rng >> 17; rng ^= rng << 5; return rng % n; }

static void big(int n)
{
    st_ledger L;
    st_ledger_init(&L, 0x5EED0009u, 1);
    uint32_t tot_cmd = 0, tot_open = 0, tot_bytes = 0, max_open = 0, max_bytes = 0, found = 0, tried = 0;
    uint32_t hist[8] = {0}, b_pick = 0, b_body = 0, b_line = 0, o_pick = 0, o_body = 0, o_line = 0;
    struct timespec a, b;
    double ns = 0;
    for (int i = 0; i < n; i++) {
        uint16_t *sc = L.sc;
        sc[V_REGION] = 1 + rnd(10); sc[V_MINUTE] = rnd(1440); sc[V_ACT] = 1 + rnd(9); sc[V_AWARE] = rnd(6);
        sc[V_VDAY] = 1 + i / 10; sc[V_WARMTH] = rnd(8);
        sc[V_TRIGGER] = rnd(3) == 0 ? 1 + rnd(11) : 0;
        sc[V_CLOCKKIND] = rnd(10) == 0 ? 4 : 0;
        sc[V_MILESTONE] = rnd(8) == 0 ? 1 + rnd(127) : 0;
        sc[V_ROOM] = rnd(4) == 0 ? 256 + rnd(256 * 7) : 0;
        last_page = 0xFFFFFFFFu;
        opens = cmds = moved = 0;
        clock_gettime(CLOCK_MONOTONIC, &a);
        st_wake(&L);
        st_pick_t p;
        uint8_t raw[4096], eff[32];
        char out[4096];
        st_block blk[16];
        int ne, nb;
        uint32_t m0 = moved, q0 = opens;
        int got = st_pick(&L, ST_REPLY, ST_TEXTURE, &p);
        b_pick += moved - m0; o_pick += opens - q0; m0 = moved; q0 = opens;
        if (got) {
            int m = st_body(&p, raw, sizeof raw, eff, &ne);
            if (m > 0) st_fill(&L, &p, raw, m, out, sizeof out, blk, 16, &nb);
            st_seen(&L, &p, eff, ne);
            found++;
            tried += p.tried;
            hist[p.band]++;
        }
        b_body += moved - m0; o_body += opens - q0; m0 = moved; q0 = opens;
        /* the line pick, as the systems memo does it, on the same wake */
        if (st_pick(&L, ST_LINE, ST_LINE, &p)) {
            int m = st_body(&p, raw, sizeof raw, eff, &ne);
            if (m > 0) st_fill(&L, &p, raw, m, out, sizeof out, blk, 16, &nb);
        }
        b_line += moved - m0; o_line += opens - q0;
        clock_gettime(CLOCK_MONOTONIC, &b);
        ns += (b.tv_sec - a.tv_sec) * 1e9 + (b.tv_nsec - a.tv_nsec);
        tot_cmd += cmds; tot_open += opens; tot_bytes += moved;
        if (opens > max_open) max_open = opens;
        if (moved > max_bytes) max_bytes = moved;
    }
    printf("{\"moments\": %d, \"found\": %u, \"tested_mean\": %.1f, \"reads_mean\": %.2f, \"page_opens_mean\": %.2f, "
           "\"page_opens_max\": %u, \"bytes_mean\": %.0f, \"bytes_max\": %u, \"host_us_mean\": %.2f, "
           "\"bands\": [%u,%u,%u,%u,%u,%u]}\n", n, found, (double)tried / (found ? found : 1),
           (double)tot_cmd / n, (double)tot_open / n, max_open, (double)tot_bytes / n, max_bytes, ns / n / 1000.0,
           hist[0], hist[1], hist[2], hist[3], hist[4], hist[5]);
    printf("{\"pick_bytes\": %.0f, \"pick_opens\": %.2f, \"body_bytes\": %.0f, \"body_opens\": %.2f, "
           "\"line_bytes\": %.0f, \"line_opens\": %.2f}\n", (double)b_pick / n, (double)o_pick / n,
           (double)b_body / n, (double)o_body / n, (double)b_line / n, (double)o_line / n);
}

static void write_pbm(const char *path, const uint8_t *fb)
{
    FILE *f = fopen(path, "wb");
    if (!f) { perror(path); exit(1); }
    fprintf(f, "P4\n800 480\n");
    fwrite(fb, 1, 48000, f);
    fclose(f);
}

/* three screens from the sample bank: a subtitle, a page of print, a page of her hand */
static void pages(const char *prefix)
{
    static uint8_t fb[48000];
    st_ledger L;
    st_ledger_init(&L, 0x5EED0009u, 1);
    uint16_t *sc = L.sc;
    struct { const char *name; uint16_t room, act, minute; } shot[3] = {
        {"subtitle", 0, ACT_WORK, 15 * 60 + 10}, {"print", 2 * 256 + 9, ACT_WORK, 11 * 60},
        {"hand", 2 * 256 + 10, ACT_CAMP, 18 * 60 + 40}};
    for (int k = 0; k < 3; k++) {
        sc[V_REGION] = REGION_COLD_WORKS; sc[V_VDAY] = 11; sc[V_WARMTH] = 5;
        sc[V_ROOM] = shot[k].room; sc[V_ACT] = shot[k].act; sc[V_MINUTE] = shot[k].minute;
        st_wake(&L);
        st_pick_t p;
        uint8_t raw[4096], eff[32];
        char out[4096];
        st_block blk[16];
        int ne, nb = 0;
        if (!st_pick(&L, ST_REPLY, ST_TEXTURE, &p)) continue;
        int n = st_body(&p, raw, sizeof raw, eff, &ne);
        st_fill(&L, &p, raw, n, out, sizeof out, blk, 16, &nb);
        memset(fb, 0, sizeof fb);
        if (k == 0) for (int y = 24; y < 480 - 96; y += 1) for (int x = 24; x < 776; x++)
            if (((x + y) & 3) == 0 && ((x ^ y) & 4)) fb[y * 100 + x / 8] |= (uint8_t)(0x80 >> (x & 7));   /* stand-in for the picture */
        int chars = st_draw_page(fb, out, blk, nb, 0, 7);
        int words = 0;
        for (int i = 0; out[i]; i++) if (out[i] != ' ' && out[i] != '\n' && (i == 0 || out[i - 1] == ' ' || out[i - 1] == '\n')) words++;
        char path[256];
        snprintf(path, sizeof path, "%s_%s.pbm", prefix, shot[k].name);
        write_pbm(path, fb);
        printf("%s: unit %u, %d words, %d characters drawn -> %s\n", shot[k].name, p.unit, words, chars, path);
    }
}

int main(int argc, char **argv)
{
    if (argc < 3) { fprintf(stderr, "usage: %s sample|big|page BANK [N|OUT]\n", argv[0]); return 2; }
    load(argv[2]);
    st_bank_hdr h;
    if (st_open(&h)) { fprintf(stderr, "bad bank\n"); return 1; }
    if (!strcmp(argv[1], "sample")) scripted();
    else if (!strcmp(argv[1], "big")) big(argc > 3 ? atoi(argv[3]) : 2000);
    else if (!strcmp(argv[1], "page")) pages(argc > 3 ? argv[3] : "build/page");
    return 0;
}
