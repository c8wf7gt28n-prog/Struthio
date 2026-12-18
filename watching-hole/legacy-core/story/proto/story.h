/*
 * story.h - the story engine's chip side: the ledger kept through sleep, and the four steps of a page change.
 *
 *   st_wake    once per wake: recompute the few derived numbers (looks in 11 nights, breaches in 7, days away,
 *              the three world-bias levels) from the ledger alone
 *   st_pick    the picker: for each band in order, read one bucket's headers from the NAND, test every passage
 *              against the ledger, keep the most fitting (specificity + nudge, then freshness + world bias,
 *              then a seeded hash). Reads: one 8-byte bucket entry and one run of headers a band tried.
 *   st_body    read the winner's text record and decode it (codec.c) into markup bytes
 *   st_fill    fill the gaps (slots, alternates, fragments) into plain text blocks: SAYS, WRITES, TYPES, STENCIL
 *   st_seen    once the page has been held 3 s: spend or deal it, note its tags, put it in the recent ring,
 *              apply its effects
 *   st_layout  break a block into lines for the 6 x 10 font at a scale (font.h): monospace, so it is counting
 *
 * The platform gives one function: st_nand_read(addr, buf, n). Nothing else: no heap, no library, no floats.
 */
#ifndef ST_STORY_H
#define ST_STORY_H
#include <stdint.h>
#include "bank.h"

#define ST_UNITS      25600u   /* unit ids: passages, documents, fragments (systems memo: about 24,900) */
#define ST_POOLS      1024u    /* deck pools, 4 bits of cycle each */
#define ST_TAGS       128u
#define ST_RECENT     32u
#define ST_MEMS       24u

/* One night of the last 64, one byte (systems memo section 3). */
#define N_LIFTED   0x01
#define N_LOOKED   0x02
#define N_WARNED   0x04
#define N_FD_HOUR  0x08    /* face-down in her hour */
#define N_WH_KEPT  0x10    /* Witching Hour kept */
#define N_WH_BREACH 0x20   /* Witching Hour breached */

typedef struct {
    uint8_t  kind, value8, memorable, called;
    uint16_t value16, day;                       /* visit day it happened */
} st_mem;                                        /* 8 bytes: a said-and-done memory (systems memo section 7) */

/* The ledger: everything the story engine must keep while the processor sleeps. No pointers; fixed size; it
 * lives in SRAM2 (8 KB, kept in Standby) and is copied to the NAND at every put-down. */
typedef struct {
    uint32_t magic, build, seed, crc;            /*    16  refuses a ledger made for another bank           */
    uint32_t now_local, last_lift, last_down;    /*    12  clock (seconds, local)                          */
    uint16_t sc[V_NSCALAR + 7];                  /*    64  scalars the conditions read (bank.h V_*)        */
    uint16_t ctr[96];                            /*   192  counters                                        */
    uint8_t  facts[256];                         /*   256  2,048 yes/no facts                              */
    uint8_t  items[64];                          /*    64  512 items                                       */
    uint8_t  nights[64];                         /*    64  the last 64 nights, newest first                */
    uint8_t  spent[ST_UNITS / 8];                /* 3,200  once: spent for good; deck: dealt this cycle    */
    uint8_t  cycle[ST_POOLS / 2];                /*   512  deck cycle per pool, 4 bits                     */
    uint16_t tag_day[ST_TAGS];                   /*   256  visit day each tag was last shown (0 never)     */
    uint16_t recent[ST_RECENT];                  /*    64  last 32 units shown                             */
    st_mem   mem[ST_MEMS];                       /*   192  said-and-done memory                            */
    uint8_t  bias[4];                            /*     4  world-bias levels: witnessing, signalling,
                                                                intrusion (0 low, 1 middle, 2 high), spare  */
    uint8_t  recent_head, line_said, pad[2];     /*     4                                                  */
} st_ledger;

typedef struct {
    uint16_t unit, pool;
    uint8_t  band, rule, spec, rank2;
    uint32_t text_off, hash;
    uint16_t text_len, tried;                    /* tried: passages tested to find it */
    uint8_t  ntag, tags[3];
} st_pick_t;

typedef struct {
    uint8_t  kind;                               /* M_SAYS, M_WRITES, M_TYPES, M_STENCIL */
    uint8_t  page;                               /* page number inside the passage */
    uint16_t start, len;                         /* in the fill buffer */
} st_block;

/* Platform: read n bytes of the bank image at addr. Returns 0 on success. */
int  st_nand_read(uint32_t addr, void *buf, uint32_t n);

int  st_open(st_bank_hdr *h);                    /* read and check the bank header; 0 if good */
void st_ledger_init(st_ledger *L, uint32_t seed, uint32_t build);
void st_wake(st_ledger *L);
int  st_pick(st_ledger *L, int band_first, int band_last, st_pick_t *out);
int  st_pick_in(st_ledger *L, int band, uint32_t bucket, st_pick_t *out);
int  st_body(const st_pick_t *p, uint8_t *raw, int cap, uint8_t *effects, int *neffects);
int  st_fill(st_ledger *L, const st_pick_t *p, const uint8_t *raw, int n, char *out, int cap,
             st_block *blocks, int maxblocks, int *nblocks);
void st_seen(st_ledger *L, const st_pick_t *p, const uint8_t *effects, int neffects);
int  st_layout(const char *s, int n, int cols, int rows, uint16_t *starts, uint16_t *lens, int *nlines);
uint32_t st_crc32(const void *p, uint32_t n);

/* page.c: draw one page of a filled passage into an 800 x 480 one-bit frame with core/font.c */
int  st_draw_page(uint8_t *fb, const char *out, const st_block *blk, int nb, int page, uint32_t seed);

/* codec.c: one shared word-piece table and Huffman code (codec_tables.c, made by pack.py) */
int  st_decode(const uint8_t *in, int inlen, uint8_t *out, int cap);

/* counters for the measurements (host and emulator only) */
extern uint32_t st_stat_reads, st_stat_bytes;

#endif /* ST_STORY_H */
