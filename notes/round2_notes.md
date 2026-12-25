# Round two: working notes (mine; not for the repository)

## Order of work
1. Round one lands (three workflows + props). Squash-merge each branch into claude/confident-hamilton-qxth4h,
   one commit per module, four checks after each. Send previews to the user.
2. Write the round-two stubs (frozen signatures) from the real round-one APIs + the final look book:
   view::world (World, Picture), view::sparks (effects), ui (Layout, Hud, Deck, Banner, Card, Film), game (Struthio).
3. Round two = BUILD ONLY, in parallel worktrees: sparks, ui, world, game (+ whatever else is independent).
   Then I integrate at once so a playable game exists early.
4. Round three on the integrated tree: verifiers per area (view look vs look book + speed; ui; game flows; page on phone
   sizes; audio cues), then editors. Then the adversarial whole-game review, speed proof, extras.
5. Retire the JS, README, built wasm, push. Publish a private playable artifact (artifacts allow own files by
   relative path and Pyodide runs there, so WebAssembly is allowed; no service worker; audio from a click only).

## Decisions made
- Frame: 768 wide. Always a HUD strip above the 1152-row playfield (never over it). The session picks the frame
  height from the viewport: tall phone -> up to 1664 with a wing deck below; otherwise 1152 + HUD rows, wing pads
  (touch only) laid translucent over the playfield's bottom corners at the old regions x3.
- World.tick(state, events, ghost) once per sim tick; World.draw(frame, top, picture) once per picture with a blend
  0..1 between the last two ticks (the old renderer's lerpPos). World.reset(state) on a new/restored/replayed State.
- Popups and effects belong to the world (world space). Banners, HUD, deck, menus are ui (screen space).
- ui::Card is one generic menu screen (heading, rows, chosen, note); the session owns the words, ui owns the looks.
  ui exposes the touch spots of a card so taps choose items.
- Loading is stepped (one sheet per frame call) with a drawn bar.
- 60 pictures a second at most, even on 120 Hz screens (as the old MIN_DRAW_MS).
- Music drive (low, high, beat, downbeat) = pure function of MusicAt seconds and 120 bpm (music.mjs visualState).
- A run continued from a save has no whole recording: it ranks for score but cannot become the ghost.
- Practice (after TAKE OVER): one Joust Mark, HUD says PRACTICE, no records, no best flight, no checkpoint.
- Daily tower: seed from the date flag; table rows carry a daily mark.
- Possible later: Buzz as a pattern; hit-stop of 3 ticks on a won joust (setting); altimeter line; class nameplates
  on first appearance; NEW BEST flash when the score passes the record mid-run.

## The shape of the new game (goes into the round-two briefs)
LOADING -> TITLE (attract behind) -> FLYING <-> PAUSED -> run ends -> LAST FLIGHT -> GAME OVER -> NEW RUN | TITLE
Side screens from TITLE and PAUSED: RECORDS, SETTINGS (SERVICE inside).

TITLE: the pilot flies a run behind the logo, dimmed. Menu: START (or CONTINUE . ROUND n, then NEW RUN), DAILY TOWER,
RECORDS, SETTINGS. Note line: HI n . ROUND r | NO RECORD YET | SAVE NOT UPDATED | SAVES ARE OFF: THIS BROWSER BLOCKS
STORAGE | SAVED RUN COULD NOT BE READ. START is chosen at first, so one press starts, as before. Idle 20 s: the menu
steps aside for the attract with PRESS START, then the ten-best table for 8 s, and round again.
Touch: tap an item; a wing moves, both wings accept. Keys: arrows/WASD move, Enter/Space accept. Pad: d-pad, A/Start.

FLYING: exactly the old game. Banners: ROUND n / FIND 6 RINGS / THEN THE GOLD RING AT THE MOON (until the player
moves); READY (respawn shimmer); EXTRA JOUST MARK (100 ticks); 6/6 . THE GOLD RING IS AT THE MOON (150);
ROUND n CLEAR (. NO LOSSES) (150) with EVERY RIVAL DESTROYED during the hold. Score popups: EGG gold, JOUST white,
RING cyan, big for an egg chain of 4+; at most 12; 48 ticks. New: the ghost; AHEAD/BEHIND YOUR BEST at round clear.
Desk mode (?desk): keys only, no title, a new run waits paused at tick 0 with the keys listed; game over offers
NEW RUN only; own save slots.

PAUSED (Esc, pad Start, blur, hidden, phone turned sideways): RESUME, SETTINGS, END RUN (to the title; the run stays
saved). Any flap resumes.

RUN ENDS: settle records first. LAST FLIGHT: film bars, the last ~8 s again, slowing into the end; FLAP TO TAKE OVER
(a second chance, not ranked); Esc/Enter skips. Then GAME OVER: FINAL n; NEW HIGH SCORE or HI n; REACHED ROUND r;
place in the ten best; NEW RUN, SHARE (keepsake picture: the tower with the path drawn up it), TITLE.

SETTINGS: SOUND 0-10, MUSIC 0-10, SCREEN SHAKE, FLASHES (FULL/REDUCED), SCANLINES, GHOST, VIBRATION, FULL SCREEN,
SERVICE (input test, sound test, picture test, frame time).
