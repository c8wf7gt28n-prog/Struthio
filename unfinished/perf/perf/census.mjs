// The census: what the compiler made of each kernel. It reads a WebAssembly
// binary just far enough to walk every function's instructions, and counts,
// for each exported function and everything it calls, the SIMD instructions
// that sit inside loops. A kernel with none was not vectorised; one whose loops
// hold `i16x8.mul` was, and the names say in which shape.
//
//     node tools/perf/census.mjs lab.wasm              a line for every export
//     node tools/perf/census.mjs lab.wasm over_pairs   that kernel's loops, instruction by instruction
import { readFileSync } from 'node:fs';
import { fileURLToPath } from 'node:url';

/** `\\0asm`, then version 1. */
const MAGIC_AND_VERSION = [0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00];
const SECTION = { custom: 0, import: 2, export: 7, code: 10 };
const FUNCTION = 0;

const OPCODE = { block: 0x02, loop: 0x03, if: 0x04, end: 0x0b, brTable: 0x0e, call: 0x10, callIndirect: 0x11, selectTyped: 0x1c, f32Const: 0x43, f64Const: 0x44, bulk: 0xfc, simd: 0xfd };
const BULK = { memoryCopy: 10, memoryFill: 11 };

/** How many LEB128 numbers follow a one-byte opcode. */
const NUMBERS_AFTER = new Map([
  ...[0x02, 0x03, 0x04, 0x0c, 0x0d, 0x10, 0x12, 0x20, 0x21, 0x22, 0x23, 0x24, 0x25, 0x26, 0x3f, 0x40, 0x41, 0x42, 0xd0, 0xd2].map((opcode) => [opcode, 1]),
  ...[0x11, 0x13].map((opcode) => [opcode, 2]),
]);
const FIRST_MEMORY_ACCESS = 0x28, LAST_MEMORY_ACCESS = 0x3e;
/** One-byte opcodes with nothing after them, as [first, last] ranges. */
const BARE = [[0x00, 0x01], [0x05, 0x05], [0x0b, 0x0b], [0x0f, 0x0f], [0x1a, 0x1b], [0x45, 0xc4], [0xd1, 0xd1]];

/** How many LEB128 numbers follow each `0xfc` instruction (the saturating conversions, then bulk memory and tables). */
const NUMBERS_AFTER_BULK = [0, 0, 0, 0, 0, 0, 0, 0, 2, 1, 2, 1, 2, 1, 2, 1, 1, 1];

/** The SIMD instructions by number; `-` is a number the standard left unused. */
const SIMD = `
v128.load v128.load8x8_s v128.load8x8_u v128.load16x4_s v128.load16x4_u v128.load32x2_s v128.load32x2_u v128.load8_splat
v128.load16_splat v128.load32_splat v128.load64_splat v128.store v128.const i8x16.shuffle i8x16.swizzle i8x16.splat
i16x8.splat i32x4.splat i64x2.splat f32x4.splat f64x2.splat i8x16.extract_lane_s i8x16.extract_lane_u i8x16.replace_lane
i16x8.extract_lane_s i16x8.extract_lane_u i16x8.replace_lane i32x4.extract_lane i32x4.replace_lane i64x2.extract_lane i64x2.replace_lane f32x4.extract_lane
f32x4.replace_lane f64x2.extract_lane f64x2.replace_lane i8x16.eq i8x16.ne i8x16.lt_s i8x16.lt_u i8x16.gt_s
i8x16.gt_u i8x16.le_s i8x16.le_u i8x16.ge_s i8x16.ge_u i16x8.eq i16x8.ne i16x8.lt_s
i16x8.lt_u i16x8.gt_s i16x8.gt_u i16x8.le_s i16x8.le_u i16x8.ge_s i16x8.ge_u i32x4.eq
i32x4.ne i32x4.lt_s i32x4.lt_u i32x4.gt_s i32x4.gt_u i32x4.le_s i32x4.le_u i32x4.ge_s
i32x4.ge_u f32x4.eq f32x4.ne f32x4.lt f32x4.gt f32x4.le f32x4.ge f64x2.eq
f64x2.ne f64x2.lt f64x2.gt f64x2.le f64x2.ge v128.not v128.and v128.andnot
v128.or v128.xor v128.bitselect v128.any_true v128.load8_lane v128.load16_lane v128.load32_lane v128.load64_lane
v128.store8_lane v128.store16_lane v128.store32_lane v128.store64_lane v128.load32_zero v128.load64_zero f32x4.demote_f64x2_zero f64x2.promote_low_f32x4
i8x16.abs i8x16.neg i8x16.popcnt i8x16.all_true i8x16.bitmask i8x16.narrow_i16x8_s i8x16.narrow_i16x8_u f32x4.ceil
f32x4.floor f32x4.trunc f32x4.nearest i8x16.shl i8x16.shr_s i8x16.shr_u i8x16.add i8x16.add_sat_s
i8x16.add_sat_u i8x16.sub i8x16.sub_sat_s i8x16.sub_sat_u f64x2.ceil f64x2.floor i8x16.min_s i8x16.min_u
i8x16.max_s i8x16.max_u f64x2.trunc i8x16.avgr_u i16x8.extadd_pairwise_i8x16_s i16x8.extadd_pairwise_i8x16_u i32x4.extadd_pairwise_i16x8_s i32x4.extadd_pairwise_i16x8_u
i16x8.abs i16x8.neg i16x8.q15mulr_sat_s i16x8.all_true i16x8.bitmask i16x8.narrow_i32x4_s i16x8.narrow_i32x4_u i16x8.extend_low_i8x16_s
i16x8.extend_high_i8x16_s i16x8.extend_low_i8x16_u i16x8.extend_high_i8x16_u i16x8.shl i16x8.shr_s i16x8.shr_u i16x8.add i16x8.add_sat_s
i16x8.add_sat_u i16x8.sub i16x8.sub_sat_s i16x8.sub_sat_u f64x2.nearest i16x8.mul i16x8.min_s i16x8.min_u
i16x8.max_s i16x8.max_u - i16x8.avgr_u i16x8.extmul_low_i8x16_s i16x8.extmul_high_i8x16_s i16x8.extmul_low_i8x16_u i16x8.extmul_high_i8x16_u
i32x4.abs i32x4.neg - i32x4.all_true i32x4.bitmask - - i32x4.extend_low_i16x8_s
i32x4.extend_high_i16x8_s i32x4.extend_low_i16x8_u i32x4.extend_high_i16x8_u i32x4.shl i32x4.shr_s i32x4.shr_u i32x4.add -
- i32x4.sub - - - i32x4.mul i32x4.min_s i32x4.min_u
i32x4.max_s i32x4.max_u i32x4.dot_i16x8_s - i32x4.extmul_low_i16x8_s i32x4.extmul_high_i16x8_s i32x4.extmul_low_i16x8_u i32x4.extmul_high_i16x8_u
i64x2.abs i64x2.neg - i64x2.all_true i64x2.bitmask - - i64x2.extend_low_i32x4_s
i64x2.extend_high_i32x4_s i64x2.extend_low_i32x4_u i64x2.extend_high_i32x4_u i64x2.shl i64x2.shr_s i64x2.shr_u i64x2.add -
- i64x2.sub - - - i64x2.mul i64x2.eq i64x2.ne
i64x2.lt_s i64x2.gt_s i64x2.le_s i64x2.ge_s i64x2.extmul_low_i32x4_s i64x2.extmul_high_i32x4_s i64x2.extmul_low_i32x4_u i64x2.extmul_high_i32x4_u
f32x4.abs f32x4.neg - f32x4.sqrt f32x4.add f32x4.sub f32x4.mul f32x4.div
f32x4.min f32x4.max f32x4.pmin f32x4.pmax f64x2.abs f64x2.neg - f64x2.sqrt
f64x2.add f64x2.sub f64x2.mul f64x2.div f64x2.min f64x2.max f64x2.pmin f64x2.pmax
i32x4.trunc_sat_f32x4_s i32x4.trunc_sat_f32x4_u f32x4.convert_i32x4_s f32x4.convert_i32x4_u i32x4.trunc_sat_f64x2_s_zero i32x4.trunc_sat_f64x2_u_zero f64x2.convert_low_i32x4_s f64x2.convert_low_i32x4_u
`.trim().split(/\s+/);

/** What follows a SIMD instruction, for those with anything after them. */
const SIMD_SHAPE = { memory: (number) => number <= 11 || number === 92 || number === 93, sixteenBytes: (number) => number === 12 || number === 13, lane: (number) => number >= 21 && number <= 34, memoryAndLane: (number) => number >= 84 && number <= 91 };

/** SIMD instructions that only carry values about: a loop made of nothing else computes nothing sixteen bytes at a time. */
const CARRIES = /^v128\.(load|store|const)|\.(splat|extract_lane|replace_lane)|^i8x16\.(shuffle|swizzle)/;

/** A place in the binary, and the ways of reading on from it. */
class Reader {
  constructor(bytes, at = 0) {
    this.bytes = bytes;
    this.at = at;
  }

  byte() {
    if (this.at >= this.bytes.length) throw new Error('the binary ends in the middle of something');
    return this.bytes[this.at++];
  }

  /** An unsigned LEB128 number. */
  number() {
    let value = 0, scale = 1, byte;
    do {
      byte = this.byte();
      value += (byte & 0x7f) * scale;
      scale *= 128;
    } while (byte & 0x80);
    return value;
  }

  /** Steps over LEB128 numbers of either sign and any width. */
  skipNumbers(count) {
    for (let skipped = 0; skipped < count; skipped++) while (this.byte() & 0x80);
  }

  skip(count) {
    this.at += count;
  }

  text() {
    const length = this.number();
    this.at += length;
    return new TextDecoder().decode(this.bytes.subarray(this.at - length, this.at));
  }

  /** An alignment and an offset; a memory index too when the alignment's sixth bit says so. */
  skipMemoryAccess() {
    this.skipNumbers(this.number() & 0x40 ? 2 : 1);
  }
}

/** The parts of a module the census needs: where each function's body lies and what the exports are called. */
function layout(bytes) {
  if (!MAGIC_AND_VERSION.every((byte, at) => bytes[at] === byte)) throw new Error('not a WebAssembly binary');
  const reader = new Reader(bytes, MAGIC_AND_VERSION.length);
  const module = { imported: 0, exports: new Map(), bodies: [], names: new Map() };
  while (reader.at < bytes.length) {
    const section = reader.byte();
    const end = reader.number() + reader.at;
    if (section === SECTION.import) module.imported = importedFunctions(reader);
    if (section === SECTION.export) module.exports = exportedFunctions(reader);
    if (section === SECTION.code) module.bodies = functionBodies(reader);
    if (section === SECTION.custom && reader.text() === 'name') module.names = functionNames(reader, end);
    reader.at = end;
  }
  return module;
}

function importedFunctions(reader) {
  const skipLimits = () => reader.skipNumbers(reader.byte() & 1 ? 2 : 1);
  const skipKind = [() => reader.skipNumbers(1), () => (reader.skip(1), skipLimits()), skipLimits, () => reader.skip(2), () => reader.skipNumbers(2)];
  let functions = 0;
  for (let left = reader.number(); left > 0; left--) {
    reader.text();
    reader.text();
    const kind = reader.byte();
    if (kind >= skipKind.length) throw new Error(`an import of an unknown kind (${kind})`);
    functions += kind === FUNCTION ? 1 : 0;
    skipKind[kind]();
  }
  return functions;
}

function exportedFunctions(reader) {
  const exports = new Map();
  for (let left = reader.number(); left > 0; left--) {
    const name = reader.text(), kind = reader.byte(), index = reader.number();
    if (kind === FUNCTION) exports.set(name, index);
  }
  return exports;
}

function functionBodies(reader) {
  const bodies = [];
  for (let left = reader.number(); left > 0; left--) {
    const end = reader.number() + reader.at;
    bodies.push({ start: reader.at, end });
    reader.at = end;
  }
  return bodies;
}

/** The debugging names, when the build kept them (`strip = false`). */
function functionNames(reader, end) {
  const FUNCTION_NAMES = 1;
  const names = new Map();
  while (reader.at < end) {
    const part = reader.byte();
    const partEnd = reader.number() + reader.at;
    if (part === FUNCTION_NAMES) for (let left = reader.number(); left > 0; left--) names.set(reader.number(), reader.text());
    reader.at = partEnd;
  }
  return names;
}

/** Walks one function, calling `see(instruction)` for each: `{ name?, loops, call?, indirect?, copies?, fills? }`. */
function walk(bytes, body, see) {
  const reader = new Reader(bytes, body.start);
  for (let groups = reader.number(); groups > 0; groups--) reader.skipNumbers(2);
  const open = [];
  let loops = 0;
  while (reader.at < body.end) {
    const opcode = reader.byte();
    const seen = { loops };
    if (opcode === OPCODE.block || opcode === OPCODE.loop || opcode === OPCODE.if) {
      open.push(opcode);
      loops += opcode === OPCODE.loop ? 1 : 0;
      seen.opens = opcode === OPCODE.loop ? 'loop' : 'block';
    }
    if (opcode === OPCODE.end) {
      loops -= open.pop() === OPCODE.loop ? 1 : 0;
      seen.closes = true;
    }
    if (opcode === OPCODE.call) seen.call = new Reader(bytes, reader.at).number();
    if (opcode === OPCODE.callIndirect) seen.indirect = true;

    if (opcode === OPCODE.simd) {
      const number = reader.number();
      seen.name = SIMD[number] ?? `simd.${number}`;
      if (SIMD_SHAPE.memory(number) || SIMD_SHAPE.memoryAndLane(number)) reader.skipMemoryAccess();
      if (SIMD_SHAPE.sixteenBytes(number)) reader.skip(16);
      if (SIMD_SHAPE.lane(number) || SIMD_SHAPE.memoryAndLane(number)) reader.skip(1);
    } else if (opcode === OPCODE.bulk) {
      const number = reader.number();
      if (number >= NUMBERS_AFTER_BULK.length) throw new Error(`an unknown instruction 0xfc ${number}`);
      seen.copies = number === BULK.memoryCopy;
      seen.fills = number === BULK.memoryFill;
      reader.skipNumbers(NUMBERS_AFTER_BULK[number]);
    } else if (opcode >= FIRST_MEMORY_ACCESS && opcode <= LAST_MEMORY_ACCESS) {
      reader.skipMemoryAccess();
    } else if (opcode === OPCODE.brTable) {
      reader.skipNumbers(reader.number() + 1);
    } else if (opcode === OPCODE.selectTyped) {
      reader.skipNumbers(reader.number());
    } else if (opcode === OPCODE.f32Const) {
      reader.skip(4);
    } else if (opcode === OPCODE.f64Const) {
      reader.skip(8);
    } else if (NUMBERS_AFTER.has(opcode)) {
      reader.skipNumbers(NUMBERS_AFTER.get(opcode));
    } else if (!BARE.some(([first, last]) => opcode >= first && opcode <= last)) {
      throw new Error(`an unknown instruction 0x${opcode.toString(16)} at byte ${reader.at - 1}`);
    }
    see(seen);
  }
}

/** One function's own tally. */
function tally(bytes, body) {
  const made = { instructions: 0, loops: 0, simd: 0, simdInLoops: 0, computing: new Map(), copies: 0, fills: 0, indirect: 0, calls: new Set() };
  walk(bytes, body, (seen) => {
    made.instructions += 1;
    made.loops += seen.opens === 'loop' ? 1 : 0;
    made.copies += seen.copies ? 1 : 0;
    made.fills += seen.fills ? 1 : 0;
    made.indirect += seen.indirect ? 1 : 0;
    if (seen.call !== undefined) made.calls.add(seen.call);
    if (!seen.name) return;
    made.simd += 1;
    if (seen.loops === 0) return;
    made.simdInLoops += 1;
    if (!CARRIES.test(seen.name)) made.computing.set(seen.name, (made.computing.get(seen.name) ?? 0) + 1);
  });
  return made;
}

/**
 * What every exported function is made of, itself and all it calls:
 * `{ name, functions, instructions, loops, simd, simdInLoops, computing, copies, fills, indirect }`,
 * where `computing` maps each SIMD instruction that does arithmetic inside a
 * loop to how often it appears. Calls through a table cannot be followed and
 * are only counted (`indirect`).
 */
export function census(bytes) {
  const module = layout(bytes);
  const own = module.bodies.map((body) => tally(bytes, body));
  return [...module.exports].map(([name, index]) => {
    const whole = { name, functions: 0, instructions: 0, loops: 0, simd: 0, simdInLoops: 0, computing: new Map(), copies: 0, fills: 0, indirect: 0 };
    const reached = new Set(), waiting = [index];
    while (waiting.length) {
      const next = waiting.pop();
      const part = own[next - module.imported];
      if (reached.has(next) || !part) continue;
      reached.add(next);
      waiting.push(...part.calls);
      for (const count of ['instructions', 'loops', 'simd', 'simdInLoops', 'copies', 'fills', 'indirect']) whole[count] += part[count];
      for (const [instruction, times] of part.computing) whole.computing.set(instruction, (whole.computing.get(instruction) ?? 0) + times);
    }
    whole.functions = reached.size;
    return whole;
  });
}

/** `i16x8 ×12, i8x16 ×4`: the lane shapes a kernel's loops compute in, most used first. */
export function lanes(computing) {
  const shapes = new Map();
  for (const [instruction, times] of computing) {
    const shape = instruction.split('.')[0];
    shapes.set(shape, (shapes.get(shape) ?? 0) + times);
  }
  return [...shapes].sort((a, b) => b[1] - a[1]).map(([shape, times]) => `${shape} ×${times}`).join(', ');
}

/** The loops of one exported function and of all it calls, a line an instruction, for reading by eye. */
export function listing(bytes, exportName) {
  const module = layout(bytes);
  if (!module.exports.has(exportName)) throw new Error(`no exported function is called ${exportName}`);
  const lines = [], reached = new Set(), waiting = [module.exports.get(exportName)];
  while (waiting.length) {
    const index = waiting.pop();
    const body = module.bodies[index - module.imported];
    if (reached.has(index) || !body) continue;
    reached.add(index);
    lines.push(`function ${index}${module.names.has(index) ? ` ${module.names.get(index)}` : ''}`);
    walk(bytes, body, (seen) => {
      if (seen.call !== undefined) waiting.push(seen.call);
      const inside = '  '.repeat(seen.loops + 1);
      if (seen.opens === 'loop') lines.push(`${inside}loop`);
      else if (seen.name && seen.loops > 0) lines.push(`${inside}${seen.name}`);
      else if (seen.call !== undefined && seen.loops > 0) lines.push(`${inside}call ${seen.call}`);
      else if ((seen.copies || seen.fills) && seen.loops > 0) lines.push(`${inside}memory.${seen.copies ? 'copy' : 'fill'}`);
    });
  }
  return lines.join('\n');
}

function main([path, exportName]) {
  if (!path) throw new Error('usage: node census.mjs lab.wasm [exported function]');
  const bytes = readFileSync(path);
  if (exportName) return console.log(listing(bytes, exportName));
  for (const made of census(bytes)) {
    const bulk = made.copies + made.fills ? `  memory.copy/fill ×${made.copies + made.fills}` : '';
    console.log(`${made.name.padEnd(28)} ${String(made.simdInLoops).padStart(5)} SIMD in ${String(made.loops).padStart(3)} loops  ${lanes(made.computing)}${bulk}`);
  }
}

if (process.argv[1] === fileURLToPath(import.meta.url)) main(process.argv.slice(2));
