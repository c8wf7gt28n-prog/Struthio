/* Host-side corpus comparison. Dynamic allocation is confined to the test. */
#include "decoder.h"

#include <stdio.h>
#include <stdlib.h>
#include <string.h>

#define CHECK(test) do { if (!(test)) { \
    fprintf(stderr, "decoder check failed on line %d: %s\n", __LINE__, #test); \
    exit(EXIT_FAILURE); } } while (0)

static uint8_t *load(const char *name, size_t *length)
{
    FILE *f = fopen(name, "rb");
    CHECK(f && fseek(f, 0, SEEK_END) == 0);
    long n = ftell(f);
    CHECK(n >= 0 && (uint64_t)n < SIZE_MAX);
    rewind(f);
    uint8_t *data = malloc((size_t)n + 1);
    CHECK(data && fread(data, 1, (size_t)n, f) == (size_t)n);
    CHECK(fclose(f) == 0);
    data[n] = 0;
    *length = (size_t)n;
    return data;
}

static char *next_line(char **cursor)
{
    char *s = *cursor;
    if (!*s) return NULL;
    *cursor += strcspn(s, "\r\n");
    if (**cursor == '\r') *(*cursor)++ = 0;
    if (**cursor == '\n') *(*cursor)++ = 0;
    return s;
}

/* Rebuild the checksum after deliberate damage so structural checks run. */
static int open_fixture(uint8_t *data, size_t size)
{
    uint32_t c = UINT32_MAX;
    for (size_t i = 0; i < size - 4; ++i) {
        c ^= data[i];
        for (int j = 0; j < 8; ++j)
            c = (c >> 1) ^ (UINT32_C(0xedb88320) & (0u - (c & 1u)));
    }
    for (unsigned j = 0; j < 4; ++j)
        data[size - 4 + j] = (uint8_t)(~c >> (8*j));
    wh_text_bank db;
    return wh_text_open(&db, data, size);
}

static void malformed(void)
{
    uint8_t data[] = {
        'W','H','W','1', 2,0,0,0, 1,0, 2,0, 3,0,0,0,
        0,0, 2,0, 'K','.',
        0,0,0,0, 1,0,0,0, 3,0,0,0,
        0,32,0, 0,0,0,0
    };
    CHECK(open_fixture(data, sizeof(data)) == 1);
    const uint8_t bad[][2] = {
        {0,'X'}, {7,255}, {8,255}, {11,255}, {15,255},
        {16,1}, {18,1}, {21,0}, {22,1}, {26,4}, {30,4},
        {34,1}, {34,240}, {35,255}, {36,240}
    };
    for (size_t i = 0; i < sizeof(bad)/sizeof(bad[0]); ++i) {
        uint8_t *field = data + bad[i][0], old = *field;
        *field = bad[i][1];
        CHECK(open_fixture(data, sizeof(data)) == 0);
        *field = old;
    }
}

int main(int argc, char **argv)
{
    if (argc != 3) {
        fprintf(stderr, "usage: %s INPUT.tsv words.bin\n", argv[0]);
        return EXIT_FAILURE;
    }
    malformed();
    size_t srcsize, size;
    char *src = (char *)load(argv[1], &srcsize), *cursor = src;
    uint8_t *pack = load(argv[2], &size);
    wh_text_bank db;
    CHECK(!wh_text_open(NULL, pack, size));
    CHECK(!wh_text_open(&db, NULL, size));
    CHECK(wh_text_open(&db, pack, size) == 1);
    uint32_t count = wh_text_count(&db);
    CHECK(count && count <= srcsize);
    CHECK(wh_text_read(&db, count, NULL, 0, NULL) == 0);
    CHECK(wh_text_read(&db, UINT32_MAX, NULL, 0, NULL) == 0);
    CHECK(wh_text_read(&db, 0, NULL, 1, NULL) == 0);
    char **lines = calloc(count, sizeof(*lines));
    char *header = next_line(&cursor);
    CHECK(lines && header && strcmp(header, "id\ttext") == 0);
    size_t longest = 0;
    for (uint32_t i = 0; i < count; ++i) {
        char *line = next_line(&cursor);
        CHECK(line && strchr(line, '\t'));
        lines[i] = strchr(line, '\t') + 1;
        size_t n = strlen(lines[i]);
        if (n > longest) longest = n;
    }
    CHECK(!next_line(&cursor));
    char *buf = malloc(longest + 2);
    CHECK(buf);
    for (uint32_t i = count; i-- > 0;) {
        size_t n = strlen(lines[i]), len = SIZE_MAX;
        CHECK(wh_text_read(&db, i, NULL, 0, &len) == 1 && len == n);
        buf[n] = '!';
        CHECK(wh_text_read(&db, i, buf, n, &len) == -1 && len == n);
        CHECK(buf[n] == '!' && (!n || buf[0] == '\0'));
        buf[n+1] = '#';
        CHECK(wh_text_read(&db, i, buf, n+1, &len) == 1 && len == n);
        CHECK(buf[n+1] == '#' && memcmp(buf, lines[i], n+1) == 0);
    }
    CHECK(!wh_text_open(&db, pack, size - 1));
    CHECK(!wh_text_count(&db));
    CHECK(!wh_text_open(&db, pack, size + 1));
    pack[size-1] ^= 1;
    CHECK(!wh_text_open(&db, pack, size));
    printf("Decoder: %lu rows verified byte for byte. Longest row %zu bytes. "
           "Bounds and damage tests passed.\n", (unsigned long)count, longest);
    free(buf);
    free(lines);
    free(pack);
    free(src);
    return EXIT_SUCCESS;
}
