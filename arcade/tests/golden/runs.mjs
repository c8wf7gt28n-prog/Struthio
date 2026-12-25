// STRUTHIO · the runs on record: who flies each flight, and how each scene is
// arranged. record.mjs flies them; golden.rs lists them by the same names.
import fs from 'node:fs';
import path from 'node:path';
import { fileURLToPath } from 'node:url';

const here = path.dirname(fileURLToPath(import.meta.url));
const SUB = 256;
const idle = (o = {}) => ({ left: false, right: false, flapEdge: false, ...o });

// ---- pilots -------------------------------------------------------------------
// The soak test's own bot (tests/tower-sim.mjs), which climbs ring by ring.
const soak = fs.readFileSync(path.join(here, '../tower-sim.mjs'), 'utf8');
const makeBot = new Function('SUB', 'frame', `${soak.slice(soak.indexOf('function makeBot'), soak.indexOf('// RULES checked'))};return makeBot;`)(SUB, idle);

function random(seed) {
  let r = seed;
  return () => ((r = (Math.imul(r, 1103515245) + 12345) >>> 0) / 4294967296);
}
// Random input: a direction held for a while, flaps of every kind, darts.
function fuzz(seed) {
  const rnd = random(seed);
  let left = false, right = false, hold = 0;
  return () => {
    if (--hold <= 0) { hold = 5 + rnd() * 50 | 0; const d = rnd() * 3 | 0; left = d === 0; right = d === 1; }
    const flap = rnd() < .12, dart = rnd() < .012, k = rnd() * 4 | 0;
    return { left, right, flapEdge: flap, flapKind: flap ? [null, 'LEFT', 'RIGHT', 'STRAIGHT'][k] : null,
      chordEdge: flap && k === 3 && rnd() < .6, dartEdge: dart, dartSide: dart ? (rnd() < .5 ? 'LEFT' : 'RIGHT') : null };
  };
}
const over = (s) => s.sim.shell === 'GAMEOVER';
// A pilot that flies until the run is over or the bot has cleared `rounds`.
const until = (rounds, pilot) => () => { const input = pilot(); return (s, content) => (over(s) || s.tower.round > rounds ? null : input(s, content)); };

// Opens with a dart and nothing else, flies at random until the run is over,
// and stays `after` ticks more.
const toTheEndAndBeyond = (seed, after) => () => {
  const input = fuzz(seed);
  let left = after;
  return (s, content, tick) => (tick === 0 ? idle({ dartEdge: true, dartSide: 'RIGHT' }) : over(s) && left-- <= 0 ? null : input());
};

export const flights = [
  // The first four, as /scratchpad/gold.mjs first made them.
  { name: 'climb', seed: 11, shielded: true, limit: 3e5, pilot: until(11, () => makeBot(11 * 31 + 1)) },
  { name: 'mortal', seed: 77, limit: 2e5, pilot: until(99, () => makeBot(77 * 31 + 1)) },
  { name: 'wild', seed: 2024, shielded: true, limit: 60000, pilot: until(99, () => fuzz(2024)) },
  { name: 'wild_mortal', seed: 5, limit: 60000, pilot: until(99, () => fuzz(99)) },
  // Seed nought (the generator starts from its own constant instead), set going by a dart alone, and flown past its end.
  { name: 'nought', seed: 0, limit: 60000, pilot: toTheEndAndBeyond(1, 90) },
];

// ---- scenes -------------------------------------------------------------------
// One byte of input, by name, and `n` ticks of it.
const I = { none: 0, left: 1, right: 2, flap: 4, flapLeft: 12, flapRight: 20, flapUp: 28, chord: 60, dartLeft: 64, dartRight: 192 };
const ticks = (n, byte = I.none) => Array(n).fill(byte);
const px = (n) => n * SUB;
// A rival in mid air, to be changed into whatever the scene needs.
const rival = (id, o = {}) => ({ id, kind: 'RIVAL', class: 'HUNTER', ghost: 'BLINKY', tier: 1, lifecycle: 'MOUNTED',
  x: px(120), y: px(100), vx: 0, vy: 0, facing: -1, phase: 0, timer: 0, rngDraws: 0, joustAwarded: false, ...o });
const rider = (id, o = {}) => rival(id, { kind: 'RIDER', lifecycle: 'DISMOUNTED', timer: 30, joustAwarded: true, ...o });
const egg = (id, o = {}) => rival(id, { kind: 'EGG', lifecycle: 'EGG', timer: 300, joustAwarded: true, ...o });
const cast = (s, ...actors) => { s.actors.push(...actors); s.sim.nextActorId = actors.length + 1; };
// Under the grid floor, feet in the lava: no flight from a new run gets here.
const UNDER_THE_FLOOR = px(330);
const under = (s) => { s.player.y = UNDER_THE_FLOOR; };

export const scenes = [
  // The lava: touched, escaped with a flap inside the rescue window, or not.
  { name: 'rescued_from_the_lava', arrange: under, frames: [...ticks(10), I.flapUp, ...ticks(200)] },
  { name: 'rescued_by_a_wing_to_the_left', arrange: under, frames: [...ticks(17), I.flapLeft, ...ticks(200, I.left)] },
  { name: 'rescued_by_the_second_wing', arrange: under, frames: [I.flapLeft, ...ticks(2), I.chord, ...ticks(150)] },
  { name: 'rescued_from_deep_in_the_lava', arrange: (s) => { s.player.y = px(400); }, frames: [...ticks(5), I.flapUp, ...ticks(300)] },
  { name: 'sinking_from_inside_the_floor', arrange: (s) => { s.player.y = px(320); }, frames: [...ticks(30), I.flapUp, ...ticks(100, I.right)] },
  { name: 'lost_to_the_lava', arrange: under, frames: [...ticks(120), ...ticks(300, I.right)] },
  { name: 'the_last_life_lost_to_the_lava', arrange: (s) => { under(s); s.sim.lives = 1; }, frames: ticks(60) },
  { name: 'a_dart_and_a_flap_too_late_in_the_lava', arrange: under, frames: [...ticks(3), I.dartRight, ...ticks(15), I.none, I.flapUp, ...ticks(150, I.left)] },
  { name: 'sinking_where_there_is_no_lava', arrange: (s) => { s.player.lavaPhase = 'SINK'; s.player.lavaTicks = 40; s.player.groundedPlatformId = 'GROUND'; },
    frames: [...ticks(12, I.right), I.flapRight, ...ticks(200, I.right)] },
  { name: 'the_lava_and_the_rivals', arrange: (s) => cast(s, rival(1, { y: UNDER_THE_FLOOR }), rider(2, { x: px(60), y: UNDER_THE_FLOOR }), egg(3, { x: px(200), y: UNDER_THE_FLOOR })),
    frames: ticks(300) },
  { name: 'a_joust_in_the_lava', arrange: (s) => { under(s); cast(s, rival(1, { x: s.player.x + px(6), y: UNDER_THE_FLOOR - px(12) }), rival(2, { x: s.player.x - px(8), y: UNDER_THE_FLOOR + px(2), class: 'SHADOW', ghost: 'INKY' })); },
    frames: [...ticks(8), I.flapUp, ...ticks(240, I.right)] },
  // Lives of a rival that no new run sees.
  { name: 'a_rival_still_arriving_mounts', arrange: (s) => cast(s, rival(1, { lifecycle: 'SPAWNING', timer: 20, y: px(200) })), frames: ticks(200, I.right) },
  { name: 'a_save_from_before_awards_were_kept', arrange: (s) => {
    const lives = ['MOUNTED', 'DISMOUNTED', 'EGG', 'HATCHING', 'REMOUNTING', 'SPAWNING'];
    const kind = { MOUNTED: 'RIVAL', SPAWNING: 'RIVAL', DISMOUNTED: 'RIDER' };
    cast(s, ...lives.map((lifecycle, i) => rival(i + 1, { lifecycle, kind: kind[lifecycle] ?? 'EGG', x: px(20 + i * 40), y: px(250), timer: 40 })));
    for (const actor of s.actors) delete actor.joustAwarded;
  }, frames: ticks(600, I.flapRight) },
  { name: 'an_egg_in_the_air', arrange: (s) => cast(s, egg(1, { x: px(60), y: px(100) }), egg(2, { x: px(150), y: px(-20), vx: 99, timer: 3000 })), frames: ticks(400) },
  { name: 'a_rider_falling_a_long_way', arrange: (s) => cast(s, rider(1, { x: px(150), y: px(100), vx: 300 })), frames: ticks(900) },
  { name: 'a_rival_that_waited_too_long', arrange: (s) => cast(s, rival(1, { timer: 5000, ghost: 'CLYDE' })), frames: ticks(300, I.left) },
  { name: 'a_rival_between_two_minds', arrange: (s) => cast(s, rival(1, { phase: (9 << 7) | (11 << 3) | 3 }), rival(2, { x: px(30), phase: (40 << 7) | (15 << 3) | 4 | 2, class: 'BOUNDER', tier: 0 })),
    frames: ticks(400, I.right) },
  // Odd corners of the tower.
  { name: 'random_numbers_from_nought', arrange: (s) => { s.rng.gameplayState = 0; }, frames: ticks(300, I.right) },
  { name: 'a_dart_at_two_rivals_equally_near', arrange: (s) => { s.player.x = px(100); s.player.y = px(100); cast(s, rival(1, { y: px(140) }), rival(2, { x: px(130), y: px(130) }), rival(3, { x: px(80), y: px(140) })); },
    frames: [I.dartRight, ...ticks(100)] },
  { name: 'the_gold_ring_taken_twice', arrange: (s) => { s.tower.ringMask = 127; s.player.x = px(203 - 14); s.player.y = px(-1133 - 19); }, frames: ticks(200) },
  { name: 'back_to_an_island_that_moves', arrange: (s) => { under(s); s.tower.check = 4; }, frames: ticks(400) },
  { name: 'paused_and_waiting', arrange: (s) => { s.sim.shell = 'PAUSE'; }, frames: ticks(20, I.flapRight) },
];
