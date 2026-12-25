// STRUTHIO ARCADE · LAST FLIGHT: a replayed flight is the same run, bit for
// bit; it can be taken over at any tick; and the effects never touch the sim.
import R from '../src/data/rules.mjs';
import { Game } from '../src/sim/game.mjs';
import { digest } from '../src/core/canonical.mjs';
import { FlightRecorder, replaySpeed, SEGMENT_TICKS, KEEP_SEGMENTS } from '../src/app/flight.mjs';
import { Fx } from '../src/render/fx.mjs';
let failures = 0;
const check = (ok, msg) => { console.log(`${ok ? 'PASS' : 'FAIL'} ${msg}`); if (!ok) failures++; };

// a careless flier: random wings, darts and rests, until GAME OVER
function fly(seed, maxTicks = 60000) {
  let r = seed;
  const rnd = () => ((r = (Math.imul(r, 1103515245) + 12345) >>> 0) / 4294967296);
  const g = new Game(R, { seed }), rec = new FlightRecorder();
  g.start();
  let dir = 0;
  for (let t = 0; t < maxTicks && g.state.sim.shell !== 'GAMEOVER'; t++) {
    if (rnd() < .04) dir = Math.floor(rnd() * 3) - 1;
    const flap = rnd() < .09, dart = rnd() < .012;
    const frame = { left: dir < 0, right: dir > 0, flapEdge: flap, flapHeld: false, flapKind: dir < 0 ? 'LEFT' : dir > 0 ? 'RIGHT' : 'STRAIGHT', dartEdge: dart, dartSide: dart ? (rnd() < .5 ? 'LEFT' : 'RIGHT') : null };
    rec.push(g.state, frame);
    rec.note(g.tick(frame).events);
  }
  return { g, rec, over: g.state.sim.shell === 'GAMEOVER' };
}
const play = (flight, n = flight.frames.length) => {
  const g = new Game(R, { state: structuredClone(flight.start) });
  for (let i = 0; i < n; i++) g.tick(flight.frames[i]);
  return g;
};
for (const seed of [5, 77, 2024]) {
  const { g, rec, over } = fly(seed), f = rec.flight(), before = digest(f);
  const span = f.frames.length;
  check(over && span <= SEGMENT_TICKS * KEEP_SEGMENTS && (span > SEGMENT_TICKS * (KEEP_SEGMENTS - 1) || span === g.state.sim.tick), `seed ${seed}: GAME OVER at tick ${g.state.sim.tick}, the last ${(span / 60).toFixed(0)} s kept`);
  check(play(f).stateDigest() === g.stateDigest(), `seed ${seed}: the replay ends in the same state digest`);
  let same = true;
  for (const at of [1, 31, SEGMENT_TICKS, Math.floor(span / 2), span - 1]) {
    const h = play(f, at), r2 = new FlightRecorder();
    r2.branch(f, at);
    for (const frame of f.frames.slice(at)) { r2.push(h.state, frame); h.tick(frame); }
    same &&= h.stateDigest() === g.stateDigest() && play(r2.flight()).stateDigest() === g.stateDigest();
  }
  check(same, `seed ${seed}: taken over at 5 points and flown the same way, it is the same run, and replays again`);
  check(digest(f) === before, `seed ${seed}: replaying changes nothing in the recording`);
  check(f.marks.length > 0 && f.marks.every((m) => m >= 0 && m < span), `seed ${seed}: ${f.marks.length} big moments marked`);
}
check(replaySpeed([100], 50) === 1 && replaySpeed([100], 100) < .35 && replaySpeed([100], 130) === 1, 'slow motion around a big moment only');
let slowest = 1; for (let i = 0; i < 300; i++) slowest = Math.min(slowest, replaySpeed([90, 100, 110], i));
check(slowest > .3, 'overlapping moments never stop the replay');

// effects: bounded, always finite, and they end
const fx = new Fx(), scene = { n: 0, bad: 0, swatch(tone, ...v) { this.n++; if (!v.every(Number.isFinite) || v[2] < 0 || v[3] < 0) this.bad++; } };
const ascent = { baseY: 0, scaleY: 2, cameraTop: 0 };
let most = 0;
for (let t = 0; t < 1200; t++) {
  if (t < 900) { fx.win('HUNTER', 128, 90, t); fx.death(4, 60, t); fx.land(250, 90, t); fx.dart('LEFT', 128, 90, t); if (t % 60 === 0) fx.rain(t); }
  scene.n = 0; fx.draw(scene, ascent, t, .3); most = Math.max(most, scene.n);
}
check(scene.bad === 0 && most > 0 && most < 2000, `effects: every quad finite, at most ${most} of the renderer's 4096`);
check(fx.list.length === 0, 'effects: all of them end');
console.log(failures ? `FLIGHT FAILURES: ${failures}` : 'flight: all checks pass');
process.exitCode = failures ? 1 : 0;
