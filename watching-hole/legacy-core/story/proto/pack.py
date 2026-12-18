"""pack.py - the desktop packer: cards in plain text in, a NAND image and the codec tables out.

    python3 -I pack.py codec    OUTDIR            learn the word-piece code (from the owner's prose and the sample
                                                  bank) and write OUTDIR/codec_tables.c and OUTDIR/codec.json
    python3 -I pack.py sample   OUTDIR            pack sample.txt into OUTDIR/bank.bin and OUTDIR/bank_names.h
    python3 -I pack.py big      OUTDIR [SEED]     pack a synthetic full-size bank (the systems memo's 24,900
                                                  units, real prose cut from held-out text, random conditions)
                                                  into OUTDIR/bank_big.bin, and print its sizes as JSON

The format is bank.h's; keep the two in step. Prototype for save/notes/council/story_engine_chip.md.

The card format is a cut-down form of the writing memo's (story_engine_writing.md section 6.1):

    CARD     name   title
    KIND     reply | clock | beat | thread | routine | texture | line | frag
    ONCE | DECK pool-name | HABIT
    WHEN     phrase            (one a line; "and" lines continue; a phrase may end with "[w3]" = weight 3)
    TAGS     NAME NAME         (at most 3; cooldowns in TAGS_COOL below)
    NUDGE    n                 (0 to 3)
    BIAS     witnessing | signalling | intrusion
    FRAGPOOL n                 (frag cards: which pool)
    STENCIL / SHE SAYS / SHE WRITES / BUILDING TYPES   text (continuation lines indented)
    OR       another version of the line above
    PAGE                       page break
    THEN     set FACT | clear FACT | add COUNTER n | give ITEM | remember KIND
Inside text: {slot:format} gaps, [a|b|c] alternates, #pool# fragments.
"""
import sys, os, re, json, struct, random, heapq, collections

HERE = os.path.dirname(os.path.abspath(__file__))
TEXT = os.environ.get('KAS_STORY_TEXT')  # Optional private corpus omitted from archive
NSYM = 1024

# ---- bank.h numbers ---------------------------------------------------------------------------------------------
BANDS = {'reply': 0, 'clock': 1, 'beat': 2, 'thread': 3, 'routine': 4, 'texture': 5, 'line': 6, 'frag': 7}
NREGION, NDAYPART, NACT, NAWARE, NTRIG, NCLOCK, NMILE, NROOM, NFRAG = 16, 8, 16, 8, 16, 16, 128, 2048, 256
B_REPLY = 0
B_CLOCK = B_REPLY + NTRIG * NAWARE
B_BEAT = B_CLOCK + NCLOCK * NREGION
B_THREAD = B_BEAT + NMILE
B_ROUTINE = B_THREAD + NROOM
B_TEXTURE = B_ROUTINE + NREGION * NDAYPART * NACT
B_LINE = B_TEXTURE + NREGION * NDAYPART
B_FRAG = B_LINE + NREGION * NAWARE
NBUCKETS = B_FRAG + NFRAG
assert NBUCKETS == 5120
EQ, NE, GE, LE, IN_, SET, CLR = range(7)
V = dict(REGION=0, DAYPART=1, ACT=2, AWARE=3, BSTATE=4, TIER=5, ROOM=6, VDAY=7, TRIGGER=8, TRIG_ARG=9, MINUTE=10,
         WARMTH=11, FOOD=12, REST=13, LIGHT=14, SEASON=15, MILESTONE=16, CLOCKKIND=17, WEEKDAY=18, MONTH=19,
         LOOKS_11=20, BREACH_7=21, KEPT_7=22, DAYS_AWAY=23, FIRST_LIFT=24, CTR0=64, FACTS=200, ITEMS=201)
E_SET, E_CLR, E_ADD, E_GIVE, E_TAKE, E_REMEMBER = 1, 2, 3, 4, 5, 6
M_SAYS, M_WRITES, M_TYPES, M_PAGE, M_STENCIL = 1, 2, 3, 4, 5
M_SLOT, M_ALT, M_ALTSEP, M_ALTEND, M_FRAG = 0x1A, 0x1C, 0x1D, 0x1E, 0x1F
SLOTS = {'visit day': 0, 'looks in 11 nights': 1, 'time': 2, 'room': 3, 'breaches in 7 nights': 4,
         'days away': 5, 'marks on the wall': 6}
FMTS = {'words': 0, 'digits': 1, 'two': 2, 'said': 3, 'clock': 4, 'stamp': 5}

# ---- the small world of the sample bank ---------------------------------------------------------------------------
REGIONS = {'berths': 1, 'cold works': 2, 'intake': 3, 'cap': 4, 'spiral': 15}
DAYPARTS = {'dawn': 1, 'morning': 2, 'afternoon': 3, 'evening': 4, 'night': 5, 'witching hour': 6}
ACTS = {'wake': 1, 'sleep': 2, 'dress': 3, 'camp': 4, 'eat': 5, 'walk': 6, 'work': 7, 'map': 9}
AWARE = {'alone': 0, 'uneasy': 1, 'haunted': 2, 'testing': 3, 'knows': 4, 'eye': 5, 'spiral': 6}
TRIGGERS = {'lift': 1, 'turn': 2, 'knock': 3, 'answer': 4, 'lean': 5, 'look-end': 6, 'face-down': 7, 'breach': 8,
            'return': 9, 'reel': 10, 'morning after breach': 11}
CLOCKS = {'threshold': 1, 'asleep': 2, 'first wake': 3, 'breach night': 4}
TIERS = {'full': 0, 'lean': 1, 'dim': 2, 'dark': 3}
FACTS = {}       # name -> index, assigned in order of first use
ITEMS = {'lamp': 1, 'keepers card': 2, 'grease pencil': 3, 'blanket': 4}
COUNTERS = {'answers': 0, 'wall marks': 1, 'knocks': 2}
TAGS = {}
TAGS_COOL = {'PEACHES': 5, 'BROTH': 2, 'WALL': 1, 'COLD_HANDS': 3, 'THE_ROD': 2, 'TALLY': 4}
AXES = {'witnessing': 1, 'signalling': 2, 'intrusion': 3}


def room_id(stamp):
    m = re.match(r'B(\d)-(\d\d)$', stamp.strip())
    return int(m.group(1)) * 256 + int(m.group(2))


def fact(name):
    if name not in FACTS:
        FACTS[name] = len(FACTS) + 1
    return FACTS[name]


def tag(name):
    if name not in TAGS:
        TAGS[name] = len(TAGS) + 1
    return TAGS[name]


def phrase(p):
    """A WHEN phrase -> (var, op, value, weight). The condition dictionary: unknown phrases fail loudly."""
    w = 1
    m = re.search(r'\s*\[w(\d)\]$', p)
    if m:
        w = int(m.group(1))
        p = p[:m.start()]
    p = p.strip().lower()
    def one(table, key):
        if key not in table:
            raise SystemExit(f'unknown value {key!r} in phrase {p!r}')
        return table[key]
    if p.startswith('region: '):
        return V['REGION'], EQ, one(REGIONS, p[8:]), w
    if p.startswith('day part: '):
        return V['DAYPART'], EQ, one(DAYPARTS, p[10:]), w
    if p.startswith('doing: '):
        return V['ACT'], EQ, one(ACTS, p[7:]), w
    if p.startswith('room: '):
        return V['ROOM'], EQ, room_id(p[6:].upper()), w
    if p.startswith('trigger: '):
        return V['TRIGGER'], EQ, one(TRIGGERS, p[9:]), w
    if p.startswith('clock: '):
        return V['CLOCKKIND'], EQ, one(CLOCKS, p[7:]), w
    if p.startswith('milestone: '):
        return V['MILESTONE'], EQ, int(p[11:]), w
    m = re.match(r'she is (\w+)( or later)?$', p)
    if m:
        return V['AWARE'], GE if m.group(2) else EQ, one(AWARE, m.group(1)), w
    if p.startswith('she has: '):
        return V['ITEMS'], SET, one(ITEMS, p[9:]), w
    if p.startswith('not fact: '):
        return V['FACTS'], CLR, fact(p[10:].upper()), w
    if p.startswith('fact: '):
        return V['FACTS'], SET, fact(p[6:].upper()), w
    m = re.match(r'(warmth|food|rest) (\d) or less$', p)
    if m:
        return V[m.group(1).upper()], LE, int(m.group(2)), w
    m = re.match(r'looks in 11 nights: (\d+) or more$', p)
    if m:
        return V['LOOKS_11'], GE, int(m.group(1)), w
    m = re.match(r'breaches in 7 nights: (\d+) or more$', p)
    if m:
        return V['BREACH_7'], GE, int(m.group(1)), w
    m = re.match(r'away (\d+) days or more$', p)
    if m:
        return V['DAYS_AWAY'], GE, int(m.group(1)), w
    m = re.match(r'visit day (\d+) or later$', p)
    if m:
        return V['VDAY'], GE, int(m.group(1)), w
    m = re.match(r'(\w+) (\d+) or more$', p)
    if m and m.group(1) in ('answers', 'knocks'):
        return V['CTR0'] + COUNTERS[m.group(1)], GE, int(m.group(2)), w
    if p == 'not dark':
        return V['TIER'], NE, TIERS['dark'], 0
    raise SystemExit(f'unknown phrase: {p!r}')


def text_bytes(s):
    """Card text -> markup bytes: {slot:fmt}, [a|b], #pool#."""
    out = bytearray()
    i = 0
    while i < len(s):
        c = s[i]
        if c == '{':
            j = s.index('}', i)
            name, _, fmt = s[i + 1:j].partition(':')
            out += bytes([M_SLOT, SLOTS[name.strip()], FMTS[(fmt or 'words').strip()]])
            i = j + 1
        elif c == '[':
            j = s.index(']', i)
            parts = s[i + 1:j].split('|')
            out.append(M_ALT)
            for k, part in enumerate(parts):
                if k:
                    out.append(M_ALTSEP)
                out += text_bytes(part)
            out.append(M_ALTEND)
            i = j + 1
        elif c == '#':
            j = s.index('#', i + 1)
            out += bytes([M_FRAG, int(s[i + 1:j])])
            i = j + 1
        else:
            out += c.encode('ascii')
            i += 1
    return bytes(out)


def parse_cards(path):
    cards, cur, field = [], None, None
    for raw in open(path, encoding='utf-8'):
        line = raw.rstrip('\n')
        if not line.strip() or line.lstrip().startswith('#'):
            continue
        m = re.match(r'(CARD|KIND|ONCE|DECK|HABIT|WHEN|  and|TAGS|NUDGE|BIAS|FRAGPOOL|STENCIL|SHE SAYS|SHE WRITES|'
                     r'BUILDING TYPES|OR|PAGE|THEN)\b\s*(.*)$', line)
        if m and not line.startswith('         '):
            key, val = m.group(1).strip(), m.group(2).strip()
            if key == 'CARD':
                name, _, title = val.partition(' ')
                cur = dict(name=name, title=title.strip(), kind=None, rule='once', pool=None, when=[], tags=[],
                           nudge=0, bias=0, fragpool=None, body=[], then=[])
                cards.append(cur)
            elif key == 'KIND':
                cur['kind'] = val.split()[0]
            elif key == 'ONCE':
                cur['rule'] = 'once'
            elif key == 'DECK':
                cur['rule'], cur['pool'] = 'deck', val
            elif key == 'HABIT':
                cur['rule'] = 'habit'
            elif key in ('WHEN', 'and'):
                cur['when'].append(phrase(val))
            elif key == 'TAGS':
                cur['tags'] = [tag(t) for t in val.split()]
            elif key == 'NUDGE':
                cur['nudge'] = int(val)
            elif key == 'BIAS':
                cur['bias'] = AXES[val]
            elif key == 'FRAGPOOL':
                cur['fragpool'] = int(val)
            elif key in ('STENCIL', 'SHE SAYS', 'SHE WRITES', 'BUILDING TYPES'):
                cur['body'].append([key, [val]])
                field = cur['body'][-1]
            elif key == 'OR':
                cur['body'][-1][1].append(val)
            elif key == 'PAGE':
                cur['body'].append(['PAGE', ['']])
            elif key == 'THEN':
                cur['then'] += [t.strip() for t in val.split('·')]
        else:   # continuation of the last text field
            field[1][-1] += '\n' + line.strip() if field[0] in ('SHE WRITES', 'BUILDING TYPES') else ' ' + line.strip()
    return cards


def body_bytes(card):
    out = bytearray()
    kinds = {'STENCIL': M_STENCIL, 'SHE SAYS': M_SAYS, 'SHE WRITES': M_WRITES, 'BUILDING TYPES': M_TYPES}
    for key, versions in card['body']:
        if key == 'PAGE':
            out.append(M_PAGE)
            continue
        if card['kind'] != 'frag':
            out.append(kinds[key])
        vs = [text_bytes(v.strip()) for v in versions]
        if len(vs) == 1:
            out += vs[0]
        else:
            out.append(M_ALT)
            for k, v in enumerate(vs):
                if k:
                    out.append(M_ALTSEP)
                out += v
            out.append(M_ALTEND)
    return bytes(out)


def effects(card):
    out = bytearray()
    for t in card['then']:
        p = t.split()
        if p[0] == 'set':
            out += struct.pack('<BBH', E_SET, 0, fact(p[1].upper()))
        elif p[0] == 'clear':
            out += struct.pack('<BBH', E_CLR, 0, fact(p[1].upper()))
        elif p[0] == 'add':
            out += struct.pack('<BBh', E_ADD, COUNTERS[' '.join(p[1:-1])], int(p[-1]))
        elif p[0] == 'give':
            out += struct.pack('<BBH', E_GIVE, 0, ITEMS[' '.join(p[1:])])
        elif p[0] == 'remember':
            out += struct.pack('<BBH', E_REMEMBER, (3 << 5) | 1, 0)
        else:
            raise SystemExit(f'unknown THEN: {t!r}')
    return bytes(out)


# ---- the codec: word pieces + one canonical Huffman code ------------------------------------------------------------
def clean(t):
    M = {'\u2014': '-', '\u2013': '-', '\u2018': "'", '\u2019': "'", '\u201c': '"', '\u201d': '"', '\u2026': '...'}
    t = ''.join(M.get(c, c) for c in t)
    t = ''.join(c if ord(c) < 128 else '?' for c in t)
    t = re.sub(r'[ \t]+', ' ', t)
    return re.sub(r'\n\s*\n+', '\n', t)


def split_words(b):
    return re.findall(rb' ?[^ ]+| ', b)


def learn_pieces(train, nsym):
    words = collections.Counter(split_words(train))
    seqs = {w: list(w) for w in words}
    merges, nxt = [], 256
    while nxt < nsym:
        pairs = collections.Counter()
        for w, c in words.items():
            s = seqs[w]
            for i in range(len(s) - 1):
                pairs[(s[i], s[i + 1])] += c
        if not pairs:
            break
        (a, b), c = pairs.most_common(1)[0]
        if c < 2:
            break
        merges.append((a, b))
        for w in words:
            s = seqs[w]
            out, i = [], 0
            while i < len(s):
                if i + 1 < len(s) and s[i] == a and s[i + 1] == b:
                    out.append(nxt)
                    i += 2
                else:
                    out.append(s[i])
                    i += 1
            seqs[w] = out
        nxt += 1
    return merges


class Codec:
    def __init__(self, merges, lengths):
        self.merges = merges
        self.rank = {p: 256 + i for i, p in enumerate(merges)}
        self.L = lengths
        # canonical codes: by (length, symbol)
        order = sorted((l, s) for s, l in lengths.items())
        self.order = [s for l, s in order]
        self.count = [0] * 16
        for l, s in order:
            self.count[l] += 1
        code, self.code = 0, {}
        prev = 0
        for l, s in order:
            code <<= (l - prev)
            prev = l
            self.code[s] = (code, l)
            code += 1
        self.depth = {}
        for i, (a, b) in enumerate(merges):
            self.depth[256 + i] = 1 + max(self.depth.get(a, 0), self.depth.get(b, 0))

    def pieces(self, b):
        out = []
        for w in split_words(b):
            s = list(w)
            while len(s) > 1:
                best = None
                for i in range(len(s) - 1):
                    r = self.rank.get((s[i], s[i + 1]))
                    if r is not None and (best is None or r < best[0]):
                        best = (r, i)
                if best is None:
                    break
                r, i = best
                s[i:i + 2] = [r]
            out.extend(s)
        return out

    def encode(self, b):
        bits, nbits, out = 0, 0, bytearray()
        for s in self.pieces(b):
            code, l = self.code[s]
            for k in range(l - 1, -1, -1):          # most significant bit of the code first
                bits |= ((code >> k) & 1) << nbits
                nbits += 1
                if nbits == 8:
                    out.append(bits)
                    bits, nbits = 0, 0
        if nbits:
            out.append(bits)
        return bytes(out)

    def decode(self, data, n):                      # the same walk as codec.c, to check the packer
        out, pos, bitbuf, bitcnt = bytearray(), 0, 0, 0
        while len(out) < n:
            code = first = index = 0
            for l in range(1, 16):
                if bitcnt == 0:
                    bitbuf, pos, bitcnt = data[pos], pos + 1, 8
                code |= bitbuf & 1
                bitbuf >>= 1
                bitcnt -= 1
                cnt = self.count[l]
                if code - cnt < first:
                    sym = self.order[index + code - first]
                    break
                index += cnt
                first = (first + cnt) << 1
                code <<= 1
            st = [sym]
            while st:
                s = st.pop()
                if s < 256:
                    out.append(s)
                else:
                    a, b = self.merges[s - 256]
                    st += [b, a]
        return bytes(out)


def huff_lengths(freq, maxlen=15):
    f = {s: c for s, c in freq.items() if c > 0}
    while True:
        h = [(c, i, (s,)) for i, (s, c) in enumerate(f.items())]
        heapq.heapify(h)
        depth = collections.Counter()
        k = len(h)
        while len(h) > 1:
            c1, _, s1 = heapq.heappop(h)
            c2, _, s2 = heapq.heappop(h)
            for s in s1 + s2:
                depth[s] += 1
            heapq.heappush(h, (c1 + c2, k, s1 + s2))
            k += 1
        if max(depth.values()) <= maxlen:
            return dict(depth)
        f = {s: (c + 1) // 2 + 1 for s, c in f.items()}


def corpus_halves():
    if not TEXT:
        raise SystemExit('Full corpus missing. Set KAS_STORY_TEXT to the folder containing canon.txt and director_essay.txt.')
    A, B = [], []
    for f in ('canon.txt', 'director_essay.txt'):
        t = clean(open(os.path.join(TEXT, f), encoding='utf-8').read())
        w = re.findall(r'\S+\s*', t)
        h = len(w) // 2
        A.append(''.join(w[:h]))
        B.append(''.join(w[h:]))
    return '\n'.join(A), '\n'.join(B)


def build_codec(outdir):
    """Trained on half A of the owner's prose plus the sample bank; half B is kept back for the big bank."""
    if TEXT:
        A, _ = corpus_halves()
    else:
        print('Recovery mode: training on sample.txt alone. Original compression estimates do not apply.', file=sys.stderr)
        A = ''
    cards = parse_cards(os.path.join(HERE, 'sample.txt'))
    sample = b''.join(body_bytes(c) for c in cards)
    train = A.encode() + b'\n' + sample
    merges = learn_pieces(train, NSYM)
    tmp = Codec(merges, {s: 1 for s in range(256 + len(merges))})
    freq = collections.Counter(tmp.pieces(train))
    for s in range(256 + len(merges)):
        freq[s] += 1                                 # every byte and piece keeps a code
    L = huff_lengths(freq)
    c = Codec(merges, L)
    assert max(c.depth.values()) <= 30
    with open(os.path.join(outdir, 'codec_tables.c'), 'w') as f:
        f.write('/* codec_tables.c - made by pack.py codec: the word-piece table and its Huffman code, and the tag\n'
                ' * cooldowns. Lives in program flash. Do not edit. */\n#include <stdint.h>\n')
        f.write(f'const uint16_t st_nsym = {256 + len(merges)};\n')
        f.write('const uint16_t st_hcount[16] = {' + ','.join(map(str, c.count)) + '};\n')
        f.write('const uint16_t st_hsym[] = {\n')
        for i in range(0, len(c.order), 16):
            f.write('  ' + ','.join(map(str, c.order[i:i + 16])) + ',\n')
        f.write('};\nconst uint16_t st_pairs[][2] = {\n')
        for i in range(0, len(merges), 8):
            f.write('  ' + ','.join('{%d,%d}' % m for m in merges[i:i + 8]) + ',\n')
        f.write('};\n')
        cool = [0] * 128
        for name, d in TAGS_COOL.items():
            cool[tag(name)] = d
        f.write('const uint8_t st_tag_cool[128] = {' + ','.join(map(str, cool)) + '};\n')
    json.dump({'merges': merges, 'lengths': {str(k): v for k, v in L.items()}, 'tags': TAGS},
              open(os.path.join(outdir, 'codec.json'), 'w'))
    return c


def load_codec(outdir):
    j = json.load(open(os.path.join(outdir, 'codec.json')))
    for name, i in j['tags'].items():
        TAGS[name] = i
    return Codec([tuple(m) for m in j['merges']], {int(k): v for k, v in j['lengths'].items()})


# ---- the bank ---------------------------------------------------------------------------------------------------------
KEYS = {  # band -> the key variables of its bucket, with their ranges
    0: [('TRIGGER', NTRIG), ('AWARE', NAWARE)],
    1: [('CLOCKKIND', NCLOCK), ('REGION', NREGION)],
    2: [('MILESTONE', NMILE)],
    3: [('ROOM', NROOM)],
    4: [('REGION', NREGION), ('DAYPART', NDAYPART), ('ACT', NACT)],
    5: [('REGION', NREGION), ('DAYPART', NDAYPART)],
    6: [('REGION', NREGION), ('AWARE', NAWARE)],
}
REAL = {'REGION': list(range(1, 11)) + [15], 'DAYPART': range(1, 7), 'ACT': range(1, NACT), 'AWARE': range(0, 7),
        'TRIGGER': range(1, NTRIG), 'CLOCKKIND': range(1, NCLOCK), 'MILESTONE': range(1, NMILE),
        'ROOM': range(0, NROOM)}


def bucket_list(band, when, fragpool):
    if band == 7:
        return [B_FRAG + fragpool]
    vals = {}
    for name, n in KEYS[band]:
        allowed = set(REAL[name])
        if band in (5, 6) and name == 'REGION' and not any(var == V['REGION'] for var, _, _, _ in when):
            vals[name] = [0]                    # anywhere: filed once under region 0 (bank.h)
            continue
        for var, op, val, w in when:
            if var != V[name]:
                continue
            if op == EQ:
                allowed &= {val}
            elif op == NE:
                allowed -= {val}
            elif op == GE:
                allowed = {a for a in allowed if a >= val}
            elif op == LE:
                allowed = {a for a in allowed if a <= val}
            elif op == IN_:
                allowed = {a for a in allowed if (val >> a) & 1}
        vals[name] = sorted(allowed)
    out = []
    def rec(i, acc):
        if i == len(KEYS[band]):
            out.append(acc)
            return
        name, n = KEYS[band][i]
        for v in vals[name]:
            rec(i + 1, acc + [v])
    rec(0, [])
    res = []
    for k in out:
        if band == 0: res.append(B_REPLY + k[0] * NAWARE + k[1])
        elif band == 1: res.append(B_CLOCK + k[0] * NREGION + k[1])
        elif band == 2: res.append(B_BEAT + k[0])
        elif band == 3: res.append(B_THREAD + k[0])
        elif band == 4: res.append(B_ROUTINE + (k[0] * NDAYPART + k[1]) * NACT + k[2])
        elif band == 5: res.append(B_TEXTURE + k[0] * NDAYPART + k[1])
        elif band == 6: res.append(B_LINE + k[0] * NAWARE + k[1])
    return res


def header(unit, band, rule, when, tags, nudge, bias, line, pool, toff, tlen):
    assert len(when) <= 7 and len(tags) <= 3
    rules = {'once': 0, 'deck': 1, 'habit': 2}
    h = struct.pack('<HBBHIH', unit, band | (rules[rule] << 3) | (len(when) << 5),
                    len(tags) | (nudge << 2) | (bias << 4) | (line << 6), 0xFFFF if pool is None else pool, toff, tlen)
    for var, op, val, w in when:
        h += struct.pack('<BBH', var, op | (w << 4), val & 0xFFFF)
    h += bytes(tags)
    return h


def write_bank(path, units, codec, build=1):
    """units: dicts with band, rule, pool_name, when, tags, nudge, bias, fragpool, body (markup bytes), eff."""
    # unit ids: deck pools contiguous
    pools = {}
    for u in units:
        if u['rule'] == 'deck':
            pools.setdefault(u['pool_name'], []).append(u)
    order = [u for p in pools.values() for u in p] + [u for u in units if u['rule'] != 'deck' and u['band'] is not None]
    for u in units:
        u['id'] = 0xFFFF                            # text-only records (document pages) have no unit id
    for i, u in enumerate(order):
        u['id'] = i
    assert len(order) <= 25600
    pool_ids = {name: i for i, name in enumerate(pools)}
    pool_tab = b''.join(struct.pack('<HH', p[0]['id'], len(p)) for p in pools.values())
    # text records
    text = bytearray()
    for u in units:
        enc = codec.encode(u['body'])
        if codec.decode(enc, len(u['body'])) != u['body']:
            raise SystemExit('codec round trip failed')
        rec = bytes([len(u['eff']) // 4]) + u['eff'] + struct.pack('<H', len(u['body'])) + enc
        assert len(rec) <= 2048
        u['toff'], u['tlen'] = len(text), len(rec)
        u['enc_len'] = len(enc)
        text += rec
    # headers by bucket
    per = collections.defaultdict(list)
    copies = 0
    for u in units:
        if u['band'] is None:
            u['nbuckets'] = 0
            continue
        bl = bucket_list(u['band'], u['when'], u.get('fragpool') or 0)
        u['nbuckets'] = len(bl)
        h = header(u['id'], u['band'], u['rule'], u['when'], u['tags'], u['nudge'], u['bias'], 0,
                   pool_ids.get(u.get('pool_name')), u['toff'], u['tlen'])
        potential = sum(w for _, _, _, w in u['when']) + u['nudge']
        for b in bl:
            per[b].append((-potential, u['id'], h))
            copies += 1
    heads = bytearray()
    btab = bytearray()
    sizes = []
    for b in range(NBUCKETS):
        hs = [h for _, _, h in sorted(per.get(b, []))]   # most specific first: the picker may stop early
        blob = b''.join(hs)
        assert len(blob) < 65536
        btab += struct.pack('<IHH', len(heads), len(blob), len(hs))
        heads += blob
        if hs:
            sizes.append(len(blob))
    off_b = 64
    off_h = off_b + len(btab)
    off_p = off_h + len(heads)
    off_t = off_p + len(pool_tab)
    hdr = struct.pack('<16I', 0x4B4E4253, 1, build, len(units), off_b, NBUCKETS, off_h, len(heads), off_p,
                      len(pools), off_t, len(text), 0, 0, 0, 0)
    img = hdr + btab + heads + pool_tab + bytes(text)
    open(path, 'wb').write(img)
    sizes.sort()
    return dict(bytes_total=len(img), bucket_table=len(btab), headers=len(heads), pools=len(pool_tab),
                text=len(text), units=len(units), header_copies=copies, copies_per_unit=round(copies / len(units), 2),
                buckets_used=len(sizes), bucket_bytes_median=sizes[len(sizes) // 2] if sizes else 0,
                bucket_bytes_p95=sizes[int(len(sizes) * .95)] if sizes else 0, bucket_bytes_max=max(sizes or [0]))


def cmd_sample(outdir):
    codec = load_codec(outdir)
    cards = parse_cards(os.path.join(HERE, 'sample.txt'))
    units = []
    for c in cards:
        units.append(dict(name=c['name'], band=BANDS[c['kind']], rule=c['rule'], pool_name=c['pool'], when=c['when'],
                          tags=c['tags'], nudge=c['nudge'], bias=c['bias'], fragpool=c['fragpool'],
                          body=body_bytes(c), eff=effects(c)))
    st = write_bank(os.path.join(outdir, 'bank.bin'), units, codec)
    with open(os.path.join(outdir, 'bank_names.h'), 'w') as f:
        f.write('/* bank_names.h - made by pack.py sample. Do not edit. */\n')
        for u in units:
            f.write('#define U_%s %d\n' % (re.sub(r'\W', '_', u['name']).upper(), u['id']))
        for k, v in FACTS.items():
            f.write('#define FACT_%s %d\n' % (k, v))
        for k, v in ITEMS.items():
            f.write('#define ITEM_%s %d\n' % (re.sub(r'\W', '_', k).upper(), v))
        for k, v in REGIONS.items():
            f.write('#define REGION_%s %d\n' % (re.sub(r'\W', '_', k).upper(), v))
        for k, v in TRIGGERS.items():
            f.write('#define TRIG_%s %d\n' % (re.sub(r'\W', '_', k).upper(), v))
        for k, v in CLOCKS.items():
            f.write('#define CLOCK_%s %d\n' % (re.sub(r'\W', '_', k).upper(), v))
        for k, v in ACTS.items():
            f.write('#define ACT_%s %d\n' % (k.upper(), v))
        for k, v in AWARE.items():
            f.write('#define AWARE_%s %d\n' % (k.upper(), v))
    words = sum(len(re.findall(rb'[A-Za-z0-9]+', u['body'])) for u in units)
    st['words'] = words
    st['text_bytes_a_word'] = round(sum(u['enc_len'] for u in units) / max(words, 1), 2)
    print(json.dumps(st, indent=1))


# ---- the synthetic full-size bank -------------------------------------------------------------------------------------
# (kind, units, words each, band, rule) from story_engine_systems.md section 2
PLAN = [('beat', 640, 180, 2, 'once'), ('thread', 660, 160, 3, 'once'), ('puzzle', 1440, 50, 3, 'once'),
        ('day', 5200, 24, 4, 'deck'), ('line', 5600, 9, 6, 'once'), ('reply', 2400, 18, 0, 'deck'),
        ('catchup', 900, 30, 0, 'deck'), ('notebook', 460, 180, 3, 'once'), ('witching', 700, 35, 1, 'deck'),
        ('lore', 1024, 270, 3, 'once'), ('watcher', 25, 3000, 3, 'once'), ('watchbook', 15, 1000, 3, 'once'),
        ('spiral', 1800, 30, 4, 'deck'), ('frag', 4000, 5, 7, 'deck')]


def cmd_big(outdir, seed=1):
    rnd = random.Random(seed)
    codec = load_codec(outdir)
    _, B = corpus_halves()                          # held out from the codec's training
    words = re.findall(r'\S+', B)
    pos = [0]
    def prose(n):
        if pos[0] + n > len(words):
            pos[0] = rnd.randrange(0, len(words) // 2)
        s = ' '.join(words[pos[0]:pos[0] + n])
        pos[0] += n
        return s.encode()
    thread_rooms = rnd.sample(range(256, 256 * 8), 330)
    units = []
    nfact = 2047
    for kind, n, wc, band, rule in PLAN:
        for i in range(n):
            when, tags, pool, fragpool = [], [], None, None
            extra = rnd.choice([0, 1, 1, 2, 2, 3])
            region = rnd.randrange(1, 11)
            if kind == 'beat':
                when.append((V['MILESTONE'], EQ, 1 + (i // 5) % 127, 1))
            elif kind in ('thread', 'puzzle', 'notebook', 'lore', 'watcher', 'watchbook'):
                when.append((V['ROOM'], EQ, rnd.choice(thread_rooms), 1))
            elif kind in ('day', 'spiral'):
                if kind == 'spiral':
                    region = 15
                dp, act = rnd.randrange(1, 7), rnd.choice([1, 2, 3, 4, 5, 6, 7, 9])
                when += [(V['REGION'], EQ, region, 1), (V['DAYPART'], EQ, dp, 1), (V['ACT'], EQ, act, 1)]
                pool = f'{kind}-{region}-{dp}-{act}'
            elif kind == 'line':
                if rnd.random() < .7:
                    when.append((V['REGION'], EQ, region, 1))
                when.append((V['AWARE'], rnd.choice([EQ, GE]), rnd.randrange(0, 6), 1))
            elif kind in ('reply', 'catchup'):
                trig = 9 if kind == 'catchup' else rnd.randrange(1, 12)
                when.append((V['TRIGGER'], EQ, trig, 1))
                if rnd.random() < .6:
                    when.append((V['AWARE'], EQ, rnd.randrange(0, 6), 1))
                pool = f'{kind}-{trig}'
            elif kind == 'witching':
                when += [(V['CLOCKKIND'], EQ, 4, 1), (V['REGION'], EQ, region, 1)]
                pool = f'wh-{region}'
            elif kind == 'frag':
                fragpool = rnd.randrange(0, 256)
                pool = f'frag-{fragpool}'
            for k in range(extra):
                r = rnd.random()
                if r < .5:
                    when.append((V['FACTS'], rnd.choice([SET, CLR, CLR]), rnd.randrange(1, nfact), 1))
                elif r < .7:
                    when.append((V['WARMTH'], LE, rnd.randrange(2, 7), 1))
                elif r < .85:
                    when.append((V['ITEMS'], SET, rnd.randrange(1, 64), 1))
                else:
                    when.append((V['LOOKS_11'], GE, rnd.randrange(1, 6), 2))
            if rnd.random() < .3:
                tags.append(rnd.randrange(1, 100))
            if wc > 120 and kind in ('lore', 'watcher', 'watchbook'):
                # a document: page records of 120 words; only page 1 is a picker unit here, the rest are records
                pages = [prose(120) for _ in range(max(1, wc // 120))]
                body = bytes([M_TYPES]) + (bytes([M_PAGE]) + bytes([M_TYPES])).join(pages[:1])
                units.append(dict(band=band, rule=rule, pool_name=pool, when=when[:7], tags=tags, nudge=0, bias=0,
                                  fragpool=fragpool, body=body, eff=b'', words=120))
                for pg in pages[1:]:
                    units.append(dict(band=None, rule='once', pool_name=None, when=[], tags=[], nudge=0, bias=0,
                                      fragpool=None, body=bytes([M_TYPES]) + pg, eff=b'', words=120))
                continue
            mark = {0: M_SAYS, 1: M_TYPES, 2: M_WRITES, 3: M_WRITES, 4: M_SAYS, 5: M_SAYS, 6: M_SAYS, 7: 0}[band]
            body = (bytes([mark]) if mark else b'') + prose(wc)
            eff = struct.pack('<BBH', E_SET, 0, rnd.randrange(1, nfact)) if rule == 'once' and rnd.random() < .5 else b''
            units.append(dict(band=band, rule=rule, pool_name=pool, when=when[:7], tags=tags, nudge=0,
                              bias=rnd.choice([0, 0, 1, 2, 3]), fragpool=fragpool, body=body, eff=eff, words=wc))
    picked = [u for u in units if u['band'] is not None]
    pages = [u for u in units if u['band'] is None]
    # page records have no header: they are found from their document's first page (next records in order)
    st = write_bank(os.path.join(outdir, 'bank_big.bin'), picked + pages, codec)
    st['words'] = sum(u['words'] for u in units)
    st['picked_units'] = len(picked)
    st['page_records'] = len(pages)
    st['note'] = 'document pages after the first are text-only records, found from their first page (no header)'
    print(json.dumps(st, indent=1))


if __name__ == '__main__':
    cmd, outdir = sys.argv[1], sys.argv[2]
    os.makedirs(outdir, exist_ok=True)
    if cmd == 'codec':
        c = build_codec(outdir)
        print(json.dumps({'symbols': 256 + len(c.merges), 'max_code_length': max(c.L.values()),
                          'max_piece_depth': max(c.depth.values())}))
    elif cmd == 'sample':
        cmd_sample(outdir)
    elif cmd == 'big':
        cmd_big(outdir, int(sys.argv[3]) if len(sys.argv) > 3 else 1)
