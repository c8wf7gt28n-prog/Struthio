// STRUTHIO · the oracle for arcade/tests/props_pictures.rs and props_placing.rs.
//
// The old game painted its eggs, its shimmer and its rings with code, and its
// scene said where each went. This script runs that very code under node and
// keeps what it made in arcade/tests/props_oracle/:
//
//   sheet.webp    every picture the old painters painted, cut from the atlas:
//                 the ring pictures at (0, 0), as ring-fx.mjs lays them out,
//                 the six eggs in a row at (0, 351), the four shimmers at (0, 387)
//   placing.txt   what emitLiveRing, emitLockedRing, emitRingBurst and the
//                 scene's drawActors drew, quad by quad, in old screen pixels
//
// Run it from arcade/ whenever the old painters are consulted again:
//
//   node tests/props_oracle.mjs
//
// It needs python3 with PIL, only to write the sheet as a lossless WebP.
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';
import RULES from '../src/data/rules.mjs';
import { visualPalette } from '../src/render/visual-spec.mjs';
import { surface, color } from '../src/render/surface.mjs';
import { paintRingFx, emitLiveRing, emitLockedRing, emitRingBurst } from '../src/render/ring-fx.mjs';
import { paintHdProps, eggSource, shimmerSource, EGG_FRAMES, EGG_CELL, SHIMMER_CELL } from '../src/render/props.mjs';

const here = path.dirname(fileURLToPath(import.meta.url));
const out = path.join(here, 'props_oracle');

// The pictures, painted exactly as atlas.mjs paints them, on a clear atlas.
const ATLAS = 2048;
const palette = visualPalette(RULES.palette);
const C = Object.fromEntries(Object.entries(palette).map(([k, v]) => [k, color(v)]));
const atlas = surface(ATLAS, ATLAS, [0, 0, 0, 0]);
paintRingFx(atlas, C);
paintHdProps(atlas, C);

const SHEET_W = 792, RINGS_H = 351, SHEET_H = RINGS_H + 36 + 96;
const sheet = new Uint8Array(SHEET_W * SHEET_H * 4);
function cut(sx, sy, w, h, dx, dy) {
  for (let y = 0; y < h; y++) {
    sheet.set(atlas.p.subarray(((sy + y) * ATLAS + sx) * 4, ((sy + y) * ATLAS + sx + w) * 4), ((dy + y) * SHEET_W + dx) * 4);
  }
}
cut(0, 904, SHEET_W, RINGS_H, 0, 0);
cut(1024, 392, 6 * 36, 36, 0, RINGS_H);
cut(1024, 616, 4 * 96, 96, 0, RINGS_H + 36);
const raw = path.join(os.tmpdir(), `struthio-props-${process.pid}.rgba`);
fs.writeFileSync(raw, sheet);
execFileSync('python3', ['-c', `
import sys
from PIL import Image
Image.frombytes('RGBA', (${SHEET_W}, ${SHEET_H}), open(sys.argv[1], 'rb').read()).save(sys.argv[2], lossless=True, exact=True, method=6)
`, raw, path.join(out, 'sheet.webp')]);
fs.rmSync(raw);

// What a quad shows, named from where on the atlas it reads.
function ringPicture(sx, sy) {
  const y = sy - 904;
  if (y < 144) return sx === 720 ? 'locked' : `band:${sx / 72}`;
  if (y < 240) return `halo:${(sx / 96) % 4}`;
  if (y < 336) return `shock:${(sx / 96) % 4}`;
  return `spark:${(sx / 16) % 3}`;
}
function propPicture(sx, sy) {
  for (const [name, f] of Object.entries(EGG_FRAMES)) {
    const [x, y] = eggSource(f);
    if (sx === x && sy === y) return `egg:${name}`;
  }
  for (let f = 0; f < 4; f++) {
    const [x, y] = shimmerSource(f);
    if (sx === x && sy === y) return `shimmer:${f}`;
  }
  throw new Error(`no prop is at ${sx}, ${sy}`);
}
const number = (n) => String(Math.round(n * 1e4) / 1e4);
// The renderer draws the far quads first: a larger z is further away.
function drawn(quads) {
  return quads.map((q, i) => ({ ...q, i })).sort((a, b) => b.z - a.z || a.i - b.i)
    .map((q) => `${q.name} ${number(q.x)} ${number(q.y)} ${number(q.w)} ${number(q.h)}`).join(' | ');
}
function ringQuads(emit) {
  const quads = [];
  emit((x, y, w, h, sx, sy, sw, sh, z) => quads.push({ name: ringPicture(sx, sy), x, y, w, h, z }));
  return drawn(quads);
}

const lines = [];
const CX = 128, CY = 192, Z = 0.68;
const KINDS = ['MAGENTA', 'GREEN'];
const RESTING = 1000;
for (const kind of KINDS) {
  for (let tick = 0; tick < 96; tick++) lines.push(`live ${kind} ${tick} ${RESTING} : ${ringQuads((add) => emitLiveRing(add, kind, CX, CY, tick, RESTING, Z))}`);
  for (const tick of [-5, 12345, 4000001]) lines.push(`live ${kind} ${tick} ${RESTING} : ${ringQuads((add) => emitLiveRing(add, kind, CX, CY, tick, RESTING, Z))}`);
  for (const tick of [0, 7, 250]) {
    for (let age = 0; age <= 23; age++) lines.push(`live ${kind} ${tick + age} ${age} : ${ringQuads((add) => emitLiveRing(add, kind, CX, CY, tick + age, age, Z))}`);
  }
  lines.push(`locked ${kind} 0 0 : ${ringQuads((add) => emitLockedRing(add, kind, CX, CY, Z))}`);
  for (let age = 0; age <= 23; age++) lines.push(`burst ${kind} 0 ${age} : ${ringQuads((add) => emitRingBurst(add, kind, CX, CY, age, Z))}`);
}

// The scene's own drawActors, lifted out of scene.mjs (it is not exported and
// the module around it needs a graphics device) and run with a rider whose
// cell is at the origin: its x is one pixel in, and the camera puts it four
// lines down, which is where the scene's sprite offset takes them back out.
const sceneSource = fs.readFileSync(path.join(here, '../src/render/scene.mjs'), 'utf8');
const body = sceneSource.slice(sceneSource.indexOf('function drawActors('), sceneSource.indexOf('function drawPlayer('));
const drawActors = new Function('toPx', 'lerpPos', 'projectAnchoredY', 'shimmerSource', 'eggSource', 'EGG_FRAMES', 'EGG_CELL', 'SHIMMER_CELL', 'Z',
  `${body}; return drawActors;`)(
  (v) => Math.floor(v / 256), (prev, cur) => cur, () => 4, shimmerSource, eggSource, EGG_FRAMES, EGG_CELL, SHIMMER_CELL, { ACTOR: 0.5, EGG: 0.6 });
function actorQuads(lifecycle, id, timer, renderTick) {
  const quads = [];
  const scene = {
    add: (x, y, w, h, sx, sy, sw, sh, z) => quads.push({ name: propPicture(sx, sy), x, y, w, h, z }),
    swatch: (name, x, y, w, h, z) => quads.push({ name: `swatch:${name}`, x, y, w, h, z }),
  };
  drawActors(scene, { state: { actors: [{ lifecycle, id, timer, x: 256, y: 0 }] }, renderTick, ascent: null }, 1);
  return drawn(quads);
}
const actor = (lifecycle, id, timer, tick) => lines.push(`${lifecycle} ${id} ${timer} ${tick} : ${actorQuads(lifecycle, id, timer, tick)}`);
// An egg's whole life, as the first round times it and as a late round does.
for (const [life, start] of [[360, 5000], [150, 77]]) for (let timer = life; timer >= 0; timer--) actor('EGG', 7, timer, start + life - timer);
for (let timer = 60; timer >= 0; timer--) for (const start of [5360, 9001]) actor('HATCHING', 7, timer, start + 60 - timer);
for (const id of [4, 5]) for (let timer = 30; timer >= 0; timer--) actor('DISMOUNTED', id, timer, 800 + 30 - timer);
for (const [lifecycle, life] of [['SPAWNING', 150], ['REMOUNTING', 90]]) {
  for (const id of [0, 1, 2, 3]) for (let timer = life; timer >= 0; timer -= id === 0 ? 1 : 7) actor(lifecycle, id, timer, 640 + life - timer);
}
fs.writeFileSync(path.join(out, 'placing.txt'), lines.join('\n') + '\n');

// The colours the painters asked for, for the constants in art/props and art/rings.
const used = ['ink', 'voidDeep', 'ivory', 'ivoryDark', 'ivoryLight', 'ring', 'ringLight', 'ringDark', 'ringDeep', 'kingdomGold',
  'cyan', 'cyanLight', 'cyanDeep', 'cyanDark', 'chromeLight', 'white', 'gold', 'goldDeep', 'goldLight', 'ochre'];
console.log(used.map((name) => `${name} ${palette[name]}`).join('\n'));
console.log(`${lines.length} lines of placing, sheet ${SHEET_W} by ${SHEET_H}`);
