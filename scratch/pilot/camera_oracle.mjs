// Replays the recorded golden flights in the JavaScript game and fingerprints
// what its TowerCamera shows: every tick, and at a ragged frame cadence.
import fs from 'node:fs';
import path from 'node:path';
import { createHash } from 'node:crypto';
const arcade = process.argv[2];
const R = (await import(path.join(arcade, 'src/data/rules.mjs'))).default;
const { Game } = await import(path.join(arcade, 'src/sim/game.mjs'));
const { TowerCamera, towerProfile, withCamera, projectY, projectAnchoredY } = await import(path.join(arcade, 'src/render/camera.mjs'));
const KINDS = ['LEGACY', 'LEFT', 'RIGHT', 'STRAIGHT'];
const input = (b) => ({
  left: !!(b & 1), right: !!(b & 2), flapEdge: !!(b & 4), flapKind: (b & 4) ? KINDS[(b >> 3) & 3] : null,
  chordEdge: !!(b & 32), flapHeld: false, dartEdge: !!(b & 64), dartSide: (b & 64) ? ((b & 128) ? 'RIGHT' : 'LEFT') : null,
});
const GAPS = [1, 1, 2, 1, 3, 6, 1, 0, 4, 9];
const sha = (text) => createHash('sha256').update(text).digest('hex');
for (const name of ['climb', 'mortal', 'wild', 'wild_mortal']) {
  const frames = fs.readFileSync(path.join(arcade, `tests/golden/${name}.frames`));
  const chainLines = fs.readFileSync(path.join(arcade, `tests/golden/${name}.chain`), 'utf8').trim().split('\n');
  const seed = Number(chainLines[0].split(' ').pop()), shielded = chainLines[1].split(' ').pop() === '1';
  const g = new Game(R, { seed }); g.start();
  const s = g.state;
  const everyTick = new TowerCamera(), ragged = new TowerCamera();
  const tops = [], targets = [], raggedTops = [], centred = [], progress = [];
  let nextLook = 0, gap = 0;
  for (let t = 0; t < frames.length; t++) {
    if (shielded) { if (s.sim.lives < 3) s.sim.lives = 3; if (s.player.invulnerableTicks < 2) s.player.invulnerableTicks = 2; }
    g.tick(input(frames[t]));
    const view = everyTick.resolve(s);
    tops.push(view.cameraTop); targets.push(view.cameraTarget);
    centred.push(towerProfile(s).targetTop);
    progress.push(Math.round((1 - view.backgroundProgress) * 1152) + ':' + Math.round((1 - view.backgroundProgress) * 1536));
    while (nextLook <= t) {
      raggedTops.push(ragged.resolve(s).cameraTop);
      nextLook += GAPS[gap++ % GAPS.length];
    }
  }
  if (g.chain !== chainLines[chainLines.length - 1]) throw new Error(`${name}: the replay does not match its golden chain`);
  console.log(name, 'seed', seed, 'shielded', shielded, 'ticks', frames.length);
  const byTheTick = tops.map((top, i) => `${top} ${centred[i]} ${progress[i].replace(':', ' ')}\n`).join('');
  console.log('  by_the_tick ', sha(byTheTick));
  console.log('  by_the_frame', sha(raggedTops.map((top) => `${top}\n`).join('')), raggedTops.length);
  console.log('  targets', sha(targets.join(',')));
  console.log('  range  ', Math.min(...tops), Math.max(...tops), 'samples', [0, 1, 100, 1000, 5000, 10000].map((i) => tops[i]).join(' '));
  fs.writeFileSync(path.join(path.dirname(process.argv[1]), `camera_${name}.tops`), tops.join('\n') + '\n');
  fs.writeFileSync(path.join(path.dirname(process.argv[1]), `camera_${name}.ragged`), raggedTops.join('\n') + '\n');
}
// the projection helpers, at a spread of places
const view = withCamera({ scaleY: 2, baseY: 0, bounds: { bottom: 336, top: -2352 } }, -1000);
console.log('projectY', [336, 0, -500, -1176].map((y) => projectY(view, y)).join(' '));
console.log('anchored', [311, 0, -500].map((y) => projectAnchoredY(view, y, 25)).join(' '));
