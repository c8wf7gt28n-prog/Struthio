// STRUTHIO · the rules oracle. Flies the old game's rules (src/sim/*.mjs,
// unchanged) and writes down every run that arcade/tests/golden.rs replays
// through the Rust rules, digest for digest.
//
//     node arcade/tests/golden/record.mjs            (rewrites the files beside it)
//     node arcade/tests/golden/record.mjs out each   (writes to out/, and every
//                                                     tick's digest to each/)
//
// A flight starts from a seed and is three files:
//     name.frames   one byte a tick (sim::Input::from_byte reads it)
//     name.chain    "seed N", "shielded 0|1", then the digest chain's link
//                   after every 600 ticks and after the last
//     name.seen     what happened in it: "LABEL count" a line (see `label`)
// A shielded flight has its lives and its shimmer topped up before every
// tick: a device of the test, so that a bot can climb for ten rounds.
//
// A scene starts from a save, because some of the rules cannot be reached
// from a new run at all (the grid floor has no hole to the lava; no rival is
// ever SPAWNING). The save is one the old game wrote and read back itself
// (checkpoint.mjs, with its schema and checksum), after the state was
// arranged by hand. A scene is one file, scenes/name.txt:
//     save {...}        the record, exactly as the old game stored it
//     frames 00041c     the input bytes, in hex
//     chain 9f3a...     the digest chain's links, as for a flight
//     seen LABEL count  what happened in it
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import R from '../../src/data/rules.mjs';
import { Game } from '../../src/sim/game.mjs';
import * as T from '../../src/sim/tower.mjs';
import * as CP from '../../src/save/checkpoint.mjs';
import schema from '../../src/save/save-schema.mjs';
import { flights, scenes } from './runs.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const [out = here, each = null] = process.argv.slice(2);
const LINK_EVERY = 600;
const SHIMMER = 150;

const KINDS = [null, 'LEFT', 'RIGHT', 'STRAIGHT'];
export function inputOf(byte) {
  const flap = !!(byte & 4), dart = !!(byte & 64);
  return { left: !!(byte & 1), right: !!(byte & 2), flapEdge: flap, flapKind: flap ? KINDS[(byte >> 3) & 3] : null,
    chordEdge: !!(byte & 32), dartEdge: dart, dartSide: dart ? (byte & 128 ? 'RIGHT' : 'LEFT') : null };
}
export function byteOf(i) {
  return (i.left ? 1 : 0) | (i.right ? 2 : 0) | (i.flapEdge ? 4 : 0) | (Math.max(0, KINDS.indexOf(i.flapKind ?? null)) << 3)
    | (i.chordEdge ? 32 : 0) | (i.dartEdge ? 64 : 0) | (i.dartSide === 'RIGHT' ? 128 : 0);
}

// An event's label: its type, and the field that says which sort it is.
function label(e) {
  const sort = e.kind ?? e.cause ?? e.reason ?? e.side ?? (e.gold ? 'GOLD' : null);
  return sort ? `${e.type}:${sort}` : e.type;
}
// Turns of the rules that leave no event of their own, told from the state
// before and after a tick. golden.rs tells them the same way.
const MOMENTS = {
  '(a flap refused: the wing is empty)': (b, i, a, ev) => i.flapEdge && b.player.wing === 0 && b.player.flapCooldown <= 1
    && b.player.invulnerableTicks === 0 && b.tower.hold === 0 && b.sim.shell === 'PLAY' && !ev.some((e) => e.type === 'FLAP'),
  '(a rival left alone comes hunting)': (b) => b.sim.shell === 'PLAY'
    && b.actors.some((x) => x.lifecycle === 'MOUNTED' && x.timer >= R.sim.stallHuntTicks - 1 && x.phase >> 7 === 0),
  '(mercy keeps a rival away)': (b, i, a) => a.tower.mercy >= 3 && a.tower.go && a.tower.hold === 0 && a.tower.cooldown === 0
    && a.player.invulnerableTicks <= SHIMMER && a.sim.shell === 'PLAY' && a.actors.length === Math.max(2, T.towerRules(a.tower.round).cap - 1)
    && T.towerRules(a.tower.round).cap > 2,
  '(no room for an arrival)': (b, i, a) => b.tower.cooldown === 0 && a.tower.cooldown === 12,
  '(a score band passed with every life in hand)': (b, i, a, ev) => a.run.lifeBands > b.run.lifeBands && !ev.some((e) => e.type === 'EXTRA_LIFE'),
  '(a tick after the game is over)': (b) => b.sim.shell === 'GAMEOVER',
};

// Flies a game with `next(state, tick)` giving each tick's input byte (or
// null to stop), and returns everything a recording keeps.
function fly(game, next, { shielded = false, limit = 400000 } = {}) {
  const s = game.state, frames = [], links = [], digests = [], seen = new Map();
  const see = (what) => seen.set(what, (seen.get(what) ?? 0) + 1);
  for (let tick = 0; tick < limit; tick++) {
    if (shielded) { s.sim.lives = Math.max(s.sim.lives, 3); s.player.invulnerableTicks = Math.max(s.player.invulnerableTicks, 2); }
    const byte = next(s, tick);
    if (byte === null || byte === undefined) break;
    const input = inputOf(byte), before = structuredClone(s);
    const result = game.tick(input);
    const events = result.events.filter((e) => e.type !== 'ARENA_ACTIVATE');
    events.forEach((e) => see(label(e)));
    for (const [moment, told] of Object.entries(MOMENTS)) if (told(before, input, s, events)) see(moment);
    frames.push(byte); digests.push(result.digest);
    if (frames.length % LINK_EVERY === 0) links.push(game.chain);
  }
  links.push(game.chain);
  return { frames, links, digests, seen: [...seen].sort(([a], [b]) => (a < b ? -1 : 1)) };
}

function writeFlight({ name, seed, shielded = false, pilot, limit }) {
  const game = new Game(R, { seed }); game.start();
  const input = pilot();
  const run = fly(game, (s, tick) => { const i = input(s, T.towerContent(s), tick); return i === null ? null : byteOf(i); }, { shielded, limit });
  fs.writeFileSync(path.join(out, `${name}.frames`), Buffer.from(run.frames));
  fs.writeFileSync(path.join(out, `${name}.chain`), `seed ${seed}\nshielded ${shielded ? 1 : 0}\n${run.links.join('\n')}\n`);
  fs.writeFileSync(path.join(out, `${name}.seen`), run.seen.map(([what, count]) => `${what} ${count}\n`).join(''));
  report(name, run, game.state);
}

function writeScene({ name, seed = 3, arrange, frames }) {
  const fresh = new Game(R, { seed }); fresh.start();
  arrange(fresh.state);
  // Through the old game's own save and load, so that it is a save it accepts.
  const store = CP.memoryStorage();
  const written = CP.writeCheckpoint(store, schema, fresh.payload());
  const restored = CP.restoreCheckpoint(store, schema);
  if (!written.committed || restored.status !== 'RESTORE') throw new Error(`${name}: the old game refuses this save`);
  const game = new Game(R, { state: structuredClone(restored.record.payload) });
  const run = fly(game, (s, tick) => (tick < frames.length ? frames[tick] : null));
  const lines = [`save ${store.getItem(CP.KEYS[written.slot])}`, `frames ${Buffer.from(run.frames).toString('hex')}`,
    ...run.links.map((link) => `chain ${link}`), ...run.seen.map(([what, count]) => `seen ${what} ${count}`)];
  fs.mkdirSync(path.join(out, 'scenes'), { recursive: true });
  fs.writeFileSync(path.join(out, 'scenes', `${name}.txt`), lines.join('\n') + '\n');
  report(name, run, game.state);
}

function report(name, run, s) {
  if (each) { fs.mkdirSync(each, { recursive: true }); fs.writeFileSync(path.join(each, `${name}.each`), run.digests.join('\n') + '\n'); }
  console.log(`${name}: ${run.frames.length} ticks, round ${s.tower.round}, score ${s.sim.score}, ${s.sim.shell}`);
  console.log('   ' + run.seen.map(([what, count]) => `${what} ${count}`).join(', '));
}

if (import.meta.url === `file://${process.argv[1]}`) {
  const only = process.env.ONLY ? process.env.ONLY.split(',') : null;
  for (const flight of flights) if (!only || only.includes(flight.name)) writeFlight(flight);
  for (const scene of scenes) if (!only || only.includes(scene.name)) writeScene(scene);
}
