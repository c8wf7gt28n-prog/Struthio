/*
 * review_wasm.js — the review's determinism check on the browser build.
 *
 * Replays the inputs written by `review_check det FILE` through sim/kas.wasm
 * (the same exports the page uses) and prints the same digest: FNV-1a over
 * every step's packed output, every frame asked for, and the final state.
 * Equal digests mean the wasm core and the native core made the same frames
 * and ended in the same state, byte for byte.
 *
 *   node test/review_wasm.js sim/kas.wasm FILE
 *   node test/review_wasm.js sim/kas.wasm --catchup   (timings, below)
 */
'use strict';
const fs = require('fs');

const wasmPath = process.argv[2];
const arg = process.argv[3];
const mod = new WebAssembly.Module(fs.readFileSync(wasmPath));
const X = new WebAssembly.Instance(mod, {}).exports;

function fnv(h, u8) {
  for (let i = 0; i < u8.length; i++) h = Math.imul(h ^ u8[i], 16777619) >>> 0;
  return h >>> 0;
}

if (arg === '--catchup') {
  const start = 1797379200 + 10 * 3600;
  X.init(9, 21);
  X.step(start, 0, 1000, 0, 0, 0, 0, 150, 300);
  let t0 = process.hrtime.bigint();
  X.step(start + 365 * 86400, 0, 2000, 0, 0, 0, 0, 150, 300);
  let t = Number(process.hrtime.bigint() - t0) / 1e9;
  console.log('wasm: one step over a 365-day gap: ' + t.toFixed(3) + ' s');
  X.init(9, 21);
  X.step(start, 0, 1000, 0, 0, 0, 0, 150, 300);
  t0 = process.hrtime.bigint();
  for (let i = 1; i <= 120 * 288; i++) {
    const u = start + i * 300, lm = Math.floor(u / 60) % 1440;
    X.step(u, 0, 1000, 0, 0, 0, 0, lm >= 420 && lm < 1380 ? 150 : 0, lm >= 480 && lm < 960 ? 300 : 0);
  }
  t = Number(process.hrtime.bigint() - t0) / 1e9;
  console.log('wasm: 120 days in 34,560 five-minute steps (sim.js CATCHUP_MAX_S): ' + t.toFixed(3) + ' s');
  X.init(9, 21);
  X.step(start, 0, 1000, 0, 0, 0, 0, 150, 300);
  t0 = process.hrtime.bigint();
  X.step(0xFFFFFFFF, 0, 2000, 0, 0, 0, 0, 150, 300);
  t = Number(process.hrtime.bigint() - t0) / 1e9;
  console.log('wasm: a clock that jumps from 2026 to 2106 in one step: ' + t.toFixed(2) + ' s');
  process.exit(0);
}

// With a native executable, capture a fresh trace and require both digests to match.
let expected;
if (process.argv[4]) {
  const native = require('child_process').execFileSync(process.argv[4], ['det', arg], { encoding: 'utf8' });
  process.stdout.write(native);
  const match = native.match(/^det digest ([a-f0-9]{8})$/m);
  if (!match) throw new Error('Missing native replay digest');
  expected = match[1];
}
const buf = fs.readFileSync(arg);
const n = buf.length / 36;
X.init(0xC0FFEE, 21);
let h = 2166136261, redraws = 0, ticks = 0;
const out4 = new Uint8Array(4);
for (let i = 0; i < n; i++) {
  const w = [];
  for (let j = 0; j < 9; j++) w.push(buf.readUInt32LE(i * 36 + j * 4));
  const r = X.step(w[0], w[1] | 0, w[2], w[3], w[4], w[5], w[6], w[7], w[8]) >>> 0;
  out4[0] = r & 255; out4[1] = (r >>> 8) & 255; out4[2] = 0; out4[3] = 0;
  h = fnv(h, out4);
  if (r & 255) { h = fnv(h, new Uint8Array(X.memory.buffer, X.fb(), 48000)); redraws++; }
  if (r & 256) ticks++;
}
h = fnv(h, new Uint8Array(X.memory.buffer, X.state(), X.state_size()));
console.log('wasm det: ' + n + ' steps, ' + redraws + ' redraws, ' + ticks + ' ticks, '
            + X.rec_count() + ' records; valid ' + X.valid());
const digest = h.toString(16).padStart(8, '0');
console.log('det digest ' + digest);
if (expected && (expected !== digest || !X.valid())) throw new Error('Native and wasm replay check failed');
