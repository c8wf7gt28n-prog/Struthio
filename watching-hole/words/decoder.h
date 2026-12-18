#ifndef WH_WORDS_DECODER_H
#define WH_WORDS_DECODER_H

#include <stddef.h>
#include <stdint.h>

/* Read-only views into a caller-owned WHW1 byte array. Keep it unchanged. */
typedef struct wh_text_bank {
    const uint8_t *dict_index, *words, *row_index, *rows;
    uint32_t count, packed;
    uint16_t nwords, letters;
} wh_text_bank;

/* Open checks all offsets, codes and the CRC. Returns 1 on success, else 0. */
int wh_text_open(wh_text_bank *db, const uint8_t *pack, size_t size);
uint32_t wh_text_count(const wh_text_bank *db);

/* Row 0 is the first data row. Use NULL, 0 for the output to measure.
 * Returns 1 on success, 0 for invalid input or -1 for a short buffer.
 * When provided, length receives the byte count excluding the trailing NUL,
 * including for short buffers. Output is empty on errors if capacity permits.
 * Output and length must be separate from each other and from pack and db. */
int wh_text_read(const wh_text_bank *db, uint32_t row, char *dst,
                 size_t capacity, size_t *length);

#endif
