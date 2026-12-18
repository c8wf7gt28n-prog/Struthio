# Rulings review of the Berths proof

Reviewer: rulings. 15 December 2026. I changed nothing in the build. I checked the code against BUILD.md, the
lead's rulings (the look section, F12, F17, F21, F22), ruling 6 and spec/day_one.md. I drove
`sim/dist/index.html` in headless Chromium and ran native probes.

Evidence is under `/tmp/claude-0/s/733830108564/scratchpad/rev/`:
- `review.c`: native probes A to O;
- `drive.js` and `beat.js`: Playwright drives of the page;
- `sheet.c`: renders the plates;
- `shots/R01..R13*.png`, `shots/B_near_*.png`, `sheet_places.png`, `sheet_wash.png`: the frames.

The sim wasm is byte-identical to a fresh build. `kas.h` and `scene.h` are unchanged against HEAD.

## What works as ruled

- **Lift, flash, tick.** Lift shows the door with the coat on the peg (R02). With the thumb held, the glass
  blinks between the door and its inverse for 3.1 s. Then one tick, then the far glass (R03). Let go at 2.9 s:
  no tick.
- **Far, near, release, put down.** Far, then near, each with its own flash and tick. Thumb off: the door. Put
  down: the door for 10 s, then a full cleanse to the stand (R10, R11). At her hour the stand shows her empty
  camp with steam (R01). The renderer will not draw an unclothed figure on the stand (scene.c:2188).
- **First night.** Begun at 08:00, 15:00 or 20:30, she washes unclothed at the trough at 21:03 on night one
  (probe A). The near glass shows it (R05).
- **The warning beat.** It is visible: about 9,000 pixels change on the near glass, about 3,000 on the far. A
  let-go on the beat writes the look (54 s) and no catch.
- **Haunting before lit day 21.** A catch never moves her to "knows" (her.c:459, 469). After the first catch:
  "Who's there?", the peg empty, salt by the door next morning. The decoy's tells (empty peg, far glass first)
  are fair.
- **Content limits.** She is a stroke silhouette with a blank face. Dress changes only the bulk values
  (scene.c:694). Every art_slot is one plain, non-explicit phrase (berths.c:195-230). A grep of every string and
  comment found nothing explicit.
- **Places.** All sixteen stand plates can be told apart (`sheet_places.png`). The night camp is dark and
  haunted (`stand_sleep.png`).

## Must fix

1. **A lean ticks.**
   - look.c:297 ticks on every glass.
   - In the page, a lean on the Wake Ward card took the tick count from 2 to 3 with no record entry (R12).
   - Ruling: day_one says "Leaning in on a page is always silent"; the tick means a look has been written.
   - Fix: tick only when `look_priv`.
2. **The tell is too short.**
   - look.c:49-50 gives 1.5 to 3.0 s, counted from the step that asks for the pause.
   - Measured 1.55 to 3.0 s (probe C). In the page the turn came 2.3 to 2.6 s after the pause finished drawing.
   - Ruling: day_one says the tell holds five seconds from the moment it finishes drawing.
3. **The catch is not covered.**
   - POSE_TURNED keeps DRESS_NONE (her.c:859-863), in 40 of 40 catches (probe D).
   - The renderer wraps cloth only on POSE_COVERED (scene.c:741). R07 is a bare silhouette.
   - The art slot reads "a cloth held to her chest", the chest-only wording the line reviewer rejected.
   - After the first catch, her tell is still unclothed (probe D2).
   - Ruling: day_one says "covered" means the cloth from chest to thigh, and after the first catch the tell is
     the cloth.
4. **An evening start loses night one.**
   - Begun at 21:30, she first washes the next evening. Begun at 22:00 or 23:30, the third evening (probe A).
   - The reason: day 1's walk money is spent, so she cannot enter the not-yet-visited Wash Room (her.c:306).
   - Ruling 6 and day_one: half an hour after she wakes if the named hour has passed, and a purse that pays the
     first three evenings.
5. **A knock count is written unsaid.**
   - look.c:315 writes KAS_REC_KNOCK (and may call `her_told`), but drawing "Two." is optional.
   - Probe E: question shown, slab put down in a dark room, two knocks. The record grows from 28 to 29, with 0
     redraws and `line_shown` 0.
   - Ruling: F6 and day_one, she says every knock count back before it is written.
6. **The record holds seconds nobody sensed.**
   - In the page: a far look held about 2 s, the page closed, reopened 20 s later. The entry written is "far,
     22 s", stamped with the reopen time.
   - Cause: `ms - glass_ms` is measured across the gap (look.c:164, 450). A lid closed, or a power cut on the
     device, does the same, up to 255 s.
   - Fix: end the look at `clk.last_ms` and `last_unix`.
7. **The second catch reads as knowing.**
   - On lit day 2 she says "Ghosts are cold. This glass is warm." (probe D2). She is arguing that the presence is
     not a ghost.
   - The owner's-chair reviewer placed this line after day 21. Before day 21 she needs a ghost line.

## Should fix

- **Stills.** They come on the clock (her.c:204, every 4 minutes) and are not capped at five. Ruling item 3: on
  her own moves, never on a clock.
- **Lines per visit.** The first visit says three lines (R02, R03, R07). F12 and day_one allow at most one.
- **The let-go line.** Letting go on the tell gives no "Something ticked." (probe N). That line turns up days
  later, at a lean (R12).
- **Face-down line.** "The glass went dark at nine." follows a look in the same hour (probe M). The ruling is "No
  tick tonight.", and only with no look earlier that hour.
- **Counts that can be false.**
  - `nights_looked` counts looks at the bed too.
  - "Every tick is in my water hour" is said unchecked.
  - Every count should come from the record.
- **A private frame on the stand.** A life restored mid-look shows the private far-glass frame on the stand
  (R13). On the device it stays there while the power is off. On restore, cleanse first.
- **Energy.** day_one's purse, one protected look a night and the frosted door are not built. The lead should
  choose between BUILD.md and the F21 change.
- **Not built.** The tap's roar as cover.
- **The look of the place.** Day plates read clinical rather than cold, and stamps B2-04, B2-08, B2-11 and B2-13
  are tiny.

## Verdict

The spine of the look is right, nothing private reaches the stand in normal play, and the content limits hold.

It is not yet as ruled:
- a lean ticks;
- the tell is half its ruled length;
- the catch frame is not covered;
- an evening start loses night one;
- the record can hold a knock count she never said back, and seconds nobody sensed;
- her second catch line undercuts the haunting.
