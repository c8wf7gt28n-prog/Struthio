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
