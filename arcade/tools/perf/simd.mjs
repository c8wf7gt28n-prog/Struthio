// STRUTHIO: are the hot loops vectorised?
//
// Reads a built module and counts, function by function, the instructions
// that work on sixteen bytes at once (SIMD) and the innermost loops, so that
// a loop that draws pixels one at a time can be told from one that draws
// four. The committed module has no names; build one that keeps them:
//
//     cd arcade
//     CARGO_PROFILE_RELEASE_STRIP=false cargo build --lib --release \
//         --target wasm32-unknown-unknown --target-dir /tmp/struthio-named
//     node tools/perf/simd.mjs /tmp/struthio-named/wasm32-unknown-unknown/release/struthio.wasm
//
// Give words after the file to choose the functions shown (any function whose
// name holds one of them), and each of their innermost loops is listed too:
// how long it is, how much of it is SIMD, and whether it multiplies and
// stores, which is what a loop that blends pixels does. With no words it
// shows the game's own drawing code, a line a function.
//
// Two things to know when reading it. Inlining folds small functions into
// their callers, so `gfx::colour::over` is counted inside whatever stamps or
// fills with it. And a loop the compiler vectorised is followed by a short
// scalar loop for the pixels left over, so a function whose loops are all
// vectorised still shows about as many scalar loops as SIMD ones: the loops
// to worry about are the scalar ones that multiply and store with no SIMD
// loop beside them.
import { readFile } from 'node:fs/promises';
import { readable } from './names.mjs';

/** The parts of the game that draw: shown when no words are given. */
const DRAWING = ['struthio::gfx', 'struthio::view', 'struthio::art::islands', 'struthio::ui', 'struthio::game', 'struthio_frame'];
/** Functions smaller than this, in instructions, with no loop are left out of the table. */
const SMALLEST_SHOWN = 40;

// ---- reading the module ----------------------------------------------------

/** A place in the module's bytes, read forwards. */
class Reader {
  constructor(bytes, at = 0, end = bytes.length) {
    Object.assign(this, { bytes, at, end });
  }

  byte() {
    return this.bytes[this.at++];
  }

  /** An unsigned number in LEB128; a signed one takes the same bytes, which is all skipping needs. */
  number() {
    let value = 0, shift = 0, byte;
    do {
      byte = this.byte();
      value += (byte & 0x7f) * 2 ** shift;
      shift += 7;
    } while (byte & 0x80);
    return value;
  }

  skip(count) {
    this.at += count;
  }

  name() {
    const length = this.number();
    return new TextDecoder().decode(this.bytes.subarray(this.at, (this.at += length)));
  }

  /** A reader of the next `length` bytes, which this one steps over. */
  part(length) {
    const part = new Reader(this.bytes, this.at, this.at + length);
    this.at += length;
    return part;
  }

  get done() {
    return this.at >= this.end;
  }
}

const SECTION = { custom: 0, import: 2, code: 10 };
const IMPORTED_FUNCTION = 0;

/** The bodies of the module's functions and the names it gives them. */
function functions(bytes) {
  const module = new Reader(bytes, 8);
  let imported = 0;
  const bodies = [];
  const names = new Map();
  while (!module.done) {
    const kind = module.byte();
    const section = module.part(module.number());
    if (kind === SECTION.import) imported = importedFunctions(section);
    if (kind === SECTION.code) {
      for (let count = section.number(); count > 0; count--) bodies.push(section.part(section.number()));
    }
    if (kind === SECTION.custom && section.name() === 'name') readNames(section, names);
  }
  return bodies.map((body, index) => ({ name: readable(names.get(imported + index) ?? `function ${imported + index}`), body }));
}

function importedFunctions(section) {
  let functions = 0;
  for (let count = section.number(); count > 0; count--) {
    section.name();
    section.name();
    const kind = section.byte();
    if (kind === IMPORTED_FUNCTION) {
      functions++;
      section.number();
    } else if (kind === 1) { // a table: its element type, then its limits
      section.byte();
      limits(section);
    } else if (kind === 2) { // a memory
      limits(section);
    } else { // a global: its type and whether it changes
      section.skip(2);
    }
  }
  return functions;
}

function limits(section) {
  const bounded = section.byte() & 1;
  section.number();
  if (bounded) section.number();
}

function readNames(section, names) {
  const FUNCTION_NAMES = 1;
  while (!section.done) {
    const kind = section.byte();
    const part = section.part(section.number());
    if (kind !== FUNCTION_NAMES) continue;
    for (let count = part.number(); count > 0; count--) names.set(part.number(), part.name());
  }
}

// ---- reading a function ------------------------------------------------------

const BLOCK = 0x02;
const LOOP = 0x03;
const IF = 0x04;
const END = 0x0b;
const MULTIPLY = [0x6c, 0x7e];
/** The plain instructions that store to memory. */
const STORES = [0x36, 0x3e];
/** The SIMD instructions that multiply, and the one that stores. */
const SIMD_MULTIPLY = [149, 181, 213];
const SIMD_STORE = 11;
const BULK_PREFIX = 0xfc;
const SIMD_PREFIX = 0xfd;
/** What follows each plain instruction that is followed by anything, as a way to step over it. */
const AFTER = new Map([
  ...[0x02, 0x03, 0x04].map((code) => [code, (body) => body.number()]), // a block's type
  ...[0x0c, 0x0d, 0x10, 0x12, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0xd2].map((code) => [code, (body) => body.number()]),
  [0x0e, (body) => { for (let count = body.number() + 1; count > 0; count--) body.number(); }], // a table of branches
  ...[0x11, 0x13].map((code) => [code, (body) => { body.number(); body.number(); }]),
  [0x1c, (body) => body.skip(body.number())],
  ...Array.from({ length: 0x3e - 0x28 + 1 }, (_, n) => [0x28 + n, (body) => { body.number(); body.number(); }]), // loads and stores
  ...[0x3f, 0x40, 0xd0].map((code) => [code, (body) => body.skip(1)]),
  ...[0x41, 0x42].map((code) => [code, (body) => body.number()]),
  [0x43, (body) => body.skip(4)],
  [0x44, (body) => body.skip(8)],
]);
const BULK = { copy: 10, fill: 11 };
/** How many numbers follow each instruction of the bulk-memory and table family. */
const NUMBERS_AFTER_BULK = { 8: 2, 9: 1, 10: 2, 11: 1, 12: 2, 13: 1, 14: 2, 15: 1, 16: 1, 17: 1 };

/** Steps over what follows a SIMD instruction. */
function afterSimd(body, code) {
  const memory = () => { body.number(); body.number(); };
  if (code <= 11 || code === 92 || code === 93) memory();
  else if (code === 12 || code === 13) body.skip(16);
  else if (code >= 21 && code <= 34) body.skip(1);
  else if (code >= 84 && code <= 91) { memory(); body.skip(1); }
}

/** Counts what a function is made of, and what each of its innermost loops is made of. */
function measure({ name, body }) {
  const counted = { name, instructions: 0, simd: 0, copies: 0, fills: 0, loops: [] };
  for (let groups = body.number(); groups > 0; groups--) { // its local variables
    body.number();
    body.byte();
  }
  const fresh = (loop) => ({ loop, instructions: 0, simd: 0, multiplies: 0, stores: 0, holdsALoop: false });
  const open = [fresh(false)];
  const close = () => {
    const closed = open.pop();
    const around = open.at(-1);
    if (!around) return;
    for (const key of ['instructions', 'simd', 'multiplies', 'stores']) around[key] += closed[key];
    around.holdsALoop ||= closed.loop || closed.holdsALoop;
    if (closed.loop && !closed.holdsALoop) counted.loops.push(closed);
  };
  while (!body.done) {
    const code = body.byte();
    const within = open.at(-1);
    counted.instructions++;
    within.instructions++;
    if (MULTIPLY.includes(code)) within.multiplies++;
    if (STORES.includes(code)) within.stores++;
    if (code === BLOCK || code === LOOP || code === IF) open.push(fresh(code === LOOP));
    if (code === END) close();
    if (code === SIMD_PREFIX) {
      const simd = body.number();
      counted.simd++;
      within.simd++;
      if (SIMD_MULTIPLY.includes(simd)) within.multiplies++;
      if (simd === SIMD_STORE) within.stores++;
      afterSimd(body, simd);
    } else if (code === BULK_PREFIX) {
      const bulk = body.number();
      if (bulk === BULK.copy) counted.copies++;
      if (bulk === BULK.fill) counted.fills++;
      for (let numbers = NUMBERS_AFTER_BULK[bulk] ?? 0; numbers > 0; numbers--) body.number();
    } else {
      AFTER.get(code)?.(body);
    }
  }
  return counted;
}

// ---- the table -----------------------------------------------------------------

/** A loop that multiplies and stores is, in this game, a loop that blends pixels. */
const blends = (loop) => loop.multiplies > 0 && loop.stores > 0;

function describe(loop) {
  const work = blends(loop) ? 'multiplies and stores' : loop.stores ? 'stores' : 'reads';
  return `${loop.simd ? 'SIMD  ' : 'scalar'} ${String(loop.instructions).padStart(5)} instructions, ${String(loop.simd).padStart(3)} SIMD: ${work}`;
}

const cell = (value, width) => String(value).padStart(width);

async function main() {
  const [file, ...words] = process.argv.slice(2);
  if (!file) throw new Error('usage: node tools/perf/simd.mjs <module.wasm> [words in the names of the functions to show]');
  const all = functions(new Uint8Array(await readFile(file))).map(measure);
  const shown = all
    .filter((counted) => (words.length ? words : DRAWING).some((word) => counted.name.includes(word)))
    .filter((counted) => counted.loops.length > 0 || counted.instructions >= SMALLEST_SHOWN)
    .sort((a, b) => b.instructions - a.instructions);
  const sum = (key) => all.reduce((total, counted) => total + counted[key], 0);
  console.log(`${file}: ${all.length} functions, ${sum('instructions')} instructions, ${sum('simd')} of them SIMD (${(100 * sum('simd') / sum('instructions')).toFixed(1)}%)`);
  if (all.every((counted) => counted.name.startsWith('function '))) console.log('This module has no names: build one that keeps them (see the top of this file).');
  console.log('"loops" are innermost loops: how many, how many hold SIMD, and how many are scalar yet multiply and store.');
  console.log('"copies" and "fills" are memory.copy and memory.fill: whole runs of pixels moved by the engine itself.\n');
  console.log(`${cell('instr', 6)}${cell('SIMD', 6)}${cell('loops', 6)}${cell('SIMD', 5)}${cell('scalar*', 8)}${cell('copies', 7)}${cell('fills', 6)}  function`);
  for (const counted of shown) {
    const vector = counted.loops.filter((loop) => loop.simd > 0).length;
    const scalar = counted.loops.filter((loop) => loop.simd === 0 && blends(loop)).length;
    console.log(`${cell(counted.instructions, 6)}${cell(counted.simd, 6)}${cell(counted.loops.length, 6)}${cell(vector, 5)}${cell(scalar, 8)}${cell(counted.copies, 7)}${cell(counted.fills, 6)}  ${counted.name}`);
    if (words.length) counted.loops.forEach((loop) => console.log(`${' '.repeat(46)}${describe(loop)}`));
  }
}

await main();
