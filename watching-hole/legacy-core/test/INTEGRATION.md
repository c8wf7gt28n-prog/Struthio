# Kasandra: the Berths proof, integrated

The integrator's account, 15 December 2026. It covers how to build and run the proof, what changed to make
it one working thing, what each step of the scripted first evening showed, the test output, the energy
figures, and every gap known today.

## 1. What is here

The proof is one program. The same C runs in two places: natively in the tests, and as WebAssembly in the
browser page.

| Part | Files | Role |
|---|---|---|
| Contract | `core/kas.h`, `core/scene.h` | Input, output, state size and the scene the core hands to the renderer. |
| The life | `core/kas.c her.c look.c energy.c record.c berths.c state.h util.h` | Her clock, her walk and what she knows; the look; the energy books; the record; the sixteen places. |
| The renderer | `core/scene.c draw.c font.c render.h draw.h font.h` | Draws a `kas_scene` into the 800 x 480 one-bit frame. |
| The page | `sim/index.html`, `sim/sim.js`, `sim/glue.c`, `sim/tools/inline.py` | The object in a browser: lift, thumb, face-down, knocks, room light, clock, the side panel. |
| Tests | `test/test_core.c`, `test/smoke_core.c`, `test/evening_dump.c`, `test/render_dump.c`, `test/sim_page.js`, `test/sim_evening.js` | Native and headless-browser checks. |

**Stubs.** `test/stub_render.c` is the only stub, and it is kept because a test needs it.
- `test_core` links the stub. It reads the stub's copy of every scene (`stub_last`) to check what the core
  asked to have drawn.
- Everything else links the real renderer: `smoke_core`, `evening_dump`, `render_dump`, `sim/kas.wasm` and
  the page.
- There is no stub core. Nothing else stands in for real code.

**The contract.** I did not change `core/kas.h` or `core/scene.h`; `git diff HEAD` on both is empty. The
renderer builder made one earlier fix in kas.h, which is already committed: the include guard was `KAS_H`,
the same name as the screen-height macro `#define KAS_H 480`, so every file that included kas.h failed under
`-Werror`. The guard is now `KAS_KAS_H`.

## 2. How to build and run

Tools used here: gcc 13.3 (`cc`), clang 18.1 with wasm-ld, python3, node 22, and Playwright with Chromium.

| Command | What it does |
|---|---|
| `make` | `test`, then `wasm`, then `dist`. |
| `make test` | `build/test_core` (core plus stub renderer), then `build/smoke_core` (core plus real renderer, three days, no blank frame). About 10 s. |
| `make wasm` | `sim/kas.wasm`: all of `core/*.c` and `sim/glue.c`, built in one call to `clang --target=wasm32 -nostdlib -ffreestanding -O2 -std=c11 -Wall -Wextra -Werror`. It has no imports. Also writes `sim/kas.wasm.js`, the same bytes as base64, so the page works when opened from disk. |
| `make dist` | `python3 -I sim/tools/inline.py` writes `sim/dist/index.html`: one file with sim.js and the wasm inlined. |
| `make evening` | The scripted evening natively, with the real renderer. Every redraw is written as a PBM to `build/evening/`, with one line per frame on stdout. |
| `make simevening` | The scripted first evening on `sim/dist/index.html`, headless (`test/sim_evening.js`). Screenshots go to `$SHOTS`, by default `/tmp/claude-0/s/733830108564/scratchpad/work/council_tmp/sim_shots/`. |
| `make simtest` | The harness builder's page tests (`test/sim_page.js`): desktop from disk, a phone at 390 px with touch, and over http. |
| `make dump` | `build/render_dump`: the renderer's sample plates, as PBMs in `build/render/`. |
| `make clean` | Removes `build/`, `sim/kas.wasm`, `sim/kas.wasm.js` and `sim/dist/`. |

**To live with it,** open `sim/dist/index.html` in a browser. It also works from disk.
- `sim/index.html` works too, as long as `sim.js` and `kas.wasm.js` sit beside it.
- Over http, the page fetches `kas.wasm` from beside itself.
- The first run asks one question: at what hour you are usually there. That hour becomes her hour.

Controls (keys in brackets):

| Group | Controls |
|---|---|
| The object | Lift and put down [L], face-down [F], thumb on the pad [hold Space, or hold the pad], knock [K]. |
| Room light | Drawer 0 [D], evening room 120 [E], bright desk 500 [B], window 2000 [W], by the clock [R]. Separate sliders set face and back light. |
| The clock | x1, x60, x600 [1, 2, 3]; skip to her hour [H]. A "Skip to" field takes any later date and time. |
| The page | Scale to fit [S], tick sound [T], side panel [P]. |

The side panel shows:
- her place, what she is doing, her hour and what she knows;
- how haunted she believes the place is;
- the art slot and caption of the frame on the glass;
- the energy books;
- the inputs sent to the core;
- the record.

The life is saved in localStorage and restored when the page is reloaded.

## 3. What I changed to make it one thing

Each change came from looking at a frame or a screenshot that was wrong, unreadable or broken.

1. **Her feet: `core/her.c` `spot()`.**
   - Problem: the core sent fixed screen spots from berths.c. They sat near the camera, so standing figures
     were drawn huge, for example in front of the Tag Wall board.
   - Fix: it now sends `her_x = her_y = 0`, and the renderer places her on its own anchor for the place,
     view and pose (render.h).
   - Cleanup: the unused `x, y` columns are gone from `kas_place_info` (`core/state.h`) and from the place
     table (`core/berths.c`). The state size is unchanged at 56,912 bytes.
2. **The lamp after a catch: `core/her.c` `place_fx`.**
   - Problem: the stand frame after a catch has the art slot "she sits on the cot in her coat, lamp lit,
     facing the door", but the frame was drawn without the lamp.
   - Fix: the frame now carries `FX_LAMP_LIT`.
3. **Her line after a drawer: `core/look.c` `begin_lift`.**
   - Problem: after 31 days dark, the lift drew nothing, so her line never appeared in the page. The first
     day back has no look budget, because the budget comes from yesterday's harvest.
   - Fix: a lift that carries a waiting line now pays for its one partial change from her walk when the
     look bucket is empty. It never does this at a private place.
4. **The cover reading: `core/energy.c` `kas_energy_get`.**
   - Problem: during a covered visit, the side panel showed "Cover frames: not paid for" in the middle of
     every look.
   - Fix: `cover_ready` now reports whether the cover still owed is in hand.
5. **The coat on the door: `core/scene.c` `door_view`.**
   - Problem: the coat and boots were always drawn, so two frames were wrong: the decoy tell ("the peg
     empty") and the door after a catch.
   - Fix: they are drawn only with `FX_COAT_PEG`; otherwise the peg is empty.
6. **The salt: `core/scene.c`.**
   - Problem: on the stand view, the salt was a few pixels on the crate and could not be read.
   - Fix: the new `salt_ward()` draws a heaped cup by the wash-room door and a dotted salt line across its
     threshold. `salt_cup()` now takes a size.
7. **The Wake Room stamp: `core/scene.c`.** "B2-01" was clipped by the top edge. It is now drawn 15 cm lower.
8. **The Round: `core/scene.c`.**
   - Problem: she stood in front of door 03, so its chalk ring sat around her head like a halo.
   - Fix: her standing spot is now between doors 02 and 03. The chalk on door 03 shows clearly above her.
9. **The page: `sim/index.html` and `sim/sim.js`.**
   - A "Skip to" date-and-time form. It goes forward only, at most 120 days, and puts the object down first
     (face-down is kept). The script uses it for 20:55, the next morning, night two and the drawer.
   - Skips now also move the real-millisecond clock that the core sees. The windows that run on
     milliseconds (the 30 s knock window, the 10 s put-down) see the skipped time. Before, "listening"
     stayed on after a skip of many hours.
   - Durations in notes read "31 days 12 h", not "32 days".
   - The record table is readable:
     - dates are short ("16 Dec 26");
     - cells have more padding;
     - values are right-aligned with their unit ("17 s", "1 knock");
     - a face-down row has no value.
10. **`Makefile`.**
    - New targets `evening` and `simevening`.
    - A `NODE_MODS` prefix so node finds the globally installed Playwright.
    - `simtest` uses it too.
11. **New tests.**
    - `test/evening_dump.c`: the evening natively.
    - `test/sim_evening.js`: the evening on the real page.

## 4. The scripted first evening, on the real page

The run:
- Playwright drives Chromium headless on `sim/dist/index.html`, opened from disk.
- Viewport 1320 x 1000 at deviceScaleFactor 1, time zone Europe/Berlin.
- The browser's clock starts at 10:00 on Wednesday 16 December 2026 and then runs at real speed.
- Holds and put-downs are real seconds.

Each step is checked against what the core reports (`window.kasSim.debug()`). Each step is photographed twice:
the whole page as `Exx_name.png`, and the glass alone at 800 x 480 as `Exx_name_glass.png`. All are in
`/tmp/claude-0/s/733830108564/scratchpad/work/council_tmp/sim_shots/`. I looked at every one.

| Step | Done | What the glass showed |
|---|---|---|
| E01 | First open | The first-run question, "At what hour are you usually there?". Answered 21. |
| E02 | The life begins, 10:00 | A full cleanse, then Berth Hall: "berth 09's lid lifted; she sits up in a thin gown, breath smoking". |
| E03 | Skip to 20:55 | The stand: the Wake Room, "she sits on the bench with her lamp". Nothing private. |
| E04 | x60 into her hour | The stand at 21:04: "her camp, empty, steam at the wash-room door". Steam rises in the far doorway. The stand never shows the private frame. |
| E05 | Lift | The door (view 1), stamp B2-09: steam through the open door, her coat on the peg and her boots below. Caption "Hot water. One hour a night." |
| E06 | Thumb held, shot at 1.35 s | The warning flash: the door frame inverted. |
| E07 | Let go at 2.0 s | No tick. The door again. |
| E08 | Hold 3.2 s | One tick at 3 s, then the far glass (view 2): high in a corner, a small figure at the trough, back to the glass. The glass mask is rounded. Caption "One hour of hot. Then nothing." |
| E09 | Let go | The door again. |
| E10 | Hold again | Its own tick, then the near glass (view 3): her silhouette at the trough, steam in front. Art "she washes at the trough, unclothed, facing the glass". |
| E11 | Keep holding | The warning beat, 9.6 s into the near glass in this run (17.7 s in an earlier run): "she has gone still at the trough, head lifting". |
| E12 | Still holding | Caught: "she turns to the lit glass, a cloth held to her chest". Caption "Who's there?" |
| E13 | Still holding | The covered frame: "she stands turned away, wrapped in a cloth". |
| E14 | Still holding | The door again, the peg empty: she has taken her coat. "Who's there?" Record: LOOK far, LOOK near, CAUGHT. Haunted 48, she is uneasy. |
| E15 | Put down, 10 s | A full cleanse. The shot is taken mid-cleanse, so the glass is all black in this run (white in an earlier run, depending on the phase). |
| E16 | On the stand | The Wake Room, her camp, empty, steam. Nothing private. |
| E17 | Skip to 07:15 next morning | The stand: "she dresses for the cold by the bench". A heaped cup of salt stands by the wash-room door, with a line of salt across its threshold. |
| E18 | Lift in the morning | The same view with "Salt by the door. Gran swore by it." |
| E19 | Skip to 21:05, night two | Her camp, empty, steam. The salt is still by the door. |
| E20 | Face-down for 10 s | The page shows the back of the slab ("FACE-DOWN: THE GLASS IS TOWARD THE TABLE"). One face-down entry is written. |
| E21 | Turn over, lift | The door, her coat on the peg. Caption "The glass went dark at nine." |
| E22 | Drawer (0 lx) | The glass dims. |
| E23 | Skip to 18 January 2027, 10:00 | 31 days 12.9 h later, the face is dark (view 4). Her walk did not move: lit day 2 to 3, only the day she went in. The skip took about 1 s in the page. |
| E24 | Bright desk 500 lx | A full redraw, the Round: "she checks her chalk marks door by door". She stands between doors 02 and 03; the chalk marks on 02 to 05 are clear. |
| E25 | Lift | "Thirty-one dark. I washed when I liked." |
| E26 | Page reload | No first-run question. The record (4 entries), the frame (pixel hash) and the clock are all the same as before the reload. |

The run ends "sim_evening: all passed": 35 checks, no page or console errors. The full log follows.

```
ok   first run asks the one question
     shot E01_first_run (the question)
ok   her hour is the owner's answer, 21:00 (21)
     shot E02_she_wakes (the life begins at 10:00, a full cleanse) at Wed Dec 16 2026 10:00:03: view 0, art "Berth Hall, stand: berth 09's lid lifted; she sits up in a thin gown, breath smoking"
ok   at 20:55 on the stand: her camp, she sits (activity 4, place 0)
ok   nothing private on the stand
     shot E03_stand_2055 (the stand at 20:55) at Wed Dec 16 2026 20:55:00: view 0, art "Wake Room, stand: she sits on the bench with her lamp"
ok   at her hour the stand shows her camp, empty, steam at the door
     shot E04_stand_her_hour (the stand in her hour) at Wed Dec 16 2026 21:04:04: view 0, art "Wake Room, stand: her camp, empty, steam at the wash-room door"
ok   lifted at her hour: the door, her coat on the peg
     shot E05_lift_door (lifted: the door) at Wed Dec 16 2026 21:04:05: view 1, art "Wash Room, door: the wash-room door ajar, steam, her coat and boots on the peg", caption "Hot water. One hour a night."
     shot E06_hold_2s_flash (thumb held 1.4 s: the warning flash, inverted phase) at Wed Dec 16 2026 21:04:06: view 1, art "Wash Room, door: the wash-room door ajar, steam, her coat and boots on the peg", caption "Hot water. One hour a night."
ok   the hold flashed (flash redraws 0 -> 1)
ok   let go at 2 s: no tick
ok   let go at 2 s: the door again (view 1)
     shot E07_let_go_door (let go at 2 s: the door) at Wed Dec 16 2026 21:04:08: view 1, art "Wash Room, door: the wash-room door ajar, steam, her coat and boots on the peg", caption "Hot water. One hour a night."
ok   held 3.2 s: one tick
ok   then the far glass (view 2)
     shot E08_far_glass (the far glass) at Wed Dec 16 2026 21:04:12: view 2, art "Wash Room, far glass: a small figure at the trough, unclothed, back to the glass", caption "One hour of hot. Then nothing."
ok   let go: the door again (view 1)
     shot E09_let_go_door (let go: the door) at Wed Dec 16 2026 21:04:12: view 1, art "Wash Room, door: the wash-room door ajar, steam, her coat and boots on the peg", caption "One hour of hot. Then nothing."
ok   a second hold: its own tick, the near glass (view 3)
     shot E10_near_glass (the near glass) at Wed Dec 16 2026 21:04:17: view 3, art "Wash Room, near glass: she washes at the trough, unclothed, facing the glass", caption "One hour of hot. Then nothing."
ok   held on: she pauses (the warning beat) after 9.6 s on the near glass
     shot E11_pause (the warning beat: she stops, head lifting) at Wed Dec 16 2026 21:04:23: view 3, art "Wash Room, near glass: she has gone still at the trough, head lifting", caption "One hour of hot. Then nothing."
ok   still holding: she turns (caught)
     shot E12_caught_turned (caught: she turns to the lit glass) at Wed Dec 16 2026 21:04:26: view 3, art "Wash Room, near glass: she turns to the lit glass, a cloth held to her chest", caption "Who's there?"
ok   a covered frame follows
     shot E13_covered (the covered frame) at Wed Dec 16 2026 21:04:27: view 3, art "Wash Room, near glass: she stands turned away, wrapped in a cloth", caption "Who's there?"
ok   then the door, the peg empty: she has taken her coat
ok   she says "Who's there?" (Who's there?)
     shot E14_door_after_catch (the door after the catch) at Wed Dec 16 2026 21:04:29: view 1, art "Wash Room, door: the wash-room door ajar, steam, the peg empty", caption "Who's there?"
ok   the record: LOOK far, LOOK near, CAUGHT (1/0/0, 1/1/9, 4/1/9)
ok   she is uneasy and the place is haunted 48 (1, 48)
ok   put down ten seconds: a full cleanse
     shot E15_putdown_cleanse (the cleanse, midway) at Wed Dec 16 2026 21:04:40: view 0, art "Wake Room, stand: her camp, empty, steam at the wash-room door"
ok   then the wide view, nothing private
     shot E16_stand_after (on the stand after the look) at Wed Dec 16 2026 21:04:42: view 0, art "Wake Room, stand: her camp, empty, steam at the wash-room door"
ok   the next morning on the stand: her camp (Wake Room, stand: she dresses for the cold by the bench)
     shot E17_morning_salt (the next morning: the salt by the door) at Thu Dec 17 2026 07:15:03: view 0, art "Wake Room, stand: she dresses for the cold by the bench"
ok   lifted, she says the salt line (Salt by the door. Gran swore by it.)
     shot E18_morning_lift (lifted in the morning) at Thu Dec 17 2026 07:15:03: view 0, art "Wake Room, stand: she dresses for the cold by the bench", caption "Salt by the door. Gran swore by it."
ok   night two, her hour: the stand shows her camp and the steam
     shot E19_night2_stand (night two, her hour, on the stand) at Thu Dec 17 2026 21:05:00: view 0, art "Wake Room, stand: her camp, empty, steam at the wash-room door"
ok   face-down ten seconds inside her hour: written once (4 entries)
     shot E20_face_down (face-down) at Thu Dec 17 2026 21:05:11: view 5, art "Wake Room, stand: her camp, empty, steam at the wash-room door"
ok   the next lift: "The glass went dark at nine." (The glass went dark at nine.)
     shot E21_after_face_down (lifted after the face-down) at Thu Dec 17 2026 21:05:12: view 1, art "Wash Room, door: the wash-room door ajar, steam, her coat and boots on the peg", caption "The glass went dark at nine."
     shot E22_into_drawer (into the drawer: 0 lux) at Thu Dec 17 2026 21:05:24: view 0, art "Wake Room, stand: her camp, empty, steam at the wash-room door"
     the 31-day skip took 926 ms in the page
ok   after 31 days in the drawer the face is dark (view 4)
ok   her walk did not move in the dark: only the day she went in was lit (lit day 2 -> 3)
     energy into the drawer 61161 uAh, out 52330 uAh
     shot E23_drawer_31_days (31 days later, still in the drawer) at Mon Jan 18 2027 10:00:00: view 4, art "Wake Room, stand: her camp, empty, steam at the wash-room door"
     shot E24_out_of_drawer (out of the drawer, on the stand at 500 lx) at Mon Jan 18 2027 10:00:04: view 0, art "The Round, stand: she checks her chalk marks door by door"
ok   lifted, she says "Thirty-one dark. I washed when I liked." (Thirty-one dark. I washed when I liked.)
     shot E25_drawer_line (lifted after the drawer) at Mon Jan 18 2027 10:00:04: view 0, art "The Round, stand: she checks her chalk marks door by door", caption "Thirty-one dark. I washed when I liked."
ok   the reload restores the life (no first-run question)
ok   the record is the same after the reload (4 entries)
ok   the same frame stands on the glass
ok   the clock goes on where it was
     shot E26_restored (after a page reload) at Mon Jan 18 2027 10:00:16: view 0, art "The Round, stand: she checks her chalk marks door by door"
ok   no page errors
```

**The same evening natively** (`make evening`) gives 42 frames, 2 ticks and 4 record entries. These are the
last lines of its run:
```
039 day  2 21:20:02 partial view 1  [lift] Wash Room, door: the wash-room door ajar, steam, her coat and boots on the peg  | caption: The glass went dark at nine.
040 day  2 21:20:14 partial view 0  [put down] Wake Room, stand: her camp, empty, steam at the wash-room door
     into the drawer: store 61166 uAh
     out of the drawer: store 52346 uAh
041 day  3 10:00:00 full    view 0  [out] The Round, stand: she checks her chalk marks door by door
042 day  3 10:00:03 partial view 0  [lift] The Round, stand: she checks her chalk marks door by door  | caption: Thirty-one dark. I washed when I liked.
evening: 42 frames, 2 ticks, 4 record entries
```

Its morning lift came at 07:40, when she was already in Berth Hall. So it said "Something ticked at the
trough." and not the salt line (see the gaps).

## 5. Test output

`make test`, quoted in full (compiler lines left out):

```
== build/test_core
init and validity: state is 56912 bytes of 65536; frame buffer 48000 bytes
strings fit their buffers; the walk graph is connected behind its gate
record: full ring keeps 1024 details, drops only the oldest, counts all 1100
day one on the stand (500 lux), each redraw:
  07:22 partial Wake Room, stand: she dresses for the cold by the bench
  07:30 partial Wake Room, stand: she makes camp on the bench; a wrist tag reads K-09
  09:02 partial Cold Lock, stand: she takes a quilted coat from a peg: fourteen pegs, six coats
  09:10 partial Cold Lock, stand: she takes a quilted coat from a peg: fourteen pegs, six coats
  10:30 partial The Round, stand: she chalks a mark on each of the nine doors
  10:38 partial The Round, stand: she chalks a mark on each of the nine doors
  12:00 partial Wake Room, stand: she eats from a tin on the bench
  13:02 partial Lockers, stand: she opens a locker and finds a lamp she can carry
  15:32 partial Wake Ward, stand: she reads the waking card on the wall
  18:02 partial Wake Room, stand: she eats from a tin on the bench
  19:00 partial Wake Room, stand: she sits on the bench with her lamp
  21:02 partial Wake Room, stand: her camp, empty, steam at the wash-room door
  22:02 partial Wake Room, stand: she draws her map by lamplight
  23:00 partial Wake Room, stand: her camp at night, her bed in shadow
a full simulated day (the third), owner looks once at 21:05 (far 4 s, near 4 s):
  200 lux on the back, 8 h: day 3 redraws 17 (partial 13, full 2, flash 2), ticks 2; in 304 uAh, out 337 uAh (sleep 280 of it), budget  69, store 59940; left: walk 0 changes, looks 0 changes, cover spent
  500 lux on the back, 8 h: day 3 redraws 18 (partial 14, full 2, flash 2), ticks 2; in 760 uAh, out 340 uAh (sleep 280 of it), budget 525, store 61302; left: walk 99 changes, looks 47 changes, cover ready
gesture: first night, near glass art_slot: "Wash Room, near glass: she washes at the trough, unclothed, facing the glass"; caption: "One hour of hot. Then nothing."
gesture: release at 2.9 s gave no tick; 3.0 s gave the tick and the far glass; the second hold went near; put down gave a full cleanse to the stand
caught: pause 30.0 s into the near look, turn 2.7 s later; written LOOK then CAUGHT; covered frame, then the door
caught: next morning the stand shows FX_SALT; lifted she says "Salt by the door. Gran swore by it."
release before the turn: only the look is written (held 7 s); not haunted
knocks: one knock 30.6 s after the lift was ignored; one inside the window made her look up
face-down inside her hour written once; outside it nothing; next lift: "The glass went dark at nine."
drawer: 31 days caught up with no redraw; no new place; walk day 2 -> 3; store 60564 -> 51872 uAh
drawer: lifted after the return she says "Thirty dark. I washed when I liked."
save and restore: 27 redraws after the copy, frames identical byte for byte
clock lost: the private frame came off, then nothing drawn, ticked or written; her life resumed when the clock came back
nerve over 40 seeds, seconds into the look when she turns: near min 9.5 median 15.8 max 37.8; far min 8.8 median 22.2 max 51.0
three weeks at 500 lux, a far and a near look (4 s each) every evening:
  day walk-day places know haunt frost tally catches store
    1        1      7    1     0     0     0       0 60486
    2        2      9    1     0     0     0       0 60894
    3        3     10    1     0     0     0       0 61302
    4        4     11    1     0     0     0       0 61713
    5        5     11    1     0     0     0       0 62124
    6        6     12    1     0     0     0       0 62535
    7        7     13    1     0     0     0       0 62946
    8        8     13    1     0     0     0       0 63357
    9        9     14    1     0     0     0       0 63768
   10       10     14    1     0     0     0       0 64176
   11       11     15    1     0     0     1       0 64587
   12       12     15    1     0     0     2       0 64998
   13       13     16    1     0     0     3       0 65409
   14       14     16    2     0     0     4       0 65820
   15       15     16    2     0     0     5       0 66231
   16       16     16    2    48     0     6       1 66636
   17       17     16    2    48     4     7       1 67047
   18       18     16    2    48     8     8       1 67458
   19       19     16    2    48    12     9       1 67869
   20       20     16    2    48    16    10       1 68280
   21       21     16    3    96    20    11       2 68679
  lit day 22, 10:00, lifted: "The glass was lit. Twenty-one nights at my water."
   22       22     16    3    96    24    12       2 69081
  at 200 lux by lit day 22: 16 of 16 places, knowing 3, frost 24
decoy: lit day 17 (2 coat nights before it); door: "Wash Room, door: the wash-room door ajar, steam, the peg empty"; near glass, caught at once: "Wash Room, near glass: dressed by the trough, she was already watching this glass"
determinism: two runs with the same seed and inputs give the same state
all core tests passed (1881 renders)
== build/smoke_core
smoke: three days with the real renderer, 69 frames drawn, none blank
```

`make wasm` and `make dist`:
```
clang --target=wasm32 -nostdlib -ffreestanding -O2 -std=c11 -Wall -Wextra -Werror -Wl,--no-entry -Wl,-z,stack-size=131072 -Wl,--strip-debug -o sim/kas.wasm core/berths.c core/draw.c core/energy.c core/font.c core/her.c core/kas.c core/look.c core/record.c core/scene.c sim/glue.c
kas.wasm: no imports; exports memory init valid step fb state state_size state_cap energy debug rec_count rec_get
python3 -I sim/tools/inline.py --wasm-js
wrote /home/user/kasandra/sim/kas.wasm.js
python3 -I sim/tools/inline.py
wrote /home/user/kasandra/sim/dist/index.html (220581 bytes)
```
The file sizes are 126,880 bytes for `sim/kas.wasm` and 220,581 bytes for `sim/dist/index.html`.

`make simtest` ends with "sim_page: all passed". It has 41 ok lines in three parts:
- A: desktop, from disk;
- B: phone, the one-file page;
- C: over http, kas.wasm fetched.

There were no page errors. `make dump` exits 0 with no blank plate.

## 6. Energy: a 200-lux and a 500-lux day

These figures come from `test_core`: a full simulated third day, with 8 hours of light on the back and one
look at 21:05 (far 4 s, near 4 s). The costs are:
- a partial change: 3 µAh;
- a full cleanse: 12 µAh;
- a flash: 3 µAh;
- sleep: 280 µAh a day.

Harvest is 0.19 µAh per lux-hour. The next day's budget is yesterday's harvest, less sleep, plus a 45 µAh loan
while the cell holds 20 mAh or more.

| | 200 lux | 500 lux |
|---|---|---|
| Harvest in (8 h) | 304 µAh | 760 µAh |
| Spent | 337 µAh (sleep 280 of it) | 340 µAh (sleep 280 of it) |
| Net for the day | -33 µAh | +420 µAh |
| Redraws | 17: 13 partial, 2 full, 2 flash | 18: 14 partial, 2 full, 2 flash |
| Ticks | 2 | 2 |
| Next day's budget (in - 280 + 45) | 69 µAh | 525 µAh |
| Cell at the end of the day | 59,940 µAh | 61,302 µAh |
| Left in the evening | walk 0 changes, looks 0 changes, cover spent | walk 99 changes, looks 47 changes, cover ready |

At 200 lux the books run short:
- A 69 µAh day is 23 one-bit changes.
- The cover (15 µAh) and her walk's floor (12 changes, 36 µAh) take most of it.
- By evening the look and walk buckets are empty, and one stand change is dropped.
- The look itself still finishes, because the frames that take a private frame off the glass borrow from
  the other buckets and from the cell.

At 500 lux there is room to spare.

**In the page** the light follows the clock: 0 lx at night, 120 lx from 07 to 09 and 17 to 24, 500 lx from 09
to 17. The hand shades the back cell to a tenth while the object is lifted. Figures from this run:
- At 21:05 on day 2: in 899 µAh, out 287 µAh.
- 31 days 12.9 h in the drawer at 0 lx: the cell went from 61,161 to 52,330 µAh, which is sleep only. The
  native evening shows the same: 61,166 to 52,346 µAh.

Over three weeks at 500 lux the cell grows from 60,486 to 69,081 µAh (the table in the test output).

## 7. Known gaps

### Rules and rulings not built, or built differently

- **F21 against BUILD.md.**
  - What is built is BUILD.md's order: cover frames, then her walk's floor, then looks (at most a third),
    then the rest to her walk.
  - Not built from F21:
    - "one look a night while the store is above its reserve", ahead of the walk floor;
    - the frosted door shown before the thumb when tonight cannot afford a look (today a hold with no cover
      money just shows the door);
    - the starting purse of about 0.4 mAh.
  - The cell ships with 60 mAh (`ship = 60000` in look.c), and the first day has a fixed 150 µAh budget.
  - The lead should decide which governs.
- **200 lux spends more than it takes in.** The lead should decide whether 200 lux is a fair back light, or
  whether the costs or the walk floor need tuning. The figures are in section 6.
- **Decoy nights.**
  - A decoy night is a testing night with a decoy roll (3 in 8).
  - On such a night the near glass is caught the moment it opens: "dressed by the trough, she was already
    watching this glass".
  - This is the one catch that comes sooner than the 8 s nerve minimum. If 8 s must always hold, change
    `catch_now` in look.c's `nerve_step`.
- **No nerve while she sleeps.** A look at her bed is written to the record but can never be caught.
- **Not built.**
  - Lifts are counted per hour (they drive the drift of her hour) but are not written as `KAS_REC_LIFT`
    ring entries.
  - `KAS_REC_BETRAYAL` is outside the proof.
- **No four-grey frames.** Every frame is a one-bit partial or a full redraw.
- **The device must wake at least every 900 s** for lit time and her walk to count. A longer gap counts as
  unseen, and harvest over it uses the lesser of the light before and after. The page wakes every 300 s.
- **The budget comes from yesterday.**
  - The first day back from a long dark has no look budget (after this run's drawer: walk floor 4 changes,
    looks 0).
  - A life begun after her hour (for example at 22:00) gets a near-empty first full day. She waits from
    13:05 and is still waiting at her hour.
  - Begun at 10:00 or 21:00, she washes the first night.
- **My change to the line after a drawer needs the lead's nod.** A waiting line may borrow its one partial
  change from her walk when the look bucket is empty (section 3, item 3).
- **The salt line has a narrow window.**
  - "Salt by the door." is said only at a lift the morning after a catch, while she is still in the Wake
    Room (about 07:00 to 07:35 in these runs).
  - Lifted later, she gives the next line in order ("Something ticked at the trough." after a completed
    look). The salt line then never comes, though the salt stays on the stand view.
  - The lamp line works the same way.
- **The "dark" line counts whole dark days.** The same 31-day drawer gives "Thirty dark" in test_core and
  "Thirty-one dark" in the page and the evening, depending on the hour the drawer began. Both follow the
  rule as written.
- **Placeholder lines** that the writer must replace are in `core/berths.c`: the lamp line, and the "knows"
  sentences for told, worked out and manners.

### The art

- All of it is placeholder line art: a plain silhouette and simple rooms, made to tell places and poses
  apart. These are not final plates.
- Three frames are over the 10 KB ink budget (zlib size): stand Stores 10.5 KB, near Berth Hall 11.6 KB,
  near Parts Cage 10.4 KB.
- POSE_LIE in the Wash Room near glass puts her on the bench at the right edge, mostly cut off.
- Room stamps on far back walls (Berth Hall, Stores) are small, though legible.
- In the Round, her reaching pose ("she chalks a mark on each of the nine doors") now reaches at the wall
  between doors 02 and 03, not at a door.
- At her hour, the steam at the wash-room door overlaps the salt cup on the stand view. Both stay readable.

### The page and the harness

- **A changed core ends a saved life.** Any change to the size of `struct kas_state` makes a saved life
  invalid. The page keeps it under `kasandra.life.v1.damaged` and asks the first-run question again.
- **Looks are recorded in whole seconds.** A look let go within a second is recorded as "0 s"; the far look
  in this run shows 0 s.
- **The status line can say "listening" on the stand.** It does so up to 30 s after a lift. This follows the
  rule (F22: knocks are heard 30 s after a lift), but it can look odd after a put-down.
- **Not covered by automated tests.**
  - The evening script does not knock. test_core and sim_page cover knocks.
  - The file-picker fallback (no kas.wasm.js and no fetch) is not tested.
  - The tick sound cannot be heard headless. Its code runs without errors.
- **The skip cannot go backwards,** by design: a life's clock never runs back.
- **inline.py is at `sim/tools/inline.py`,** not `tools/inline.py`, because writes are allowed only in core/,
  sim/ and test/. Move it if the lead wants it at the top.
- **Makefile.**
  - Any new `core/*.c` not in the LIFE list is treated as renderer and left out of test_core.
  - test_core always links `test/stub_render.c`.
- **The browser clock is installed by Playwright** (`page.clock.install`), so the page believes it is
  16 December 2026. Real seconds still pass for holds and put-downs, and the nerve timing varies from run to
  run (9.6 s and 17.7 s in two runs; 8.8 to 51 s over 40 seeds in test_core).
- **Nothing is committed.** I did not run `git commit`.
