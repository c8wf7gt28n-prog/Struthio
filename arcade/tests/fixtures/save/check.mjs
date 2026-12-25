// STRUTHIO · has the old game read what the new game writes. Run from anywhere:
//   node arcade/tests/fixtures/save/check.mjs
// written_by_rust.stored is a storage the Rust game left (tests/save_old_game.rs
// pins it byte for byte, and written_by_rust.tsv with it: seat, slot, tick, the
// digest of the state, and its digest FLOWN_ON ticks later). The old game's own
// code must restore each seat's run from it to that state, fly it on to the
// same digest, and find the high score where it always looked.
import { readFileSync } from 'node:fs';
import R from '../../../src/data/rules.mjs';
import { Game } from '../../../src/sim/game.mjs';
import * as CP from '../../../src/save/checkpoint.mjs';
import schema from '../../../src/save/save-schema.mjs';
import { digest } from '../../../src/core/canonical.mjs';
import { deskStorage } from '../../../src/app/desk.mjs';

const read = (name) => readFileSync(new URL(name, import.meta.url), 'utf8');
let failures = 0;
const check = (ok, m) => { if (!ok) { failures++; console.log('FAIL', m); } };
const FLOWN_ON = 2400;
const input = (t) => ({ left: t % 90 < 30, right: t % 90 > 60, flapEdge: t % 9 === 0, flapHeld: false, flapKind: 'STRAIGHT' });

const raw = CP.memoryStorage(Object.fromEntries(read('written_by_rust.stored').split('\n').filter(Boolean).map((l) => l.split('\t'))));
const seats = { web: raw, desk: deskStorage(raw) };
const rows = read('written_by_rust.tsv').trim().split('\n').map((l) => l.split('\t'));
check(rows.length === 2, 'a web run and a desk run');
// the other slot of the web run is still the old game's own save
const spared = JSON.parse(raw.getItem(CP.KEYS.B));
check(spared.payload.sim.tick === 3600, 'web: the save the old game left in slot B was spared');
for (const [seat, slot, tick, now, later] of rows) {
  const r = CP.restoreCheckpoint(seats[seat], schema);
  check(r.status === 'RESTORE' && r.slot === slot && !r.repairPointer, `${seat}: the old game restores slot ${slot} by its pointer (${r.status} ${r.slot} ${JSON.stringify(r.reasons || '')})`);
  if (r.status !== 'RESTORE') continue;
  const p = r.record.payload;
  check(String(p.sim.tick) === tick && digest(p) === now, `${seat}: the state at tick ${tick} is the one Rust saved`);
  const game = new Game(R, { state: structuredClone(p) });
  if (game.state.sim.shell === 'PAUSE') game.state.sim.shell = 'PLAY';
  for (let t = p.sim.tick; t < p.sim.tick + FLOWN_ON; t++) game.tick(input(t));
  check(digest(game.payload()) === later, `${seat}: ${FLOWN_ON} ticks on, the old game and the new are in the same state`);
  // the old game saves over it, and still reads its own save
  const w = CP.writeCheckpoint(seats[seat], schema, game.payload());
  check(w.committed && w.slot !== slot && CP.restoreCheckpoint(seats[seat], schema).record.payload.sim.tick === p.sim.tick + FLOWN_ON, `${seat}: the old game saves on in the other slot`);
}
// records: read as session.mjs reads them (JSON.parse, then .best)
const best = JSON.parse(raw.getItem(CP.KEYS.RECORDS)).best;
check(best && best.score === 61500 && best.round >= 1 && typeof best.kills === 'number' && typeof best.deaths === 'number' && /^STRUTHIO-ARCADE-/.test(best.build) && best.date === '2026-12-25', `the old game finds the new high score (${JSON.stringify(best)})`);
check(seats.desk.getItem(CP.KEYS.RECORDS) === raw.getItem(CP.KEYS.RECORDS), 'desk mode reads the same records');
check(!raw.getItem(CP.KEYS.WARNING), 'no save warning is left for the old game to show');
console.log(failures ? `SAVE CHECK FAILURES: ${failures}` : 'save check: the old game reads everything the new game wrote');
process.exitCode = failures ? 1 : 0;
