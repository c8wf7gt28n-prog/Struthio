# The story engine: how a small chip picks the right page from a million words (systems memo)

Systems designer (key "systems"), 17 December 2026, from about 02:20 UTC. Status: complete (sections 0 to 16).
Scripts: `budget.py` (words and units), `ledger_and_cost.py` (ledger bytes, wear, picker RAM, time and charge),
`repeat.py` (how soon things recur), `sim_cost.py` (the checker's run time), `picker_demo.py` (a small model of the
picker that computes the six worked examples).
Brief: `save/notes/council/story_engine_brief.md`. Rulings 1 to 30 and the lead's five limits
(`save/spec/rulings_2026-12-15.md`) bind every line. Nothing here is canon until the lead and the owner confirm it.

Tags: [V] seen in a file today (named); [C] my calculation (scripts in
`/tmp/claude-0/s/733830108564/scratchpad/work/council_tmp/story_engine/systems/`, run with `python3 -I`);
[G] a guess. A "starting number" is mine, to be tuned in the browser build.

## 0. The answer in ten lines

1. The words live on the memory chip as about 20,000 short **passages** (the unit the engine chooses), about
   1,050 long **documents** (found texts read page by page) and about 4,000 **fragments** (phrases that fill
   gaps inside a passage). Every passage carries its own conditions, its own weight and its own memory rule.
2. The engine reads one small **ledger** (her state, the owner's acts, the clock, the record's counts), under
   6 KB, kept in the part of the processor's memory that survives sleep and copied to flash at every put-down.
3. At every page change it asks one question: of the passages whose conditions are true **now**, which fits
   best? It answers in three steps: a **band** (what kind of moment this is: a reply to what the owner just
   did, a page the clock owns, a story beat, a thread, her routine, texture), then **specificity** (the passage
   that names more of the present wins, so writers can write a general page and a sharper one beside it), and
   only between equals, freshness and a gentle world bias, then a seeded tie-break. No language model, no score.
4. Nothing repeats too soon: one-time passages are spent for good; everyday passages are dealt like a shuffled
   deck (none twice until the deck is through); tags carry cooldowns ("no peaches for five days").
5. She remembers: passages set facts, and a small memory of "things said and done" lets later passages call
   back to them in numbers and dates, the only way she ever speaks of the owner (F4).
6. Inside a passage, slots are filled from the ledger (counts, times, places, the lamp), alternates rotate, and
   small grammars build the building's noises and the spiral's whispers.
7. Her day runs on the real clock and is computed, not stored; the story's spine (three seasons, 128
   milestones, floors in visit days) moves only in the owner's hand; the endless spiral after the third season
   is built from the same parts plus the owner's own record, so it never runs dry.
8. Her hour and the Witching Hour are both clock windows with hard gates; they never overlap, and nothing the
   owner does in the Witching Hour moves anything in her hour (P13).
9. Same history, same story: every "random" choice is a hash of the object's seed and what is being decided.
10. A desktop build of the same C code replays 10,000 simulated owners over two years to prove every passage is
    reachable, the spine finishes on every path, and no page contradicts canon or the limits.

## 1. The engine in plain words

Think of a very large card index in a drawer, and a clerk with a short memory and a clock.

- **The library** is the card index: every passage, document and fragment, written by people before sealing,
  stored as plain text on the memory chip with a small header on each card that says when it may be used.
- **The ledger** is the clerk's notebook: where she is, what she has, what she knows, what she has said, what
  the owner did and when, which cards are spent, and the counts from the building's watch book.
- **The clock** is the processor's own real-time clock. Her day is a timetable read off it, so the engine can
  say where she is at 14:20 on visit day 37 without having stored it.
- **The picker** is the clerk's rule for pulling the next card. It runs once per page change, on the owner's
  act (a lift, a turn of the dial, a knock, an answer, a fingertip in the hollow, a face-down, a turn up in the
  Witching Hour), or on the reel's next step while held.
- **The filler** finishes the card: it puts the right count, time, place and phrase into the card's gaps, and
  picks which of the card's alternates to use today.
- **The checker** is not on the object. It is a desktop program that runs the same picker over thousands of
  imaginary owners and years of imaginary days before sealing, and refuses the build if any card is never
  reachable, any card breaks canon, or any owner act moves her hour.

The "little bit of intelligence" the owner asked for (ruling 28) is in three places: the picker always takes
the passage that knows the most about this moment; the filler lets one passage say the right thing in many
moments; and the ledger lets the story remember. None of it is a model. All of it is authored.

The ideas are old and proven in games, which is why I trust them on a small chip: "storylets" or
quality-based narrative (small cards unlocked by state, as in Failbetter's *Fallen London*), and "most specific
rule wins" dialogue (Valve's system for *Left 4 Dead*, where the line whose conditions match the most facts is
said). Small text grammars of the *Tracery* kind fill the gaps. I use all three, cut down to integers and bits.

## 2. The unit of text

Four sizes, from large to small. Only the second is what the picker chooses.

| Unit | What it is | Size | How it is chosen | Memory rule |
| --- | --- | --- | --- | --- |
| **Page** | One screen: a picture, at most one spoken line (14 words), or a page of print (about 120 words) or her hand (72) | one page change | The result, not a choice | The back stack keeps 8 page ids, never a private still |
| **Passage** | A storylet: a short scene, a routine moment, a line, a reply. Conditions, weight, effects, art request, text with gaps | 1 to 6 pages; 1 to 600 words | By the picker (sections 4 to 6) | Once, deck or habit (section 6) |
| **Document** | A found text: a tag, a keeper's book, a lore log, the last watcher's book | 1 to 40 pages of print | By place: it lies where it lies. A passage decides when she finds it and which three lines she reads aloud | Once (read pages kept) |
| **Fragment** | A phrase that fills a gap in a passage: a noise of the building, a time said aloud, the lamp's state | 1 to 12 words | By the filler, from a small pool with its own conditions | Deck inside its pool |

A passage is the unit because it is the smallest piece a writer can make true. A sentence on its own cannot
carry "only after the Thaw, only if she has the lamp, not twice in a week"; a whole chapter carries too much to
be reused. A passage of one moment can.

Each passage belongs to one **band** (what kind of moment it serves; section 5) and one **pool** (a group of
passages that stand in for each other, such as "Cold Works, afternoon, at work"). Pools are what make a deck.

**Where a million words go** [C, `budget.py`; the unit counts and lengths are starting numbers]:

| Part | Units | Words each | Words | Rule |
| --- | --- | --- | --- | --- |
| Spine beats (128 milestones, about 5 passages each, with variants for facts) | 640 | 180 | 115,200 | once |
| Threads (about 110 across ten regions; endings yours, hers or open) | 660 | 160 | 105,600 | once |
| Puzzles (about 120): plates, rungs of the hint ladder, read-backs, outcomes | 1,440 | 50 | 72,000 | once |
| Her day: wake, meals, work, errands, camp, the map hour, sleep | 5,200 | 24 | 124,800 | deck |
| Her lines (one unprompted spoken line a held visit, at most 14 words) | 5,600 | 9 | 50,400 | once, some habit |
| Replies to the owner's acts (knock, dial, lean, after a look, face-down) | 2,400 | 18 | 43,200 | deck |
| Catch-ups and returns after absence (3 hours to 6 months) | 900 | 30 | 27,000 | deck |
| Her notebook (her working log to the light) | 460 | 180 | 82,800 | once |
| The Witching Hour (the building's night, the wall, the morning after) | 700 | 35 | 24,500 | deck, some once |
| Lore logs (1,024, canon) | 1,024 | 270 | 276,480 | once |
| The last watcher's book | 25 | 3,000 | 75,000 | once |
| The watch book's crew-era pages (the owner's own lines are generated from the record) | 15 | 1,000 | 15,000 | once |
| The spiral (B?-??): rooms, whispers, record echoes | 1,800 | 30 | 54,000 | deck |
| Fragments (the gap fillers every passage shares) | 4,000 | 5 | 20,000 | deck |
| **Total** | **about 24,900** | | **about 1.09 million** | |

About 19,800 passages, 1,064 documents and 4,000 fragments. About 64% of the words are in passages (the
book that reads itself) and 34% in documents (the library the owner may read) [C]. The play book of play.md
(112,000 words) grows most: her day, her lines and replies go from a few hundred passages to about 13,000,
because that is where repetition would show first. The 500,000-word first draft of P8 is the same plan with
every "deck" row cut to a third and the lore logs at 150 words; the engine does not change between the two.

**On the chip** [C]: about 6.4 MB of plain text at 5.9 bytes a word [G], 7.1 MB with the marks for gaps and
alternates, plus about 1.1 MB of headers and conditions (44 bytes a unit): **about 8.2 MB, 6% of a 128 MB chip**.
I store the text uncompressed, and twice (section 12): about 16 MB. Beside the art's three levels in the
layered-room memo (Lean 51.9, Typical 96.3, Rich 192.3 MiB [V `art_engine_brief.md`, from SYSTEM.md]) that fits
Typical art on a 128 MB chip (about 112 MiB of it) and Rich art on a 256 MB chip [C]. Compression would save about
4 MB a copy, and add code and a decoder to test; ruling 29 says simple. If the art grows past Typical on a 128 MB
chip, drop the text's second copy before compressing it.

## 3. What the engine reads: the ledger

The ledger is one fixed block of bytes, no pointers, with a version, the library's build number and a
checksum, like the core's `struct kas_state` today [V `/home/user/kasandra/core/state.h`]. It lives in the 8 KB of
the processor's memory that survives sleep (SRAM2 on the STM32L412 [V brief]) and is copied to flash at every
put-down, into a ring of 8 slots, so a flat store loses at most the last session [C: 6,570 checkpoints over three
years at six sessions a day is about 820 erases per flash page, against about 10,000 allowed [G typical]].

| Part of the ledger | Bytes [C] | What the engine reads from it |
| --- | --- | --- |
| Header (magic, version, library build, the object's seed, checksum) | 20 | Refuses a ledger made for another library |
| Clock and calendar | 28 | Real time, time zone, visit day, last lift, last put-down, her birth day |
| Her place and state | 36 | Room (one of 2,048) and so region and stratum; what she is doing; pose and dress; behavioural state; awareness; how she found out; four needs; healing ages; her hour; cloth and packed glasses; terms and OPEN days; an errand and its return time |
| Items | 64 | 512 canon items, one bit each |
| Facts | 256 | 2,048 yes/no facts: doors, gates, thread endings, choices (confess, lie, silent), what she has said that matters |
| Counters | 192 | 96 numbers: looks, warned looks, answers right and wrong, catches, breaches, complied nights, longest absence, days since each |
| Night history | 64 | The last 64 nights, one byte each: lifted, looked, warned, face-down in her hour, Witching Hour kept or breached |
| Puzzles and threads | 148 | Each puzzle's rung, her trust in the light for it, wrong count; each thread unopened, open, yours or hers |
| Spine | 12 | Milestone, season, the one pending beat |
| Spent and dealt bits | 3,108 | One bit per passage, document and fragment (section 6) |
| Deck cycles, tag cooldowns, recent ring | 704 | Section 6 |
| Said-and-done memory | 192 | 24 remembered moments (section 7) |
| Psych-Log tendencies, Witching Hour, reel | 52 | Sections 5, 9 and 10 |
| **Total** | **4,876 (4.8 KB)** | With the core's look machine and energy books (about 300 B), 5.2 KB of 8 KB; 3 KB spare |

The full record (the watch book: every look, answer, warning, breach, with date, time and seconds; about 16
bytes an entry, F17) is not in the ledger. It is appended to flash, about 2,000 entries and 32 KB a year [C, at
about 5 entries a visit day], and never wiped. The ledger keeps only its counts and the 64-night history, which
is all the picker needs; only the watch book's own pages (read at the Watch Desk and the Survey) read the
entries back.

**What each thing the task names becomes, as a variable the conditions can test:**

- *Real clock and season.* Minute of the day, day part (six: dawn 04:00, morning 06:00, afternoon 12:00, evening
  18:00, night 00:00, and the Witching Hour 02:00 to 04:00 inside night), weekday, the real month. Her world has
  no sky (Zero Exit), so the real season reaches her only as the building's: the daylight rods glow for as many
  hours as the object's back saw light (winter: "The rod went grey at four."), and the cold regions are colder in
  the real winter by one step of her warmth need. Visit day and real days since her waking are separate numbers.
- *Room and stratum.* Her room id; its region, stratum and flags (private, near glass, cold, camp) come from the
  room table on the chip. Per-room state (the canon's 16 bytes a room, 32 KB) does not fit in 8 KB and is not
  needed: only the rooms that change get fact bits (a door open, chalk on a wall).
- *Her needs.* Warmth, food, rest, light: 0 to 7 each, moved by her timetable and region, met by her routine.
  They colour her routine; they never time her hour, her cloth or her return (rulings item 8).
- *Behavioural state.* The canon's four: scouting (default by day), tending and resting (cold, tired, a
  building-made scrape or burn healing), hiding and bracing (after hammering or shaking: a covered frame or an
  empty room, rulings item 12), waiting at the glass (only once she knows; she stares back, she never poses).
  Computed at each wake from needs, the clock and the last hour's acts; not stored for long.
- *Awareness.* The rulings' seven states, mapped onto the canon's five stages so writers can use either: alone
  = stage 0; uneasy = 1 (draft-sensory: the tick in her room); haunted and testing = 2 (lens-suspicion); knows
  and terms = 3 (reciprocal); holds the Eye = 4 (protocol discovery, at the Survey); and the spiral = 5 (observer
  became subject).
- *The Psych-Log's axes.* Witnessing, signalling, intrusion: three tendencies computed on demand from the last
  28 visit days of the night history and counters (section 5). Not stored as scores, and not hidden: anyone with
  the record can recompute them.
- *Items, the record, energy tier.* Bits; counts and the night history; the governor's tier (Full, Lean, Dim,
  Dark; play.md section 9) read at each wake.
- *What the owner just did.* The **trigger** that woke the picker: LIFT, TURN (dial page), KNOCK n, ANSWER
  (value), LEAN (hollow on a public page), LOOK-END (the look machine has finished and the door is redrawn),
  FACE-DOWN, BREACH (turned up or lifted in the Witching Hour), RETURN (a lift after an absence; the absence's
  length is a number), REEL (held, no input, the next screen is due).

**What the engine never reads or writes.** Her hour's clock time, her cloth, her terms and OPEN evenings, which
glasses she has found, covered or packed, and every private frame belong to the core's watch machine (the look,
`look.c` and `her.c` today), not to the story engine. Passages may read them (so she can speak of them), never
write them, and can never ask for a private picture. That one wall is what lets the validator promise P13: no
passage, however it is picked, can move when, where or whether she washes, undresses or changes.

## 4. Preconditions: when a passage may be used

A passage's **conditions** are a short list of tests on the ledger, all of which must be true (AND). Each test
is four bytes on the chip: which variable (one of up to 1,024), which test (equals, not equals, at least, at
most, one of a small set, bit set, bit clear), a weight (0 to 7, used by salience), and a 16-bit value. A range
is two tests. There is no OR inside a passage: to say "in the Berths or the Cold Works", a writer uses "one of"
on a small set, or writes two passages. That keeps every passage readable as a sentence ("in the Cold Works, in
the afternoon, at work, while the Thaw runs, when she is cold") and makes the checker's job exact.

Some variables are not stored but **computed** when tested, from the ledger alone: the day part; minutes until
her hour; days since a counter's date; looks in the last n nights (from the night history); the owner's usual
lift hour (the busiest of the 24 hourly lift counts the core already keeps, `lift_hour[24]` [V state.h]); the
three Psych-Log tendencies; whether a memory of a given kind exists and how old it is (section 7).

**Conditions the writer does not have to write.** The compiler (the desktop program that packs the library)
reads each passage's text and adds the conditions its words need, so a writer cannot forget them:

- a gap that names an item (`{item:lamp}`) requires that she holds it;
- a room name or stamp requires that she has been there;
- a time word ("this morning", "tonight") requires the day part;
- the way she addresses the light or the glass (`{addr}`, below) requires the awareness its form belongs to;
- a count from the record requires that the count is above zero, unless the writer wrote the zero case;
- a dated gap requires the clock (dated lines are suspended while the clock is lost, rulings item 10).

**Implicit gates every passage passes**: not spent (once) or not dealt this cycle (deck); its own gap in visit
days since last shown; every one of its tags out of cooldown; not among the last 32 passages shown; the energy
tier can pay for its pages (each passage states how many pages, four-grey frames and live windows it asks for);
and never at a private place in her hour, where answer channels are dead (P5) and the watch machine alone draws.

**Effects** (what a passage changes when it counts as seen, after 3 seconds held; play_book): set or clear
facts, add to counters, start or end a thread, advance a puzzle's rung, give or take an item, move her (a stop,
an announced errand with its return time), and remember a moment (section 7). Replies take effect at once. The
compiler rejects any effect on the watch machine's fields and any effect outside a held session (P2: outside a
session she crosses no gate, solves nothing, enters no new place, opens no text, reaches no beat).

## 5. Salience: how the most fitting passage wins

The picker runs at each trigger. It fills one page in two parts: the **body** (the picture and any print or
handwriting) and the **line** (at most one spoken subtitle of 14 words). It picks the body first.

**Step 1, the band.** Bands are kinds of moment, tried in a fixed order. The first band with an eligible
passage gives the body; lower bands wait for the next page.

| Order | Band | When it has a candidate | Examples |
| --- | --- | --- | --- |
| 1 | Reply | The owner's act just now needs an answer in this page change | A read-back after an answer; the count said back after knocks; "No tick tonight."; the catch-up after a return |
| 2 | Clock | The clock owns the moment | The threshold at her hour; her asleep at night; the Witching Hour after a breach; the day's first wake page |
| 3 | Beat | A spine milestone or a hint-ladder rung is pending (P2: it fell due between sessions) | She works the bleed order out in view |
| 4 | Thread | An open thread lives in her current place | The tag wall, the second visit |
| 5 | Routine | Her timetable has her doing something now | Grease on a valve wheel at 15:10 |
| 6 | Texture | Always: the building's small doings, an idle line, a lean-in's caption | Frost ticking on the lamp glass |

The system pages (the cleanse, a covered frame, the frosted door at Dark, the box frame) are not chosen at
all: the core draws them before the picker is asked.

The same three steps also make three picks that are not page bodies: her **day plan** at 04:00 (in the spiral,
the turn's room, what she does there and its whisper, a band of their own); the **line** (below); and each
**fragment** inside a passage (section 8).

**Step 2, specificity.** Inside the band, each eligible passage scores the sum of the weights of its
conditions (weight 1 unless the writer marked a test as the point of the passage, up to 7; a plain safety gate
such as "not at Dark" is marked 0 so it does not count as knowing more). A general passage
("afternoon, at work") has two or three tests; a sharp one ("afternoon, at work, Cold Works, Thaw day 4, she is
cold, the owner's answer yesterday was wrong") has six and wins whenever it is true. This is the whole trick of
the "most specific rule" systems: writers write the general page first, then add sharper pages over time, and
the engine always prefers the sharper one when the moment fits it. No writer has to rank pages against each
other.

The rank is read in order, like a dictionary: first **specificity plus the writer's nudge**; only between
passages equal on that, **freshness plus world bias**; only between passages equal on both, **the seeded hash**
(step 3). I tried adding all of them into one score in the demo model first (`picker_demo.py`), and a general
page that was fresh and leaned the owner's way tied a sharper page and won on the hash; ranking in order fixes
that and keeps "most specific wins" the one rule a writer must learn.

- **Nudge** (0 to +3): for the rare page that must win by design. Counted with specificity.
- **Fresh** (+2, deck passages only): never yet shown in any cycle. Old favourites wait for new ones.
- **World bias** (0 to +2, Routine, Texture and the spiral only): a passage may lean one way, toward
  witnessing, signalling or intrusion; it gains the owner's current level (low 0, middle 1, high 2) on that
  axis. This is the canon's Psych-Log, "never as a score, always as world bias": a patient owner meets more of
  the quiet alcoves among the pages that were already eligible; a shaker meets more of the locked grates. It never
  touches Reply, Clock, Beat or Thread, never decides whether a page exists, and never reaches her hour. The
  three levels are computed from the last 28 visit days: **witnessing** from held minutes, study left put down
  and calm late sessions; **signalling** from answers and knocks a visit day; **intrusion** from shakes,
  hammering, page-flicking and Witching Hour breaches. Looks are counted in none of them: the watch has its own
  ruled machine, and content gated on looking was cut (rulings, "Cut from the pile"). Levels [starting numbers]:
  middle from a quarter of the 28 visit days showing the trait, high from a half.

**Step 3, the tie-break.** Equal ranks go to the highest of a seeded hash of (the object's seed, the passage,
the visit day, the wake count), then to the lowest id. A hash is a fixed way of scrambling numbers: the same
inputs always give the same output, but the outputs look unrelated, so it behaves like a dice roll that can be
replayed exactly. So ties are settled the same way every time for the same
history (section 11), but differently on each of the five objects if their seeds differ.

**The line.** After the body: if the trigger needs a spoken reply (a read-back, a count said back), that is the
line. Else, if the body passage brings its own line, that. Else, if this held visit has not had its one
unprompted line (F12), the picker runs the line pool with the same three steps and takes the winner only if its
specificity is at least 4 [starting number]. So she speaks when she has something particular to say, and is
silent otherwise. Silence is the default; specificity buys speech.

## 6. Exhaustion and cooldowns: nothing repeats too soon

Every unit has one of three memory rules.

- **Once.** Spent when seen; never again. Beats, threads, puzzle pages, her notebook, documents, most lines.
  About 9,900 units [C].
- **Deck.** Like a shuffled deck: inside its pool, a passage is dealt when seen and not again until every
  passage of the pool that is eligible has been dealt; then the pool's cycle number goes up and its dealt bits
  clear. Her day, replies, catch-ups, the Witching Hour's night pages, the spiral, fragments. One bit per unit
  and four bits per pool [C: 3.1 KB and 320 B].
- **Habit.** A few lines and moments are meant to come back, because people have habits ("Broth.", "Thank you,
  old dial." before she knows). No dealt bit, only a gap.

On top of the rule, four brakes:

1. **Gap.** Each passage has a smallest gap in visit days before it may show again (defaults by band: reply 1,
   texture 2, routine 3, Witching Hour 5, spiral 7, habit 5).
2. **Tag cooldowns.** Up to 128 tags shared across passages (PEACHES, DEAD_CREW, SALT, TALLY, BURN, THE_ROD,
   COLD_HANDS ...), each with its own cooldown: "no two peaches passages within 5 visit days", however many are
   written. The ledger keeps the last visit day of each tag.
3. **The recent ring.** No passage among the last 32 shown, whatever its rule. This also guards the seam where a
   deck is reshuffled, so the last card of one cycle cannot be the first of the next.
4. **Caps** (from play.md and F12): at most 12 new walk, puzzle and question pages a day and 45 a week; at most
   24 new screens of the reel a day; at most one unprompted spoken line a held visit.

"Seen" means held on screen for 3 seconds (play_book): a glance does not burn a beat. Going back with the dial
redraws the page from its id (the same passage, the same alternate; section 8) and spends nothing.

**There is always a page.** Every place, day part and activity has one plain fallback in the Routine band (a
picture, no words, habit rule), so a band never runs dry into a blank. The checker proves the fallback exists
for every context she can be in.

**How long before anything repeats** [C, `repeat.py`; pool sizes and show rates are starting numbers]: her
5,200 routine passages make about 35 per region, day part and activity, of which about 21 are eligible at a
given moment. A daily evening player sees about 10 routine screens a visit day, so a context's deck lasts about
25 visit days, about one region's stay in season one (21 to 28 visit days for a daily player [C from play.md's
12 to 16 weeks over four regions]). A two-minute checker's deck lasts about 125 visit days; a heavy reader at the
reel's cap of 24 screens sees the deck turn over every 10 visit days, with the alternates rotated (section 8).
Her 5,600 lines are mostly spent, not recycled: at 1.5 a visit day they last about 3,700 visit days.

## 7. Callbacks: she remembers what she said and what you did

Three kinds of memory, from cheapest to richest.

**Facts.** A passage sets a fact when it is seen; later passages test it. "She left peaches on the desk for the
light" is fact `PEACHES_FOR_LIGHT`; a week later a routine passage that requires it says "Peaches still on the
desk." She has remembered something she did, at the cost of one bit.

**The said-and-done memory.** 24 slots of 8 bytes: what (she said a marked line; you answered right or wrong;
you warned her; you looked; you turned up the glass in the Witching Hour; you were away), a value (the line, the
answer, the seconds, the length of absence), when (to the minute), how memorable (1 to 7, set by the writer of
the passage that stored it), and how many times it has been called back. When the slots are full, the least
memorable of the oldest goes. Anything that must never be forgotten (the answers to her two identity questions,
a betrayal, how she found out) is a fact and a counter as well, so losing a slot loses only the detail.

A **callback passage** names a memory in its conditions ("a wrong answer of yours, 1 to 3 days old, not yet
called back") and its gaps read that memory: `{m.value}`, `{m.days_ago:words}`, `{m.time:said}`. When it is seen,
the memory's call-back count goes up, so the same moment is called back at most once or twice, days apart.
Because callbacks have more conditions, they win on specificity whenever their moment exists (section 5): the
engine prefers remembering to idling, without any rule saying so.

**The record.** The counts and the 64-night history answer questions in numbers: looks in the last eleven
nights ("nine of the last eleven", rulings item 10), breaches this week, the longest absence, the owner's usual
hour, the median seconds of a hold. These are how she speaks of the owner once she knows: facts, counts, hours,
minutes, days, never a guess at what the owner feels or wants (F4). The compiler enforces the address form with
`{addr}`: before she knows it fills from the forms of her awareness (the machine, "old dial"; nobody; the dead
watcher, "watcher"; the light; the glass). Each line is marked with whom it speaks to; a line spoken to the
living owner, rather than to the light, the glass or a ghost, is a compile error in any passage that can be
eligible before she knows.

## 8. Variation inside a passage

One passage must read well on many days. Four tools, all decided by the ledger, none by chance at run time.

1. **Gaps (slots) filled from state.** `{thaw_day:words}` gives "four"; `{time:said}` "ten past two";
   `{time:digits}` "02:10" (the watch book's figures); `{looks_11:words}` "nine"; `{room:stamp}` "B3-07";
   `{room:name}` "the condenser gallery"; `{lamp}` the lamp as the energy tier sees it ("Lamp's low.");
   `{addr}` the form of address (section 7). A tiny formatter does number words, plurals and "a/an".
2. **Alternates.** `[a hand's width|two bolt-heads|past the second gauge]`. Which one shows is
   (cycle + a hash of the seed and the passage) mod the number of alternates. A deck passage therefore says it
   differently each time its deck comes round; within one showing it is fixed, so going back shows the same
   words.
3. **Conditional spans.** `{if warmth>=5}Her breath hangs over the wheel.{/if}` using the same tests as
   conditions. Used sparingly: two sharper passages are clearer than one passage full of ifs.
4. **Small grammars.** `#noise#` expands from the fragment pool "noise", whose entries have their own conditions
   (region, day part, tier) and are themselves dealt as a deck: "the pipes knock twice", "frost ticks on the lamp
   glass", "a draught from the Round, then nothing". Fragments may contain fragments, three levels at most. This is
   how the spiral's whispers and the building's night are built (sections 9 and 10).

**Checks the compiler makes on every passage**, before anything reaches the chip:

- **Fit.** It expands the longest case (the longest alternate, the longest value of every gap) and fails the
  build if a line passes 14 words under a picture, a print page 120 words, or her hand 72 (play.md section 5).
- **Zero Tech Jargon.** A word list (battery, charge, solar, sensor, screen, pixel, refresh, device, signal,
  data, wireless and the rest) is forbidden in everything she says or finds. Hardware reaches her only as a
  draught, a knock, a temperature shift or an afterimage (canon).
- **Her voice** (P16). No diminutives, pet names, nursery cadence, "please" to the glass, "show me" or any line
  that can read as asking to be looked at; nothing that says she likes being watched or deserves it (limit 5);
  no line that guesses the owner's feelings ("you want", "you like", "you're lonely"). These are word-and-phrase
  lints plus a human read; the lints catch slips, the reading catches meaning.
- **Canon.** No sky at S0; no credits or "the end"; no codex pop-ups (documents are found, read in her hand or
  on a bench); room stamps exist in the room table; an item named is one of the 512.

## 9. Pacing: her day on the real clock, the spine in the owner's hand

Two clocks, as play.md rules (P2, P7): her day runs on the real clock and needs no one; the story (gates,
solves, new places, found texts, beats) moves only in a held session, counted in visit days (a day from 04:00 to
04:00 with at least one lift held 10 seconds).

**Her day is computed, not stored.** At 04:00 each day the engine picks her **day plan**: a passage of a
special kind (the core's `kas_day`, up to six stops [V state.h]) chosen by the same picker from her region, the
season of the story, her needs, open threads and any announced errand. Its stops are only places she has
already walked; the frontier stop is where she works at the open problem. Where she is at any minute is then a
pure function of the plan and the minute, so nothing is written while the object lies on the stand, and a lift
at 15:10 finds her exactly where her timetable puts her. Her needs are summed along the same timetable.

The timetable follows the canon's four clock windows, bent to the rulings' routine (F11):

| Real clock | Canon window | Her day here | Bands most used |
| --- | --- | --- | --- |
| 04:00 to 06:59 | (3:14 wakeups) | Asleep; the Programme's step at 03:14 has just reset jammed locks | Clock |
| 07:00 to 11:59 | Scouting and scavenging | Wake, dress, broth; errands to walked rooms; lockers, chalk marks | Routine, Thread |
| 12:00 to 17:59 | Duct and stair descent | The day's hard job at the frontier; thirst, cold hands, the building's scrapes | Routine, Thread, Beat |
| 18:00 to her hour | Wound care and drying (as mending and drying) | Camp: back from the frontier, mends and dries her things, supper, the notebook | Routine, Reply |
| Her hour (one hour, starting between 18:00 and 00:00) | | The watch machine's hour (rulings item 1) | Clock (threshold only) |
| After her hour | | The map hour, then sleep (asleep by 02:00 on every path) | Routine |
| 00:00 to 03:59 | 3:14 wakeups | Asleep; on some nights she wakes at 03:14 by her own clock (never woken by the owner, rulings item 8); the Witching Hour 02:00 to 04:00 | Clock |

**She walks while you watch.** The reel (P7) is the recent past, compressed, ending at now, as in play.md's
day ("At 19:30 the reel runs about six minutes: she returns, shelves the tins, sits under the rod").

1. **A lift** opens on the catch-up card if one is due (away 3 hours or more and something happened), else on
   the first screen of the reel if the owner missed part of her day, else on her now. A turn of the dial forward
   skips straight to now; the owner who wants a two-minute check lifts and turns.
2. **What you missed.** The engine lists the segments of her day between the last page the owner saw and now
   (stops, walks, meals, an errand's return, a machine event such as the Thaw's frost line moving). It shares out
   the reel's screens left today (24 at Full, 12 at Lean, none at Dim) to those segments: machine events and
   returns first, then one screen a stop, then the longest segments. Each screen is a Routine or Texture pick made
   as if the clock read that segment's minute, so the 15:10 screen says what she did at 15:10. Segments that do
   not fit are folded into the catch-up card, not lost.
3. **Now, live.** When the reel reaches now it keeps pace with her: a new screen only when her timetable moves
   her, never faster. At camp in the evening, she settles and the page holds.

It stops at every beat, choice, puzzle, text and threshold (P7). Put down, nothing moves; the page stays.

**The spine.** Three seasons (the three games of the arc, all on the one object): season one is the Berths,
the Cold Works, the Intake and the Cap; season two the Engine and Quarters, the Warren and the Survey; season
three the Pylons and Stacks, the Approach and Well, and the Unpoured (rulings, "Regions in order"). The canon's
**128 milestones** are the spine's knots, about 44, 44 and 40 a season [G]. Each milestone is a small record: its
gate conditions, its **floor** (the earliest visit day it may come; for private firsts, P12's calendar of an
owner who never answers), its beat passages, and the threads it opens.

- A milestone becomes **pending** when its conditions hold and its floor has come. Only one beat is pending at a
  time; it plays at the next lift as a beat in the hand, and restarts if interrupted (play_book).
- The **hint ladder** (play.md section 4) counts visit days, so a puzzle the owner never answers is still
  solved, slower. That is the spine's only engine of pressure, and it is enough: the passive owner reaches the
  end; the helper reaches it sooner; nobody is stuck.
- The **real clock gives the spine its weather**: the Thaw takes six real days, the Programme door opens twice a
  day at fixed clock times, the Dial's drain takes five real weeks. These cannot be hurried by any act.
- Starting numbers from play.md: season one in 12 to 16 weeks for a daily player, the whole in 12 to 20 months.

**The spiral.** After the last milestone of season three the object does not end. There are no credits and no
wipe (canon). The engine changes one thing: the day plan comes from the spiral pool instead of the spine. Each
visit day is one **turn** of the stair: a room from the 128 spiral slots (B?-??), what she does there, a
whisper, and an **echo** of the owner's own record. Her life, her hour and the watch go on as ruled. Every
13th turn [starting number] the stair comes back to the Berth Hall's far glass where she woke, a little
changed each time (another column of tallies; the first night's date read aloud). The canon's spiral "packs"
become world bias: a patient owner's turns lean to flooded chapels and condensation mirrors, a knocker's to pipe
chambers where she knocks back in the owner's exact rhythm (from the record's knock timings), a breaker of the
Witching Hour's to locked grates and double shadows. Awareness stage 5 (observer became subject) is the echo: she reads
the owner's habits back as facts ("You come at 21:40. You stay four minutes.").

It never runs dry [C, `repeat.py`]: with 128 rooms, 60 activities and 300 whispers each dealt as a deck, a whisper
first recurs after 300 spiral visit days, its exact wording (3 alternates rotating by cycle) after 900, about
2.5 years of daily play; the same room, activity and whisper together again only after 9,600 visit days. The
echo is never the same twice, because it quotes counts that keep changing.

The rulings' question 10(b) asks for "an authored last scene after three seasons (ruling: yes)"; the canon asks
for no end. This design gives both: the last scene is written and plays once; the spiral is what the glass
shows afterwards. The lead should confirm this reading (open question 1).

## 10. Her hour and the Witching Hour: selection and gates

Both are windows on the real clock. Both are owned by the core's watch machine for anything private; the story
engine supplies only the pages around them and what she says afterwards.

**Her hour** (rulings item 1, P12, P20).

- It starts at the hour the owner named at the bench (21:00 if unnamed). Until she knows, the building moves it
  toward the hour the object is most often lifted; once she knows, she sets it herself at the hour with the
  fewest lifts. The core already keeps it within three hours of the named hour (`drift_span = 3` [V
  `/home/user/kasandra/core/look.c`]).
- **New gate:** its start is held between 18:00 and 00:00 whatever the drift or her choice (starting numbers),
  so her hour can never reach the Witching Hour: her map hour and sleep follow her hour, and she is asleep by
  02:00 on every path. Once she knows, "the hour with the fewest lifts" is chosen among those hours only.
- A lift in her hour gives the Clock band's **threshold**: the camp with steam at the wash-room door; lifted,
  the door and her coat on the peg. Everything after a fingertip in the hollow is the watch machine's (the
  flash, the tick, the glasses, the cleanse; rulings item 3). The picker is never asked for a private page.
- After it, the trigger LOOK-END lands the page on her bench (P11). The Reply band picks her line to the light,
  in her hand, from the bench pool (conditions: awareness, warned or unwarned, the night's facts; never a word
  about her body, never thanks for a view; "help never buys a view; a view never buys help", play.md section 8).
- The next lift by day picks the morning's Reply: the lines the core has today (`LN_TICKED`, `LN_DARK_AT`,
  `LN_SALT`, `LN_LOOKED_AWAY` [V state.h]) become pools with variants by awareness and count.

**The Witching Hour** (ruling 27: from 02:00 to 04:00 the object asks to lie face down; turning it up to look
is the transgression; she notices; the building records it on the wall).

- **The window** is 02:00 to 04:00 local, every night, only while the clock is set (dated lines are suspended
  when it is lost). The core must read face-up and face-down while asleep (hw4_package_brief, ruling 27).
- **How the object asks** without changing the screen on its own (ruling 8): the request is part of the
  pictures already on the glass. The keepers' card she finds in the reserve on the second morning (1 ATTEND,
  2 YES, 3 NO; P20 and play.md section 6) carries a fourth line stencilled under the code:
  `02-04  GLASSES TO THE WALL`. From then every camp page carries it on the wall, as WATER and her hour are
  carried (P11), so whatever page is left on the stand at bedtime asks. The Witching Hour counts nothing before
  the night after she finds the card: an owner cannot break a rule the object has not yet shown.
  In the fiction it is the keepers' rule: the Programme runs its step at 03:14 and the glasses were turned to the
  wall while it ran. The lore logs say why, a piece at a time.
- **Three ways a night ends**, settled at 04:00:

| Night | What the object sensed | What it means |
| --- | --- | --- |
| Kept | Face-down by 02:10 and not turned up before 04:00 | Nothing is said. The cells faced the room all night (ruling 27). |
| Open | Never face-down, never lifted in the window | Nothing. No wrong rests on light alone (rulings item 12) |
| Breached | Lifted, or turned face-up, between 02:00 and 04:00 | One breach a night counts, the first. From face-down it is "turned"; from the stand, "lifted" |

- **What a breach shows** (Clock band, trigger BREACH). The building's night, never her hour: her camp in
  shadow, her asleep, dressed, a wide view (P17); or, on the nights her own clock wakes her at 03:14, her awake,
  dressed, by the lamp; or, if the hold spans 03:14, the Programme's step: doors cycling in the dark, the drum
  turning. On the first page the camp's **tally wall** shows tonight's mark, already made, in no hand she owns.
  That wall is the building's record (the lead's reading of ruling 27): one mark per breached night, counted
  for good, carried to each new camp. Her sleep is a private place (rulings, "Private places"), so a fingertip in
  the hollow during a breach is the watch machine's look like any other: written in the watch book, ticking,
  covered by the same limits. The picker never draws it.
- **She notices**, by the only channels canon allows: the glass glowed (F16: the glass glows when the object
  is lit) or was warm, and the wall has a new mark. The next lift by day takes a morning-after Reply, chosen by
  awareness and the breach count: alone, a mark she did not make; uneasy and haunted, the ghost that marks the
  wall; testing, a test of it by day (a cup left where the glass can see it, as rulings item 6 has her do);
  knows, the facts ("Two-forty. Third night this week."); holds the Eye, the line in the book. A breach does
  not move what she knows (F7 moves that only on completed looks, catches and a knock count said back); it
  moves her words and the wall.
- **Hard gates**: one breach a night; never in her hour (clamped apart); never wakes her (rulings item 8: no
  input wakes her; her 03:14 wakings are her own, from the clock and the seed); never changes her hour, cloth,
  terms, OPEN evenings or glasses (P13), except to cover her: from the third breach once she knows, she sleeps
  with her coat over the glass that sees her bed (a cover, which P13 allows; my proposal, which the lead may
  drop, since it costs the owner a view rulings item 8 did not list); a kept night pays nothing but the
  light the cells drank (no reward, no score); a breach at Dark still counts (the act is the lift), and shows the
  frosted door.
- **Milestones of the wall** are once passages: the first mark; the first week of marks; the wall filling a
  column; in season two, the keepers' own old wall found under hers with marks from before her. Between them the
  breach pages are a deck by region (the Berths' night is cold pumps; the Engine's is the warm wall breathing).

## 11. Determinism: the same history gives the same story

The engine is two pure functions: `pick(ledger, trigger) -> page` and `apply(ledger, page seen) -> ledger`.
Nothing else goes in.

- **History** means: the owner's acts with their minute (and, for knocks, the count the core has already
  decoded), the clock, and the two readings the object takes from the world at each wake: the energy tier and
  the light on the back. Tier and light change what is affordable and what the rods do, so they are part of the
  history; the simulator feeds them as numbers, and the object logs them.
- **No running random generator** for story choices. Every "random" decision is a hash of the object's seed and
  the names of what is being decided (the passage, the visit day, the wake count, the alternate group). An extra
  decision somewhere cannot shift every later one, as a running generator's next number would. The core today
  uses a running generator (`kas_rand`, [V state.h]) for the nerve rolls; I recommend keyed hashes there too.
- **Integers only.** No floating point, no division by a measured value inside a rank. Ties end on the hash and
  then on the passage id, so the order is total.
- **The library is fixed.** The image carries a build hash; the ledger stores it and refuses another. Sealed means
  it never changes (ruling 24), so the same ledger always meets the same library.
- **The proof** is a replay: a history logged by the browser build is replayed by the desktop build and by the
  processor build on a development board, and all three must give the same list of page ids, byte for byte.

The seed is set at the bench, one per object. If the five objects get five seeds, the five owners live five
slightly different books (which alternate, which tie-break, which room on spiral turn 96) with the same spine.
If the owner wants all five the same, one seed. Open question 3.

## 12. On the chip: time, energy, memory

All [C] from `ledger_and_cost.py` unless marked; the rates are guesses until the board exists.

| What | Number | Note |
| --- | --- | --- |
| Memory-chip reads per page change | about 9 pages of 2,048 B | the index list (1), candidate headers for this trigger and region (4), the body (1), fragments (3); 2,048-byte pages [V hw4_memory.md] |
| Time per page change | about 10 ms; 26 ms worst case (1,000 candidates) | 8 ms of chip reads at a cautious 20 MHz single-lane bus [G], 2 ms of processor work at 80 MHz |
| Charge per page change | about 0.08 µAh, 1.5% of the 5 µAh page change in the brief | the chip's read current 25 mA typical [V hw4_memory.md]; the processor about 8 mA at 80 MHz [G] |
| A return after any absence | at most 7 days stepped one by one, the rest counted: about 17 ms extra | so a six-month drawer costs the same as a week |
| Working memory while picking | 5.6 KB | candidates 2 KB, one chip page 2.1 KB, the page's text 1 KB, gap stack and scratch 0.5 KB |
| Ledger kept in sleep | 4.8 KB of the 8 KB that survives standby | section 3 |
| Program code | about 8 to 12 KB [G] | conditions, rank, deck rules, filler, number words, line breaking |
| The library on the memory chip | about 8.2 MB (about 16 MB with a second copy) | section 2 |

- **Time and energy hide under the panel.** A one-bit page change already takes 0.3 to 0.6 seconds on the
  panel (rulings, "Screen"); 10 ms of picking before it is not seen and costs about 1.5% of the change. The text
  work fits inside a page change, as the brief requires; it never needs a second one.
- **Memory is shared in time, not added.** The picker runs, writes the page order (plate, layers, pose, text
  boxes) into a small block, frees its 5.6 KB, and then the layered-room compositor uses its 16.6 KB to draw
  [V `/home/user/kasandra/visuals/artdir/layers_system/SYSTEM.md`]. Peak is the larger of the two, not the sum.
  SYSTEM.md times the compositor on a 160 MHz part (34 to 101 ms a frame); on the 80 MHz STM32L412 that is about
  double [C], still under the panel's own time.
- **The index.** Candidates are grouped on the chip by trigger and region, so the picker reads only the few
  hundred headers that can possibly apply (the reply pool for a knock in the Intake; the routine pool for the
  Cold Works in the afternoon), never all 20,000. Each header is 24 bytes (id, band, rule, pool, gap, two tags,
  lean, nudge, cost, where its conditions, body and art request start); each condition is 4.
- **Robustness for ten years.** The memory chip (a NAND flash) corrects its own bit errors [V hw4_memory.md:
  4- or 8-bit error correction on the Winbond and GigaDevice parts]; every 2 KB page of the library also carries a checksum, and the library is
  written twice (16 MB of a 128 MB chip). A page that fails its checksum is read from the twin. That is the
  simplest guard against the one fault a sealed object cannot recover from.
- **The clock lost.** If the clock is lost (rulings, "the record"), dated passages are not eligible, the
  Witching Hour and her hour's clock pages are suspended, and the picker uses visit order alone until the owner
  sets the clock at the Programme clock.

## 13. Testing: the checker on the desk

Nothing can be fixed after sealing (rulings 7, 9 and 24), so the whole story is proved on a desk first. Three
layers, cheapest first.

**1. The compiler** (reads the writers' source, packs the image) refuses to build on:

- a syntax error, an unknown variable, room, item, tag or fragment pool;
- text that does not fit its box in its longest expansion (section 8);
- a word from the Zero Tech Jargon list; a voice lint (P16, limit 5); a line spoken to the living owner that
  can be eligible before she knows (section 7);
- an effect on the watch machine's fields (her hour, cloth, terms, OPEN days, glasses), a request for private
  art, or an effect that would run outside a held session (P2);
- art tags that put a hurt, frightened, ill or tearful pose in the same passage as an exposure tag (limit 4;
  there should be none, since the picker cannot ask for private art at all);
- a passage whose words claim a first ("first time", "never before") without a once rule or a zero count;
- a context she can be in (region, day part, activity) with no plain fallback.

**2. Static reachability.** For every passage the compiler asks: is there any state in which all its conditions
hold? Every fact a condition needs must be set by some passage or core event; every count range must be
reachable; two facts from one exclusive group (the Cap's CONFESSED, LIED, SILENT) can never both be required.
A passage that fails is dead text and stops the build.

**3. The simulator.** The same C picker and core, built for the desktop, run thousands of imaginary owners at
a fast clock. Each is a script of habits with a seed:

- play.md P13's eight (helper, watcher, reader, absentee, liar, wrong-answerer, router, hammerer);
- and for this engine: the Witching Hour keeper (always face-down), the breaker (up at 02:00 to 04:00 most
  nights), the night owl, the two-minute checker, the weekend player, the studier, absences of a week, a month
  and six months, a dim room (Lean and Dim for weeks), a drawer (dark for months), and random mixtures;
- each over two years of real time, under each of the five seeds.

At about 60 picks a visit day, 10,000 owners over 730 days is about 440 million picks; at about 5 µs a pick that
is about 9 minutes on 4 cores, about 18 with the P13 twin runs [C, `sim_cost.py`]. It fails the build on:

| Check | Fails when |
| --- | --- |
| Coverage | Any passage, document or fragment never shown across all owners. Passages rare by design (a six-month absence after a betrayal) must name a scripted owner that reaches them |
| The spine finishes | Any owner who keeps visiting does not reach the last milestone and the spiral (bound: 900 visit days for the slowest, starting number) |
| No dead state | Any day with no eligible page above the fallback for more than 14 visit days before the spiral |
| P13 | The full validator of play.md: each owner against a twin with one input removed; her hour, cloth, terms, OPEN evenings, glasses and private firsts must be identical, except the ruled staging |
| Canon and limits on every page | A dated line with no clock; "you" to the living owner before she knows; an item named she does not hold; a callback to a memory that does not exist; S0 with a sky; a breach page in her hour; a Witching Hour page that wakes her |
| Repetition | Any passage shown twice inside its gap; less than 80% first-time words in any 30-day window of the spine, or 60% in the spiral (starting numbers) |
| Determinism | Two runs of the same owner differ; desktop and processor builds differ on the golden histories |

The checker also writes every simulated owner's evenings out as pages, so a writer can read a month of a liar's
or an absentee's story as it would be lived, in the browser build. Lints find slips; only reading finds a dull
or wrong book.

**Golden histories.** The six worked examples below, and the first evening of
`play_first_evening_pages.md`, become fixed tests: given this history, these page ids, these words.

## 14. Six worked examples

Each was run through a small model of the picker (`picker_demo.py`, [C]); the passages in it are samples I wrote
to show the engine, not the book. "Spec" is specificity plus nudge; "second" is freshness plus world bias; ties
after both go to the seeded hash. The rank tables list every candidate the model was given, eligible or not.

### Example 1. An ordinary afternoon

**The moment.** Visit day 31, a Tuesday in February, 15:10. She is in the Cold Works at the condenser gallery
(B3-07), Thaw day 4 of 6. Awareness: haunted. Warmth need 5 of 7. Tier: Lean. This morning the owner paged the
plates of puzzle CW-05 (a studied day, P4). The owner last saw her at 13:05.

1. **The core first.** Not her hour (21:00), not the Witching Hour. Today's plan (picked at 04:00) has her at
   B3-07, working, from 13:20 to 16:40.
2. **The lift.** Away 2 hours 5 minutes: under the 3 hours a catch-up card needs. The owner missed one segment,
   her walk from camp (13:05 to 13:20); 9 of today's 12 Lean reel screens are left, so the lift opens on one walk
   screen, picked as if the clock read 13:15 (the Round, coat on, lamp at her belt). Held 40 seconds (Lean), the
   reel reaches now.
3. **Bands.** Reply: nothing (no act to answer). Clock: nothing (afternoon). Beat: nothing (today is a studied
   day, so CW-05's ladder holds, P4). Thread: none open at B3-07. **Routine**: the pool "Cold Works, afternoon,
   at work".

| Passage | Conditions beyond the pool's three | Result |
| --- | --- | --- |
| cw.work.grease.plain | none | out: dealt earlier in this cycle |
| cw.work.grease.cold | warmth at least 5 | spec 4, second 0 |
| cw.work.thaw.frostline | Thaw day 3 to 5 (weight 2), warmth at least 5 | out: tag THAW cooling (a Thaw passage showed yesterday; the tag waits 2 days) |
| **cw.work.gauge.count** | holds her notebook; the owner studied CW-05 today (weight 2) | **spec 6, second 2: wins** |
| cw.work.lean.breath | tier Lean; leans to witnessing | spec 4, second 4 (fresh 2, the owner's patience 2) |

4. **Fill.** The pool is in its second cycle, so the alternate `[Still|Back to]` turns to "Back to"; the gap
   `{here}` comes from her pose, "from the ladder".
5. **The page.** Plate B3-07; the frost line drawn at Thaw day 4 (a state layer); her kneeling at the gauge
   bank. Her line, which belongs to the passage, so the line pool is not run and this visit's one unprompted
   line is used: **"Back to the fourth gauge. Reads like a nine from the ladder."** (12 words)
6. **Effects.** Dealt bit; tag GAUGES stamped day 31; the recent ring. Nothing is solved (P2). The owner, who
   studied that gauge this morning, has just heard her misread it: the mistake is visible, as P3 asks.

The fresh page that leans the owner's way ranks second. Summed into one score it would have tied the gauge page
and could have won on the hash; that is why the rank is read in order (section 5).

### Example 2. A knock while she is at work

**The moment.** Visit day 52, a Saturday, 11:20. The Intake, at the Programme door's drum (B1-04), puzzle IN-03
open at rung 0. Awareness: testing. Tier: Full. Four days ago the owner's answer at the Cold Works bleed was
wrong (four; it was three): it sits in the said-and-done memory, not yet called back.

1. **The lift** shows her now, at the drum (seen at 08:00, nothing missed). Held, the owner knocks once on the
   back: ATTEND, "call her" (play.md section 6). Knocks are heard while held and 30 seconds after (P9).
2. **Bands.** The knock wants an answer in this page change: **Reply**. The body stays (the same plate; one
   partial window turns her head up), and the reply is the line.

| Passage | Conditions | Result |
| --- | --- | --- |
| call.generic.work | one knock; at work | spec 2, second 2 |
| call.rung1.in03 | one knock; IN-03 at rung 0 (weight 2); the Intake; at work | spec 5 |
| **call.rung1.in03.doubt** | one knock; IN-03 at rung 0 (2); the Intake; a wrong answer of the owner's under 7 days old, not yet called back (3); awareness haunted or testing | **spec 8: wins** |

3. **The line.** **"Six, then nine. Shut. Last time, watcher, you said four."** (10 words) It is rung 1 of the
   ladder ("says what she tried") and a callback in one. It speaks to the light, which she still calls the dead
   watcher (P16); it is marked as spoken to the light, so it passes the rule that nothing is said to the living
   owner before she knows. It states facts: a number and a time, never a guess at why (F4).
4. **Effects.** Rung 1 done; the memory's call-back count goes to 1, so the wrong answer is not thrown at the
   owner again for weeks; knocks +1. If the owner now answers IN-03, she says it back and checks it first: one
   wrong answer makes her check the next (play.md section 4).

She remembered what the owner did, and the engine chose to say it because that passage knew more about this
moment than the plain one, not because any rule said "be reproachful".

### Example 3. A long absence

**The moment.** Last lift 3 March, 21:40, after a completed look at 21:10. Next lift 17 April, 18:05: 45 days
[C]. The slab stood on its stand in a dim room, so the back saw light most days (no dark days), and the store has
fallen to Dim. She is at the Intake camp, testing; IN-03 waits at rung 1, because the ladder counts visit days
and there were none (P2, P4).

1. **The core advances her life**: 7 days stepped one by one (needs, healing, her timetable), 38 counted (about
   17 ms, section 12). Her tally by the Trunk Door gets 45 marks; the grease-pencil tallies on her left forearm
   show the last week (the canon's "tally marks on her left forearm", in the lead's reading). A scrape from the
   steam vent at B1-02 (the building's, ruling 15) has healed on the clock. 45 Witching Hour nights were open:
   nothing counted. Her hour ran 45 times with no look and no record entry. What she knows did not move (F7).
   The night history shifts 45 nights.
2. **Trigger RETURN** (45 days). Dim: no reel; pages by the dial only. **Reply** band, the pool for absences of
   a month or more:

| Passage | Conditions | Result |
| --- | --- | --- |
| return.1m.generic | away 28 days or more | spec 2 |
| return.1m.testing | and testing | spec 3 |
| return.1m.testing.tally | and up to 90 days; her tally started (weight 2) | spec 6 |
| return.1m.dark | and 28 or more dark days (weight 2) | out: the back saw light. In a drawer this one would have spoken, with the rulings' own line: "Forty-five dark. I washed when I liked." |
| **return.1m.after_look** | away 28 to 90 days; testing; tally; the last thing before the silence was a look (weight 3) | **spec 8: wins** |

3. **The page.** Her bench at camp; the lamp turned low and LAMP LOW chalked (energy as fiction at Dim); the
   tally wall at 45; the tallies on her forearm. **"Forty-five days. Last tick was the third of March."** (9
   words). Counts and a date (F4). The canon's "deepen her suspicion" is carried in what she says, not in her
   state; and the line names the owner's last act, not the absence, which carries no guilt (rulings item 12).
4. **Next turn: the catch-up card.** Up to three facts from the while-away list, ranked by how much each matters,
   in her hand: "Stores twice. Tins: fourteen. Arm's healed." Then the clock's page: 18:05, camp, evening.
5. **Effects.** Longest absence 45; a memory "away 45 days from 3 March" (memorable 5), for a later callback;
   visit day 62 begins. Three page changes at Dim.

### Example 4. A puzzle she gets wrong

**The moment.** Visit day 33, 07:52, two days after example 1. CW-05 is one of the mistake puzzles (P3): gauge
four reads 6, but from the ladder she reads 9, and her plan (rung 0, said on day 31) bleeds the wrong line first.
On day 32 the owner leaned in on the gauge (the close view shows the needle's tail) but sent no answer. play.md:
"A mistaken plan is acted on at the next visit day unless answered, at the first lift of that day."

1. **The first lift of the day**: the Clock band's wake page (up, broth, coat on). The owner turns the dial:
   trigger TURN.
2. **Beat** band: the mistaken plan is pending.

| Passage | Conditions | Result |
| --- | --- | --- |
| cw05.wrong.acted | CW-05 planned (weight 3); plan "nine first" (2); unanswered | spec 6 |
| **cw05.wrong.acted.cold** | the same, and warmth at least 5 | **spec 7: wins** |
| cw05.wrong.after_owner_wrong | CW-05 planned; the owner has been wrong before (2) | out |
| cw05.right.owner | the owner answered, with 6 | out |

3. **The pages** (a three-page passage). (1) Valve four's wheel turning under her hands: a live window, 2 frames
   at Lean. (2) The relief valve vents far off and the gallery fogs; she is drawn annoyed, coat on, in a plain
   frame; line **"Wrong one."** A wrong answer lands on the building (P14): never her body, never a fright.
   (3) Her notebook, in her hand: **"Gauge four is a six. Read it upside down from the ladder. Programme resets at
   03:14. Again tomorrow."**
4. **Effects.** CW-05 wrong count 1; fact CW05_MISREAD; fact THAW_DELAYED (the Thaw starts a day late: the
   spine's weather moved a day, by her mistake, not by any act of the owner's); a memory "she misread 6 as 9"
   (memorable 4). Her last rung is always right (play.md section 4): tomorrow she bleeds it in the right order, in
   view.
5. **Callbacks it makes possible.** The next night's Witching Hour pages know about the fog (example 5). On
   visit day 41, at the Intake's gauge board, a routine passage that requires CW05_MISREAD and 5 days since says:
   "Six or nine. Reading it from the top now."

Had the owner answered (one knock, 6 on the brass telltale, one knock), she would have read it back ("Six? Not
nine.") and checked from the top; the Beat band would then have held cw05.right.owner, with thanks by her
awareness (haunted: "All right, watcher. Six.").

### Example 5. A Witching Hour breach the next night

**The moment.** The night after example 4. At 23:30 the owner laid the slab face down (its camp page carried
`02-04 GLASSES TO THE WALL`). At 02:41 the owner turns it face up and holds it 3 minutes. One earlier breach
(visit day 20): the wall has one mark. Tonight is not one of her 03:14 waking nights (her own clock and the
seed decide those; a breach never wakes her).

1. **The core first.** The window is open and the clock set. Tonight was "kept"; now it is "breached, turned".
   It writes the record (02:41, TURNED), breaches 2, the night's byte, and a memory "breach at 02:41". Her hour
   (21:00) is long over; nothing about it, her cloth or what she knows changes.
2. **Trigger BREACH.** The clock owns 02:00 to 04:00: **Clock** band, the night pool.

| Passage | Conditions | Result |
| --- | --- | --- |
| night.camp.asleep | the Witching Hour | spec 1 |
| night.cw.pumps | and the Cold Works | spec 2 |
| night.cw.pumps.fog | and the Thaw delayed (weight 2) | spec 4, second 2 |
| night.cw.awake314 | and tonight is a waking night (2) | out |
| **night.wall.second_mark** (once) | the Witching Hour; a breach; exactly 2 breaches (3); turned up | **spec 6: wins** |

3. **The page.** The camp in shadow, wide; she asleep under her coat, dressed (P17); the stencil on the wall; the
   tally wall with two marks, the second fresh. No words: she is asleep, and whispers belong to stages 4 and 5.
   The fog page stays in its deck for a later breach. If the owner held a fingertip in the hollow, the watch
   machine would take over as at any private place (her sleep is one): the flash, the tick, the far glass, a line
   in the watch book. The story engine is not asked. Put down, this page stays (it is not private).
4. **The morning after.** Visit day 34, 07:40, the first lift: **Reply** band, because a breach under 8 hours
   old is in memory.

| Passage | Conditions | Result |
| --- | --- | --- |
| after.breach | a breach in the last 8 hours (weight 2) | spec 3 |
| after.breach.haunted | and haunted | spec 4 |
| **after.breach.haunted.second** | and exactly 2 breaches (2) | **spec 6: wins** |
| after.breach.thaw | and the Thaw delayed | spec 4 |

   **"Two marks now. Glass was warm before three. Not my hand."** (11 words). She noticed in the ways canon
   allows (a temperature shift; the glass glows when the object is lit, F16), and the building recorded it on the
   wall. She does not know what the owner is; her words keep to what she saw.
5. **Effects.** The memory's call-back count goes to 1. Two breaches in 28 visit days leave intrusion low. The
   face-down hours turned the cells to the room (ruling 27): little at night in a dark room, more by day.

### Example 6. Deep in the spiral

**The moment.** Visit day 702, about two years in. Season three's last scene played on visit day 606; this is
spiral turn 96. She holds the Eye (the Survey is long past); awareness stage 5. Her hour is 20:00, the hour with
the fewest lifts, which she chose. Over the last 28 visit days: long still holds and pages studied on most days
(witnessing high), few answers (signalling low), breaches on 7 nights (intrusion middle). The owner lifts at
22:15, after her hour.

1. **The day plan at 04:00 was the spiral's.** Turn 96 is not a return turn (those are every 13th: 91, 104). The
   turn is three picks, each from a deck still in its first cycle (96 is under 128 rooms and 300 whispers).
2. **The room** (spiral band; world bias allowed):

| Passage | Conditions; lean | Result |
| --- | --- | --- |
| **spiral.room.chapel_flooded** | stage 5; leans to witnessing | spec 1, second 4 (fresh 2, witnessing high 2); **wins on the hash** |
| spiral.room.mirror_condensed | stage 5; not at Dark (weight 0); leans to witnessing | spec 1, second 4; loses on the hash |
| spiral.room.grate_double | stage 5; leans to intrusion | spec 1, second 3 (intrusion middle 1) |
| spiral.room.pipes_knockback | stage 5; 50 knocks or more on record (2); leans to signalling | out: 31 knocks in two years |
| spiral.room.mirror.anniversary | stage 5; within 3 days of her waking's anniversary (3) | out |

   The patient owner meets a quiet room; between two quiet rooms the seed decides, not the owner. On an object
   with another seed it would be the mirror room.
3. **The whisper** (negative-space text, canon's stages 4 and 5): whisper.habit.three (spec 3: it knows the
   breaches; second 3) beats whisper.habit.hour (spec 1). Filled: **"SEVEN NIGHTS UP AT THREE. THE WALL COUNTS."**,
   set unboxed in the chapel's deepest shadow. Counts only (F4).
4. **The line**, the visit's one unprompted line, threshold 4: spiral.line.breach_week (spec 4: two breaches
   this week, weight 3) speaks: **"Up at three twice this week. I heard the wall."** (10 words).
   spiral.line.turns (spec 2) stays silent today; it waits for a day with less to say.
5. **The page.** The flooded chapel's slot plate (B?-??), its water lit by her lamp; she sits on the dry top
   step, dressed, writing in her notebook; the whisper in the shadow at the edge; her line in the lower third.
6. **Effects.** The room and the whisper are dealt; the line is spent; tomorrow is turn 97.

**Why the spiral does not run dry** [C, `repeat.py`]: a whisper first recurs after 300 spiral visit days and
its exact wording after 900 (about 2.5 years of daily play); the same room, doing and whisper together again only
after 9,600 visit days; and the counts it reads back change every week. The stair returns to the Berth Hall's far
glass every 13 turns, a little changed each time, so the endless part still has a landmark.

## 15. What a writer writes

Writers never touch C or bytes. They write plain text files, one per region and band, in a small format the
compiler reads. Example 1's winner, as a writer would write it:

```
@passage cw.work.gauge.count
  band routine   rule deck   pool cw.work.afternoon   gap 3
  when region = COLD_WORKS, daypart = AFTERNOON, act = WORK
  when holds NOTEBOOK, studied_today = CW05 *2
  tags GAUGES
  art  plate @here, pose kneel_gauges, layer frost_line @thaw_day
  line to:self  "[Still|Back to] the fourth gauge. Reads like a nine {here}."
```

And example 5's morning line:

```
@passage after.breach.haunted.second
  band reply   rule deck   pool after.breach   gap 5
  when trigger = LIFT, memory BREACH age 0..8h echoed 0 *2
  when aware = HAUNTED, breaches = 2 *2
  art  plate @camp_bench, pose hand_on_wall, layer tally_wall @breaches
  line to:self  "Two marks now. Glass was warm {m.time:rough}. Not my hand."
  then echo memory
```

`*2` is a weight. `to:self` marks whom the line speaks to (section 7). The compiler adds the conditions the words
imply (section 4), packs the header, conditions and text, and refuses anything section 13 lists. Writing a
sharper variant later is adding one more block with one more `when`: nothing else changes, and the engine will
prefer it whenever it fits.

**Who writes what.** Following play.md section 10: her lines, her notebook and her hour's pages are never
model-drafted; the library may have drafting help only if the owner allows it (rulings question 22). The
engine's needs add one job: a **wiring pass** per region (5 to 10 minutes a passage, play.md's figure) to set
conditions, weights and tags, and to read the simulator's month-long reels for that region.

## 16. Open questions and dissent

For the lead (and the owner where marked):

1. **The end** (owner, rulings question 10(b)). The rulings give an authored last scene after three seasons;
   canon gives an endless spiral with no credits. I read both as true: the last scene plays once, then the glass
   shows the spiral. Confirm.
2. **The Psych-Log axes against F7** ("no score, no hidden axes"). I made them tendencies computed from the
   record, visible to anyone who reads it, and allowed them only to choose among pages already eligible, in
   Routine, Texture and the spiral, as a second key after specificity. If the lead holds F7 strictly, set the
   bias to zero; nothing else changes.
3. **Five seeds or one** (owner). Five objects could carry five slightly different books with the same spine.
4. **The Witching Hour's private frame.** I allow exactly one: her sleep, through the watch machine's ordinary
   look, as at any camp (dressed, in shadow, P17). The art-engine brief speaks of "the Witching Hour's private
   frames"; if more is meant, the lead must rule it, and P13's validator must cover it.
5. **Breaches counted as intrusion.** My choice, for world bias only. They could be a fourth tendency ("night")
   or nothing.
6. **Her hour held to 18:00 to 00:59** whatever the drift or her choice, so it never meets the Witching Hour or
   her sleep. If the owner names 23:00, the drift range shrinks on the late side. Confirm.
7. **The million.** The engine is the same at 500,000 words (P8's first draft) and at a million; the extra
   half goes to her day, her lines and replies (where repetition shows first), the lore logs and the spiral.
8. **The processor.** I sized everything for the STM32L412 of the brief (8 KB kept in standby, 80 MHz). The
   rulings' F22 names the STM32U535; the ledger and the picker fit both.
9. **The "seen" rule.** A page is spent after 3 seconds held (play_book). A shorter time burns beats on glances;
   a longer one lets a fast flicker see a beat without spending it. Tune in the browser build.
10. **The canon's "wound care" window** (18:00 to 23:59) becomes "mending and drying": wound care as the closest
    view was cut by the lead's limits. Her healing is a clock fact and a line, never a view.

Dissent I record against my own design:

- **A plain branching script would be easier to read.** A hand-made tree (as in ink-style interactive fiction)
  can be read top to bottom; a pool of storylets can only be read through the simulator's reels. I keep the
  storylets because a tree cannot cover two years of real-clock days without repeating, and because the spine's
  beats are still written as ordered multi-page passages, readable as scenes.
- **Ranking in order makes the world bias quiet.** It only decides between pages equal in specificity. That is
  what "never as a score, always as world bias" asks, but an owner who wants the Psych-Log to be felt more will
  feel it mostly in the spiral, where most pages are equal in specificity.
- **The ledger is tight for the future.** 4.8 KB of 8 KB leaves about 3 KB; doubling the passages would fill it.
  If the book grows past about 40,000 units, the dealt bits move to the memory chip with a small cache.

