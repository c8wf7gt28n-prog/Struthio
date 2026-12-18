# The Watching Hole: what it is, and where I plan to take it

## What it is

The Watching Hole is a one-bit narrative game about watching someone who knows she is watched. Kasandra lives in Aethelgard, a flooded underground city of 2,048 rooms. You see her through a hidden glass, 800 × 480 pixels of engraved black and white, sized for an e-paper handheld. You can knock: once, twice, three times. What the knocks mean is something the two of you work out together, and never quite settle. Time keeps running while you are gone. When you come back, the game replays every whole minute you missed, up to 31 days, and shows you what she did with them.

Underneath is an unusually rigorous machine. A C engine holds the whole world as state that can only change through journaled setters. A playthrough is a tape of accepted commands, at most 20,000 of them, and replaying a tape rebuilds the world exactly, so History can show any earlier turn without touching the present. The same C compiles natively and to WebAssembly. The tests compare 528 states and 6,864 picture hashes between the two. Everything ships as one offline 30 MB HTML file, with the word book, sample saves, 345 hand-finished plates and the renderer inside it. I rebuilt it here with Zig 0.13.0 and got your shipped file back byte for byte. All 24 native programs, parity and all 53 browser checks pass. Few projects of any size can say that.

The heart is in THE-WORLD-THAT-REMEMBERS-HER.md: the world as an append-only history, and Kas moving from escapee to claimant. Much of it is really built. She always gets the shutter. Private intervals hide from History. Absence counts as respect. Her model of you (trust, intrusion, ritual) carries forward into later chapters. The Inner Life ends with her deciding whether to keep a hinge or screw the exit shut. The ethics are part of the mechanics.

## What 21 editions have done to it

The project has grown by accretion. Each edition added a chapter and put its door at the front: at the top of the README, of the in-game Guide and of the Saves dialog. A first-time player opens the Guide ("At the glass") and reads about the Loupe, the Tin Mouse and A Life of Her Own before reaching "Your first move", which is section nine of 31. Saves is one flat list of 37 buttons, newest chapter first, about 2,200 pixels tall, with no descriptions. The Controls section leaves out B, P, W and L. On day one, P offers a chapter-two start. The game's depth turns into a wall at the door.

The parallel review, nine agents reading the engine, chapters, renderer, browser, word system, tooling and design and playing the game in Chromium, also found real defects. Each was confirmed by running it:

- **Wrong text at an emotional peak.** The Warm Wall window captions are indexed off by four plates. A dry evening shows the flood lines. After supper the code reads past the end of a 20-entry array, which is undefined behaviour in C. In the shipped WebAssembly the four supper views show unrelated sentences, so "We saved the chipped cup for you" never appears.
- **Lost writing.** Lines you are drafting in the word book disappear if the tab stays hidden for a minute (the away-time catch-up closes the dialog), or if you press Escape inside the draft box.
- **Turns recorded by accident.** In Night Rounds, the arrow keys on a focused select commit a game turn. In History, the Seventeenth Light controls stay live at the latest turn, so a click records a turn and throws you out of History.
- **Accessibility.** Long dialogs open with focus on Close, so pressing Space to scroll closes them. Most actions drop keyboard focus to the page body. Several canvases lack an image role.
- **Smaller seams.** Life-of-Her-Own absences complete the Night Bell silently. The 02:14 question can be waited out with no closing line. A plural reads "1 letters".

There is also a structural constraint. `tools/release.py` caps each ZIP at 14,000,000 bytes, and 03-Source sits only 21,836 bytes under it, so any growth needs room made somewhere. I found about 39 KB by recompressing the word book's one-bit PNGs at zlib level 9. That is lossless and deterministic.

## How I plan to advance it

The order matters. The rule that governs everything is: never change what an existing tape means. No command is renumbered. Any change to rules goes behind a new save version. Parity, the panel banks and every sample hash stay as they are.

**1. Correctness first (0.21.1).** Fix the caption indexing and add a native test that pins every window caption to its plate, which the parity tour runs past today without checking. Make the away-time catch-up and Escape leave your drafts alone. Make history-sensitive controls respect History. Stop selects from committing turns on arrow keys. Keep focus where the player was, and let Space scroll a dialog. Captions aren't hashed, so all of this is save-safe, and I'll prove it by rerunning the full suite, comparing state digests and checking that the sample tapes still decode to their recorded hashes.

**2. The first hour (0.22.0).** Reorganize the Guide around the player: a short "Start here" (the glass, knocking, passages, time away, History, controls), then the chapters in story order, each shown only once your story has reached it. Group Saves into chapters with one-line descriptions taken from the README's table. Keep every button label exactly as it is, because the tests and your own habits depend on them. Add a "Start here" and a story-order chapter map to the README. Add the missing gating table to MASTER-ARCHITECTURE.md: what opens each chapter, which save version it writes, and its hard limits.

**3. Coherence with the design.** Close the narrative seams with text-only changes: the bell's completion note during her own time, and a closing line if the 02:14 question lapses. Be honest in the interface that glancing at the glass counts against her privacy and that knocks build ritual. The game already acts on both and never says so.

**4. One step toward the vision, proposed rather than rushed.** The engine defines a RETURNED signal but never emits it. Coming back after an absence is the game's central gesture, and today her model of you doesn't see it. Making reliability count (she learns whether you come back) would deepen the claimant arc. It also changes every tape with away time in it, so it belongs behind a v18 header with prior rules for older tapes. I'll design that with tests and bring it to you before building it.

Everything is saved as I go. The project is on your branch. A loop commits and pushes every 60 seconds, and each agent's report lands in `watching-hole-work/agents/`.
