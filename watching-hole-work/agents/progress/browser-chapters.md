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
