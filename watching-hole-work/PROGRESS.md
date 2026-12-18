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
3. Next: synthesize, choose improvements, verify adversarially, implement, rebuild, rerun every suite.
