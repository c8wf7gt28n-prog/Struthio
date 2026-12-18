# Proposal: v18, "She counts your returns" and "Her own dark"

This is a proposal. Nothing in this file has been built. Both parts change the story rules, so they need a new save header (v18), and every 0.21.x save must replay exactly as it does today. Read part A first. It is small and makes part B possible.

## What the engine has today

- **Kas keeps a record of you, but half of it never moves.** `wh_observer` (world/include/wh_world.h:133) has seven fields: patience, reliability (starts at 128), protective, intrusion, ritual, absence and last_signal. Five signals change them (world.c:342-383):
  - TAP raises ritual and her trust.
  - LOOK raises intrusion and her fear.
  - RESPECT_PRIVACY raises patience, protective, her trust and her privacy.
  - BREACH_PRIVACY raises intrusion and fear and lowers her trust.
  - RETURNED raises reliability and lowers absence.

  Nothing sends RETURNED (grep game/ and world/), so reliability and absence never change. No story code reads reliability, absence or patience. Only the demo prints patience.
- **Coming back is one command.** Time away is replayed as AWAY_BASE+minutes (1025-45664), one command per return. absence() (game.c:436) picks the line she says and lets the clock run. The browser counts real time away. The Bell's "Leave for 8 hours" and "Let an hour pass" are separate commands, not returns.
- **Rule changes already have a pattern.** A tape records how many of its commands follow the older rules (`old_prefix`, high half of bytes 4-7 since v15; game.c:830-836). Those commands replay with `prior_rules` set. pack() picks the header from what the run contains (game.c:822), and decode() accepts v2-v17 (game.c:859). The Long Years accepts YEARS commands only under exactly v17 (game.c:834, `!=0x11394857`).
- **Her darkness is the prologue's, and it costs one click.** "Will you let me close it from in here?" (game.c:256). Give and Watch both close the glass (game.c:529-533). latch_hour (game.c:329-337) reopens it after 60 minutes, or 120 after an intrusion. Plate 012 then reads CLAIMED. Every later private interval is minutes long. It pauses her life instead of hiding a life that goes on (rounds.inc:383, years.inc:211, autonomy.inc:494). The Second Cup shows its exact countdown and lets you skip it (visits.js:41).
- **Free command numbers:** 912-1023 (between YEARS_LIMIT and AWAY_BASE), 818-839, 872-879 and 885-889.

## Part A: she counts your returns (small)

**Rule.** Under v18, every accepted absence command also sends RETURNED. The strength depends on how long you were gone:

| Away | Strength | Reliability | Absence |
|---|---|---|---|
| up to 1 day | 2 | +2 | -2 |
| up to 1 week | 1 | +1 | -1 |
| longer | 0 | none | first rises by the whole days away (at most 12), then falls by 1 |

The last row needs one direct adjust() call beside the signal. Fields stay within 0-255, as adjust() already clamps.

**Why.** Coming back is the game's central gesture, and today her model of you never sees it. With this rule the two fields mean something: reliability is how dependably you return, and absence is how much of you is missing. Both are integers derived from the tape, so replay stays deterministic.

**What the player sees.** Three things, all text:
1. A returning line, after absence() has chosen its own. If reliability crossed 160 since the last return, she says "You came back again." If absence is above 8, she says "I stopped setting two cups."
2. Two readouts, reliability and absence (numbers 20 and 21 are free), so the browser can show them.
3. Lines for "Notes on the glass" (being drafted in 0.22.0), once she has counted at least three returns. For example: "You come back. I've stopped wondering if."

**Compatibility.**
- Header 0x12394857.
- When an older tape loads and play continues, `old_prefix` covers all of its commands. They replay with no signal, so every v2-v17 digest stays the same.
- The first v18 return sets the observer's `reserved` byte to 1. pack() then knows to write the v18 header, as `upgraded` does for v15. Older tapes never set it, and they never send RETURNED, so their observer bytes and digests stay the same. No new hash lane is needed: the hash already reads the observer whole (world.c:480-505).
- Relax game.c:834 from `!=0x11394857` to `<0x11394857`, so a v18 tape can still hold Long Years commands.
- Add 0x12394857 to decode()'s whitelist. Bump the browser key to `wh.tape.v18.0`, with v17.0 first in the list of old keys.

**Tests.**
- All 29 supplied saves, the sample tapes and the panel banks reproduce byte for byte.
- A v17 tape extended under v18 writes old_prefix = its length, and native and WASM replay match.
- One return of 6 hours versus two of 3 hours: the rounds and years tracks stay equal (split-time equivalence holds for the simulations), and reliability differs by design.
- Fuzz: 10,000 random absence sequences keep both fields within 0-255, and replay gives the same digest.

**Cost.** About 60 lines of C and 30 of JavaScript, one new native test and an extension of tests/parity.js. Low risk.

## Part B: her own dark (large)

This is the design's climax, staged late instead of in the prologue. The prologue stays as it is.

**When.** In The Long Years, at the first season boundary after the Inner Life verdict (IL_END), or after a full Night Rounds book, her season card becomes a request that echoes plate 011. "I want the glass for a while. Not an hour."

**Your answers (new commands).**
- 912, "Let the glass be hers": the dark begins.
- 913, "Ask her to keep it open": she waits a season and counts the refusal. The third time, she closes it without asking, as 533 does in the prologue.
- 914, a knock on the closed glass: recorded and counted, never answered, like the Second Cup's 745.

**How long.** The span is fixed when the dark begins, from integer state, and is never shown:
`1440 + 720·max(0, intrusions − kept) + 1440·SAW + 1440·(IL_END = 2) − 360·min(4, streak) − 60·(reliability − 128)/8 + 1440·refusals`, clamped to 12 hours to 7 days. Part A is what lets a dependable observer earn a shorter dark.

**While it is dark.**
- Her life goes on. Rounds, years and her own decisions all keep running, but every watch inside the span is sealed.
- frame() is all ink in every mode except one map page, which gains a chalk tick for each finished day.
- allowed() rejects every story and time command, including 534, 713-716, 814-817 and 892-895. It accepts only real time away, 914, Export and Back up.
- The Bell and Workroom time buttons are hidden, so only real time can end the dark.
- Every reader must treat the sealed range as private, at any History cursor: years.js, watch_notes.js, year_cards.js, layers.js (Loupe), fork.js, album.js, the restore preview, tools/bank.js and press.js. Fork refuses sealed hours, as it already refuses shut ones.

**After.** She opens the glass on her own. The new Warm Wall rendering shows what she did with the time, and one or two rooms stay withheld: drawn on her map, never on yours. The span itself never appears, but History shows the sealed watches as a black band you cannot step into.

**Storage.** Ask season, start watch and minute, span, end watch, refusals, knocks and variant: about nine integers. Candidates are the annual-lane slots 16-31 and life slots 1708-1719. Both need an exhaustive check that nothing else uses them.

**Tests.**
- Every reader above, at every cursor inside the span, shows nothing new (extend tests/gallery.js and tests/inner.c private_visit).
- Fork, Loupe and the banks refuse sealed hours.
- A dark split into many returns ends at the same watch as one long return.
- All existing prologue figures stay fixed: 60 and 120 minutes, 5,156 states, 37 least actions.
- A sample save that starts just after she reopens, so testers needn't wait days.

**Cost and risk.** Large: about 400-600 lines across C and the browser, plus new art for the Warm Wall variant. The main risk is a reader that misses the sealed check and leaks her private life; the test list above exists for that reason. A dark that only real days can end is also a risk for players, so the sample save matters.

## Decisions I need from you

1. **Part A first, on its own?** I recommend it. It is small, keeps every save working and gives later chapters something true to say about how you come back.
2. **Can the player refuse her the dark?** As proposed, refusing defers it twice and the third time she takes it anyway: a claimant, not a supplicant. The design document leans that way, but it is your call.
3. **Real days?** A dark of up to 7 real days is the point of the design, but some players will stop there. The sample save covers testers. Should players get a way through (for example, an exported tape opened elsewhere), or none?
4. **Should Panel Press and the art banks ever show sealed hours to you, the author?** As proposed, no.
