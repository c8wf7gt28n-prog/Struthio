# The Watching Hole · Recovered code

> **Historical report from 0.1.** For the current tests, build instructions and browser save differences, read [LEGACY-CHANGES.md](LEGACY-CHANGES.md).

This folder preserves **three separate experiments** from the team archive. The old Berths simulator uses placeholder artwork. The native simulation and the story picker run separately. No hardware firmware is ready to flash. Treat BUILD.md and the archived reports as history.

## Try it offline

Open **sim/dist/index.html** in a browser with JavaScript and WebAssembly. Choose 21 for her hour. Press **H** to skip there, **L** to lift, then hold **Space** for three seconds and release. **P** opens the inspector. Saves use browser storage when available.

The one-file page matches the original archive byte for byte. The embedded WebAssembly ran under Node. Local Chromium was unavailable for an end-to-end UI test.

## Run the source on Linux

From this folder with GNU Make, a C11 compiler and Python 3 installed, run each line independently.

```sh
make smoke
make -C story/proto run pages
cat story/proto/build/sample_run.txt
python3 -I test/check_groups.py
```

- The real renderer drew 69 nonblank frames over three simulated days.
- The story sample packed 31 cards, ran 18 scripted moments and rendered three 800 × 480 PBM pages. Pillow also makes PNGs if installed.
- The last command reports **12 of 17 groups passing** and exits with an error. It runs the original tests individually so every failure is visible. The original `make test` stops at the first failure.

## Where to resume

Keep the archived browser version as a reference while reconciling the native C code. The two versions produced different outcomes on the same 7,958 input steps.

| Version | Save bytes | Redraws | Record entries | Replay digest |
| --- | ---: | ---: | ---: | --- |
| Archived browser | 56,912 | 81 | 5 | 1dd7521a |
| Recovered C | 56,916 | 95 | 7 | 9f7d3c94 |

The native replay repeated identically three times. To compare the versions again, use Node.js and the same C compiler.

```sh
mkdir -p build
cc -std=c11 -O2 -Wall -Wextra -Werror core/*.c test/review_check.c -o build/review_check
./build/review_check det build/inputs.bin
node test/review_wasm.js sim/kas.wasm build/inputs.bin
```

**First decision** — choose which behavior to keep before rebuilding the browser module. In core/look.c, the warning lasts five seconds plus the panel delay. Two old tests expect about three seconds or less. The other failures involve the second hold, a flag after returning from darkness, and the third day's redraw count. Both light levels produced 18 redraws despite different budgets. See test/test_core.c lines 320, 402, 478, 692 and 849.

Keep a copy of this folder. The original `make clean` deletes the archived browser build. To compile a fresh browser version in a separate copy with Clang and wasm-ld, use `make -B dist` to force a rebuild. Keep old saves separate.

## Repairs and limits

- Restored original filenames, reconstructed the missing test renderer and added the isolated test runner. Removed one unused local from core/her.c so strict compilation works. The game logic and original assertions are unchanged.
- Decoded sim/kas.wasm from sim/kas.wasm.js. Rebuilding the HTML with the recovered binary reproduced the original page exactly.
- The story packer uses sample.txt alone by default because the private prose corpus was missing. Compression results only describe this sample. The optional large synthetic run still requires canon.txt and director_essay.txt in a folder named by the KAS_STORY_TEXT environment variable. Clean the story build before switching corpora.
- The story prototype's microcontroller linker script m4.ld was absent. Only the desktop story sample was exercised. Real panel timing, power and controller fit remain unverified.
