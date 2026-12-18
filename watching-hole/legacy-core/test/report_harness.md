# Report: the browser harness (builder of the harness)

## What exists

| File | What |
| --- | --- |
| `Makefile` | `make test` (native: `test_core` with the stub renderer, then `smoke_core` with the real renderer when it is present), `make smoke`, `make wasm` (`sim/kas.wasm` and `sim/kas.wasm.js`), `make dist` (`sim/dist/index.html`), `make simtest` (the page, headless), `make dump` (the renderer's sample plates), `make` (test, wasm, dist), `make clean`. Rewritten from the core builder's version, and their targets still work. |
| `.gitignore` | `build/`, `sim/kas.wasm`, `sim/kas.wasm.js`, `sim/dist/`, `*.o`. |
| `sim/glue.c` | One static 16-byte-aligned state buffer of `KAS_STATE_BYTES`. Exports with plain integers: `init(seed, owner_hour)`, `valid()`, `step(unix_s, tz_min, ms, lifted, face_down, pad, knocks, face_lux, back_lux)` returning `redraw \| tick<<8 \| listening<<9`, `fb()`, `state()`, `state_size()`, `state_cap()`, `energy()`, `debug()`, `rec_count()`, `rec_get(i)`. The last four return the addresses of static structs that the page reads by offset. `_Static_assert`s pin every offset the page reads. |
| `sim/index.html`, `sim/sim.js` | The page. No frameworks, no network. |
| `sim/tools/inline.py` | Run with `python3 -I`. It writes `sim/dist/index.html` (sim.js and the wasm inlined as base64, one page to publish), or, with `--wasm-js`, `sim/kas.wasm.js`. It sits under `sim/`, not `tools/`, because the brief allows writes only in `core/`, `sim/` and `test/`. |
| `test/sim_page.js` | Playwright (Chromium) run of the page, with screenshots at deviceScaleFactor 1. |

There is no `stub_kas.c`: the real core and renderer were present and build, so the page was tested against them.

## What works

- `make` from clean: all core tests pass, the smoke test passes (69 frames, none blank), and `kas.wasm` (126 KB) has no imports.
- `make simtest`: all checks pass in three runs, with no page or console errors.
  - **A. Desktop, `sim/index.html` from disk** (via `kas.wasm.js`). The clock is pinned to 10:00 Berlin time.
    - The first-run question; a full cleanse as the first frame; the panel off by default.
    - Skip to her hour: she is at the water, and the stand shows "her camp, empty, steam at the wash-room door".
    - Lift: the door.
    - Hold Space: the flash, one tick at 3 s, the far glass. Let go: the door. A second hold: the near glass (art_slot "Wash Room, near glass: she washes at the trough, unclothed, facing the glass").
    - Two looks in the record and its table.
    - Listening after a lift. Put down 10 s: a full cleanse, then the stand.
    - x600 runs the clock (20 min in 2 s).
    - A reload restores the life, the record, the last frame and the clock.
    - Face-down; a new life with confirmation, which keeps a backup.
  - **B. Phone (390 x 844, touch), `sim/dist/index.html`**: the glass fits the screen; a finger held on the pad gives the tick and the far glass; lifting the finger lets go.
  - **C. Over http from localhost**: `kas.wasm` is fetched from beside the page.
- Panel timing, measured as ink coverage every 0.1 s:
  - The warning blinks between the inverted and the normal door every 0.5 s.
  - The tick comes at about 3.1 s, and the far glass appears 0.4 s later.
  - The cleanse runs old-inverted, black, white, black, white, new-inverted, new: about 3.2 s.
- Reopened six hours later, the page catches up in 72 steps five minutes apart; she is asleep at 03:06.
- With localStorage refused (a strict sandbox), the life runs and one note says it will not be kept.
- Screenshots: `/tmp/claude-0/s/733830108564/scratchpad/work/council_tmp/sim_shots/` (A01 to A16, B01 to B03, P01, P02).

## Harness decisions (the host still decides nothing about her)

- **Sensors.** Face-down, the face sensor reads 0 lx. In the hand, the back cell gets a tenth of the room light. What is sent is shown under the sliders.
- **Unseen time.** The device wakes at least every 15 minutes, so a gap (a closed page, a throttled tab, a skip) is stepped through in 300 s slices with the room's light at each slice, never in one jump. Gaps over 120 days are one jump.
- **"By the clock"** is on at first run and turns off when a slider or preset is touched. It sets the room light from the hour: 0 lx 00 to 07, 120 lx 07 to 09 and 17 to 24, 500 lx 09 to 17. Without it, a closed page would harvest and stay lit all night at the slider's value.
- **Skip to her hour** puts the object on its stand and moves the clock to five minutes into her next hour, by which time she is at the water. Inside her hour it only says so.
- **The clock.** The simulated clock's offset from real time is saved, and speed resets to x1 on load. "Back to the real clock" is in the panel; if her life is ahead she waits, as the core does. Real milliseconds continue across reloads.
- **The glass dims** with low face light (reflective e-paper). On a screen smaller than 800 device pixels it is smoothed, otherwise drawn pixel for pixel.

## What is open

- **For the core (seen, not changed):** a life begun after her hour (22:00) gets its first full day budgeted from a near-empty first day: walk 6 changes, looks 0. She waits from 13:05 and is still waiting at her hour. Begun at 10:00 or 21:00, she washes the first night.
- **For the core:** the cell ships with 60 mAh (`ship = 60000`). F21 speaks of a starting purse of about 0.4 mAh.
- **Saved lives across core changes:** a saved life whose state size no longer matches the core is set aside under `kasandra.life.v1.damaged`, and the first-run question returns. For the three weeks, changing `struct kas_state` ends the life.
- **`make test` and the stub:** `test_core` always links the stub renderer, because it reads `stub_last`. The real renderer runs in `smoke_core`.
- **Makefile file lists:** any new `core/*.c` that is not in the Makefile's LIFE list counts as renderer.
- **Not tested:** the file picker (the last fallback when neither `kas.wasm.js` nor fetch works). The tick is not heard headless, but its code runs without errors.
- `kas.h` and `scene.h` are unchanged.
