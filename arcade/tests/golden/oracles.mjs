// STRUTHIO · two small oracles, asked of the old game's rules and written
// down for arcade/tests/joust_rules.rs and arcade/tests/tower_layout.rs.
//
//     node arcade/tests/golden/oracles.mjs       (rewrites joust.txt and layout.txt beside it)
//
// joust.txt: one contact between the player and a rival, as tests/rules.mjs
// stages it, for every pairing of sideways speed, climbing speed and height.
//     vx vy WWW..CC..LLL     the outcome with the rival 12 px lower, 11 px lower, ...
//                            up to 12 px higher: Win, Lose, Clash or None
// layout.txt: what tests/tower-report.mjs finds with the islands where they
// are after 0, 85, 170 and 255 ticks.
//     at 85                  the tick
//     hop 3 7 2              from island 3 a flight lands on island 7, with 2 flaps at the least
//     ring S4.2 1            ring 2 of set 4 is taken with 1 flap at the least (GOLD: the gold ring)
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import R from '../../src/data/rules.mjs';
import { Game } from '../../src/sim/game.mjs';
import * as T from '../../src/sim/tower.mjs';
import { analyze } from '../tower-layout.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const EMPTY = { left: false, right: false, flapEdge: false, flapHeld: false };

// tests/rules.mjs, word for word.
function contact({ vx, vy, rivalAbovePx }) {
  const g = new Game(R, { seed: 9 }); g.start();
  const s = g.state;
  for (let i = 0; i < 5; i++) g.tick(EMPTY);
  s.actors = [];
  Object.assign(s.player, { x: 120 * 256, y: 100 * 256, vx, vy, groundedPlatformId: null, invulnerableTicks: 0 });
  s.actors.push({ id: 99, kind: 'RIVAL', class: 'HUNTER', ghost: 'BLINKY', tier: 1, lifecycle: 'MOUNTED',
    x: 120 * 256, y: (100 - rivalAbovePx) * 256, vx: 0, vy: vy, facing: -1, phase: 0, timer: 0, rngDraws: 0, joustAwarded: false });
  const r = g.tick(EMPTY);
  return r.events.find((e) => e.type === 'JOUST_WIN') ? 'W' : r.events.find((e) => e.type === 'PLAYER_DEATH') ? 'L' : r.events.find((e) => e.type === 'JOUST_CLASH') ? 'C' : 'N';
}
const SPEEDS = [-300, -27, -26, -25, 0, 25, 26, 27, 300], CLIMBS = [-400, -22, -21, -20, 0, 200];
const joust = [];
for (const vx of SPEEDS) for (const vy of CLIMBS) {
  let row = '';
  for (let rivalAbovePx = -12; rivalAbovePx <= 12; rivalAbovePx++) row += contact({ vx, vy, rivalAbovePx });
  joust.push(`${vx} ${vy} ${row}`);
}
fs.writeFileSync(path.join(here, 'joust.txt'), joust.join('\n') + '\n');

const rings = [];
T.RING_SETS.forEach((set, si) => set.forEach((r) => rings.push({ ...r, key: `S${si + 1}.${r.order}` })));
rings.push({ ...T.GOLD_RING, key: 'GOLD' });
const layout = [];
for (const phase of [0, 85, 170, 255]) {
  const { edges, ringBest } = analyze(rings, { phases: [phase] });
  layout.push(`at ${phase}`);
  for (const [from, hops] of [...edges].sort(([a], [b]) => a - b)) for (const [to, flaps] of [...hops].sort(([a], [b]) => a - b)) layout.push(`hop ${from} ${to} ${flaps}`);
  for (const ring of rings) if (ringBest.has(ring.key)) layout.push(`ring ${ring.key} ${ringBest.get(ring.key).flaps}`);
}
fs.writeFileSync(path.join(here, 'layout.txt'), layout.join('\n') + '\n');
console.log(`joust.txt: ${joust.length} rows; layout.txt: ${layout.length} lines`);
