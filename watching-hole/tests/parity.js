'use strict';
const assert = require('node:assert/strict');
const fs = require('node:fs');
const { execFileSync } = require('node:child_process');

const mod = new WebAssembly.Module(fs.readFileSync('build/watch.wasm'));
assert.deepEqual(WebAssembly.Module.imports(mod), [], 'The game must run without imports');
const g = new WebAssembly.Instance(mod).exports;
const bytes = 800 * 480 / 8;
const plates = fs.readFileSync('assets/ink.pak');
assert.equal(plates.length, 345 * bytes);
new Uint8Array(g.memory.buffer, g.plates_buf(), plates.length).set(plates);

// Native playback has already asserted the same frame hashes in reverse.
const rows = execFileSync('./build/compare', ['--trace'], { encoding: 'utf8' })
  .trim().split(/\r?\n/).map(row => JSON.parse(row));
assert.equal(rows[0][0], -1);
const modes = ['room', 'map', 'coat', 'transcript', 'atlas', '416x240', 'bell', 'door', 'post', 'bridges', 'tides', 'cabins', 'table'];
function checkPosition(turn, recalling) {
  const [, state, ...pixels] = rows[turn];
  const label = (recalling ? 'recall ' : 'live ') + turn;
  assert.equal(pixels.length, modes.length);
  assert.equal(g.readout(4, 0), turn, label + ' cursor');
  assert.equal(g.digest() >>> 0, state, label + ' state');
  for (let i = 0; i < modes.length; i++) {
    const mode = recalling ? modes.length - i - 1 : i;
    const ptr = mode===5 ? g.small_frame(0) : g.frame(mode===12?17:mode===11?16:mode>=6?mode-1:mode);
    const frame = new Uint8Array(g.memory.buffer, ptr, mode===5 ? 12480 : bytes);
    let hash = 2166136261;
    for (const value of frame) hash = Math.imul(hash ^ value, 16777619);
    assert.equal(hash >>> 0, pixels[mode], label + ' ' + modes[mode]);
  }
  assert.equal(g.digest() >>> 0, state, label + ' after drawing');
}

assert.equal(g.new_game(), 1);
for (let turn = 0; turn < rows.length; turn++) {
  if (turn) {
    const cmd = rows[turn][0];
    assert.equal(g.allowed(cmd), 1, 'allowed ' + cmd + ' at turn ' + turn);
    assert.equal(g.play(cmd), 1, 'play ' + cmd + ' at turn ' + turn);
  }
  checkPosition(turn, false);
}
for (let turn = rows.length - 1; turn >= 0; turn--) {
  assert.equal(g.recall(turn), 1, 'recall ' + turn);
  checkPosition(turn, true);
}
console.log('Native/Wasm: no imports, %d matching states and %d matching pixel hashes (live + recalled)',
  2 * rows.length, 2 * rows.length * modes.length);
