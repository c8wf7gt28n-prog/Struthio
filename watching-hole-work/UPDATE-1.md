# Update 1: The Watching Hole, 18 December, 09:20 UTC

## Where things stand

The work is now one release, 0.22.0 "Living Engravings". It combines the save-safe fixes I first planned as 0.21.1 with the first-hour work. Everything is in the working tree and goes to the Struthio branch about every 60 seconds. Nothing has been released yet; I'm building the release now. The six screenshots come from today's build.

## The most serious problem: two tabs could silently lose a turn

Adversarial review found this. With the game open in two tabs of one browser, both tabs share one local save. When both saved within a few milliseconds, each before it heard of the other's write, the tab with the newer turn could adopt the other's older copy. The turn vanished from storage and from both tabs, with no warning. In a real two-process sweep it happened in 24 of 51 attempts. My own first fix made this crossing worse, so the review earned its keep.

The fix gives every save record a random id and a trail of the 15 records it grew from. Each trail entry carries a hash of its story: the tape, your margin notes, the clock setting and the deep post. When storage changes, a tab finds the newest record both stories share and decides:

- If its story hasn't moved since then, it follows.
- If only its story moved, it writes its story back.
- If both moved, the tab that was written over asks you (screenshot 6).

Identical stories never ask.

A new test, `tests/tabs.js`, holds a tab's view of storage so that every crossing plays out the same way, in both orders. It also covers:
- new playthroughs;
- the same turn taken twice;
- 20 missed turns;
- an old 0.21.0 save;
- 26 real races at -6 to +6 ms.

It fails on 0.21.0, fails on my first fix, and passes now.

## Smaller fixes, each with a test

- A held Enter key no longer repeats turns.
- "Stop watching" no longer restarts a shift.
- The plan list no longer overshoots its ends, and it commits when you click elsewhere.
- Time away is kept correctly when tabs hand a story back and forth, even with a book open or a tab hidden.
- Walks are blocked while two tabs disagree.
- "Open the saved story" really reloads now.
- A knock made in the Room no longer replaces the Bell page's own note.
- Dialogs keep focus. Space scrolls a long dialog instead of closing it, and focus returns where you were.

The engine now reports how full the journal is. Near its limit the player sees "The journal has room for 600 more turns. Export it to keep this playthrough." That used to fail silently.

## The first hour (screenshots 2–5)

The Guide now opens with what a new player needs: who Kasandra is, then "Start here" (your first move, Kasandra, wayfinding, away time, evidence, controls). The Kasandra entry now says what the game already does: knocks build a ritual and earn trust, and she notices when you look at the glass itself. Chapters follow, folded, in the order Kas meets them. No earlier text was cut.

Saves now shows this playthrough first, then 32 chapter starts in 14 groups in story order. Each has a one-line description, such as "31 days, 744 decisions and 110 rooms where she stopped". Every button label is unchanged, so existing tests and your habits still work.

## Checks that matter for the release

- **Verification run 3.** The native, HTML and parity builds passed, and 57 of 58 browser tests passed. The one failure was a backup test comparing a restored save byte for byte. The new id field changes those bytes on purpose, so the test now compares the story itself, and it passes.
- **Panel banks.** I rebuilt both banks (512 MB and 256 MB) this morning. Both indexes and all 15 bank tapes are byte-identical to 0.21.0, so nothing so far changes a single frame or recorded story.
- **PNGs.** Four-Years.png regenerates byte-identical. The reel tool for The-Other-Chair.png and The-Last-Door.png failed in this container. Since the frames are identical, I'll ship the 0.21.0 originals unless I can rebuild them identically.
- **Size.** 03-Source had only 21,836 bytes to spare under 14 MB. Recompressing the word book's pictures at the highest zlib level gives back about 18 KB, with identical pixels.

## In progress: the narrative pass

**Notes on the glass.** Two independent agents are drafting it: short lines that say what the engine already tracks but never tells you. A judge will merge the better draft with the best lines of the other.

**Engine text fixes.** A third agent drafted two, and the full test suite passes with them:
- **The bell during her own time.** If the bell reaches a new stage while she lives her own hours, that is the news when you return. It stays unsaid behind her slats or the shutter.
- **The 02:14 question can lapse.** If the hour runs past four unanswered, she says: "At four she draws the corner of the cloth back onto the bench. 'Not tonight, then.' She turns to face the glass again."

I'm adding one correction before the lapse line goes in. Older tapes never close that question, so they must not show the line. Both fixes are text only: saves, digests and frames stay the same, and I'll prove that by rebuilding the banks again.

**Docs.** A docs agent is writing the README's "Start here" and chapter map, plus the missing table of what opens each chapter.

## Your decision: step 4

`watching-hole-work/PROPOSAL-v18.md` designs the next step I think goes deepest. The engine defines a "returned" signal but never sends it, so Kasandra never learns whether you come back. The proposal:
- scales the signal by how long you were gone;
- puts it behind a new save version (v18), so every older tape replays exactly;
- includes tests.

It ends with four questions for you, and nothing in it is built until you answer them.

## Next

1. Integrate the narrative patches after their adversarial checks.
2. Rebuild and rerun everything.
3. Bump the version to 0.22.0 and add a 0.22.0 section to the build report.
4. Produce the three ZIPs, each under 14 MB, and send them to you.

I'll send screenshots as each piece lands, starting with Notes on the glass.
