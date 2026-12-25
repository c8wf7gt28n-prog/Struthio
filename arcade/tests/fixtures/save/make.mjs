// STRUTHIO · writes real saves with the old game's own code, for the Rust
// reader to prove itself on (tests/save_old_game.rs). Run from anywhere:
//   node arcade/tests/fixtures/save/make.mjs
// Each NAME.stored holds what the old game left in storage at some moment, one
// "key<TAB>value" a line. expected.tsv says what each must be read as:
//   name  seat  status  slot  tick  digest-of-the-state  digest-after-FLOWN_ON-more-ticks
// (the digest is the old game's: SHA-256 of the state in canonical JSON; a run
// saved on the pause screen is resumed before it is flown on, as the old game did)
import { writeFileSync } from 'node:fs';
import R from '../../../src/data/rules.mjs';
import { Game } from '../../../src/sim/game.mjs';
import * as CP from '../../../src/save/checkpoint.mjs';
import schema from '../../../src/save/save-schema.mjs';
import { digest, checkpointChecksum } from '../../../src/core/canonical.mjs';
import { startPaused, deskStorage } from '../../../src/app/desk.mjs';

const here = new URL('.', import.meta.url);
const input = (t) => ({ left: t % 90 < 30, right: t % 90 > 60, flapEdge: t % 9 === 0, flapHeld: false, flapKind: 'STRAIGHT' });
const expected = [];
const FLOWN_ON = 2400;
function flownOn(payload) {
  const game = new Game(R, { state: structuredClone(payload) });
  if (game.state.sim.shell === 'PAUSE') game.state.sim.shell = 'PLAY';
  for (let t = payload.sim.tick; t < payload.sim.tick + FLOWN_ON; t++) game.tick(input(t));
  return digest(game.payload());
}
function keep(name, store, seats) {
  const lines = store.keys().sort().map((k) => `${k}\t${store.getItem(k)}\n`);
  if (lines.some((l) => l.split('\t').length !== 2 || l.indexOf('\n') !== l.length - 1)) throw new Error(`${name}: a value holds a tab or a newline`);
  writeFileSync(new URL(`${name}.stored`, here), lines.join(''));
  for (const [seat, view, payloadFix] of seats) {
    const r = CP.restoreCheckpoint(view, schema);
    const payload = r.record && (payloadFix ? payloadFix(structuredClone(r.record.payload)) : r.record.payload);
    expected.push([name, seat, r.status, r.slot ?? '-', ...(payload ? [payload.sim.tick, digest(payload), flownOn(payload)] : ['-', '-', '-'])].join('\t'));
  }
}
const web = (store) => [['web', store]];
const save = (store, game) => { const w = CP.writeCheckpoint(store, schema, game.payload()); if (!w.committed) throw new Error(`not committed: ${w.reason}`); return w; };
const fly = (game, from, to) => { for (let t = from; t < to; t++) game.tick(input(t)); };
const sign = (record) => JSON.stringify({ ...record, checksum: checkpointChecksum(record) });

// 1. a run just begun: the one save the old game makes at NEW RUN
let g = new Game(R, { seed: 7 }); g.start();
let store = CP.memoryStorage();
save(store, g);
keep('new_run', store, web(store));

// 2. mid-climb: two saves, so both slots are full and the pointer names B; and the old best score
g = new Game(R, { seed: 5 }); g.start();
store = CP.memoryStorage();
fly(g, 0, 3000); save(store, g);
fly(g, 3000, 3600); save(store, g);
store.setItem(CP.KEYS.RECORDS, JSON.stringify({ best: { score: 48250, round: 3, kills: 31, deaths: 4, build: 'STRUTHIO-ARCADE-1.9.0', date: '2026-11-02' } }));
keep('mid_climb', store, web(store));
const midClimb = Object.fromEntries(store.keys().map((k) => [k, store.getItem(k)]));

// 3. the same, three saves on: the pointer is back on A, and A is the newer
fly(g, 3600, 4800); save(store, g);
keep('third_save', store, web(store));

// 4. a write torn by a closing tab: slot A was being rewritten and is cut short; the pointer still names B
store = CP.memoryStorage(midClimb);
store.setItem(CP.KEYS.A, store.getItem(CP.KEYS.B).slice(0, 4000));
keep('torn_write', store, web(store));

// 5. the pointer lost: both slots are good, the later one wins
store = CP.memoryStorage(midClimb);
store.removeItem(CP.KEYS.ACTIVE);
keep('pointer_lost', store, web(store));

// 6. the pointed slot was tampered with (a better score): its checksum fails, the other slot is read
store = CP.memoryStorage(midClimb);
const cheat = JSON.parse(store.getItem(CP.KEYS.B)); cheat.payload.sim.score += 1000;
store.setItem(CP.KEYS.B, JSON.stringify(cheat));
keep('tampered', store, web(store));

// 7. junk in both slots, and a record that is another game's
store = CP.memoryStorage(midClimb);
store.setItem(CP.KEYS.A, '{"format":"struthio-arcade-save","version":1,"payload":{}}');
store.setItem(CP.KEYS.B, 'not json');
keep('junk', store, web(store));
store.setItem(CP.KEYS.A, JSON.stringify({ ...cheat, format: 'struthio-save' }));
keep('foreign', store, web(store));

// 8. a run flown to its end: the old game saves the GAMEOVER state too
g = new Game(R, { seed: 11 }); g.start();
store = CP.memoryStorage();
let t = 0;
while (g.state.sim.shell !== 'GAMEOVER' && t < 200000) { g.tick(input(t)); if (++t % 2000 === 0) save(store, g); }
if (g.state.sim.shell !== 'GAMEOVER') throw new Error('the run never ended');
save(store, g);
keep('game_over', store, web(store));

// 9. desk mode beside a web run: desk slots of their own, the records shared, a desk warning
store = CP.memoryStorage(midClimb);
const deskStore = deskStorage(store);
const desk = new Game(R, { seed: 7 }); startPaused(desk);
save(deskStore, desk);
keep('desk_start', store, [['web', store], ['desk', deskStore]]);
desk.state.sim.shell = 'PLAY';
fly(desk, 0, 1500); save(deskStore, desk);
deskStore.setItem(CP.KEYS.WARNING, 'SAVE NOT UPDATED');
keep('desk_flown', store, [['web', store], ['desk', deskStore]]);

// 10. a save from a build before the mercy rule and the joust flag: neither field is in it.
// The state it must be read as has no mercy shown (the old game played an absent mercy as 0).
store = CP.memoryStorage(midClimb);
const early = JSON.parse(store.getItem(CP.KEYS.B));
delete early.payload.tower.mercy;
for (const a of early.payload.actors) delete a.joustAwarded;
store.setItem(CP.KEYS.B, sign(early));
keep('early_build', store, [['web', store, (p) => { p.tower.mercy = 0; return p; }]]);

writeFileSync(new URL('expected.tsv', here), expected.join('\n') + '\n');
console.log(expected.join('\n'));
