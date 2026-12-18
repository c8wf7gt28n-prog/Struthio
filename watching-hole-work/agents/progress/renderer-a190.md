# renderer agent (run wf_a190c43e-ef4, agent ad1393ab) progress
Saved periodically to survive usage resets. A second renderer agent (wf_827cba3b-ca4) writes
scratchpad/agents/renderer/notes.txt; this one keeps its scratch in scratchpad/agents/renderer/a190/.
## Status
- [07:20] start: orienting (file list, sizes, docs).
- [07:27] read render.c, section.c, folio.c, game.h, readout dispatch (game.c:687), layers.inc lens (gear&15).
  Notes: lens(readout 99) 1-4 cutaway,5-8 window plates (r 0/4 only; reset on any cmd game.c:466), 9-12 plates 297+, 13 hours plate.
  Candidates to verify: draw_section early return (r>=2048 || deep&&!mapped) leaves fb stale for callers that still return fb
  (frame 39-42, room() lens 1-4/13, life_frame, mouse_frame); window_frame returns 0 w/o drawing inside room().
  Plan: compile own probe harness in scratch (no make, no tree edits) against wh copy sources.
- [07:40] read engravings.inc (panel path, plate_tone, relief, transmission), draw.c, living_ink 1-540.
  Verified NON-issues: chime_swing negative isqrt unreachable (rain_at 0..3 -> |dx|<=12,|dy|<=7 < 23).
  Stale `day` fields when !day.active: all core uses guarded; mapped/lived imply life_on (hydro_allowed needs life_on) -> not reachable.
  Pinning: compare.c (13 modes live+reverse recall; parity.js native vs wasm); shipped panels/{256,512}/frames.json sha256
  per raster (release.py requires Panel-Press.html to embed index sha) -> ANY pixel change in bank tour needs bank regen.
  world_frames.js: 8192 distinct view_place rasters, also distinct below row 95; ink.js distinct counts 51/992/4608, 5651.
- [07:27 real] Built probe harness: scratch obj archive (agents/renderer/a190/obj/libwh.a, compiled from wh copy, no make) +
  probe1.c (sentinel-prefill detection of undrawn/partially drawn frames over modes 0-61 on all sample tapes). Running.
  Lens 13 (hours plate) paths: 712 requires r<512, mind_allowed requires room<512, hours_tick guarded -> deep&&!mapped stale path
  appears guarded; probe will confirm.
