#include "decoder.h"

static uint16_t le16(const uint8_t *p)
{
    return (uint16_t)(p[0] | ((uint16_t)p[1] << 8));
}

static uint32_t le32(const uint8_t *p)
{
    return le16(p) | ((uint32_t)le16(p + 2) << 16);
}

static uint32_t crc32_wh(const uint8_t *p, size_t n)
{
    uint32_t crc = UINT32_MAX;
    while (n--) {
        crc ^= *p++;
        for (unsigned i = 0; i < 8; ++i)
            crc = (crc >> 1) ^ ((crc & 1u) ? UINT32_C(0xedb88320) : 0u);
    }
    return ~crc;
}

uint32_t wh_text_count(const wh_text_bank *db)
{
    return db ? db->count : 0;
}

int wh_text_read(const wh_text_bank *db, uint32_t row, char *dst,
                 size_t capacity, size_t *length)
{
    size_t used = 0;
    if (length) *length = 0;
    if (dst && capacity) dst[0] = '\0';
    if ((!dst && capacity) || !db || row >= db->count) return 0;
    const uint8_t *offset = db->row_index + 4u * row;
    uint32_t i = le32(offset), end = le32(offset + 4);
    if (i > end || end > db->packed) return 0;
    while (i < end) {
        const uint8_t *s = db->rows + i++;
        size_t n = 1;
        unsigned id = *s;
        if (id < 32 || id > 126) {
            if (id >= 240) {
                if (i == end) goto invalid;
                id = 145 + (id - 240) * 256 + db->rows[i++];
            } else if (id >= 127) {
                id -= 95;
            }
            if (id >= db->nwords) goto invalid;
            const uint8_t *entry = db->dict_index + 2u * id;
            uint16_t a = le16(entry), b = le16(entry + 2);
            if (a >= b || b > db->letters) goto invalid;
            s = db->words + a;
            n = b - a;
        }
        /* Reserve one byte for the terminator even when measuring. */
        if (used >= SIZE_MAX - n) goto invalid;
        if (dst && used + n < capacity)
            for (size_t j = 0; j < n; ++j) dst[used+j] = (char)s[j];
        used += n;
    }
    if (length) *length = used;
    if (dst) {
        if (used >= capacity) {
            if (capacity) dst[0] = '\0';
            return -1;
        }
        dst[used] = '\0';
    }
    return 1;
invalid:
    if (dst && capacity) dst[0] = '\0';
    return 0;
}

int wh_text_open(wh_text_bank *db, const uint8_t *pack, size_t size)
{
    if (!db) return 0;
    db->count = 0;
    if (!pack || size < 30 || pack[0] != 'W' || pack[1] != 'H' ||
        pack[2] != 'W' || pack[3] != '1') return 0;
    uint32_t count = le32(pack + 4);
    db->nwords = le16(pack + 8);
    db->letters = le16(pack + 10);
    db->packed = le32(pack + 12);
    uint64_t expected = 26u + 4 * (uint64_t)count + 2u * db->nwords
                         + db->letters + db->packed;
    if (!count || db->nwords > 4241 || expected > UINT32_MAX || expected != size ||
        crc32_wh(pack, size - 4) != le32(pack + size - 4)) return 0;
    db->dict_index = pack + 16;
    db->words = db->dict_index + 2u * (db->nwords + 1u);
    db->row_index = db->words + db->letters;
    db->rows = db->row_index + 4u * (count + 1u);
    if (le16(db->dict_index) || le16(db->dict_index + 2u*db->nwords) != db->letters ||
        le32(db->row_index) || le32(db->row_index + 4u*count) != db->packed) return 0;
    for (unsigned i = 0; i < db->nwords; ++i) {
        const uint8_t *p = db->dict_index + 2u * i;
        uint16_t a = le16(p), b = le16(p + 2);
        if (b <= a || b - a < 2 || b - a > 31 || b > db->letters) return 0;
    }
    for (unsigned i = 0; i < db->letters; ++i)
        if (db->words[i] < 32 || db->words[i] > 126) return 0;
    db->count = count;
    for (uint32_t i = 0; i < count; ++i) {
        if (wh_text_read(db, i, NULL, 0, NULL) != 1) {
            db->count = 0;
            return 0;
        }
    }
    return 1;
}
