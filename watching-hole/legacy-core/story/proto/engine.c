/*
 * engine.c - the story engine's chip side: picker, body reader, filler, seen, layout. See story.h.
 *
 * Freestanding C99: no library, no heap, no floats. RAM it owns while a page change runs (not kept in sleep):
 * the bank header (64 B), one window of headers (ST_HBUF), and the caller's buffers. The ledger is the caller's
 * (in SRAM2). Every NAND read goes through st_nand_read, which the measurements count.
 */
#include "story.h"

#ifndef ST_HBUF
#define ST_HBUF 2048           /* one NAND page: the header window, then the compressed record */
#endif

uint32_t st_stat_reads, st_stat_bytes;
static st_bank_hdr H;
static uint8_t hbuf[ST_HBUF];

extern const uint8_t st_tag_cool[ST_TAGS];       /* visit days a tag rests after use (codec_tables.c) */

static uint16_t rd16(const uint8_t *p) { return (uint16_t)(p[0] | (p[1] << 8)); }
static uint32_t rd32(const uint8_t *p) { return p[0] | (p[1] << 8) | ((uint32_t)p[2] << 16) | ((uint32_t)p[3] << 24); }
static void zero(void *d, uint32_t n) { uint8_t *p = d; while (n--) *p++ = 0; }

static uint32_t mix(uint32_t h)
{
    h ^= h >> 16; h *= 0x7feb352du; h ^= h >> 15; h *= 0x846ca68bu; h ^= h >> 16;
    return h;
}

static int nread(uint32_t addr, void *buf, uint32_t n)
{
    st_stat_reads++;
    st_stat_bytes += n;
    return st_nand_read(addr, buf, n);
}

uint32_t st_crc32(const void *p, uint32_t n)
{
    const uint8_t *b = p;
    uint32_t c = 0xFFFFFFFFu;
    while (n--) {
        c ^= *b++;
        for (int k = 0; k < 8; k++) c = (c >> 1) ^ (0xEDB88320u & (0u - (c & 1u)));
    }
    return ~c;
}

int st_open(st_bank_hdr *h)
{
    if (nread(0, &H, sizeof H)) return -1;
    if (H.magic != ST_MAGIC || H.version != ST_VERSION || H.nbuckets != ST_NBUCKETS) return -2;
    if (h) { const uint8_t *s = (const uint8_t *)&H; uint8_t *d = (uint8_t *)h; for (unsigned i = 0; i < sizeof H; i++) d[i] = s[i]; }
    return 0;
}

void st_ledger_init(st_ledger *L, uint32_t seed, uint32_t build)
{
    zero(L, sizeof *L);
    L->magic = 0x4C445347u;   /* "GSDL" */
    L->seed = seed;
    L->build = build;
}

/* ---- Wake: the derived numbers, from the ledger alone ------------------------------------------------------- */
static int nights_with(const st_ledger *L, int n, uint8_t mask)
{
    int c = 0;
    for (int i = 0; i < n && i < 64; i++) c += (L->nights[i] & mask) != 0;
    return c;
}

void st_wake(st_ledger *L)
{
    uint16_t *sc = L->sc;
    uint32_t m = sc[V_MINUTE] % 1440u;
    /* day parts: 0 none, 1 dawn 04-06, 2 morning 06-12, 3 afternoon 12-18, 4 evening 18-24, 5 night 00-02,
       6 the Witching Hour 02-04 */
    sc[V_DAYPART] = m < 120 ? 5 : m < 240 ? 6 : m < 360 ? 1 : m < 720 ? 2 : m < 1080 ? 3 : 4;
    sc[V_LOOKS_11] = (uint16_t)nights_with(L, 11, N_LOOKED);
    sc[V_BREACH_7] = (uint16_t)nights_with(L, 7, N_WH_BREACH);
    sc[V_KEPT_7] = (uint16_t)nights_with(L, 7, N_WH_KEPT);
    sc[V_DAYS_AWAY] = (uint16_t)(L->last_down && L->now_local > L->last_down ?
                                 (L->now_local - L->last_down) / 86400u : 0);
    /* world bias, starting numbers (systems memo section 5): middle from a quarter of 28 nights, high from half */
    int w = nights_with(L, 28, N_WH_KEPT), s = L->ctr[0] > 28 ? 28 : L->ctr[0], x = nights_with(L, 28, N_WH_BREACH);
    L->bias[0] = (uint8_t)(w >= 14 ? 2 : w >= 7 ? 1 : 0);
    L->bias[1] = (uint8_t)(s >= 14 ? 2 : s >= 7 ? 1 : 0);
    L->bias[2] = (uint8_t)(x >= 14 ? 2 : x >= 7 ? 1 : 0);
    L->line_said = 0;
}

/* ---- The picker ----------------------------------------------------------------------------------------------- */
static uint32_t bucket_of(const st_ledger *L, int band)
{
    const uint16_t *sc = L->sc;
    uint32_t rg = sc[V_REGION] % ST_NREGION, dp = sc[V_DAYPART] % ST_NDAYPART, aw = sc[V_AWARE] % ST_NAWARE;
    switch (band) {
    case ST_REPLY:   return ST_B_REPLY + (sc[V_TRIGGER] % ST_NTRIGGER) * ST_NAWARE + aw;
    case ST_CLOCK:   return ST_B_CLOCK + (sc[V_CLOCKKIND] % ST_NCLOCK) * ST_NREGION + rg;
    case ST_BEAT:    return ST_B_BEAT + sc[V_MILESTONE] % ST_NMILE;
    case ST_THREAD:  return ST_B_THREAD + sc[V_ROOM] % ST_NROOM;
    case ST_ROUTINE: return ST_B_ROUTINE + (rg * ST_NDAYPART + dp) * ST_NACT + sc[V_ACT] % ST_NACT;
    case ST_TEXTURE: return ST_B_TEXTURE + rg * ST_NDAYPART + dp;
    case ST_LINE:    return ST_B_LINE + rg * ST_NAWARE + aw;
    default:         return 0xFFFFFFFFu;
    }
}

static int bitget(const uint8_t *b, uint32_t i) { return (b[i >> 3] >> (i & 7)) & 1; }
static int cycle_of(const st_ledger *L, uint16_t pool)
{
    return pool >= ST_POOLS ? 0 : (L->cycle[pool >> 1] >> ((pool & 1) * 4)) & 15;
}

static int test(const st_ledger *L, const uint8_t *c)
{
    uint8_t var = c[0], op = c[1] & 15;
    uint32_t val = rd16(c + 2), x;
    if (op == ST_SET || op == ST_CLR) {
        const uint8_t *bs = var == V_FACTS ? L->facts : var == V_ITEMS ? L->items : 0;
        uint32_t lim = var == V_FACTS ? 2048u : 512u;
        if (!bs || val >= lim) return 0;
        return bitget(bs, val) == (op == ST_SET);
    }
    if (var < V_NSCALAR) x = L->sc[var];
    else if (var >= V_CTR0 && var < V_CTR0 + 96) x = L->ctr[var - V_CTR0];
    else return 0;
    switch (op) {
    case ST_EQ: return x == val;
    case ST_NE: return x != val;
    case ST_GE: return x >= val;
    case ST_LE: return x <= val;
    case ST_IN: return x < 16 && ((val >> x) & 1);
    default:    return 0;
    }
}

static int recent_has(const st_ledger *L, uint16_t unit)
{
    for (unsigned i = 0; i < ST_RECENT; i++) if (L->recent[i] == (uint16_t)(unit + 1)) return 1;
    return 0;
}

static void reshuffle(st_ledger *L, uint16_t pool)
{
    uint8_t e[4];
    if (pool >= ST_POOLS || pool >= H.npools) return;
    if (nread(H.pools_off + 4u * pool, e, 4)) return;
    uint32_t first = rd16(e), n = rd16(e + 2);
    for (uint32_t u = first; u < first + n && u < ST_UNITS; u++) L->spent[u >> 3] &= (uint8_t)~(1u << (u & 7));
    uint8_t c = (uint8_t)((cycle_of(L, pool) + 1) & 15);
    uint8_t *b = &L->cycle[pool >> 1];
    *b = (pool & 1) ? (uint8_t)((*b & 0x0F) | (c << 4)) : (uint8_t)((*b & 0xF0) | c);
}

static int pick_in(st_ledger *L, int band, uint32_t bucket, uint32_t min_spec, st_pick_t *out);

int st_pick_in(st_ledger *L, int band, uint32_t bucket, st_pick_t *out)
{
    return pick_in(L, band, bucket, 0, out);
}

/* min_spec: the line band speaks only when it has something particular to say (systems memo section 5: a line
 * needs specificity 4 or more). Headers are sorted by what they could score, so the scan stops at the first
 * header that could not reach min_spec, or could not beat the best found. */
static int pick_in(st_ledger *L, int band, uint32_t bucket, uint32_t min_spec, st_pick_t *out)
{
    uint8_t e[8];
    if (bucket >= ST_NBUCKETS || nread(H.buckets_off + 8u * bucket, e, 8)) return 0;
    uint32_t off = rd32(e), nbytes = rd16(e + 4), count = rd16(e + 6);
    if (!count) return 0;
    const uint16_t vday = L->sc[V_VDAY];
    const int biased = band == ST_ROUTINE || band == ST_TEXTURE || band == ST_LINE;
    uint16_t blocked[8];
    int nblocked = 0, have = 0, tried = 0;
    uint32_t bspec = 0, brank = 0, bhash = 0;

    for (int pass = 0; pass < 2; pass++) {
        uint32_t pos = 0;
        int done = 0;
        while (pos < nbytes && !done) {
            uint32_t n = nbytes - pos > ST_HBUF ? ST_HBUF : nbytes - pos, p = 0;
            if (nread(H.headers_off + off + pos, hbuf, n)) return 0;
            while (p + ST_HDR_FIXED <= n) {
                const uint8_t *h = hbuf + p;
                uint32_t ncond = h[2] >> 5, ntag = h[3] & 3, len = ST_HDR_FIXED + 4 * ncond + ntag;
                if (p + len > n) break;                  /* straddles the window: read again from here */
                p += len;
                tried++;
                uint16_t unit = rd16(h), pool = rd16(h + 4);
                uint8_t rule = (h[2] >> 3) & 3;
                int dealt = 0;
                if (unit >= ST_UNITS) continue;
                if (rule != ST_HABIT && bitget(L->spent, unit)) {
                    if (rule == ST_ONCE) continue;
                    dealt = 1;
                }
                if (recent_has(L, unit)) continue;
                const uint8_t *c = h + ST_HDR_FIXED, *t = c + 4 * ncond;
                uint32_t potential = (h[3] >> 2) & 3;
                for (uint32_t k = 0; k < ncond; k++) potential += (c[4 * k + 1] >> 4) & 7;
                if (potential < min_spec || (have && potential < bspec)) { done = 1; break; }   /* sorted */
                int ok = 1;
                for (uint32_t k = 0; k < ntag && ok; k++) {
                    uint16_t d = L->tag_day[t[k] & 127];
                    if (d && (uint16_t)(vday - d) < st_tag_cool[t[k] & 127]) ok = 0;
                }
                uint32_t spec = 0;
                for (uint32_t k = 0; k < ncond && ok; k++, c += 4) {
                    if (!test(L, c)) ok = 0;
                    else spec += (c[1] >> 4) & 7;
                }
                if (!ok) continue;
                if (dealt) {                             /* eligible but for the deck: note the pool */
                    int seen = 0;
                    for (int k = 0; k < nblocked; k++) seen |= blocked[k] == pool;
                    if (!seen && nblocked < 8) blocked[nblocked++] = pool;
                    continue;
                }
                spec += (h[3] >> 2) & 3;                 /* the writer's nudge counts with specificity */
                uint32_t rank = 0, axis = (h[3] >> 4) & 3;
                if (rule == ST_DECK && cycle_of(L, pool) == 0) rank += 2;   /* fresh */
                if (biased && axis) rank += L->bias[axis - 1];
                uint32_t hh = mix(L->seed ^ mix(unit * 2654435761u ^ ((uint32_t)vday << 16) ^ L->sc[V_TRIGGER]));
                if (!have || spec > bspec || (spec == bspec && (rank > brank || (rank == brank && hh > bhash)))) {
                    have = 1; bspec = spec; brank = rank; bhash = hh;
                    out->unit = unit; out->pool = pool; out->band = (uint8_t)band; out->rule = rule;
                    out->spec = (uint8_t)spec; out->rank2 = (uint8_t)rank; out->hash = hh;
                    out->text_off = rd32(h + 6); out->text_len = rd16(h + 10);
                    out->ntag = (uint8_t)ntag;
                    for (uint32_t k = 0; k < 3; k++) out->tags[k] = k < ntag ? t[k] : 0;
                }
            }
            if (p == 0) return 0;                        /* a header larger than the window: packer error */
            pos += p;
        }
        if (have || !nblocked) break;
        for (int k = 0; k < nblocked; k++) reshuffle(L, blocked[k]);   /* the deck is through: shuffle, retry */
        nblocked = 0;
    }
    out->tried = (uint16_t)tried;
    return have;
}

static int better(const st_pick_t *a, const st_pick_t *b)      /* a beats b */
{
    if (a->spec != b->spec) return a->spec > b->spec;
    if (a->rank2 != b->rank2) return a->rank2 > b->rank2;
    return a->hash > b->hash;
}

int st_pick(st_ledger *L, int band_first, int band_last, st_pick_t *out)
{
    for (int b = band_first; b <= band_last; b++) {
        uint32_t min_spec = b == ST_LINE ? 4 : 0;
        int got = pick_in(L, b, bucket_of(L, b), min_spec, out);
        if ((b == ST_TEXTURE || b == ST_LINE) && L->sc[V_REGION] % ST_NREGION) {
            st_pick_t any;                       /* the passages that hold in any region */
            uint16_t keep = L->sc[V_REGION];
            L->sc[V_REGION] = 0;
            uint32_t bk = bucket_of(L, b);
            L->sc[V_REGION] = keep;
            if (pick_in(L, b, bk, min_spec, &any) && (!got || better(&any, out))) { *out = any; got = 1; }
        }
        if (got) return 1;
    }
    return 0;
}

/* ---- The body: effects, then the compressed text --------------------------------------------------------------- */
int st_body(const st_pick_t *p, uint8_t *raw, int cap, uint8_t *effects, int *neffects)
{
    uint32_t n = p->text_len;
    if (n > ST_HBUF || nread(H.text_off + p->text_off, hbuf, n)) return -1;
    uint32_t ne = hbuf[0], q = 1 + 4 * ne;
    if (q + 2 > n) return -1;
    for (uint32_t i = 0; i < 4 * ne && i < 32; i++) effects[i] = hbuf[1 + i];
    *neffects = (int)(ne > 8 ? 8 : ne);
    uint32_t dlen = rd16(hbuf + q);
    if ((int)dlen > cap) return -1;
    return st_decode(hbuf + q + 2, (int)(n - q - 2), raw, (int)dlen);
}

/* ---- The filler -------------------------------------------------------------------------------------------------- */
typedef struct {
    st_ledger *L;
    const st_pick_t *p;
    char *out;
    int cap, o, depth;
    st_block *blk;
    int maxb, nb, page;
} fill_t;

static void put(fill_t *f, char c) { if (f->o < f->cap - 1) f->out[f->o++] = c; }
static void puts_(fill_t *f, const char *s) { while (*s) put(f, *s++); }

static const char *const ones[20] = {"zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
    "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen"};
static const char *const tens[10] = {"", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty",
    "ninety"};

static void put_digits(fill_t *f, uint32_t v, int width)
{
    char t[10];
    int n = 0;
    do { t[n++] = (char)('0' + v % 10); v /= 10; } while (v && n < 10);
    while (n < width) t[n++] = '0';
    while (n) put(f, t[--n]);
}

static void put_words(fill_t *f, uint32_t v)
{
    if (v >= 100) { put_digits(f, v, 1); return; }
    if (v < 20) { puts_(f, ones[v]); return; }
    puts_(f, tens[v / 10]);
    if (v % 10) { put(f, '-'); puts_(f, ones[v % 10]); }
}

static void put_time_said(fill_t *f, uint32_t m)
{
    uint32_t h = (m / 60) % 24, mm = ((m % 60) + 2) / 5 * 5;
    if (mm == 60) { mm = 0; h = (h + 1) % 24; }
    uint32_t h12 = h % 12 ? h % 12 : 12, n12 = (h + 1) % 12 ? (h + 1) % 12 : 12;
    if (mm == 0) { put_words(f, h12); puts_(f, " o'clock"); return; }
    if (mm == 15) { puts_(f, "quarter past "); put_words(f, h12); return; }
    if (mm == 30) { puts_(f, "half past "); put_words(f, h12); return; }
    if (mm == 45) { puts_(f, "quarter to "); put_words(f, n12); return; }
    if (mm < 30) { put_words(f, mm); puts_(f, " past "); put_words(f, h12); return; }
    put_words(f, 60 - mm); puts_(f, " to "); put_words(f, n12);
}

static void put_slot(fill_t *f, uint8_t slot, uint8_t fmt)
{
    const uint16_t *sc = f->L->sc;
    uint32_t v;
    int at = f->o, k = f->o - 1;                     /* a sentence start gets a capital, as a writer would */
    while (k >= 0 && f->out[k] == ' ') k--;
    int cap = k < 0 || (f->nb > 0 && k < f->blk[f->nb - 1].start) || f->out[k] == '.' || f->out[k] == '?' ||
              f->out[k] == '!' || f->out[k] == '\n';
    switch (slot) {
    case S_VDAY:      v = sc[V_VDAY]; break;
    case S_LOOKS_11:  v = sc[V_LOOKS_11]; break;
    case S_TIME:      v = sc[V_MINUTE]; break;
    case S_ROOM:      v = sc[V_ROOM]; break;
    case S_BREACH_7:  v = sc[V_BREACH_7]; break;
    case S_DAYS_AWAY: v = sc[V_DAYS_AWAY]; break;
    case S_BREACH_ALL: v = f->L->ctr[1]; break;
    default:          v = 0;
    }
    switch (fmt) {
    case F_WORDS:       put_words(f, v); break;
    case F_DIGITS:      put_digits(f, v, 1); break;
    case F_TWO:         put_digits(f, v, 2); break;
    case F_TIME_SAID:   put_time_said(f, v); break;
    case F_TIME_DIGITS: put_digits(f, (v / 60) % 24, 2); put(f, ':'); put_digits(f, v % 60, 2); break;
    case F_STAMP:       put(f, 'B'); put_digits(f, v / 256, 1); put(f, '-'); put_digits(f, v % 256, 2); break;
    }
    if (cap && at < f->o && f->out[at] >= 'a' && f->out[at] <= 'z') f->out[at] = (char)(f->out[at] - 32);
}

static void open_block(fill_t *f, uint8_t kind)
{
    if (f->nb > 0 && f->blk[f->nb - 1].len == 0 && f->blk[f->nb - 1].start == f->o) f->nb--;   /* drop empty */
    if (f->nb > 0) f->blk[f->nb - 1].len = (uint16_t)(f->o - f->blk[f->nb - 1].start);
    if (f->nb >= f->maxb) return;
    st_block *b = &f->blk[f->nb++];
    b->kind = kind; b->page = (uint8_t)f->page; b->start = (uint16_t)f->o; b->len = 0;
}

static void emit(fill_t *f, const uint8_t *r, int a, int b);

static void emit_frag(fill_t *f, uint8_t pool)
{
    st_pick_t fp;
    uint8_t fr[256], eff[32];
    int ne;
    if (f->depth >= 2 || !st_pick_in(f->L, ST_FRAG, ST_B_FRAG + pool, &fp)) return;
    int n = st_body(&fp, fr, sizeof fr, eff, &ne);
    if (n <= 0) return;
    if (fp.rule == ST_DECK && fp.unit < ST_UNITS) f->L->spent[fp.unit >> 3] |= (uint8_t)(1u << (fp.unit & 7));
    f->depth++;
    emit(f, fr, 0, n);
    f->depth--;
}

static void emit(fill_t *f, const uint8_t *r, int a, int b)
{
    for (int i = a; i < b; i++) {
        uint8_t c = r[i];
        if (c == M_SAYS || c == M_WRITES || c == M_TYPES || c == M_STENCIL) {
            if (f->depth == 0) open_block(f, c);
        } else if (c == M_PAGE) {
            f->page++;
            if (f->nb > 0) open_block(f, f->blk[f->nb - 1].kind);
        } else if (c == M_SLOT && i + 2 < b) {
            put_slot(f, r[i + 1], r[i + 2]);
            i += 2;
        } else if (c == M_FRAG && i + 1 < b) {
            emit_frag(f, r[++i]);
        } else if (c == M_ALT) {
            int n = 1, j = i + 1, end;
            for (end = j; end < b && r[end] != M_ALTEND; end++) if (r[end] == M_ALTSEP) n++;
            uint32_t k = (cycle_of(f->L, f->p->pool) + (mix(f->L->seed ^ f->p->unit) >> 8)) % (uint32_t)n;
            int s = j;
            for (; s < end && k; s++) if (r[s] == M_ALTSEP) k--;
            int e = s;
            while (e < end && r[e] != M_ALTSEP) e++;
            f->depth++;
            emit(f, r, s, e);
            f->depth--;
            i = end;
        } else if (c >= 0x20 || c == '\n') {
            put(f, (char)c);
        }
    }
}

int st_fill(st_ledger *L, const st_pick_t *p, const uint8_t *raw, int n, char *out, int cap,
            st_block *blocks, int maxblocks, int *nblocks)
{
    fill_t f = {L, p, out, cap, 0, 0, blocks, maxblocks, 0, 0};
    emit(&f, raw, 0, n);
    if (f.nb > 0) f.blk[f.nb - 1].len = (uint16_t)(f.o - f.blk[f.nb - 1].start);
    out[f.o] = 0;
    *nblocks = f.nb;
    return f.o;
}

/* ---- Seen: held 3 s ------------------------------------------------------------------------------------------- */
void st_seen(st_ledger *L, const st_pick_t *p, const uint8_t *eff, int ne)
{
    uint16_t u = p->unit;
    if (u < ST_UNITS && p->rule != ST_HABIT) L->spent[u >> 3] |= (uint8_t)(1u << (u & 7));
    L->recent[L->recent_head] = (uint16_t)(u + 1);
    L->recent_head = (uint8_t)((L->recent_head + 1) % ST_RECENT);
    for (int k = 0; k < p->ntag && k < 3; k++) L->tag_day[p->tags[k] & 127] = L->sc[V_VDAY] ? L->sc[V_VDAY] : 1;
    for (int k = 0; k < ne; k++, eff += 4) {
        uint8_t op = eff[0], tg = eff[1];
        uint16_t v = rd16(eff + 2);
        switch (op) {
        case E_SET:  if (v < 2048) L->facts[v >> 3] |= (uint8_t)(1u << (v & 7)); break;
        case E_CLR:  if (v < 2048) L->facts[v >> 3] &= (uint8_t)~(1u << (v & 7)); break;
        case E_ADD:  if (tg < 96) L->ctr[tg] = (uint16_t)(L->ctr[tg] + (int16_t)v); break;
        case E_GIVE: if (v < 512) L->items[v >> 3] |= (uint8_t)(1u << (v & 7)); break;
        case E_TAKE: if (v < 512) L->items[v >> 3] &= (uint8_t)~(1u << (v & 7)); break;
        case E_REMEMBER: {
            int w = 0;                         /* replace the least memorable, then the oldest */
            for (int s = 1; s < (int)ST_MEMS; s++) {
                st_mem *a = &L->mem[s], *b = &L->mem[w];
                if (a->memorable < b->memorable || (a->memorable == b->memorable && a->day < b->day)) w = s;
            }
            st_mem *m = &L->mem[w];
            m->kind = tg; m->value16 = v; m->value8 = 0; m->memorable = (uint8_t)(tg >> 5 ? tg >> 5 : 1);
            m->called = 0; m->day = L->sc[V_VDAY];
        } break;
        }
    }
}

/* ---- Layout: the 6 x 10 font is monospace, so a line is a count of cells ----------------------------------------- */
int st_layout(const char *s, int n, int cols, int rows, uint16_t *starts, uint16_t *lens, int *nlines)
{
    int i = 0, nl = 0;
    while (i < n && nl < rows) {
        while (i < n && s[i] == ' ') i++;
        if (i >= n) break;
        int start = i, last_sp = -1, j = i;
        while (j < n && s[j] != '\n' && j - start < cols) { if (s[j] == ' ') last_sp = j; j++; }
        int end;
        if (j >= n || s[j] == '\n') end = j;
        else if (s[j] == ' ') end = j;
        else if (last_sp > start) end = last_sp;
        else end = j;                                  /* a word longer than the line: cut it */
        starts[nl] = (uint16_t)start; lens[nl] = (uint16_t)(end - start); nl++;
        i = end;
        if (i < n && s[i] == '\n') i++;
    }
    *nlines = nl;
    return i;                                          /* bytes laid out; the rest goes on the next page */
}
