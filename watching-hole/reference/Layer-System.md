# The layer system: rooms stored and drawn as layers

Track "layers_system", 16 December 2026. This is the main deliverable of this folder. Everything in the folder
rebuilds with `python3 -I src/build_all.py`. Nothing outside this folder was changed.

## The short answer

The owner asked: will the pictures be drawn in layers, or each one drawn whole by hand? The answer is both, each
used where it works best.

**Every walkable view is a layered room.** A room is one hand-inked plate in the owner's manga style, plus small
layers on top:
- door and valve states;
- water levels;
- steam and frost frames;
- chalk and tallies;
- her figure, with a mask, and the things that stand in front of her;
- her one subtitle line.

Light is not drawn at all. Each room stores nine numbers, and at run time they become a screentone darkening.

**Moments that are one composition are drawn whole.** These are:
- events, such as the steam burst;
- every frame where she touches the room;
- her near views;
- the 120 four-grey moments;
- the bespoke chambers.

**What layers give the owner.** Rooms become dynamic. One plate gives every energy tier (Full, Lean, Dim, Dark),
her lamp's pool wherever she stands, each door open or shut, the water at each level, steam that moves, and the
chalk she wrote.

**Why layers make it cheaper.**
- Storage: the typical game is 96.3 MiB with layers. With every tier and door state baked into whole plates
  instead, it is 436 MiB. That is 38 % of a 256 MB NAND against 85 % of a 512 MB NAND.
  - The 512 MB W25N04KV costs $13.91.
  - The 256 MB MX35LF2G14AC costs $7.20, but only 392 are in stock.
  - The 256 MB W25N02KV costs $10.39, with 3,638 in stock.
  - The 128 MB W25N01KV ($5.06, 9,947 in stock) holds the lean build. It also holds a slightly trimmed typical
    build (section 3).
- Processor: the compositor needs about 16.6 KB of RAM and no frame buffer.
  - On the current 160 MHz processor, a full frame takes 34-101 ms.
  - On a 56 MHz Cortex-M0+ with the KRLE codec, it takes 54-117 ms.
  - The panel itself takes 300 ms for a partial refresh and 3 s for a full one. So the art does not hold back the
    choice of processor.

**My recommendation for tonight's cost decision: a 256 MB (2 Gbit) SPI NAND.**
- It holds the typical build at 38 % full (44 % with KRLE).
- It still fits if plates grow to 40 KB each.
- At q1 it costs about $2 more than a 1 Gbit part (MX35LF2G14AC against W25N01KV).
- It costs $3.5-6.7 less than the 4 Gbit part now in the design.

Take 128 MB only if both of these hold:
- the team commits to the lean build, or to a typical build with more shared kit plates (section 3);
- plates stay near 28 KB.

## What is in this folder

| File | What it is |
|---|---|
| `SYSTEM.md` | this document |
| `fig1_stack.png` | the layer stack, exploded, from the demo room, with bytes per layer |
| `fig2_states.png` | one room in six states from the same layers (glance size and 1:1 crops) |
| `fig3_compositor.png` | the strip compositor: data flow, RAM, time per job at 160 and 56 MHz |
| `fig4_dirty.png` | eight changes and the partial-refresh rectangle each gives |
| `fig5_storage.png` | lean, typical and rich builds against 128, 256 and 512 MB |
| `fig6_authoring.png` | the artist's layer panel, the export rules, the build tool's checks |
| `fig7_limits.png` | what layers do badly; the split between layered and whole |
| `frames/*.png` | the six composed states of the demo room, 800 x 480, one bit |
| `packs/*.kroom` | room packs in the firmware's format (deflate and KRLE), including the dirty-rectangle pairs |
| `packs/layers.json` | every layer instance of the demo room: op, box, bytes under each codec |
| `codecs.json` | four codecs on 55 team pictures (glass, light, art tracks), plus band and tile variants |
| `dirty.json` | the eight rectangles |
| `mcu_counts.json` | Cortex-M33 instruction counts per job (emulator), with bit-exact checks |
| `metrics.json` | time, energy, RAM, code size, with every assumption named |
| `storage.json` | the whole-game arithmetic, every line with its source |
| `check_report.json` | the build tool's checks on the demo layers and two bad samples |
| `captions.json` | a title and caption for every PNG |
| `src/` | `kaslayers.py` (reference library), `demo_room.py`, `compositor.c` (the firmware compositor), `m33.ld`, `mcu_count.py`, `dirty.py`, `codecs_survey.py`, `metrics.py`, `storage.py`, `kas_check.py`, `figs.py`, `build_all.py` |

The demo room is S0-01, "The false cap". Its plate is the owner's render as the glass track inked it
(`visuals/artdir/glass/plates/S0-01_inked.png`). Her figure was cut out of that plate, painted out, and put back
as a layer. The following were drawn over the plate:
- the cap ajar;
- a flood;
- three steam frames;
- chalk;
- her tallies on the arch leg;
- the arch leg as an occluder;
- the subtitle.

The steam is a placeholder (five round puffs). It shows the mechanism, not the art.

## 1. The layer stack

### Slots and draw order (fig. 1)

A room is a list of layer instances, drawn in a fixed slot order. A slot is a class of layer, not a layer that is
always on. A typical room draws 3 to 9 instances.

This follows the lead's ruling F19 ("no 13-layer compositor"). There is no limit on the number of layers. The real
budget is time, and each instance costs about its area.

| Slot | Name | Holds | Op | Lit | Planes | Demo bytes (deflate / KRLE) |
|---|---|---|---|---|---|---|
| L | light (not a layer) | the exposure: tier, her lamp's pool, time of day, a calm band under the subtitle; nine numbers in the room record | ORed into lit layers | n/a | none (36 B of numbers) | 0 |
| 0 | plate | the room: line, blacks, screentone, the stencilled place stamp | COPY | lit | ink | 28,227 / 34,206 |
| 1 | props | doors, valves, hatches and levers in each state; an object she has moved | MASK | lit | ink + mask | 327 / 252 (door ajar) |
| 2 | water | flood levels, puddles, reflections of the plate | MASK | lit | ink + mask | 3,488 / 4,153 (level 1, 800 x 49) |
| 3 | fx_back | steam, frost, drips, falling grit behind her (shared library frames) | MASK | lit | ink + mask | 1,190 / 1,286 (one frame) |
| 4 | marks_back | chalk on far surfaces: run-time text in a chalk hand, in the room's slots | CONTRAST | unlit | ink | 154 / 155 |
| 5 | her | her pose sprite at a spot, with mask and a 1 px keyline | MASK + keyline by CONTRAST | unlit | ink + mask + key | 363 / 366 (56 px) |
| 6 | occluder | what stands in front of her at that spot (arch leg, railing, pipe); the water over her feet ("wade") | MASK | lit | ink + mask | 1,232 / 1,214 |
| 7 | marks_front | marks on near surfaces (her tallies on the arch leg) | CONTRAST | unlit | ink | 79 / 79 |
| 8 | fx_front | steam or spray between her and the glass | MASK | lit | ink + mask | (empty in the demo) |
| 9 | glass | what is on the glass itself: condensation, frost creeping from the edges, a crack; shared across rooms; optional | MASK | unlit | ink + mask | (not built) |
| 10 | subtitle | her one line, set at run time (Inter Medium 25 px, white, 1.5 px black keyline, no box) | MASK | unlit | ink + mask | 936 / 995 |

### Formats

**One bit everywhere in the layered stack.** Every plane uses the same format:
- 1 = black;
- rows packed MSB first, 8 px a byte. The SSD1677 wants 1 = white; the SPI loop inverts for free.

Each layer is cropped to its box. The box's x and width are multiples of 8, because the controller's RAM window
counts x in bytes.

A layer has one, two or three planes:
- a MASK layer has an ink plane and a mask plane;
- a COPY plate or a CONTRAST mark has the ink plane alone;
- her figure adds a keyline plane.

**Four greys only in whole frames.** The 120 four-grey moments are whole frames, not layers.
- They are stored as two bit planes with the same band codec: 54,010 B a frame measured, deflate.
- They are shown with the panel's grey waveform on a full refresh.
- Why not layer them: the light screen and the contrast ops work on one bit. A four-grey layered room would need a
  second copy of every layer, for only 120 frames. That is not worth it.
- The light track's one-bit "twin" of each moment (27,983 B) covers Lean and the hold flash.

To confirm with the ink and hardware tracks: that the SSD1677-class four-grey mode loads the two planes into its
two RAMs, so the strip path can send them unchanged.

**Compression in bands.** Each plane is cut into 16-row bands on the panel's global 16-row grid.
- Each band is compressed on its own, with a 4-byte offset per band.
- Because bands sit on the grid, any strip meets at most one band of each layer.
- Any rectangle decodes only the bands it covers.

Each layer carries a codec flag:
- **deflate** (raw, per band) is the dense codec;
- **KRLE** is the fast one: a byte run-length code with four token kinds (literal, run, copy from the row above,
  and copy from two rows above, the tone period).

Measured on the six inked plates (mean bytes):

| Codec | Bytes | Against zlib-9 |
|---|---|---|
| zlib-9 on the whole plate (the art team's yardstick; cannot be decoded in parts) | 25,762 | base |
| deflate per 16-row band | 27,983 | +8.6 % |
| KRLE per band | 33,311 | +29 % |
| LZ4 per band (the owner's choice) | 38,122 | +48 % |

LZ4 is larger than KRLE on every set measured. Its decode speed was not measured here. I drop it.

**Bands, not tiles.** Variants on the inked plates (deflate, mean):

| Variant | Bytes | Against 16-row bands |
|---|---|---|
| 32-row bands | 26,902 | -3.9 % |
| 8-row bands | 29,805 | +6.5 % |
| 400 px tiles | 29,247 | +4.5 % |
| 200 px tiles | 31,167 | +11.4 % |

Tiles would cut what a narrow rectangle reads from NAND: the door ajar reads 17,042 B to send 832 B a plane. But
that read takes milliseconds and is not the bottleneck (section 2). Sixteen-row bands match the strip, so I keep
them.

### The light is a screen, not a layer

The light is nine numbers:
- the pool's centre, its two radii and its falloff;
- the floor level (16 = full light, 0 = black);
- a calm band: rows y0 to y1 capped at a level, with a 4-row ramp at its edges.

For each strip, the compositor:
1. works out one light level per 8-pixel byte, using lookup tables (no square root or division per byte);
2. turns that level into a 4 x 4 ordered-dot pattern (the glass track's (d+) screen);
3. ORs the pattern into the ink of every lit layer, inside the layer's mask.

So one plate gives Full, Lean, Dim and Dark, her lamp's pool following her, and the time of day (fig. 2, states A
to E).

The calm band is the glass track's fix for subtitles over busy floors, done at run time. The floor under her line
drops to a 50 % dot. She is unlit, so her silhouette keeps its contrast (fig. 2, A against A2).

### Ops

There are five ops:

| Op | What it does |
|---|---|
| COPY | the plate |
| OR | black ink only |
| CLEAR | white ink only |
| MASK | ink inside a mask |
| CONTRAST | each pixel of the plane takes the colour opposite its ground, judged per 8-px byte: white on a byte with 4 or more black pixels, otherwise black |

CONTRAST draws her keyline, the chalk and the tallies. It is why her outline, the tallies and "WAITING ON LIGHT"
still read on a black panel at Dark (fig. 2, C).

One weakness showed up when I looked at state E. Where chalk crosses a sharp edge in the plate, letters flip colour
byte by byte: the F of "NO SURFACE" over a pipe. The fix is in authoring:
- chalk slots go on even ground;
- the build tool can check the ground under each slot.

### The room record

A room record is about 512 B (a guess, counted in storage). It holds:
- the instance list: asset id, x, y, slot, and the state bit that switches each instance;
- the light numbers;
- the chalk slots (x, y, height);
- her spots: feet point, size class, the occluders at that spot, and which pose variants fit;
- the steam emitter points;
- the waterline levels.

What changes at run time:
- the owner's 16 B/room state table (kept as it is);
- the save's chalk text;
- her position.

### Against the owner's own documents

Sources (in `$S/work/text/`):
- `master_plan_rev2b.txt` section 8.1 (the 13-layer compositor);
- `foundation_rules.txt` section 8;
- `director_essay.txt`;
- `pda.txt` section 3.4 (the 4-layer compositor) and section 6.2 (kas_pack.py).

| Owner's idea | Here | Why |
|---|---|---|
| "Parametric brutalism": reusable architectural layers 0-7 (vaults, pipes, flooded floors, grates, door states, chalk) recombined across the graph | **Kept, split by when it happens.** Kit pieces (pipes, grates, girders) are combined into the plate at build time. Doors, water, steam and chalk stay run-time layers. | Combining eight architectural layers at run time costs time on every change and shows seams. A flattened plate costs nothing at run time. The plate is still made from kit pieces, and a shared kit plate serves 15-30 % of views. |
| 25 to 35 bespoke chambers | **Kept** as whole frames. Counted as 25-35 a region (250-350 in all), following the brief. | A chamber is one composition. If the owner meant 25-35 in all, storage drops by about 7 MiB. |
| Layers 0-7 streamed from flash with LZ4 | **Kept, codec changed** to band-coded deflate or KRLE | LZ4 is the largest of the three on one-bit art (above). |
| A 96 KB four-grey SRAM frame buffer (master plan); a 5,808 B one-bit buffer at 264 x 176 (bible) | **Dropped.** 16-row strips, about 16.6 KB in all, no frame buffer. | The panel keeps its own frame. A strip path fits a 40 KB processor. |
| Layer 8: her pose and expression | **Kept** (slot 5): pose sprites at 3-4 sizes, with drawn variants for Dim and Dark | |
| Layer 9: somatic condition (shiver, sweat, tally scars, the B4-09 steam burn) as an overlay on her | **Dropped as an overlay.** Her state shows in drawn pose variants: how she stands, holds an arm, moves. She stays clothed, and nothing is drawn onto her body. Tallies go on the walls, in chalk (slot 7). The burn itself is an event, drawn whole (section 5). | An overlay on her has to be redrawn for every pose and size anyway, so it is a pose variant, not a layer. A mark kept on her figure is the "lingering" that the team's rule forbids. |
| Layer 10: held item silhouette | **Kept as part of the pose sprite**, or as a contact sprite drawn per room (section 5) | An item in her hand shares her pixels. |
| Layer 11: deterministic ghosting layer on rapid swipes | **Dropped.** | The panel ghosts by itself, and the ink track models it. A simulated ghost doubles the refresh. |
| Layer 12: subtitle and B?-?? corner stamp | **Subtitle kept** (slot 10). **Corner stamp dropped:** place is the stencilled stamp in the plate (ruling). | |
| Bible "Layers 9-13": lighting/shadow stencil, XOR/dither glitch, stare-back vignette, inversion pass, manga bubbles | **The lighting stencil is kept** as the light screen. **Glitch, XOR and inversion are dropped.** **Bubbles are dropped** (ruling: speech is one subtitle line). **The stare-back** is a whole frame. | XOR or inversion flips most of the panel. That makes it a full refresh (7.1 uAh, 3 s) with heavy ghosting: an event, not a layer. |
| PDA 4-layer: room plate, state overlays (water, doors, dark-vision ink), her pose + mask, bubbles | **Kept, except the bubbles.** Dark-vision is the Dark tier with CONTRAST marks. | |
| 16 B/room state table | **Kept.** It switches layer instances. | |
| kas_pack.py: 1-bit PNG layers into compressed blobs with CRC | **Kept as the build tool's job**, extended with the checks of section 4 | |
| 12,000 shared components, about 10.2 MB at 264 x 176 | **Changed.** At 800 x 480 there are 8.3 times as many pixels, so a plate is about 28 KB (the bible's 2.5-3.2 KB plates were 264 x 176). | |

## 2. The compositor on the processor

### How it works (fig. 3)

For each 16-row strip that the frame or the rectangle covers:

1. Clear the strip. The plate's COPY usually covers it.
2. If the light is on, build the screen rows for the strip (1,600 B).
3. For each layer instance, in slot order, whose box meets the strip and the rectangle:
   - find its band through the band index;
   - read the band from NAND into a 2 KB buffer;
   - decode it into scratch (ink, mask, key: 3 x 1,600 B);
   - apply the op on the byte columns the rectangle covers, with the screen ORed into lit layers.
4. Send the strip's rows of the rectangle to the SSD1677 RAM window: 0x24 for the new frame, 0x26 for the old.

A full frame is 30 strips. A rectangle uses only the strips it covers; her step is 5 strips and 7 byte columns.

The C version is `src/compositor.c`. It is checked bit for bit against the Python reference (`kaslayers.py`):

| Build | What was checked | Mismatched pixels |
|---|---|---|
| host (cc -O2) | 6 states x 2 codecs | 0 |
| Cortex-M33 (clang thumbv8m -O2, run in the Unicorn emulator) | 6 full frames and 8 rectangles, each x 2 codecs | 0 |

### RAM

Measured from the M33 ELF, plus the stack and buffers the firmware adds:

| Item | Bytes |
|---|---|
| strip being composed | 1,600 |
| second strip (so SPI out overlaps the next compose) | 1,600 |
| light screen for the strip | 1,600 |
| decode scratch, 3 planes | 4,800 |
| room table (layer records, band index pointers) | 876 |
| light tables (dx2 400, dmin2 68, screen bytes 68) | 536 |
| deflate fixed tables (fixl, fixd) | 1,216 |
| popcount table | 256 |
| stack for deflate's dynamic tables (estimate) | about 2,048 |
| NAND read buffer, one page | 2,048 |
| **total** | **about 16,580** |

- Static RAM of the build: 10,898 B.
- Code (`.text`, both decoders, the light, the ops): 15,206 B.

Against the processors on the table:
- the STM32U031 (12 KB) is too small;
- the STM32U083 and STM32L412 (40 KB) are enough for the compositor, though the rest of the firmware needs its
  share;
- the current STM32U535 has 274 KB.

No frame buffer is kept. The "old" frame for RAM 0x26 is composed again from the previous state's instance list.

### Time and energy

All assumptions are in `metrics.json`.

- **Instructions are counted.** The Cortex-M33 build was run in an emulator.
- **Cycles are assumed:**
  - 1.3 cycles an instruction, range 1.1-1.6 [G];
  - the M0+ at 1.4 x the M33's instruction count [G].
- **Clocks and currents:**
  - 160 MHz MCU at about 5 mA (hw2_options [G]);
  - 80 MHz M4 at 3 mA [G];
  - 56 MHz M0+ at 2 mA [G].
- **NAND** (W25N01GV datasheet Rev G):
  - read current 25 mA typical;
  - tRD 60 us to open a page, ECC on;
  - one-bit SPI at 40 MHz (5 MB/s), shared with the panel;
  - the NAND time is given as a range: best case, pages read in order; worst case, a page opened for every band.
- **Panel:**
  - SPI at 20 MHz (2.5 MB/s), about 1 mA [G] while it takes data;
  - refresh energies from hw_display: partial 0.71 uAh, full 7.1 uAh;
  - play.md gives 2.8 uAh for a one-bit change with its cleanses; the brief gives about 4.9 uAh a page change.
- **Compose, NAND and SPI are added in series.** This is conservative: double strips let SPI overlap compose.
- **Passes per change:**
  - a full frame (a page turn): one compose;
  - a partial refresh in a gesture: two (new into 0x24, refresh, new again into 0x26);
  - a partial refresh after deep sleep: three, because the panel's RAM is lost.

Worst-case time, from NAND read to the last byte in panel RAM (best cases are in the JSON). Times are KRLE /
deflate.

| Job | Rectangle | Instructions | 160 MHz M33 | 80 MHz M4 | 56 MHz M0+ | Energy at 160 MHz |
|---|---|---|---|---|---|---|
| full frame A: plate, her, line | 800 x 480 | 0.81 M / 5.68 M | 36 / 74 ms | 43 / 120 ms | 56 / 213 ms | 0.085 / 0.131 uAh |
| full frame B: 7 layers, Dim | 800 x 480 | 2.50 M / 8.26 M | 56 / 101 ms | 76 / 168 ms | 117 / 303 ms | 0.145 / 0.201 uAh |
| full frame E: 9 layers, Lean, calm band | 800 x 480 | 2.19 M / 8.16 M | 54 / 101 ms | 72 / 167 ms | 107 / 300 ms | 0.146 / 0.204 uAh |
| her step, two composes | 56 x 58 | 0.17 M / 1.30 M | 10.5 / 28 ms | 13 / 49 ms | 19 / 91 ms | 0.055 / 0.078 uAh |
| her step after deep sleep (three composes) | 56 x 58 | same | 16 / 43 ms | | | 0.082 / 0.116 uAh |
| her step with her lamp carried | 576 x 162 | 1.22 M / 3.65 M | 44 / 83 ms | 64 / 142 ms | 103 / 261 ms | 0.134 / 0.183 uAh |
| steam frame | 112 x 121 | 0.22 M / 1.74 M | 12 / 36 ms | 16 / 65 ms | 23 / 121 ms | 0.056 / 0.086 uAh |
| subtitle on | 256 x 22 | 0.07 M / 0.53 M | 4.3 / 12 ms | 5.4 / 20 ms | 7.6 / 37 ms | 0.020 / 0.030 uAh |
| chalk at Dark | 152 x 13 | 0.03 M / 0.24 M | 1.5 / 4.8 ms | 2.0 / 8.8 ms | 3.1 / 17 ms | 0.006 / 0.011 uAh |
| water rises | 800 x 49 | 0.18 M / 1.30 M | 13 / 31 ms | 16 / 52 ms | 22 / 94 ms | 0.048 / 0.069 uAh |
| door ajar | 32 x 208 | 0.31 M / 2.71 M | 17.5 / 56 ms | 23 / 100 ms | 33 / 188 ms | 0.089 / 0.137 uAh |

What the table shows:

- **Everything fits inside the panel's 300 ms partial refresh, on all three processors.** The one exception is
  deflate full frames on the 56 MHz M0+, which reach 300 ms. A full frame is a full refresh (3 s) anyway.
- **With KRLE, the processor is not the bottleneck.** Frame A at 160 MHz breaks down as:
  - about 6.6 ms of CPU;
  - 8-10 ms of NAND;
  - 19.2 ms of panel SPI.
  
  Quad SPI to the NAND saves only 6-8 ms on a full frame.
- **The compose costs a few percent of a change's energy.**
  - A her step: 0.03-0.055 uAh (KRLE), against 0.71 uAh for the partial refresh and 2.8 uAh for a change with
    its cleanses.
  - A full frame: 0.16-0.20 uAh (deflate), against 7.1 uAh for a full refresh.
- **The rectangle is exact; the read is not.** A band is a full-width strip of its layer, so a narrow rectangle
  still decodes whole bands. The door ajar reads 17,042 B to send 832 B a plane, and it still takes only 17.5 ms.

### From a changed layer to the partial-refresh rectangle (fig. 4)

1. Take the boxes of the instances that changed, old and new. If the light changed, add the box of the pool's
   reach, old and new. The union of these boxes is the candidate.
2. Compose the old state and the new state inside the candidate (strip by strip, as above), compare them, and trim
   to the pixels that differ.
3. Widen x to whole bytes. That rectangle goes to the ink engine.

`dirty.py` asserts that every changed pixel lies inside the rectangle.

| Change | Candidate | Rectangle sent | Size | Bytes a plane | Pixels that change |
|---|---|---|---|---|---|
| her step out from the arch leg (lamp left behind) | 216,375-280,433 | 224,375-280,433 | 56 x 58 | 406 | 334 |
| the same step with her lamp carried (pool moves 30 px) | 0,310-584,480 | 0,318-576,480 | 576 x 162 | 11,664 | 2,863 |
| steam frame 0 to 1 | 504,181-616,302 | same | 112 x 121 | 1,694 | 1,479 |
| subtitle goes up | 272,419-528,442 | 272,420-528,442 | 256 x 22 | 704 | 1,597 |
| chalk at Dark | 432,352-584,365 | same | 152 x 13 | 247 | 425 |
| water rises over the floor | 0,431-800,480 | same | 800 x 49 | 4,900 | 23,556 |
| the cap opens a hand's width | 528,206-560,414 | same | 32 x 208 | 832 | 2,605 |
| energy tier Full to Lean | whole panel | whole panel | 800 x 480 | 48,000 | 41,011 (a full refresh) |

The cost of a change follows what moves.
- Her step without her lamp is a 56 x 58 window.
- With the lamp, it is a quarter of the panel, because the light moves with her.

Light that moves is the most expensive kind of change. A design choice follows: her lamp's pool can stay put while
she takes small steps, and move when she sets the lamp down.

## 3. Storage

**Units.**
- KiB = 1,024 B; MiB = 1,048,576 B.
- A 1 Gbit SPI NAND holds 65,536 pages of 2,048 B, which is 128 MiB.

**The rule for "fits."** A build may fill at most 70 % of the chip after a 2 % bad-block reserve:

| Chip | Most a build may use |
|---|---|
| 128 MB | 87.8 MiB |
| 256 MB | 175.6 MiB |
| 512 MB | 351.2 MiB |

The 30 % left over is for redraws, art that grows, and a second copy of the index.

**Unit sizes.** These are measured on the team's pictures where such pictures exist. [G] marks a guess.

| Unit | Deflate | KRLE | Source |
|---|---|---|---|
| room plate, inked manga | 27,983 | 33,311 | mean of the six glass-track inked plates |
| plate dense with tone (rich build) | 33,620 | 42,336 | the six Bayer plates (a proxy) |
| four-grey whole frame, two planes | 54,010 | 64,263 | six posterised glass plates |
| water level | 3,488 | 4,153 | demo flood, 800 x 49 |
| occluder | 1,232 | 1,214 | demo arch leg |
| prop state | 1,000 | 1,000 | [G] (the demo door ajar is 327 B, a steam frame 1,190 B) |
| FX frame | 1,190 | 1,286 | demo steam frame |
| her pose, 4 sizes (400/200/100/40 px) | 7,648 | 7,912 | her track: 3,346 + 1,231 + 497 + 183 B zlib-9, x 1.27 for band coding, x 1.15 for the keyline [G] |
| her near view, one bit / four grey | 8,056 / 12,617 | 8,334 / 13,052 | her track, largest of three, x band coding |
| room record | 512 | 512 | [G] |
| text | 2.7 B a word | | [G] |

### Per room

A typical layered room, deflate:

| Part | Arithmetic | Bytes |
|---|---|---|
| plate | | 27,983 |
| prop states | 4 x 1,000 | 4,000 |
| water levels | 0.75 x 3,488 | 2,616 |
| occluder | 1 x 1,232 | 1,232 |
| room record | | 512 |
| **total** | | **36,343 (35.5 KiB)** |

Shared by all rooms:
- her poses: 80 sprites x 7,648 B = 0.58 MiB, for all sizes and both lighting variants;
- steam and frost frames: 150 x 1,190 B = 0.17 MiB.

The demo room's packs, with every instance and band index included, run from 29,744 B (state A) to 36,388 B
(state E, nine layers).

### The whole game, typical build (deflate), every line

The brief's world: 2,048 rooms, about 2,000 pages, 15 % of views on a shared kit plate.

| Item | Count | x Bytes | = MiB | How counted |
|---|---|---|---|---|
| room plates | 1,821 | 27,983 | 48.60 | 2,048 x 0.85 = 1,741 unique, + 80 kit bases |
| prop states | 8,192 | 1,000 | 7.81 | 2,048 x 4 |
| water levels | 1,536 | 3,488 | 5.11 | 2,048 x 0.75 |
| occluders | 2,048 | 1,232 | 2.41 | 2,048 x 1 |
| room records | 2,048 | 512 | 1.00 | one per glass, dark ones included |
| bespoke whole frames | 300 | 27,983 | 8.01 | 30 a region x 10 |
| four-grey moments | 120 | 54,010 | 6.18 | two planes |
| their one-bit twins | 120 | 27,983 | 3.20 | for Lean and the hold flash |
| close-ups | 300 | 27,983 | 8.01 | play.md: about 300 |
| her poses | 80 | 7,648 | 0.58 | 40 poses x 2 lighting variants, 4 sizes each |
| her near views, one bit | 60 | 8,056 | 0.46 | |
| her near views, four grey | 60 | 12,617 | 0.72 | |
| FX library | 150 | 1,190 | 0.17 | |
| notebook drawings, documents | 200 | 6,000 | 1.14 | [G] |
| text | 1,000,000 words | 2.7 | 2.57 | [G] |
| fonts | 1 | 307,200 | 0.29 | [G] |
| **total** | | | **96.27 MiB (100,944,400 B)** | KRLE: 111.4 MiB |

### Three builds against three chips (fig. 5)

What each build assumes:
- **Lean:** the lead's first walk (F14). 1,200 views, 30 % of them on kit plates (900 plates), 250 whole frames,
  150 close-ups, her at 3 sizes, 0.5 M words.
- **Typical:** the build in the table above.
- **Rich:** every view its own dense plate, plus 600 second views (2,648 plates); 8 props and 2 water levels a
  view; 350 whole frames, 240 four-grey frames, 600 close-ups; 3 lighting variants of her; text uncompressed.
- **Typical, no layers:** the typical build with every tier (4) and door state (2) baked into whole plates. The
  plates alone are 1,821 x 8 x 27,983 B = 388.8 MiB.

| Build | Deflate | KRLE | Share of 128 / 256 / 512 MB (deflate) | Smallest chip by the rule |
|---|---|---|---|---|
| lean | 51.9 MiB | 60.6 MiB | 41 % / 20 % / 10 % | **128 MB** |
| typical | 96.3 MiB | 111.4 MiB | 75 % / 38 % / 19 % | **256 MB** (128 MB is over the rule, at 75 %) |
| rich | 192.3 MiB | 229.3 MiB | 150 % / 75 % / 38 % | **512 MB** |
| typical, no layers | 436.4 MiB | | over / over / 85 % | none by the rule; 512 MB at 85 % full |

**How sensitive this is to plate size.** The typical build has 2,541 plate-sized pictures: 1,821 plates, 300
bespoke frames, 120 twins and 300 close-ups.

| Mean plate size | Total | Share of 128 MB | Share of 256 MB |
|---|---|---|---|
| 24 KB | 86.6 MiB | 68 % | 34 % |
| 28 KB (measured, inked) | 96.3 MiB | 75 % | 38 % |
| 33.6 KB (Bayer-dense) | 109.9 MiB | 86 % | 43 % |
| 40 KB | 125.4 MiB | 98 % | 49 % |

So 256 MB holds the typical build however dense the manga tone turns out.

**The manga style does not make plates bigger.** The manga track redrew B7-02 with real screentone, beta blacks
and cut-back tone. It is 21,341 B zlib-9, against 22,265 B for the glass track's inked treatment of the same crop
(their `metrics.json`). So the owner's manga style does not push plates above the 28 KB unit used here.

**How the typical build could fit 128 MB.**
- Under the rule: put 30 % of views on kit plates (1,514 plates) and cut close-ups to 200. Typical is then
  85.4 MiB, 66.7 % of 128 MB. It fits, but with almost no margin for denser plates.
- By relaxing the 70 % rule: the typical build fits physically at 75 % full.

### Prices from the parts scan

JLC prices at q1 / q10, from `council_tmp/hw3/parts/nand.out`:

| Part | Size | Price q1 / q10 | Stock |
|---|---|---|---|
| W25N01KVZEIR | 1 Gbit, 128 MB | $5.06 / $4.26 | 9,947 |
| Zetta ZD35Q1GC | 1 Gbit | $5.93 / $5.18 | |
| MX35LF2G14AC | 2 Gbit, 256 MB | $7.20 / $6.18 | 392 |
| W25N02KVZEIR | 2 Gbit | $10.39 | 3,638 |
| W25N04KVZEIR | 4 Gbit, 512 MB (current) | $13.91 | |

Layers take the game from the 512 MB part to a 256 MB one:
- with the Winbond W25N02KV, that saves $3.52;
- with the Macronix MX35LF2G14AC, it saves $6.71.

The 128 MB part would save $8.85, if the lean build is chosen.

## 4. The authoring pipeline in the owner's manga style (fig. 6)

### Tool and canvas

Either of two tools works:
- **Clip Studio Paint** is the manga standard. It has screentone layers, an aliased pen and vector guides, and it
  reads and writes .psd.
- **Krita** is free. Its export can be scripted in Python, and it saves .ora (a zip of PNG layers with a stack
  file).

The build tool reads the document itself: .ora directly, .psd through a PSD reader. It never reads PNGs saved by
hand.

**Canvas.** One document a room, 1600 x 960 px (2x the panel). The manga track's B7-02 pass worked this way: drawn
at 2x, then reduced.
- Line and blacks are drawn with an aliased (one-bit) pen.
- Tone is painted as flat grey IDs (10, 25, 50 %), never as tone texture.

**Reduction.** The tool:
1. reduces line and blacks to 1x by majority;
2. screens each grey ID with the house dot on the panel's own grid, with dots on even x and even y, so every
   layer's tone meets the plate's tone with no seam;
3. keeps the owner's screentone choices: dot, line and gradient tones at panel-friendly frequencies (the manga
   track's tone cards).

**Hand pass.** The artist opens the 1x result as a layer, fixes faces and joins with a 1 px pen, and saves. The
tool keeps that hand pass on top of later rebuilds.

### Names and export

- **Folders are the slots:** plate, props, water, fx_back, marks_back, her, occluder, marks_front, fx_front, glass,
  subtitle.
- **A layer's name is its key:** `room/slot/name@state`, for example `S0-01/props/door@ajar` or
  `S0-01/occluder/arch@spot1`.
- **A folder named `guides` is never exported.** It holds:
  - the subtitle band (rows 412-449);
  - the lamp spots, with a preview of each tier;
  - her spots (feet point and size class);
  - chalk slots and steam emitter points.
  
  The tool reads those guides as the room record's numbers.
- **The mask is the layer's painted area (alpha).** Occluders are drawn as a mask only. Their pixels are cut from
  the plate, so they always match it.
- **Shared parts live in library documents:** `lib/her/<pose>@<size>[@dim]`, `lib/fx/<kind>_<n>@<frame>` and
  `lib/kit/<piece>`. A room places them by name and point; it never copies them.

### What the build tool checks

The checks are in `kas_check.py`. Each one was run on the demo room and on two bad samples:
- a valve exported with a soft brush;
- an arch leg redrawn by hand instead of cut from the plate.

| Check | Rule | Demo result |
|---|---|---|
| C1 | only panel black and white (no grey, no anti-aliased edge) | soft-brush valve: 430 grey pixels, fail |
| C2 | ink inside the mask | all pass |
| C3 | box snapped to 8 px in x | valve at x 610: fail (the tool pads the box, and says so) |
| C4 | stored bytes under the budget for its kind | all pass |
| C5 | tone on the house phase | plate 99.5 %, occluder 99.2 %; valve and redrawn arch leg 0.0 %: fail |
| C6 | stray single pixels (a bench item for ghosting) | plate 2,728, water 429; reported |
| C7 | hatching finer than about 3 px (the glass track's field test); a warning | water 0.61 (my ripples are too fine: a real finding); wade 0.73; subtitle 0.50 (text, so exempt) |
| C8 | occluder pixels equal the plate's | demo 0; redrawn arch leg: 865 px differ, fail (a seam whenever she is not behind it) |
| C9 | her height within 5 % of its size class, keyline present | all three sprites pass |

Budgets used for C4:

| Kind | Budget |
|---|---|
| plate | 40,000 B |
| prop | 3,000 B |
| water | 6,000 B |
| FX frame | 3,000 B |
| occluder | 4,000 B |
| her sprite (56 px class) | 2,500 B |
| mark | 1,000 B |
| subtitle | 2,000 B |

Two checks to add:
- the ground under each chalk slot must be even (from the state E finding);
- no layer may change more than a set share of its own box per frame (a ghosting budget for animated FX).

### How the parametric layers recombine across rooms

| Kind | When | How |
|---|---|---|
| pipes, grates, girders (kit) | build time | placed in the room document and flattened into the plate; no run-time cost, no seams |
| water lines | build time | one waterline path a room; the tool draws levels 1 to 3 (black water, the plate above reflected, a white rim), and a "wade" occluder for every spot under water |
| chalk and tallies | run time | text in the chalk hand, in the room's slots, from the save; CONTRAST op |
| steam, frost, drips | run time | frames from `lib/fx` placed at the room's emitter points; lit, so they darken with the room |
| light | run time | nine numbers a room, plus the calm band; no light art at all |
| her | run time | poses from `lib/her` at the room's spots, sized by the spot's depth, with drawn Dim and Dark variants |
| dark glasses | build time | rooms that are dark in the fiction share one dark frame and their stamp |

## 5. What layers do badly, and the split (fig. 7)

1. **Her touching the room.** In the her track's frame (d), B2-12, her palm on valve 09 shares pixels and one
   keyline with the wheel. A generic pose cannot do that. A contact is drawn per room, either:
   - as a her sprite with the prop in it (454 B in frame (d)); or
   - as a whole frame.
2. **Light on her.** The run-time screen darkens the room by adding dots. Laid over her figure, it turns her face,
   hands and jacket to dots (fig. 7, panel 2). So:
   - she is drawn unlit, with a keyline;
   - her Dim and Dark looks are drawn variants of each pose (counted twice in storage);
   - light that models her face, her shadow on the floor and her reflection are drawn too. A reflection could be a
     per-spot layer made at build time; this is not tried yet.
3. **Faces.** Her face needs 200 px or more (her track). Near views are whole frames.
4. **Events.** The steam burst at B5-07 (the owner's vent, inked by the glass track) is one composition: the jet,
   the cloud and the grating together. A steam sprite over a plate would not fill the room that way.
   - Event frames are drawn whole.
   - The frame where the building's steam reaches her is drawn whole too. It is shown as horror: she is clothed,
     the moment is brief, and it is not lingered on. It is never a sprite effect laid on her figure.
   - The manga track's numbers point the same way. As layers, shironuki, focus lines, an impact flash and a steam
     burst cost 14.6-50.2 KB each (their `metrics.json`): as much as a plate. Three of the four cover 92-100 % of
     the panel.
5. **Four-grey moments.** Whole frames (section 1).
6. **Chalk on mixed ground.** CONTRAST flips colour per byte, so chalk slots go on even ground.

**The split I recommend.**
- **Layered: every walkable view.** 2,048 rooms on about 1,821 plates. All the states and tiers of a room come from
  its one plate.
- **Whole: about 840 pictures.**
  - 300 bespoke chambers (25-35 a region);
  - 300 close-ups;
  - 120 four-grey moments, with their one-bit twins;
  - about 120 near views of her;
  - every event, and every frame where she touches the room.

In the typical build, layered rooms take 66 MiB (71 %) and whole frames 27 MiB. By the screens the player sees, the
walk is mostly layered rooms. By artist hours, the whole frames are the larger part.

A whole frame is stored as a plate (slot 0), so the subtitle, chalk and light can still go on top of it.

## Evidence, and how it was made

- **Bit-exact checks.** On the host: 6 states x 2 codecs. On the M33 build: 6 full frames and 8 rectangles,
  x 2 codecs. In every case, 0 pixels differ.
- **Instruction counts.** Unicorn 2.1 ran the Cortex-M33 ELF, built with clang
  (`--target=thumbv8m.main-none-eabi -mcpu=cortex-m33 -O2`) and linked with ld.lld. Every Thumb-2 instruction
  inside `kas_compose` was counted.
  - Host callgrind counts on x86 were used during development. With zlib's inflate: state A 2.24 M, state B 4.33 M.
- **Codec sizes.** 55 pictures from the glass, light and art tracks (`codecs.json`). Bands are coded exactly as the
  firmware reads them, offsets included.
- **Pictures.** I looked at every PNG in 1:1 crops and at glance size (326 px). What I saw:
  - her keyline reads at Dim and at Dark;
  - the white arch leg visibly cuts her (fig. 2);
  - the calm band makes the line read over the floor (A against A2);
  - the placeholder steam reads as pale balloons, not steam;
  - the water ripples are too fine at a glance (C7 agrees);
  - the chalk breaks over a pipe edge in state E.

## Still open

1. **Nothing is measured on silicon.** The cycles per instruction (1.3, range 1.1-1.6), the M0+ factor (1.4) and
   the MCU currents are assumptions. A bench run of `compositor.c` on the STM32U535 would settle them, and on the
   U083 if that part is chosen.
2. **Does partial-refresh energy scale with the window's size?** If the SSD1677 drives the whole panel for any
   window, small rectangles save time but not energy. This is for the ink and hardware tracks.
3. **Four greys through the two RAMs.** To confirm on the panel (section 1).
4. **The steam is a placeholder, and the water's ripples are too fine.** Both need the artist's drawing in the
   owner's manga style, using the manga track's tone cards.
5. **A per-room asset index and the NAND layout.** An index from asset id to (page, offset, length) costs about
   4-8 B an asset, which is about 120-240 KB for 30,000 assets. Unless the room's entries are cached, it needs one
   more NAND read per asset. Not built.
6. **Tiles for narrow rectangles.** Tiles cost +4.5 % at 400 px and +11 % at 200 px, and would cut the door-ajar
   read from 17 KB. They are not needed at these times. They are worth it only if NAND energy turns out larger than
   assumed.
7. **Some unit sizes are guesses:** the room record's 512 B, the prop state's 1,000 B, text at 2.7 B a word, and
   fonts. Together they are about 12 % of the typical total.
8. **"25 to 35 bespoke chambers": per region or in all?** The brief counts per region (250-350); the owner's text
   may mean in all. The difference is about 7 MiB.
9. **Her shadow and reflection** as per-spot layers made at build time: not tried.
10. **Which file format the build tool reads.** For Clip Studio documents, the tool needs a PSD reader that can
    read layer folders and names. Krita's .ora is simpler. Choose one with the artist.
