/*
 * codec.c - the text decoder: one shared Huffman code over word pieces.
 *
 * The packer (pack.py) learns, from the whole text, up to ST_NSYM pieces: the 256 bytes, then pieces made by
 * joining the commonest adjacent pair again and again (" the", "ing", " she", " the light" ...). Each piece
 * above 255 is stored as its two parts (st_pairs, 4 bytes a piece). One canonical Huffman code over the pieces
 * (st_hcount, st_hsym) then gives common pieces short codes. Both tables are made at build time and live in
 * the processor's own flash with the program (codec_tables.c), so decoding needs no NAND read and no RAM
 * table: a passage decodes alone, from its first bit.
 *
 * Bits are read least significant first from each byte; a code is read one bit at a time, most significant
 * bit first, as Mark Adler's puff.c reads deflate's codes. Slow per bit, but a page of print is a few
 * thousand bits.
 */
#include "story.h"

extern const uint16_t st_hcount[16];    /* codes of each length 1..15 (index 0 unused) */
extern const uint16_t st_hsym[];        /* symbols in canonical order */
extern const uint16_t st_pairs[][2];    /* for a piece p >= 256: its two parts */

int st_decode(const uint8_t *in, int inlen, uint8_t *out, int outlen)
{
    uint32_t bitbuf = 0;
    int bitcnt = 0, pos = 0, o = 0;
    uint16_t stack[32];
    while (o < outlen) {
        int code = 0, first = 0, index = 0, sym = -1;
        for (int len = 1; len < 16; len++) {
            if (bitcnt == 0) {
                if (pos >= inlen) return -1;
                bitbuf = in[pos++];
                bitcnt = 8;
            }
            code |= (int)(bitbuf & 1u);
            bitbuf >>= 1;
            bitcnt--;
            int count = st_hcount[len];
            if (code - count < first) { sym = st_hsym[index + (code - first)]; break; }
            index += count;
            first += count;
            first <<= 1;
            code <<= 1;
        }
        if (sym < 0) return -1;
        int sp = 0;
        stack[sp++] = (uint16_t)sym;
        while (sp) {
            uint16_t s = stack[--sp];
            if (s < 256) {
                if (o >= outlen) return -1;
                out[o++] = (uint8_t)s;
            } else {
                if (sp > 30) return -1;
                stack[sp++] = st_pairs[s - 256][1];
                stack[sp++] = st_pairs[s - 256][0];
            }
        }
    }
    return o;
}
