/*
 * bank.h - the story bank as it lies on the serial NAND, and the ids the engine and the packer share.
 *
 * Prototype for the chip memo (save/notes/council/story_engine_chip.md). Plain C99, no library, no heap.
 * The packer (pack.py) writes exactly these layouts; keep the two in step.
 *
 * The bank is one read-only image, built on the desktop before sealing:
 *
 *   offset 0         st_bank_hdr (64 B)
 *   buckets_off      the bucket table: ST_NBUCKETS entries of st_bucket (8 B), indexed by a number the engine
 *                    computes from the moment (band + room, region, day part, activity, trigger ...). It is the
 *                    whole index: no search, one small read.
 *   headers_off      passage headers, grouped by bucket (a passage that fits many buckets is copied into each).
 *                    The picker reads one bucket's headers in one read, and tests them in RAM.
 *   pools_off        the deck pool table: npools entries of st_pool (4 B): the unit ids of a pool are contiguous.
 *   text_off         text records: effects, then the body compressed with the codec in codec_tables.c.
 *
 * All numbers little-endian. Offsets are bytes from the start of the image.
 */
#ifndef ST_BANK_H
#define ST_BANK_H
#include <stdint.h>

#define ST_MAGIC      0x4B4E4253u   /* "SBNK" */
#define ST_VERSION    1u

typedef struct {
    uint32_t magic, version, build, nunits;
    uint32_t buckets_off, nbuckets;
    uint32_t headers_off, headers_len;
    uint32_t pools_off, npools;
    uint32_t text_off, text_len;
    uint32_t reserved[4];
} st_bank_hdr;                                   /* 64 bytes */

typedef struct {
    uint32_t off;      /* bytes from headers_off */
    uint16_t nbytes;   /* bytes of headers in this bucket */
    uint16_t count;    /* passages in this bucket */
} st_bucket;                                     /* 8 bytes */

typedef struct {
    uint16_t first;    /* first unit id of the pool */
    uint16_t count;
} st_pool;                                       /* 4 bytes */

/* ---- Bands: the kinds of moment, tried in this order (systems memo section 5) ------------------------------ */
enum { ST_REPLY = 0, ST_CLOCK, ST_BEAT, ST_THREAD, ST_ROUTINE, ST_TEXTURE, ST_LINE, ST_FRAG, ST_NBANDS };

/* ---- The bucket number of a moment, by band ------------------------------------------------------------------ */
#define ST_NREGION    16
#define ST_NDAYPART   8
#define ST_NACT       16
#define ST_NAWARE     8
#define ST_NTRIGGER   16
#define ST_NCLOCK     16
#define ST_NMILE      128
#define ST_NROOM      2048
#define ST_NFRAGPOOL  256

#define ST_B_REPLY    0u                                         /* trigger x awareness          128 */
#define ST_B_CLOCK    (ST_B_REPLY + ST_NTRIGGER * ST_NAWARE)     /* clock kind x region          256 */
#define ST_B_BEAT     (ST_B_CLOCK + ST_NCLOCK * ST_NREGION)      /* milestone                    128 */
#define ST_B_THREAD   (ST_B_BEAT + ST_NMILE)                     /* room                        2048 */
#define ST_B_ROUTINE  (ST_B_THREAD + ST_NROOM)                   /* region x day part x activity 2048 */
#define ST_B_TEXTURE  (ST_B_ROUTINE + ST_NREGION * ST_NDAYPART * ST_NACT)  /* region x day part   128 */
#define ST_B_LINE     (ST_B_TEXTURE + ST_NREGION * ST_NDAYPART)  /* region x awareness           128 */
#define ST_B_FRAG     (ST_B_LINE + ST_NREGION * ST_NAWARE)       /* fragment pool                256 */
#define ST_NBUCKETS   (ST_B_FRAG + ST_NFRAGPOOL)                 /* 5,120 buckets, 40,960 bytes      */
/* Texture and line passages that hold anywhere are filed once, under region 0, and the picker reads the
 * region's bucket and region 0's: two small reads instead of a copy in every region. */

/* ---- A passage header, as packed bytes (12 + 4 x ncond + ntag) ----------------------------------------------
 *   0-1   unit id (its spent or dealt bit in the ledger)
 *   2     band (bits 0-2) | rule (bits 3-4) | ncond (bits 5-7, at most 7)
 *   3     ntag (bits 0-1) | nudge (bits 2-3) | bias axis (bits 4-5, 0 none) | line (bit 6: brings its own line)
 *   4-5   deck pool (0xFFFF none)
 *   6-9   text record offset, from text_off
 *   10-11 text record length
 *   then  ncond conditions of 4 bytes: var, op | weight << 4, value (16 bits)
 *   then  ntag tag numbers of 1 byte (0 to 127)
 */
#define ST_HDR_FIXED  12
enum { ST_ONCE = 0, ST_DECK = 1, ST_HABIT = 2 };

/* ---- Conditions ---------------------------------------------------------------------------------------------- */
enum {                     /* ops */
    ST_EQ = 0, ST_NE, ST_GE, ST_LE,
    ST_IN,                 /* value is a 16-bit mask; true if bit (var) is set */
    ST_SET, ST_CLR         /* var is a bit set (facts, items); value is the bit */
};
/* Variables (the ledger as the conditions see it). 0..63 scalars, 64..159 counters, 200.. bit sets. */
enum {
    V_REGION = 0, V_DAYPART, V_ACT, V_AWARE, V_BSTATE, V_TIER, V_ROOM, V_VDAY, V_TRIGGER, V_TRIG_ARG,
    V_MINUTE, V_WARMTH, V_FOOD, V_REST, V_LIGHT, V_SEASON, V_MILESTONE, V_CLOCKKIND, V_WEEKDAY, V_MONTH,
    /* computed when tested, from the night history and the clock */
    V_LOOKS_11, V_BREACH_7, V_KEPT_7, V_DAYS_AWAY, V_FIRST_LIFT,
    V_NSCALAR,
    V_CTR0 = 64,           /* counters 0..95 */
    V_FACTS = 200, V_ITEMS = 201
};

/* ---- Effects (in the text record, before the body): 4 bytes each: op, target, value16 ------------------------ */
enum { E_SET = 1, E_CLR, E_ADD, E_GIVE, E_TAKE, E_REMEMBER };

/* ---- Body markup bytes (after decoding) ---------------------------------------------------------------------- */
#define M_SAYS     0x01    /* a spoken subtitle line follows (at most 14 words) */
#define M_WRITES   0x02    /* her hand */
#define M_TYPES    0x03    /* the building's typed voice */
#define M_PAGE     0x04    /* page break */
#define M_STENCIL  0x05    /* text painted in the picture */
#define M_SLOT     0x1A    /* then slot id, then format */
#define M_ALT      0x1C    /* alternates: M_ALT a M_ALTSEP b M_ALTSEP c M_ALTEND */
#define M_ALTSEP   0x1D
#define M_ALTEND   0x1E
#define M_FRAG     0x1F    /* then fragment pool number: expands one fragment, picked like a passage */

enum { S_VDAY = 0, S_LOOKS_11, S_TIME, S_ROOM, S_BREACH_7, S_DAYS_AWAY, S_BREACH_ALL };
enum { F_WORDS = 0, F_DIGITS, F_TWO, F_TIME_SAID, F_TIME_DIGITS, F_STAMP };

#endif /* ST_BANK_H */
