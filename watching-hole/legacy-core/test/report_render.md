# Renderer report

The renderer for the Berths proof is in place: one-bit raster, bitmap font and
`kas_scene_render` for all sixteen places and every view. It builds natively and
for wasm32 under `-Werror`. I rendered every frame type and looked at it. Linked
with the real core, the smoke run draws 69 frames and none are blank.

## Contract fix (kas.h)

- `core/kas.h`: the include guard was `KAS_H`, which is also the name of the
  screen-height macro (`#define KAS_H 480`). So every file that included kas.h
  failed under `-Werror` with "KAS_H redefined".
- The guard is now `KAS_KAS_H`. Nothing else in kas.h changed. scene.h is untouched.

## What exists

| file | what |
|---|---|
| `core/draw.h`, `core/draw.c` | Raster on the 800x480 MSB-first buffer. Pixel set, clear and get. Lines: Bresenham with clipping, dashed, thick, tapered. Rectangles, filled or not. Circles, discs, ellipses, arcs. Even-odd polygon fill and convex hull. Patterns: grey (Bayer 8x8, 0..64), concrete, frost (0..24), water, shadow hatch, dark, tile, mesh and stripes, each also usable ink-only. Whole-frame passes: invert, dim to night (`kas_dim`), dim around a lamp (`kas_dim_pool`), ghost (the last frame), glass-lens mask. Also integer sin, cos, sqrt and a hash. |
| `core/font.h`, `core/font.c` | 6x10 cell bitmap font, all printable ASCII. Curly quotes, dashes and the ellipsis fold to ASCII. Styles: plain, hand (jittered, for pages) and stencil (bridged, for room stamps). At 2x a line is 12 px a character, so 42 characters are 504 px and two lines fit the lower third. 1x is for stamps. |
| `core/scene.c` | `kas_scene_render`. A small pinhole camera in centimetres (yaw only, shift lens: walls stay upright) with near-plane clipping, then hand-ordered painting. Each place has a room, a camera, furniture, and anchors for the stamp, tallies, glass, lamp, tap, peg and her spots by pose. |
| `core/render.h` | Two helpers beyond scene.h: `kas_scene_spot(place, view, pose, &x, &y)` gives the renderer's own foot spot, and `kas_scene_stamp(place)` gives the default "B2-01".."B2-16". |
| `test/render_dump.c` | Renders 88 scenes to PBM in `/tmp/claude-0/s/733830108564/scratchpad/work/council_tmp/render/`, prints ink, and fails on a blank frame. |

## How it reads (frames looked at)

- **The sixteen places**, V_STAND from a high corner, each easy to tell apart:
  - Wake Room: bench, drain, locker.
  - The Round: curved corridor with numbered doors.
  - Cold Lock: vault wheel, coats on pegs, grating.
  - Berth Hall: capsules, open lids, hers ajar, frost.
  - Tag Wall: HELD / RELEASED board.
  - Watch Desk: desk, book, glass.
  - Wake Ward: cots, card on the wall.
  - Stores: racks, tins, ledger on a lectern.
  - Wash Room: trough with water and tap, bench, towel hook.
  - Lockers: open and shut lockers, bench.
  - Lamp Room: a drum of glass rods fanning into dark walls, one lit. It changes with her_x, tally_count and pose.
  - Brine Gallery: fourteen numbered valve stations, grated drain.
  - Parts Cage: mesh, shelves of parts.
  - Stair Head: railed well, ten steps down to the ice plug with the tool bag frozen in, a pool once thawed.
  - Trunk Door: riveted bulkhead, porthole showing a stair.
  - Duct Mouth: floor grille, warm-air marks, arrow.
- **The stamp** is stencilled on a wall plate in the picture, sized by depth, never an overlay.
- **V_FAR** is a fixed zoom on the place's focus seen through a rounded glass mask. It does not follow her.
- **V_NEAR** is closer. The Wash Room has its own near glass set in the tiles above the trough, looking back across it. She is large and cut at the trough rim, with the water in front of her.
- **V_DOOR** shows the wash-room door with louvres, light spilling under it, a coat on the peg (FX_COAT_PEG), boots, and steam wisps from the louvres (FX_STEAM).
- **Her**:
  - A plain silhouette: tapered strokes with a white halo, a head and hair. A blank face oval appears only when she faces the glass.
  - Dress changes only the outline bulk: coat, work, under, none.
  - Scale comes from depth, so she is small far and large near.
  - Every pose was checked in far and near:
    - stand, walk, sit, reach;
    - lie on the seat or bed;
    - crouch, a kneel leaning to the work;
    - pause, risen to her knees with a hand stopped;
    - turned, facing the glass with a hand coming up;
    - covered, back to the glass, wrapped.
  - Kneeling with her back to the glass read as "standing short", so it is drawn three-quarter.
- **FX marks**:
  - steam wisps;
  - cloth weave over the whole frame;
  - salt cup by the door;
  - lamp glow;
  - her tallies (gates of five) and the other tallies (struck sixes, 26 of them), scratched along the wall;
  - chalk ring, cross and arrow;
  - running water with a splash;
  - lit glass with rays;
  - an inverted flash.
- **Night** dims the room with a Bayer dither. With FX_LAMP_LIT, a pool of light falls around her lamp.
- **V_DARK** is the room almost black. **V_LAST** is the room as a hatched ghost, with the caption as plain black text.
- **The caption** is white on a black bar at the bottom: up to two lines of 42, wrapped at spaces.
- **V_BOOK** is the watch book or ledger as a page of hand-lettered ruled lines. The Wake Ward and Tag Wall show a pinned card instead.

## Rules held

- **No body drawn.**
  - She is strokes and a blank head. No features, no anatomy.
  - Private frames exist only as the core's art_slot phrase.
  - The renderer never draws her in V_STAND, V_DARK or V_LAST when dress is DRESS_NONE. This is a second lock behind the core's own rule that nothing private goes on the stand.
- **Freestanding C11** (stdint.h and stddef.h only), integer only, no malloc, no mutable globals (only const tables), deterministic (a hash, no PRNG state).

## Builds and tests

```
cc -std=c11 -Wall -Wextra -Werror -O2 -Icore core/draw.c core/font.c core/scene.c test/render_dump.c -o render_dump
./render_dump /tmp/claude-0/s/733830108564/scratchpad/work/council_tmp/render   # exit 0, 88 frames, none blank
clang --target=wasm32 -nostdlib -ffreestanding -O2 -std=c11 -Wall -Wextra -Werror -c core/{draw,font,scene}.c   # OK
llvm-nm -u draw.o font.o scene.o   # only __stack_pointer and our own kas_* symbols: no memset/memcpy
```

- gcc 13 and clang 18 both build the renderer natively with `-pedantic` too.
- The core builder's Makefile tests both pass:
  - `test_core`, the core with the stub renderer: "all core tests passed (1890 renders)";
  - `smoke_core`, the core with this renderer: "three days with the real renderer, 69 frames drawn, none blank".
- A scratch copy of the smoke test that saves every frame showed the integrated frames reading correctly: the camp, sleeping with the lamp, the stand, the door with steam and coat, the far and near wash-room glass.

## Ink budget (zlib level 9 of the 48000-byte frame)

- **Place stands, every place in V_STAND:** 4.3 to 9.8 KB, except Stores at 10.5 KB.
- **Wash Room:**
  - far glass, every pose: 9.2 to 9.7 KB;
  - near glass: 7.2 to 9.5 KB;
  - door: 3.5 to 5.8 KB.
- **Other frames:**
  - night: 2.7 to 7.9 KB;
  - book and card: 1.6 to 3.6 KB;
  - caption: 9.4 KB;
  - dark: 3.3 KB;
  - last: 5.9 KB.
- **Over 10 KB:**
  - Stores stand: 10.5 KB;
  - near Berth Hall: 11.6 KB;
  - near Parts Cage: 10.4 KB.
- **What costs:**
  - The cost is mostly the count of long thin lines (formwork, joints, shelves) and the dithered fringe of the glass mask.
  - Concrete pores are cheap: halving them saved about 150 B.

## Open

- **Her position from the core.** `her.c` sends fixed screen spots per place from `berths.c`, for example (300, 410) in the Wake Room, and (400, 470) in near views.
  - The renderer honours them for standing poses, as scene.h says.
  - Sitting, lying, crouching and pausing always go on the renderer's own anchors (seat, bed, trough), because only the renderer knows where those are drawn. render.h documents this.
  - With the core's spots, standing figures land near the camera and are large, for example in front of the Tag Wall board.
  - Sending her_x = her_y = 0, or the values from `kas_scene_spot`, puts her where the art expects her.
- **Over budget:** Stores, near Berth Hall and near Parts Cage are 0.4 to 1.6 KB over 10 KB. They could lose formwork tie dots or use a plainer lens fringe.
- **LIE in the Wash Room near glass** lies on the bench at the right edge of the frame and is mostly cut off. It is an odd pose there anyway.
- **Stamps on far walls** (Berth Hall, Stores) are drawn at 1x and are small, though legible.
- **Placeholder art.** The figure is a plain silhouette by design. The art is for telling places and poses apart, not final plates.
