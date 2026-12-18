# browser-chapters agent progress (saved periodically to survive resets)
Area: per-chapter browser modules in browser/ other than game.js
## Status
- [start] fresh. Listing browser/ and reading game.js registration pattern.
## Findings so far
(none yet)
- [07:2x] Built game_full.js (bundle order) + analysis.json (eslint-scope). No duplicate top-level decls, no implicit globals.
  Module-level mutable state only in: night(atLock) compact(deepPost) hours(hourBearing,watch*) duty(nightLens,nightCamera)
  house(housePlanner) address(bridgeMap) ferry(waterMap,seaTarget) table(palm,palmClick). Everything else rebuilds from read() per open.
  Cross-module writes to game state: night/compact/hours/house set point/waypoint; strata/keeps/album set tab/mapPast/pastBell.
- [07:3x] Read: game.js, shell.html, bundle.js, night, compact, layers(Loupe), strata, hours, visits, weather.
  Candidates:
  * side-panel <details> (hours fieldBook/treeBook, visits cupKeepsakes) recreated closed on every drawUI -> lose open state (strata ledger remembers via `rows`). verify in browser.
  * hours.js:61-63 module-level capture listeners on document click/keydown stop the watch on ANY interaction (by design?).
  * strata "Open in History"/keeps/album set tab="past" directly (bypass select()) - check stale bellLook/survey/transcript/waterMap.
  * Dialog chaining idiom popup.addEventListener("close",fn,{once:true});popup.close() repeated in ~17 modules; if popup not open, listener lingers -> ghost open later. check years.js:21, inner.js:116.
  * postTab() double drawUI (select()+drawUI()).
- [07:4x] Read: life, years, inner, album, land(openPlace), duty, ferry, table, six(compareRoom), address.
  Candidates:
  * duty.js:62 nightPref <select> onchange -> go(808+k): only select that COMMITS A TURN on change; keyboard arrow on closed select fires change -> records a turn + drawUI destroys select (focus lost). verify w/ Playwright (Night Rounds sample).
  * go() from inside reader dialogs (land apply(), years play(), inner act()) calls select("scene") -> underlying tab silently switches from Map to Room.
  * ferry.js:103-104 cabins: aria-label "Cabin i" hides visible "× i" (tried) state.
  * six.js:93 compareRoom canvas has aria-label but no role=img (others set role=img). check main pattern.
  * openPlace/openCity/openRoute/openDistrict/openRounds lack shutter guard (f(2048)||read(154)) unlike other readers; entry points guard. land apply() re-opens after go() even if shutter closed -> stats/voice shown w/ "Shutter closed" picture. verify if reachable.
  * whole-dialog re-render on each click (inner show(), years show(), land address()) destroys focused button -> keyboard focus lost (a11y). verify.
  * openBridges/postTab double drawUI.
- [07:5x] PLAYWRIGHT VERIFIED (probe1.js, shipped HTML, read-only):
  A) #lifeChoices <details> open -> click Shelter (cmd 755) -> turn 210->211 and details re-created CLOSED. CONFIRMED.
  B) Night Rounds sample: focus #nightPref, ArrowDown -> turn 212->213 recorded "Explore", activeElement=BODY (focus lost); 2nd ArrowDown no-op. CONFIRMED.
  Read also: footsteps(fork-safe release pattern), fork(2nd wasm instance, hardcoded 345*48000 plates), mind/chimes/thread/tin/mouse heads, house, cuts, gates openGates.
  New candidate: cuts.js:7 fixed=read(4)!==read(5) lacks tab!=="past" (others use live=tab!=="past"&&read(4)===read(5)) -> in History at latest turn, Seventeenth-light cut buttons enabled; go() records + leaves History. verify (probe E).
- [08:0x] PLAYWRIGHT VERIFIED (probe2.js):
  C) Inner Life: focus #ilWire + Enter -> activeElement BODY; next Tab -> #ilTable (dialog start). Long Years #yrTab1 same. CONFIRMED focus loss on in-dialog re-render.
  D) Watershed: Map tab -> #worldPlace -> #wellTick803 (+15 min): turn 211->212 and tab switches map->scene behind open dialog; after close user is on Room. CONFIRMED.
  E) A sky indoors: History tab at cursor 211/211 -> #tinKey (Seventeenth light): 16/16 .dieOption enabled, no "Return to Live" note; clicking records turn 212 and exits History. CONFIRMED (cuts.js:7 lacks tab check).
- [08:1x] Perf probe (probe3.js) on 10,724-turn "long way" tape: api.recall 0.3-8ms, full recall sweep 24ms, drawUI 8.8ms,
  strata indexing 260ms, album 34ms, keeps 43ms, gates 14ms, History tab 108ms. => no perf problem in readers; double drawUI ~9ms nit.
  a11y: canvases with aria-label but no role=img: land.js:66,136 six.js:91 thread.js:22 weather.js:87 (others use role=img).
- [08:2x] Direct History entries bypass select(): album.js:269 keeps.js:318 strata.js:112 game.js:628 -> only tab-scoped transient flags stale (bellLook/survey/transcript/atLock/waterMap/bridgeMap) => maintainability note, not visible bug.
  Keyboard conventions: Arrow/Home/End handlers in album, city, district, footsteps, house, keeps, layers, mouse, paths, rounds, strata, table, years (each its own keys(); rounds guards input/select targets).
  NEXT: skim sky/year_cards/watch_notes/letters/life_lines/place_voice/round_voice/association; check fork 345*48000 vs plates size; then StructuredOutput.
- [08:3x] fork.js 345*48000 == assets/ink.pak (16,560,000) == game.h INK_SIZE; constant duplicated in tests/parity.js, tools/plates.js, tools/year_print.js => not a live bug (downgrade).
  tests: tests/duty.js:44 selectOption("#nightPref","2") expects immediate commit (r293==2) -> any nightPref fix must update test.
  tests/cuts.js:24 clicks '#tinDesk summary' once; tests/hours.js:83 '#treeBook summary' once -> persisting <details> open state is test-compatible.
  PROBE4 CONFIRMED: shared #popup dialog (shell.html:59) has empty accessible name (AX name ""), no aria-labelledby -> every chapter reader opens unnamed. Fix: aria-labelledby="dtitle".
  sky.js: RAF loop guarded by intact() + stop on close; robust.
- [08:4x] PROBE5/6/7 CONFIRMED queued-close race (city.js:528 comment): album opened while previous dialog's close event still queued -> album's {once:true} close handler (album.js:291) runs immediately, removes keydown -> ArrowLeft dead.
  probe5 synthetic popup.close();openAlbum(): 39->39 (control 39->38). probe6 real keys Escape+Enter concurrently on #album: 8/8 reopened albums keyboard-dead. probe7 awaited keys: works (39->38).
  Same exposure: strata.js:368 (keydown+pause), inner.js:359, years.js:197 (stop), weather.js:397, thread.js:125, sky.js:419, paths.js:358 (ResizeObserver), layers.js:153 (guarded, benign), fork.js:91 dispose.
  Robust pattern exists: city.js:530/district.js:583 `if(popup.open&&layout.isConnected)return;` and footsteps/mouse/rounds/chimes release().
  Sliders without aria-valuetext: inner.js:290 #ilScrub, land.js:81, six.js:94, thread.js:17 #thTime, years.js:109 #yrSeek (others set it).
  thread.js:106 local function go(n) shadows global go(cmd) (maintainability).
- [08:5x] probe8: Watershed +15min x400 never closed shutter -> land/city/district/paths/rounds missing shutter guard NOT reachable here (open question only).
  Per-module readout/api/cmd table computed (node one-liner). Direct api.play only in sample starts (then resume()) and walking loops (night.js:47, house.js:61; both store()).
  fork twin WASM is per-dialog, disposed on close (by design).
  NEXT: StructuredOutput.
- [09:0x] All evidence re-quoted; calling StructuredOutput now (10 opportunities, 5 Playwright-verified + dialog-name + race).
