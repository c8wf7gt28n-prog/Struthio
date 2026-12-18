# The Watching Hole word bank · WHW1

A row is one piece of exact English text. A room caption, a line Kas speaks and a whole document can all use the same bank. The host chooses the row from story state. The decoder reconstructs the text, including every space, capital, spelling choice and `|` paragraph break.

## Build and verify

Run these commands from the project root with Python 3 and a C11 compiler. Set `corpus` to the two-column source file. The output directory is created if missing.

```sh
python3 tools/wordbook.py
corpus=build/corpus.tsv
out=build/wordtests
python3 tools/wordpack.py "$corpus" "$out"
cc -std=c11 -O2 -Wall -Wextra -Werror -pedantic -Iwords \
   words/decoder.c tests/decoder.c -o "$out/decoder_test"
"$out/decoder_test" "$corpus" "$out/words.bin"
```

The first line must read `id`, one tab and `text`. Each following line has a unique nonempty ID, one tab and the text. Use printable ASCII (the ASCII subset of UTF-8), with LF, CRLF or CR line endings. Empty text and repeated text are allowed. No quoting or escaping is applied. At least one data row is required.

The output files serve different purposes.

- `words.bin` is the runtime bank. Ordinal 0 refers to the first data row. Keep the source ID-to-row mapping with the matching build. Reordering the source changes ordinals, and retraining can reassign token codes. Use story IDs for persistent saves.
- `dictionary.tsv` lists each zero-based index, encoded hex bytes, actual uses, net bytes saved by that entry and the exact fragment. Spaces may lead or trail the final column. Its savings are `hits × (fragment length − code length) − fragment length − 2`. The command reports overall net savings against the sum of source text lengths, excluding the TSV header, IDs, tabs and line endings. Small or highly varied banks can grow because of index overhead.

The compiler counts 2–4 byte fragments, words and word pairs including variants with a final space. Training uses at most 262,144 bytes. Larger banks contribute 128 evenly spaced windows of 2,048 bytes. Rows always stay separate. A trie and a shortest-path calculation choose a minimum-byte encoding for each row given the current table. Repeated passes prune low-value entries and assign common fragments one-byte codes. A final pass covers the complete corpus and drops any entry that fails to earn back its own storage. All missing characters pass through literally. No runtime language model is needed.

## Reading a bank

```c
#include "decoder.h"

int read_first(const uint8_t *bytes, size_t size, char *text, size_t capacity)
{
    wh_text_bank db;
    if (!wh_text_open(&db, bytes, size)) return 0;
    return wh_text_read(&db, 0, text, capacity, NULL);
}
```

Open once per bank. Keep the memory-mapped bytes unchanged and accessible for the life of the view. Open checks total size and CRC, validates all indices, checks dictionary characters and scans each token. It returns 1 on success or 0 on failure. `wh_text_count(&db)` gives the number of rows. Use an initialized, successfully opened view for all reads.

`wh_text_read(&db, row, NULL, 0, &n)` measures the decoded byte count. A writable buffer needs `n + 1` bytes for the terminating NUL. Reads return 1 on success, 0 for invalid input and −1 for a short buffer. A short read reports the required length excluding the NUL and leaves an empty string if space permits. The length pointer is optional. Each read jumps directly to one row and runs in time proportional to that row's length. The freestanding C11 decoder uses a fixed-size view, a few local variables and the caller's buffer. It allocates no heap and uses no recursive expansion.

The host test compares all rows in reverse order with the source, checks measured lengths and exact or short buffers, and rejects bad checksums, invalid offsets, truncated codes and invalid references. It recomputes checksums for malformed fixtures to exercise the structural checks independently.

## Byte layout

The file is byte-packed with no padding. All integer fields and offsets are unsigned and little-endian. The two-byte token form below has a distinct byte order.

| Block in order | Bytes | Meaning |
| --- | ---: | --- |
| Signature | 4 | ASCII `WHW1` |
| N | 4 | Row count, at least 1 |
| D | 2 | Dictionary entries, 0 through 4,241 |
| B | 2 | Total dictionary characters, at most 65,535 |
| P | 4 | Total encoded row bytes |
| Dictionary offsets | 2 × (D + 1) | Relative to the start of the next block |
| Dictionary characters | B | Raw ASCII, 2–31 bytes per entry |
| Row offsets | 4 × (N + 1) | Relative to the start of the next block |
| Encoded rows | P | Literal bytes and dictionary references |
| CRC-32 | 4 | All preceding bytes, using Python `zlib.crc32` |

Total bytes are `26 + 2D + B + 4N + P`. For example, a single empty row occupies 30 bytes. Each offsets table starts at zero, never decreases and ends at the corresponding block length. The bytes for index i run from offset i up to, and excluding, offset i + 1. There are no stored terminators. A file may occupy at most 4,294,967,295 bytes and must fit the target's address space. A decoded row plus its NUL must fit in `size_t`.

| First byte in hex | Bytes consumed | Meaning |
| --- | ---: | --- |
| `00–1f` | 1 | Entry 0–31, equal to the byte |
| `20–7e` | 1 | Literal printable ASCII |
| `7f–ef` | 1 | Entry 32–144, first byte minus 95 |
| `f0–ff` | 2 | Entry 145–4,240, computed as `145 + (first − 240) × 256 + second` |

The second byte may have any value, including zero. The trailing checksum uses reflected polynomial `0xedb88320`, initial value `0xffffffff` and final XOR `0xffffffff`. It detects accidental damage. It provides no source authentication.
