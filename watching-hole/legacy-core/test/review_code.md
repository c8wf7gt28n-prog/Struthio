# Code review: the core and the glue

2026-12-15. Nothing in `core/` or `sim/` was changed. Added to `test/`, outside `make test`:
`review_check.c`, `review_wasm.js`, `review_energy.py`.

Build: `gcc -std=c11 -Wall -Wextra -Werror -O1 -fsanitize=address,undefined -fno-sanitize-recover=all
-o /tmp/rc core/{kas,her,look,energy,record,berths,draw,font,scene}.c test/review_check.c`, then
`/tmp/rc MODE` (modes named below).

**Verdict.** Sound for the browser proof. One must-fix before the device; seven should-fixes.

## What holds, with proof

- **Freestanding.**
  - The core includes only `stdint.h`, `stddef.h` and its own headers.
  - `kas.wasm` has no imports.
  - Built with `gcc -ffreestanding` at `-O2` and `-O3`, no core file references memset, memcpy, memmove or
    memcmp.
  - No writable globals: the only data sections are `.data.rel.ro` tables.
- **No floats.** None in the source. None in `kas.wasm`: llvm-objdump's 364 `f32.select` are the untyped
  `select` (opcode 0x1b).
- **No undefined behaviour found.**
  - Clean under gcc ASan+UBSan (no recover) and clang `-fsanitize=undefined -fsanitize-trap=all`:
    `test_core`, `smoke_core`, `evening_dump`, `render_dump`, and every `review_check` mode except
    `forge`, which is meant to fail.
  - `long`, 400 days with 65,535-lux spells, drawers and dim weeks: the store stays within 59,985 to
    100,000 µAh. The harvest accumulator peaks at 190 × 65,535 + 59,999, far under 2^32.
  - `-Wconversion -Wsign-conversion`: three harmless uint8 narrowings (look.c 129, 439, 453).
- **Bounds** (`render`).
  - Every line, every hour word and arguments 0–255 fit 84 bytes and two lines of 42.
  - The worst watch book (four caught looks of 255 s): 6 lines, 30 wide, 159 of 192 bytes.
  - 400 random scenes, no fault: out-of-range enums, ±32,767 coordinates, 600-byte unbroken or broken-UTF-8
    text.
- **Deterministic** (`det`).
  - Eight scripted days, 7,958 steps, 81 frames, 5 records: lifts, both glasses, a catch, knocks,
    face-down, the clock lost under a held glass, a drawer, an unseen gap, a time-zone change.
  - Three copies agree byte for byte at every step: a clean buffer; a garbage-filled buffer with a dirtied
    stack; a copy restored into fresh garbage every 97 steps.
  - The digest of all outputs, all frames and the final state is `1dd7521a` for gcc -O0, gcc -O2 with
    sanitizers, clang -O2, and the shipped `sim/kas.wasm` under node (`review_wasm.js`).
- **State and checksum** (`valid`).
  - 56,912 of 65,536 bytes. The static asserts prove no padding; FNV-1a covers every byte except the
    checksum.
  - 47,310 single-bit corruptions, all refused. Any one-byte change is caught, because each FNV-1a step is
    a bijection.
  - Another version, another size, an all-zero blob: refused. `sim.js` `restore()` checks `valid()` and
    sets a refused blob aside.
- **Catch-up** (`time`). One step over 365 days: 525,600 minutes in 0.025 s native, 0.023 s wasm.
- **Energy.** `review_energy.py` recomputes four 200-lux and four 500-lux days by hand from BUILD.md and
  matches every number the core prints:
  - harvest 304 and 760 µAh; sleep 280 a day, 11 or 12 each hour;
  - budgets 69 and 525: cover 15, walk 36 and 336, looks 18 and 174;
  - out = sleep + 3·partial + 12·full + 3·flash, and the store at every midnight.

## Must fix

1. **A restart in the middle of a look skips the grace window** (look.c:445, kas.c:269).
   - kas.h counts `ms` from power-on, so it starts again after any reset. Look timers are `ms - stamp`;
     nothing checks for time going backward.
   - `msreset`, 1.5 s into the flash: a restart at ms 200 with the thumb on ticks and opens the glass at
     once. No three seconds to let go.
   - 1 s into the far glass: 30 nerve seconds are rolled in one step and she pauses at once, so she is
     caught by the restart, not by the owner.
   - The same wrap ends a put-down at once and records 255 seconds held.
   - Fix: when `in->ms < clk.last_ms`, drop FLASH, GLASS and CATCH to the door (a must frame, pad
     disarmed); restart the put-down, face-down and listening timers from now.
   - Only the device is exposed: the page keeps ms monotonic.

## Should fix

1. **kas_step re-signs a corrupted state** (kas.c:278, 302). It checks only the magic, then rewrites the
   checksum. In `valid`, a blob kas_valid refuses is valid again after one step. A host that steps before
   checking, or a RAM fault between wakes, launders the damage into the journal. Check validity on entry
   (one more 57 KB pass).
2. **Catch-up has no ceiling** (kas.c:137). In `time`, a clock read as 0xFFFFFFFF lives 41.6 million minutes
   in one step: 1.6 s native, 1.7 s wasm, likely minutes on a microcontroller. Cap the loop (say 400 days)
   and treat the rest as a jump.
3. **A wrong but non-zero clock is trusted** (kas.c:126, record.c:21-22). In `clockback`, an RTC that comes
   back as 2000-01-01 freezes her life, but the look is written dated 2000 into a record that is never
   wiped. Treat a clock more than a day behind `last_unix` as lost.
4. **The flash is charged as one change but shown as six** (look.c:91, sim.js:139). The page blinks the
   whole frame six times in three seconds; on the panel each blink is a whole-screen change. Hold one
   inverted frame, or charge the real count. At 200 lux the 18 µAh of look money pays exactly two holds
   (flash, glass, release: 9 µAh each).
5. **F21 against BUILD.md** (energy.c:83-99). The code is BUILD.md's order, exactly. In that order looks
   vanish below about 195 lux for eight hours (190 lux: budget 53, looks 0; 150 lux: 45, 0). That is the
   evening living room F21 was changed to fund. INTEGRATION.md already asks the lead to choose.
6. **Harvest over an unseen gap counts the night** (kas.c:133). The lesser of the light before and after
   is used for every minute, so a gap from one afternoon to the next morning in the same light credits a
   whole night. Only the device can hit this: the page wakes every 300 s.
7. **No sanitizer target.** Add `make san` (the build line above), and check the `det` digest against
   `kas.wasm`.

## Nits

- **kas_valid checks integrity, not ranges.** `forge` re-signs a blob with `rec.head` at 60,000; ASan stops
  the write at record.c:22. Range-check `rec.head`, `rec.count`, `lk.state` and `her.place`.
- **32-bit microcontrollers** need libgcc's `__divdi3` and `__udivdi3` for her.c, draw.c and scene.c: link
  `-lgcc`. Wasm has native `i64.div`.
- **The frame buffer** is 48,000 of the 56,912 state bytes and is rebuilt exactly from `shown`. Keeping it
  out of the journal and the checksum saves flash wear and most of the checksum's 65 µs a step (native).
- **The page's 120-day catch-up blocks for 5.3 s.** In a native run, 2.3 s of it is checksums; the rest
  draws 1,189 frames nobody sees, each paid from her walk.
- **A two-knock answer after the put-down** is written and can make her know (look.c:315-317), though no
  frame says it back: the stand carries no caption.
- **A look completed to the tick, then cut by a lost clock,** is dropped from the record (look.c:384-389).
- **The sleep figure.** INTEGRATION.md §6 and test_core say "sleep 280 of it"; at 23:59 sleep is 268 and
  spending is 69 or 72 µAh. A whole day nets −45 or +408 µAh, not −33 or +420.
- **500 lux, eight hours:** the rulings say 0.81 mAh; BUILD.md's rate gives 0.76.
