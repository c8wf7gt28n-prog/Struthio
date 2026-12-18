# The Berths in 0.2

This folder holds the older 16-place Berths prototype. The main game and the story experiment in `story/proto` each run separately. The original browser page in `sim/dist/index.html` is unchanged.

## What changed

The core now records a line once its caption reaches a dated frame. A redraw that costs more energy than Kas has leaves the line pending. This fixes the return from 31 days in darkness and lets a displayed question accept a knock reply. The reply enters the record once, even if the frame redraws.

Four stale checks now follow the recovered C rules.

- A continuous three-second hold needs regular input samples. A gap longer than two seconds breaks contact. A new test checks that losing contact cancels a hold.
- Both warning tests now require five visible seconds plus 600 ms for panel refresh. The tests check the instant before the turn and the first poll that can catch it.
- On day three both light levels can fund 18 redraws. The 200 lux run draws on the starter reserve. The 500 lux run leaves it intact. The test checks the energy spent and carried forward.

## Reproduce the checks

Run these commands from this folder. Native tests use GNU Make and a C11 compiler. The browser build also needs Python 3, sed, Clang and wasm-ld. Parity uses Node.js.

```sh
make test
python3 -I test/check_groups.py
make wasm dist parity
```

For Zig in place of Clang and wasm-ld, use the following command.

```sh
make CLANG="zig cc" WASM_TARGET="-target wasm32-freestanding" wasm dist parity
```

All 19 native test groups passed with 1,944 test renders. The real renderer produced 69 nonblank frames in three simulated days. Native C and the Zig-built WebAssembly matched on 7,958 inputs, 95 redraws, 6 ticks and 7 records. The replay digest was `75799509`. It covers step results, rendered frames and final state.

Open `build/sim/dist/index.html` after building. It uses separate browser storage because current saves occupy 56,916 bytes and the archived page expects 56,912. There is no save migration. The Makefile writes and cleans only the build directory.

Both optional Playwright checks, `make simtest` and `make simevening`, passed with headless Chromium in this release. Set `CHROMIUM` to its executable path if using a system installation. Panel timing, battery life and device fit still need physical measurements.
