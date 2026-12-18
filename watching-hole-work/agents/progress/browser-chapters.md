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
