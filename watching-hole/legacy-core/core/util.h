/*
 * util.h — the few library helpers the core needs, written out because the
 * core is freestanding (no libc). Everything here is static inline and keeps
 * no state, so it adds no globals.
 */
#ifndef KAS_UTIL_H
#define KAS_UTIL_H

#include <stdint.h>
#include <stddef.h>

static inline void kas_memset(void *dst, int v, size_t n)
{
    uint8_t *d = (uint8_t *)dst;
    for (size_t i = 0; i < n; i++)
        d[i] = (uint8_t)v;
}

static inline void kas_memcpy(void *dst, const void *src, size_t n)
{
    uint8_t *d = (uint8_t *)dst;
    const uint8_t *s = (const uint8_t *)src;
    for (size_t i = 0; i < n; i++)
        d[i] = s[i];
}

static inline int kas_memcmp(const void *a, const void *b, size_t n)
{
    const uint8_t *x = (const uint8_t *)a;
    const uint8_t *y = (const uint8_t *)b;
    for (size_t i = 0; i < n; i++)
        if (x[i] != y[i])
            return x[i] < y[i] ? -1 : 1;
    return 0;
}

static inline size_t kas_strlen(const char *s)
{
    size_t n = 0;
    if (!s)
        return 0;
    while (s[n])
        n++;
    return n;
}

static inline int kas_streq(const char *a, const char *b)
{
    size_t i = 0;
    if (!a || !b)
        return a == b;
    for (;; i++) {
        if (a[i] != b[i])
            return 0;
        if (!a[i])
            return 1;
    }
}

/* Copy src into dst (cap bytes, NUL included), truncating. Returns the length. */
static inline size_t kas_strcpy(char *dst, size_t cap, const char *src)
{
    size_t i = 0;
    if (!cap)
        return 0;
    if (src)
        for (; src[i] && i + 1 < cap; i++)
            dst[i] = src[i];
    dst[i] = 0;
    return i;
}

/* Append src to the string already in dst, truncating. Returns the new length. */
static inline size_t kas_strcat(char *dst, size_t cap, const char *src)
{
    size_t n = kas_strlen(dst);
    if (n >= cap)
        return n;
    return n + kas_strcpy(dst + n, cap - n, src);
}

/* Unsigned decimal. Returns the length written (NUL-terminated). */
static inline size_t kas_fmt_uint(char *dst, size_t cap, uint32_t v)
{
    char tmp[11];
    size_t n = 0, i = 0;
    do {
        tmp[n++] = (char)('0' + v % 10u);
        v /= 10u;
    } while (v && n < sizeof tmp);
    if (!cap)
        return 0;
    while (n && i + 1 < cap)
        dst[i++] = tmp[--n];
    dst[i] = 0;
    return i;
}

/* Two digits, no NUL. */
static inline void kas_fmt_2d(char *p, uint32_t v)
{
    p[0] = (char)('0' + (v / 10u) % 10u);
    p[1] = (char)('0' + v % 10u);
}

/* "21:14" from a minute of the day (0–1439). out needs 6 bytes. */
static inline void kas_fmt_hhmm(char *out, uint32_t minute_of_day)
{
    minute_of_day %= 1440u;
    kas_fmt_2d(out, minute_of_day / 60u);
    out[2] = ':';
    kas_fmt_2d(out + 3, minute_of_day % 60u);
    out[5] = 0;
}

/* Civil date from days since 1970-01-01 (H. Hinnant's algorithm, integers only). */
static inline void kas_civil(int32_t z, int32_t *y, uint32_t *m, uint32_t *d)
{
    z += 719468;
    int32_t era = (z >= 0 ? z : z - 146096) / 146097;
    uint32_t doe = (uint32_t)(z - era * 146097);
    uint32_t yoe = (doe - doe / 1460u + doe / 36524u - doe / 146096u) / 365u;
    uint32_t doy = doe - (365u * yoe + yoe / 4u - yoe / 100u);
    uint32_t mp = (5u * doy + 2u) / 153u;
    *d = doy - (153u * mp + 2u) / 5u + 1u;
    *m = mp < 10u ? mp + 3u : mp - 9u;
    *y = (int32_t)yoe + era * 400 + (*m <= 2u ? 1 : 0);
}

/* "MM-DD" from days since 1970. out needs 6 bytes. */
static inline void kas_fmt_mmdd(char *out, int32_t days)
{
    int32_t y;
    uint32_t m, d;
    kas_civil(days, &y, &m, &d);
    kas_fmt_2d(out, m);
    out[2] = '-';
    kas_fmt_2d(out + 3, d);
    out[5] = 0;
}

/* A number in words, 0–99 ("thirty-one"); digits above that. */
static inline size_t kas_numword(char *dst, size_t cap, uint32_t n, int capital)
{
    static const char *const ones[20] = {
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight",
        "nine", "ten", "eleven", "twelve", "thirteen", "fourteen", "fifteen",
        "sixteen", "seventeen", "eighteen", "nineteen"
    };
    static const char *const tens[10] = {
        "", "", "twenty", "thirty", "forty", "fifty", "sixty", "seventy",
        "eighty", "ninety"
    };
    size_t len;
    if (!cap)
        return 0;
    dst[0] = 0;
    if (n >= 100u)
        return kas_fmt_uint(dst, cap, n);
    if (n < 20u) {
        len = kas_strcpy(dst, cap, ones[n]);
    } else {
        len = kas_strcpy(dst, cap, tens[n / 10u]);
        if (n % 10u) {
            len = kas_strcat(dst, cap, "-");
            len = kas_strcat(dst, cap, ones[n % 10u]);
        }
    }
    if (capital && dst[0] >= 'a' && dst[0] <= 'z')
        dst[0] = (char)(dst[0] - 'a' + 'A');
    return len;
}

/* An hour of the clock in words, as she would say it: 21 -> "nine". */
static inline size_t kas_hourword(char *dst, size_t cap, uint32_t hour24, int capital)
{
    uint32_t h = hour24 % 12u;
    return kas_numword(dst, cap, h ? h : 12u, capital);
}

static inline uint32_t kas_popcount(uint32_t v)
{
    uint32_t n = 0;
    while (v) {
        n += v & 1u;
        v >>= 1;
    }
    return n;
}

#endif /* KAS_UTIL_H */
