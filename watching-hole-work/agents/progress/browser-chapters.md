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
