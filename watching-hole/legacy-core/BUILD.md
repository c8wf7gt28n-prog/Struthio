# Building Kasandra

The goal is the object: a sealed solar e-paper slab on which Kasandra lives. The road there, from the
rulings (F23, F24):

1. **The browser proof** of the first region, the Berths, at the object's real 800 x 480 one-bit
   resolution, running on the real clock. It is lived with for at least three weeks. (This folder.)
2. **A dummy slab** with one touch pad, to find a thumb gesture a resting hand and a guest do not make.
3. **The bench kit** (about US$215, a guess) to measure the numbers everything rests on.
4. **The panel on a stand** for a month, driven by this same core.
5. **A custom board** last.

## Layout

| Path | What |
| --- | --- |
| `core/kas.h` | The contract. Freestanding C11: no malloc, no libc, no floats, no globals. The same core runs in the browser (WebAssembly) and later on the object's processor. |
| `core/scene.h` | The line between deciding and drawing. The core fills a `kas_scene`; the renderer draws it. |
| `core/kas.c`, `core/her.c`, `core/look.c`, `core/energy.c`, `core/record.c`, `core/berths.c`, `core/state.h` | The life: clock, her routine and what she knows, the look, the energy books, the record, the Berths. |
| `core/scene.c`, `core/draw.c`, `core/font.c` | The renderer: one-bit raster, placeholder line art, the caption font. |
| `sim/` | The browser harness: canvas, simulated sensors, time controls, a side panel. |
| `test/` | Native tests, built with the host compiler. |
| `Makefile` | `make test` (native), `make wasm` (`sim/kas.wasm`), `make` (both). |

## Rules for the code

- **Freestanding.** Core files include only `<stdint.h>` and `<stddef.h>` and the project's own headers.
  Write your own `memset`/`memcpy` equivalents (`kas_memset`, `kas_memcpy` in `core/util.h`).
- **Deterministic.** One seeded PRNG in the state. No time source except the `kas_input`.
- **Integer only.** Energy in microamp-hours, light in lux, time in seconds and milliseconds.
- **The state is one struct** (`core/state.h`), fixed size, under `KAS_STATE_BYTES`, with magic, version
  and a checksum. The host saves and restores it whole.
- **The host decides nothing.** It feeds sensors, shows the frame when asked, plays the tick when asked.
- **Art is placeholder.** Rooms are code-drawn line art. She is a plain silhouette; code never draws a
  body. Every frame names the authored plate it stands in for (`art_slot`), so pacing can be judged now.
- **Builds clean** with `-std=c11 -Wall -Wextra -Werror` natively and with
  `clang --target=wasm32 -nostdlib -ffreestanding` for the browser.

## What the proof must do (the lead's rulings and ruling 6)

- **Real clock.** Her day runs on local time: wake 07:00, work and walk, meals, her private hour (starts at
  the hour the owner names, default 21:00), the map hour, sleep about 23:00. The harness can speed time up
  for testing; the look's three-second hold always runs on real milliseconds.
- **The stand view.** On the stand the glass shows the wide view of wherever she is. At her hour: her camp,
  steam at the wash-room door. Nothing private is ever drawn on the stand.
- **The look.** Lift: at a private place the door, her coat on a peg. Thumb held three seconds: the frame
  flashes for those three seconds (time to let go), then one tick, then the far glass for as long as the
  thumb stays. Thumb off: the door again. A second hold (its own flash and tick) goes to the near glass.
  Put down for ten seconds: the wide view is redrawn. A completed look at a private place is written in the
  record: date, time, place, glass, seconds.
- **From the first night** (ruling 6). Her first evening, she washes at the trough, which faces the near
  glass. Nothing is held back.
- **The nerve.** While the owner holds a look, she may turn toward the glass. A warning beat comes first: she
  stops, head lifting (one partial change). Let go before she turns and you got away with it. Still holding
  when she turns: caught. Before she can know (lit day 21), she thinks the building is haunted: she covers
  (a covered frame), and the next morning the stand view shows a cup of salt by the door or her lamp left
  burning. Each catch raises how haunted she believes the place is.
- **Face-down** inside her hour is the clean act: she is unseen. "You looked away. Why?" only after she knows.
- **Knocks** are heard only for 30 seconds after a lift. One knock is a noise: she looks up.
- **Energy** (F21). Costs: a one-bit partial change 3 µAh; a full cleanse 12 µAh; sleep 280 µAh a day,
  charged by the hour. Harvest: 0.19 µAh per lux-hour on the back. Each day's budget is set aside in order:
  the cover frames (door and wide view) first; then her walk's floor; then looks, which may take at most a
  third of the day's changes. A hold with no energy for its cover frame shows only the door. She enters no
  new place while the face is dark.
- **What she knows.** Alone; uneasy after the first completed look; testing after a pattern (looks on 3 of
  the last 5 nights, not before lit day 14); knows not before lit day 21. Later states come with later
  regions and are out of the proof.
- **The record** is never wiped. The side panel of the proof may show it; the object only ever shows it
  through her.
- **Clock lost** (unix_s = 0): the last frame stands, nothing dated is written or spoken.

The fine detail of the first three weeks (her lines, the haunting, what makes her turn) comes from the
day-one design round (`notes/council/day1_*.md`) and lands in `core/berths.c` as data.
