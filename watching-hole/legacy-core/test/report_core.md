# Report: the core life (builder of the life)

## What exists

| File | What |
| --- | --- |
| `core/state.h` | The internal state: one fixed `struct kas_state` (56,912 bytes of 65,536) holding magic, version, checksum (FNV-1a), size, the xorshift32 PRNG, the clock, the energy books, the look, her, the record ring, the scene now shown (plain values), the caption, page and art_slot buffers, and the 48,000-byte frame. Exact-size `_Static_assert`s on every part, so there is no padding to leak. It also holds the internal enums, the tunables type and the internal prototypes. |
| `core/util.h` | `kas_memset`, `kas_memcpy`, `kas_memcmp`, `kas_strlen`, `kas_strcpy`/`kas_strcat` (bounded), times (`"21:14"`), dates, numbers in words. |
| `core/kas.c` | `kas_init`, `kas_valid`, `kas_step`, `kas_fb`, `kas_debug_get`, `kas_state_size`; whole-minute catch-up; the face sensing; `present()`, which charges each redraw, commits the scene and calls `kas_scene_render`. |
| `core/her.c` | Her day on local time, her place, pose and dress, the walk, stop events, what she knows, the haunting (wards, dressing for bed, the faster wash), drift of her hour, her lines, the stand, hand and glass scenes. |
| `core/look.c` | **The tunables table** (`kas_tune_table`, every number in one place), then the gesture, the nerve and knocks. |
| `core/energy.c` | The books in BUILD.md: costs, harvest per lux-hour, sleep per hour, the daily budget and reserve order, the look cap, cover first, must-frames. |
| `core/record.c` | Append-only ring of 1,024 details. When full it drops the oldest detail and keeps every count. Nothing is written undated. |
| `core/berths.c` | The sixteen places (stamps, exits, far/near glass, pages, her spot), the walk graph with its gate, the plan for lit days 1 to 21 and the camp day after, her lines, pages, art_slot phrases. |
| `test/test_core.c` | Native tests with plain checks (below). |
| `test/stub_render.c` | A stand-in for `kas_scene_render`, for the tests. |
| `test/smoke_core.c` | The core linked with the real renderer: three days, every frame drawn, none blank. |
| `Makefile`, `.gitignore` | `make test`, `make wasm` (`sim/kas.wasm`), `make`. |

## What works (`make test`, all pass)

- Init and validity: the state is valid after init and the checksum catches a flipped byte.
- Day one on the stand at 500 lux: 14 redraws, from dressing at 07:22 to night at 23:00. At 21:02 the stand shows her camp, empty, with steam at the wash-room door; it never shows a private frame.
- A full day (the third), with one look (far 4 s, near 4 s):
  - At 200 lux: 17 redraws (13 partial, 2 full, 2 flash), 2 ticks.
    - In 304 µAh, out 337 µAh.
    - Budget 69: the walk floor and the looks are spent; one stand change is dropped.
  - At 500 lux: 18 redraws, 2 ticks.
    - In 760 µAh, out 340 µAh.
    - Budget 525, with 99 walk changes and 47 look changes left.
- The gesture:
  - Releasing at 2.9 s gives no tick; at 3.0 s comes the tick and the far glass.
  - A second hold goes to the near glass.
  - Putting it down for 10 s gives a full cleanse to the stand.
  - On the first night the near glass's art_slot is "Wash Room, near glass: she washes at the trough, unclothed, facing the glass".
- The caught rule:
  - The pause, then the turn 1.5 to 3 s later.
  - LOOK then CAUGHT are written.
  - A covered frame, then the door.
  - The next morning the stand shows FX_SALT, and she says the salt line.
  - A catch on lit day 20 does not make her know; on lit day 21 while testing it does.
- Release before the turn: only the LOOK is written.
- The nerve over 40 seeds:
  - Near: turn at 9.5 s minimum, 15.8 s median.
  - Far: turn at 8.8 s minimum, 22.2 s median.
  - Never before 8 s.
- Knocks: one 30.6 s after the lift is ignored; one inside the window makes her look up.
- Face-down inside her hour is written once (nothing outside it); the next lift gives "The glass went dark at nine."
- A 31-day drawer:
  - It catches up with no redraw and she enters no new place.
  - Her line waits until a frame can carry it: "Thirty dark. I washed when I liked."
- Save and restore by copying bytes: 27 redraws afterwards, identical byte for byte.
- Clock lost: the private frame comes off; then nothing is drawn, ticked or written until the clock comes back.
- Three weeks at 500 lux with a look every evening:
  - All sixteen places; testing from lit day 14; a decoy catch on day 16, which brings salt the next morning.
  - The Thaw is done by day 22.
  - Caught on lit day 21, she knows: "The glass was lit. Twenty-one nights at my water."
- Decoy nights: no coat on the peg at the door, she waits dressed by the trough at the far glass, and the near glass is caught at once.
- Determinism: the same seed and inputs give the same state.
- Builds:
  - Clean with gcc and clang `-std=c11 -Wall -Wextra -Werror`.
  - Clean under ASan and UBSan.
  - Clean with `clang --target=wasm32 -nostdlib -ffreestanding -O2 -std=c11 -Wall -Wextra -Werror -c`, with no libc symbols.
  - `make wasm` links the core and the real renderer into `sim/kas.wasm` (125 KB, no imports); one day ran in node.

## What is open

- **Spend vs. harvest at 200 lux:** the books spend more than they take in (337 µAh out against 304 µAh in), and by evening the day's looks are gone. That is the specification working as written (F21). Whether 200 lux is a fair back light is a question for the lead.
- **The decoy:** on a testing night the near glass is caught as it opens, so the 8 s minimum does not apply to it. This follows day_one.md: the tells are the empty peg and the far glass.
- **The nerve while she sleeps:** it does not run. A look at her bed is written but never caught.
- **Lifts:** they are counted by hour for the drift of her hour, not written as `KAS_REC_LIFT`. BETRAYAL is not built.
- **Placeholder text:** some lines (the lamp line, the "knows" sentences for told and worked-out, manners) need the writer.
- **Four-grey frames:** not modelled. Every frame is one-bit partial or full.
- **Waking the device:** it must wake at least every 15 minutes (900 s) for lit time and her walk to count; a longer gap counts as unseen.
- **The return from a long dark:** the first day back has no look budget, because the budget comes from yesterday's income.
