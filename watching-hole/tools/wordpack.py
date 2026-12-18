#!/usr/bin/env python3
"""Learn a shared dictionary and index a two-column story corpus. No dependencies."""
import argparse
from collections import Counter
from pathlib import Path
import re
import struct
import zlib

SHORT = 145                             # 00..1f and 7f..ef
MAX_WORDS = SHORT + 4096                # f000..ffff
WORD = re.compile(rb"[A-Za-z0-9]+(?:['-][A-Za-z0-9]+)*")


def load_rows(path):
    rows, ids = [], set()
    # Accept CR, LF and CRLF only. Preserve every space.
    lines = path.read_bytes().replace(b"\r\n", b"\n").replace(b"\r", b"\n").split(b"\n")
    if lines[0] != b"id\ttext":
        raise ValueError("expected id and text as tab-separated headers")
    if not lines[-1]:
        lines.pop()
    for n, line in enumerate(lines[1:], 2):
        name, tab, text = line.partition(b"\t")
        if not name or not tab or name in ids:
            raise ValueError(f"row {n} needs a unique id followed by one tab")
        if re.search(rb"[^ -~]", name) or re.search(rb"[^ -~]", text):
            raise ValueError(f"row {n} contains a control or a non-ASCII character")
        ids.add(name)
        rows.append(text)
    if not rows:
        raise ValueError("the corpus has no rows")
    return rows


def samples(rows):
    """Bound the training work even for a large corpus. Encode every byte later."""
    limit = 262144
    size = sum(map(len, rows))
    if size <= limit:
        return rows
    # Spread 128 windows from the first to the last byte. Keep slices of
    # adjacent rows separate, so a learned phrase cannot cross a line.
    width = limit // 128
    start = offset = window = 0
    parts = []
    for row in rows:
        end = offset + len(row)
        while start < end:
            a, b = max(offset, start), min(end, start + width)
            if b > a:
                parts.append(row[a-offset:b-offset])
            if end < start + width:
                break
            window += 1
            if window == 128:
                return parts
            start = window * (size - width) // 127
        offset = end
    return parts


def candidates(rows):
    freq = Counter()
    for text in rows:
        # Short spelling fragments coexist with whole terms and word pairs.
        for width in (2, 3, 4):
            freq.update(text[i:i+width] for i in range(len(text) - width + 1))
        matches = list(WORD.finditer(text))
        for i, w in enumerate(matches):
            for end in matches[i:i+2]:
                a, b = w.start(), end.end()
                if 4 < b - a <= 31:
                    freq[text[a:b]] += 1
                if b < len(text) and text[b] == 32 and 4 <= b - a <= 30:
                    freq[text[a:b+1]] += 1
    # Each new entry also costs its letters and a 16-bit offset.
    return arrange(freq, 1)


def arrange(hits, cost):
    def score(word):
        return hits[word] * (len(word) - cost) - len(word) - 2
    table, size = [], 0
    for word in sorted((w for w in hits if score(w) > 0), key=lambda w: (-score(w), w)):
        if len(table) == MAX_WORDS:
            break
        if size + len(word) <= 65535:
            table.append(word)
            size += len(word)
    return table


def code(i):
    if i < SHORT:
        return bytes([i if i < 32 else i + 95])
    return struct.pack(">H", 0xf000 + i - SHORT)


def trie_for(table):
    root = {}
    for i, word in enumerate(table):
        node = root
        for ch in word:
            node = node.setdefault(ch, {})
        node[None] = (word, code(i))
    return root


def encode(text, trie, counts=None):
    """Shortest tokenization for this table. A single printable byte is literal."""
    n = len(text)
    costs = [0] * (n + 1)
    use = [None] * n
    for i in reversed(range(n)):
        best = 1 + costs[i + 1]
        node, j = trie, i
        while j < n:
            node = node.get(text[j])
            if node is None:
                break
            j += 1
            entry = node.get(None)
            if entry and len(entry[1]) + costs[j] < best:
                best = len(entry[1]) + costs[j]
                use[i] = entry
        costs[i] = best
    data, i = bytearray(), 0
    while i < n:
        if use[i]:
            word, token = use[i]
            data.extend(token)
            if counts is not None:
                counts[word] += 1
            i += len(word)
        else:
            data.append(text[i])
            i += 1
    return bytes(data)


def train(rows):
    training = samples(rows)
    table = candidates(training)
    for _ in range(6):
        # Recompute actual hits after overlap. Move frequent fragments into
        # the one-byte tier and drop entries that cost more than they save.
        hits = Counter()
        root = trie_for(table)
        for text in training:
            encode(text, root, hits)
        ranked = sorted(arrange(hits, 1), key=lambda w: (-hits[w], w))
        shorter = ranked[:SHORT]
        other = arrange(Counter({w: hits[w] for w in ranked[SHORT:]}), 2)
        nxt = shorter + other
        if nxt == table:
            break
        table = nxt
    return table


def indexed(chunks, fmt):
    off = [0]
    for chunk in chunks:
        off.append(off[-1] + len(chunk))
    return struct.pack("<" + str(len(off)) + fmt, *off) + b"".join(chunks)


def pack(rows):
    table = train(rows)
    while True:
        trie = trie_for(table)
        hits = Counter()
        streams = [encode(text, trie, hits) for text in rows]
        keep = [w for i, w in enumerate(table)
                if hits[w] * (len(w) - len(code(i))) > len(w) + 2]
        if keep == table:
            break
        table = keep
    dlen, plen = sum(map(len, table)), sum(map(len, streams))
    if 16 + (len(table)+1)*2 + dlen + (len(rows)+1)*4 + plen + 4 > 0xffffffff:
        raise ValueError("pack exceeds the 32-bit address limit")
    header = struct.pack("<4sIHHI", b"WHW1", len(rows), len(table), dlen, plen)
    data = header + indexed(table, "H") + indexed(streams, "I")
    bank = data + struct.pack("<I", zlib.crc32(data))
    report = ["index\thex\thits\tsaved_bytes\tfragment"]
    for i, w in enumerate(table):
        net = hits[w] * (len(w) - len(code(i))) - len(w) - 2
        report.append(f"{i}\t{code(i).hex()}\t{hits[w]}\t{net}\t{w.decode('ascii')}")
    return bank, "\n".join(report) + "\n", len(table)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("corpus", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    try:
        rows = load_rows(args.corpus)
        bank, table, n = pack(rows)
        args.output.mkdir(parents=True, exist_ok=True)
        args.output.joinpath("words.bin").write_bytes(bank)
        args.output.joinpath("dictionary.tsv").write_bytes(table.encode("ascii"))
    except (ValueError, OSError) as err:
        parser.error(str(err))
    raw = sum(map(len, rows))
    print(f"Word pack: {len(rows)} rows, {n} fragments, {raw} raw text bytes, "
          f"{len(bank)} packed bytes including all indexes. Net saving {raw-len(bank)} bytes.")


if __name__ == "__main__":
    main()
