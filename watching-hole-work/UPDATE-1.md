# Update 1: The Watching Hole, 18 December, 09:20 UTC

## Where things stand

The work is now one release, 0.22.0 "Living Engravings". It combines the save-safe fixes I first planned as 0.21.1 with the first-hour work. Everything is in the working tree and goes to the Struthio branch about every 60 seconds; the latest saves pushed cleanly. Nothing has been released yet. I'm building the release now. The six screenshots come from today's build.

## The most serious problem: two tabs could silently lose a turn

Adversarial review found this, and it matters most. Open the game in two tabs of one browser and both share one local save. When both tabs saved within a few milliseconds, each before it heard of the other's write, the tab holding the newer turn could adopt the other tab's older copy. The turn vanished from storage and from both tabs, with no warning. In a real two-process sweep it happened in 24 of 51 attempts. My own first fix ("a clean tab follows") made this crossing worse, so the review earned its keep.

The fix gives every save record a random id and a short trail of the 15 records it grew from. Each trail entry carries a hash of its story: the tape, your margin notes, the clock setting and the deep post. When storage changes, a tab finds the newest record both stories share and decides:

- If its story hasn't moved since then, it follows.
- If only its story moved while the other tab just kept time, it writes its own story back.
- If both moved, the tab that was written over asks you (screenshot 6): "Open the saved story", "Keep this tab's story" or "Export this run".

Identical stories never ask. A tab that shares no recent record follows only a story that carries on every turn and note it holds.

A new test, `tests/tabs.js`, makes this repeatable. It lets a tab hold its view of storage, so every crossing plays out the same way in both orders. It also covers new playthroughs, the same turn taken twice, 20 missed turns, a 0.21.0 record without the new fields, and 26 real races at -6 to +6 ms. It fails on 0.21.0, fails on my first fix, and passes now. "Open the saved story" also really reloads now. Before, it compared the save with the last record instead of with memory, so an unsaved turn survived.

## Smaller fixes, each with a test

- A held Enter key no longer repeats turns on a button the game had just refocused.
- "Stop watching" no longer restarts a shift.
- The plan list no longer overshoots its ends. It commits when you click elsewhere, even mid-redraw.
- Time away is kept correctly when two tabs hand a story back and forth, even with a book open or a tab hidden.
- Walks and House Key visits are blocked while two tabs disagree, so nothing slips past the question.
- The Bell page shows a knock's answer only for knocks made on the Bell page. Before, a knock in the Room replaced the Bell's own note.
- Dialogs open on themselves. Space scrolls a long one instead of closing it, and focus returns where you were.
- Plurals, labels and accessibility names are fixed throughout.

The engine now reports how full the journal is. Near its limit the player sees, for example, "The journal has room for 600 more turns. Export it to keep this playthrough." That used to fail silently. There are new asserts on the save layout and a test that rolls back an absence cut off at the cap.

## The first hour (screenshots 2–5)

The Guide now opens with what a new player needs: a sentence about Kasandra, then "Start here" (your first move, Kasandra, wayfinding, away time, evidence, controls). The Kasandra entry finally says what the game does: knocks build a ritual and earn trust, and she notices when you turn to look at the glass itself. After that come the chapters, folded, in the order Kas meets them, then the reading tools and backups. No earlier text was cut.

Saves now shows this playthrough first, then 32 chapter starts in 14 groups in story order. Each has a one-line description, such as "31 days, 744 decisions and 110 rooms where she stopped". Every button label is unchanged, so existing tests and your habits still work.

## Checks that matter for the release

- Verification run 3: native, HTML and parity builds passed, and 57 of 58 browser tests passed. The one failure was a test comparing a restored save byte for byte, which the new id and trail change on purpose. It now compares the story itself and passes.
- I rebuilt both panel banks (512 MB and 256 MB) this morning. Both indexes and all 15 bank tapes are byte-identical to 0.21.0, so nothing so far changes a single frame or recorded story.
- Four-Years.png also regenerates byte-identical.
- The reel tool for The-Other-Chair.png and The-Last-Door.png failed in this container. Since the frames are identical, I'll ship the 0.21.0 originals unless I can rebuild them identically.
- Space: 03-Source had only 21,836 bytes to spare under 14 MB. Recompressing the word book's pictures at the highest zlib level gives back about 18 KB, with identical pixels.

## In progress: the narrative pass

Two independent agents are drafting "Notes on the glass": short lines that tell the truth about what the engine already tracks but never says. A judge will merge the better draft with the best of the other. A third agent drafted two engine text fixes, and the full `make test` suite passes with them:

- **The bell during her own time.** If the bell reaches a new stage while she lives her own hours, that is now the news when you return. A finished lamp job waits behind it. It stays unsaid behind her slats or the shutter.
- **The 02:14 question can lapse.** If the hour runs past four with no answer, she says so: "At four she draws the corner of the cloth back onto the bench. 'Not tonight, then.' She turns to face the glass again."

I'm adding one correction before it goes in. Tapes recorded under older rules never close that question, so they must not show the line. Both changes are text only: saves, digests and frames stay the same, and I'll prove that by rebuilding the banks again.

A docs agent is writing the README's "Start here" and chapter map, plus the missing gating table in MASTER-ARCHITECTURE: what opens each chapter, which save version it writes, and its limits.

## Your decision: step 4

`watching-hole-work/PROPOSAL-v18.md` designs what I think is the deepest next step. The engine defines a "returned" signal but never sends it, so Kasandra's model of you never learns whether you come back. The proposal scales it by how long you were gone, gates it behind a new save version (v18) so every older tape replays exactly, and includes tests. It also sketches "her own dark", hours she keeps for herself. Nothing in it is built. It ends with four questions for you, and I won't build it until you've answered them.

## Next

1. Integrate the narrative patches after their adversarial checks.
2. Rebuild and rerun everything: native tests, all browser tests, parity, banks.
3. Bump to 0.22.0 and write the build report section.
4. Rebuild Panel Press and produce the three ZIPs, each under 14 MB.
5. Send them to you.

I'll send screenshots as each piece lands, starting with Notes on the glass.
