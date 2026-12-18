# The Watching Hole: improvement session log

This folder holds the working notes for improving The Watching Hole 0.21.0. The project itself
is in `../watching-hole/`. It was imported unchanged from the three delivered ZIPs: 03-Source,
plus `reference/` from 02-Panels. Build outputs stay out of git.

An autosave loop commits and pushes `watching-hole/` and `watching-hole-work/` every 60 seconds.
Finished workflow agent reports are exported to `agents/<run-id>/<label>.json`.

## Reproduce the environment

```sh
# Zig 0.13.0, the compiler the edition was built with. Verify the checksum against ziglang.org/download/index.json.
curl -O https://ziglang.org/download/0.13.0/zig-linux-x86_64-0.13.0.tar.xz
# expected sha256 d45312e61ebcc48032b77bc4cf7fd6915c11fa16e4aad116b66c9468211230ea
tar xf zig-linux-x86_64-0.13.0.tar.xz
cd watching-hole
make && make test                        # 24 native programs
make html ZIG=/path/to/zig-linux-x86_64-0.13.0/zig
make parity ZIG=...                      # native vs WebAssembly
make browser-test                        # 53 Playwright checks; Chromium from Playwright
```

## Baseline (0.21.0 as delivered)

- `make` and `make test`: all 24 native programs passed. Compare digest: final state `dea56a93`.
- `make html` with Zig 0.13.0 reproduces the shipped `The-Watching-Hole.html` **byte for byte**
  (sha256 `c021ad96460a4cc551591d7c0a2e93cd5f897bf42882f4f7596ee854e4bebb17`, 30,565,483 bytes).
- `make parity`: 528 matching states and 6,864 matching pixel hashes, no WebAssembly imports.
- Browser suite: see `tests/baseline-browser/summary.txt` (still running when this was written).

## Release constraint

`tools/release.py` refuses any ZIP over 14,000,000 bytes. Delivered sizes and headroom:

| ZIP | Bytes | Headroom |
| --- | ---: | ---: |
| 01-Game | 12,947,357 | 1,052,643 |
| 02-Panels | 13,367,820 | 632,180 |
| 03-Source | 13,978,164 | **21,836** |

03-Source is dominated by `assets/ink.pak` (8.66 MB compressed) and `Kasandras-Word-Book.html`
(3.72 MB compressed, mostly base64 one-bit PNGs written by `tools/word_art.js` at zlib's default level).
Any source growth must fit, or room must be made losslessly.

## Status

1. Baseline complete: native suite, parity and all 53 browser tests pass on 0.21.0 (9.6 minutes for the browser suite;
   `world_frames.js` alone takes 132 s). Results in `tests/baseline-browser/`.
2. Understand: nine area readers. Reports land in `agents/<run-id>/<label>.json` as they finish.
   - `wf_a190c43e-ef4`: engine-core, chapters (the original run; stopped after these two to avoid duplicates)
   - `wf_827cba3b-ca4`: renderer, browser-shell
   - `wf_4e4c3351-543`: browser-chapters, words
   - `wf_ba610492-f73`: tooling, vision-gap
   - `wf_aa18d7ac-bcb`: play-test (Playwright against the shipped HTML)
   The script for the last four is `workflows/map-readers.workflow.js`-style (copied under `scripts/`).
3. Understanding is complete. Three readers (renderer, tooling, play-test) hit the usage limit before returning,
   but their own notes cover their areas and are kept in `agents/play-test/progress.md`,
   `agents/progress/renderer-a190.md` and the tooling notes summarized below.
   Tooling notes, verified by that agent: the three ZIPs rebuild byte for byte with `release.py --check --set`;
   `release.py` accepts a stale HTML when `build/watch.wasm` is missing (no source check); `inner_reel.js` without
   ImageMagick 7 silently drops `The-Last-Door.png` from 02-Panels; every native test recompiles `game.c`
   (about 85 s of CPU); `tests/geography.c:31` has a side effect inside `assert`; the version string is hard-coded in
   five places; `world_frames.js` (132 s) could be split across workers; `make browser-test` does not depend on the
   bundle it tests.
4. 0.21.1, step 1 (save-safe correctness), implemented:
   - Engine: Warm Wall window captions (off by four plates; read past the array after supper). Pinned in
     `tests/layers.c` and the parity tour (`tests/compare.c`); the compare output is unchanged.
   - Word book: kept lines and drafts live in the host (`bookDesk`), so closing the book by Escape or a return keeps
     them. Escape in a filled draft leaves the field first. Away time that arrives while the book is open is held
     (`heldAway`) and applied when it closes; the stored `at` subtracts it, so a crash still counts it.
   - Two tabs: a tab with nothing unsaved (`clean()`) adopts the other tab's save (`adoptSave()`), and time spent in
     the other tab no longer counts as away. A real race shows a banner with Open the saved story / Keep this tab's
     story / Export, and turns are blocked until the player chooses.
   - Load save file: a .whb goes to the backup preview; a damaged or foreign file is refused before the
     confirmation; a failed rebuild after rejection no longer claims the run is intact.
   - History guard in the seventeenth light (`cuts.js`); the Night Rounds plan list no longer records a turn per
     arrow key (Enter, click or leaving the list sets it).
   - Dialogs open on themselves (Space scrolls, Escape closes), have an accessible name, and keep focus when a
     reader redraws. After an action the keyboard returns to the same control, or to the room title. Desks the
     player opened stay open.
   - A knock from the Bell page shows her answer there; Rest to 02:14 says when it runs to the next night;
     Controls in the Guide lists every key; plurals in Night Rounds and the city map; canvas image roles; ruled-out
     cabins announced.
   - Boot: base64 decoded natively or in a plain loop (was a callback per byte: 2-3 s for the 22 MB art pack under
     load); the word book's 3 MB document is decoded once per visit.
   - New browser test `tests/shell.js` covers all of the above; `tests/offline.js` now expects a damaged file to be
     refused before the confirmation and checks a well-formed impossible tape separately.
5. Engine robustness (save-safe; every digest, pixel hash and sample round trip unchanged):
   - Readouts 18 (journal slots left) and 19 (refused events). A return that the journal can't hold keeps as much
     of the absence as fits ("The journal is nearly full. 45m recorded…"); a full journal says so instead of
     "She waited for your answer"; a refused action names the journal only when the journal refused it.
   - Saves warns when the journal nears its end (1,000 turns or 65,536 events left).
   - A load that fails and also loses the run in memory stops autosave (`keep=false`) and offers Reload.
   - `make test` now runs `years_cap_test` (the calendar test built with a 16,000-event journal), which already
     existed in `tests/years.c` but was never built; it now also checks readouts 18/19.
   - `wh_room_state` padding made explicit (`reserved[2]`, like `wh_kasandra`/`wh_observer`); static asserts pin the
     byte layout the state hash reads. `tests/geography.c` keeps its asserts under NDEBUG. Docs: journal limits in
     README, v16 storage slot and v17 header in MASTER-ARCHITECTURE, tape comment points to the version table.
   - Measured: month-long absences add 150-250 events a day, so the 1,048,576-event journal fills only in very
     long runs (the four-year carryover test reaches 574,318).
6. Verification run 2 (`scripts/verify.sh`, after steps 4-5): native, HTML, parity and 57/57 browser tests pass.
7. 0.22.0, step 2 (first hour), in progress:
   - Guide: an opening paragraph, Start here (first move, Kasandra, wayfinding, away time, evidence, controls),
     chapters in story order folded closed, reading tools folded, then backups. All earlier text kept; the Kasandra
     entry now says what knocks and looking do (knocks add to ritual and trust; turning to the glass itself raises
     intrusion and her fear, as world.c does).
   - Saves: this playthrough first, then 32 chapter starts in 14 groups in story order, each with a one-line
     description (README sample table), linked by aria-describedby. Labels unchanged, so every test still finds them.
   - shell.js checks the guide and saves order and the full-journal messages (with a stubbed journal).
8. Adversarial review (`wf_238d6015-eda`): focus, storage, chapters and tests reviewers done; verifiers running.
   Fixed from it, each with a test:
   - Held Enter repeating turns on a refocused button (guard now limited to controls refocus() put back, so
     dialogs that were never rebuilt keep native key repeat); Stop watching restarting a shift (now stops on the
     key press, also when Space is held across a tick); the plan list overshoot, commit-on-blur during a redraw, and
     a real mouse press on another control after browsing (the plan is set as that click begins, so it still lands).
   - Time away: held time survives adoption between two tabs with books open; a tab in conflict while hidden keeps
     its time for whichever story the player keeps; walks and House Key visits are blocked during a conflict.
   - The Bell page shows a knock's answer only for knocks made on it (`bellReply`).
9. Two tabs, crossing saves (the review's most serious finding). Two tabs can save within the same few milliseconds,
   each before its storage cache has the other's write. With step 1's "a clean tab follows", the tab holding the
   newer turn could adopt the other tab's older copy: the turn vanished from storage and both tabs, with no prompt
   (24 of 51 attempts in a real two-process sweep). Fix (`browser/game.js` reconcile()):
   - Every record carries a random `id` and a `trail` of the 15 records it grew from, each with a 53-bit hash of
     its story (tape, margins, clock switch, deep post). `sealed()` writes them; backups restored locally too.
   - A storage event is only a signal. The tab reads what storage holds, finds the newest record both grew from,
     and decides: a tab whose story hasn't moved since then follows; a tab whose story moved while the other only
     kept time writes its own back; when both moved, the tab that was written over asks (Open / Keep / Export).
     Identical stories never ask. A tab that shares no recent record follows only a story that carries on every
     turn and margin it holds (tape prefix check), else asks.
   - "Open the saved story" compares the save with memory, not with the last record, so it really reloads.
   - New `tests/tabs.js` replays every crossing in both orders by letting a tab hold its view of storage and its
     events, plus new playthroughs, the same turn twice, missed events (20 turns, back-forward cache), a 0.21.0
     record, and 26 real races at -6..+6 ms. It fails on 0.21.0 and on the step-1 build, and passes now; a traced
     run shows each case takes the intended path (writes back / follows / asks).
   - The reviewer's scenarios s1, s6 (19,000-turn tab opened mid-turn: turn now kept), s7 now pass; s2-s4 no
     longer reach a conflict because the stories merge (rerun with distinct moves: away time and locks correct).
10. Verification run 3 (`scripts/verify.sh` into the scratch `verify3`): native, HTML and parity pass; 57 of 58
    browser tests passed. `tests/backup.js` compared a restored record byte for byte, which the new `id`/`trail`
    change on purpose; it now compares the story fields and checks the id is fresh. Rerun: passes.
11. Test review applied to `tests/shell.js`: the 30 s heartbeat is off in tests, preconditions are asserts (not `if`
    branches), the conflict loop captures what each tab holds before showing the other, the journal note is
    checked alone (`refused=0`), and a new case checks "room for 600 more turns".
12. Space: `tools/word_art.js` now deflates the word-book pictures at level 9 (pictures identical, PNG bytes
    smaller): the word book shrinks 51,664 bytes, about 18 KB in the 03-Source zip, which had only 21,836 bytes of
    headroom under 14 MB before our changes.
13. `PROPOSAL-v18.md`: design for step 4 (the RETURNED signal and "her own dark"), written for the user to decide.
    Nothing in it is built.
14. Narrative pass, first two patches integrated (`wf_df7f601c-101` drafts; their verifiers are still queued):
    - Docs: README "Start here" and a chapter map in story order (anchors checked), three missing sample rows
      (45 rows, matching "45 example saves"); MASTER-ARCHITECTURE "Chapter gates" (one row per chapter: the
      condition in play, gate function, header, hard limits); the design essay gets an appendix mapping each idea
      to code. `tests/lategates.c` plays every gate and fails if the doc stops naming a gate, command or header
      (27 of 28 mutations caught; the miss is equivalent).
    - Engine text (game/game.c, text only): a bell stage reached during her own hours is the news when you come
      back (a finished lamp job waits behind it; unsaid behind her slats or the shutter); and the 02:14 question
      can lapse: "At four she draws the corner of the cloth back onto the bench. 'Not tonight, then.' She turns
      to face the glass again." (tests: absence.c life_bell, lamp_bell, private_bell; story.c lapsed_night).
    - I had planned to hide the lapse line under the earlier rules. That would be wrong: a save this early is
      written as v4, and v4 replays every turn under the earlier rules, so the line would vanish from History on
      every reload. Added a reload check to `lapsed_night`; a mutant with that gate fails it.
    - Full `make test` passes. Both panel banks rebuilt: indexes and all 15 tapes byte-identical to 0.21.0.
    - Screenshots of each step are in `screenshots/update-1` and `update-2`.
15. Release inputs: Four-Years.png regenerates byte-identical. `tools/inner_reel.js` needs ImageMagick 7
    (`magick`), and its canvas text depends on local fonts (Georgia), so its PNGs cannot match here; the frames are
    unchanged, so The-Other-Chair.png and The-Last-Door.png ship as the 0.21.0 originals.
16. Storage verifier (`wf_238d6015-eda`): all five storage findings confirmed against the reviewed diff, and the
    current tree's fixes confirmed (crossing saves, held time with books open in two tabs, hidden time across a
    conflict, the walk lock, "Open the saved story" really reloading). Two residuals fixed, each with a test:
    a House Key walk during a conflict now closes the desk and shows the choice behind it (it did nothing,
    silently); and a tab whose storage failed keeps saying "Session only · Export to keep" after it opens the
    saved story (it claimed "Saved locally").
17. Review workflow `wf_238d6015-eda` complete (8 agents). Tests verifier: two findings refuted, four confirmed
    and already fixed in the tree. Two refinements applied to `tests/shell.js`:
    - The decode check counts native calls on the normal page, so it proves both paths were compared. On a
      browser without `Uint8Array.fromBase64` it logs a note instead of failing the whole suite.
    - Saves is also checked with only a refused event behind the warning, using the real journal room.
18. Version strings bumped to 0.22.0 (shell, word book, Panel Press, README, docs, release.py with a
    2026-12-18 ZIP date, wordbook.py). Verification run 4 started on a snapshot of the tree.
19. Release dry run (`release.py --check --set`, after `make press`): 01-Game 12,931,404 bytes; 02-Panels
    13,368,099; 03-Source 13,971,334 (28,666 bytes of headroom, up from 21,836). The-Other-Chair.png and
    The-Last-Door.png are copied from the 0.21.0 02-Panels; Four-Years.png regenerates identical.
    `release.py` now refuses to run without build/watch.wasm and requires the shipped prints; The House Key and
    Cat Came Back prints stay optional, as in 0.21.0.
20. `make press` and `make press-test`: all seven Panel Press checks pass on the 0.22.0 build (345 plates identical
    to source, both journals offline, Long Years 354 prints, Inner Life 256 prints, House Key both sizes).
21. Verification run 4 (snapshot of the tree at the version bump): native, HTML (30,555,065 bytes) and parity
    passed, and 57 of 58 browser checks passed. world_frames failed only because the snapshot had no native
    `build/watch` (neither `make test` nor `make html` builds it). Built there, it passes: 8192 room and camera
    rasters. `scripts/verify.sh` now builds `build/watch` before the browser checks.
22. Clean rebuild from the three candidate ZIPs unpacked together (rc0): `make -j4 test` passed in 1m48s,
    `make html` reproduced the shipped game HTML and the word book byte for byte, and parity passed.
23. Usage pause, 09:56 to 12:40 UTC: every agent stopped at the account's 5-hour limit. Nothing was lost; the last
    save before it was 9756c56. Draft A of Notes on the glass had finished its patch and its fresh-copy checks
    (native digests identical, all 56 browser checks passed, including its own tests/notes.js); draft B had
    working code but no patch or test run yet.
24. After the pause: a judge merges the two drafts on the current tree (Draft A as the base, with Draft B's
    forecast-against-return line and wire tally weighed), then an adversarial verifier checks History, privacy,
    globals, cost and test strength. The engine-text and chapter-gate verifiers were rerun in parallel.
