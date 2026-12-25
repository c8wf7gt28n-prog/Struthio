// STRUTHIO: the speed lab's stopwatch.
//
// Does a frame fit in a sixtieth of a second on a phone? One command, from
// anywhere, prints the same table every time:
//
//     node arcade/tools/perf/run.mjs
//
// It serves arcade/ on localhost, opens the real page (index.html, struthio.js
// and the committed struthio.wasm: run tools/build.sh first to measure a
// change) in headless Chromium, once shaped like a phone and once like a
// desktop, and plays: the title, a run near the floor, the same run climbing
// the tower, and a pause. In each scene it times, inside the page, every call
// of the exported struthio_frame, every putImageData and every whole animation
// frame, at full speed and with the processor slowed four and six times (the
// usual stand-ins for a mid-range and a slow phone), and counts the refreshes
// of the screen that got no new picture.
//
// The bird is flown blind, by the keyboard alone: "up the tower" is bursts of
// flapping that carry it one to three screens above the floor, with rests on
// whatever island is under it, so the picture scrolls for most of that scene.
// It does not reach the moon; examples/perf_frame.rs draws every height.
//
//     --seconds N    how long each measurement lasts (default 4)
//     --look DIR     also save a picture of every scene there, to see what was measured
//     --json FILE    also write every figure there
//     --wasm FILE    measure this build of the game in place of the committed struthio.wasm
//     --profile      also say, scene by scene, which functions of the game the time went to
//                    (at full speed; give it a --wasm that kept its names: simd.mjs says how to build one)
//
// The page is served cross-origin isolated, which is what makes the page's
// clock fine enough (5 µs) to time a call of a millisecond.
import { createServer } from 'node:http';
import { readFile, writeFile, mkdir } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { extname, join, normalize, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { readable } from './names.mjs';

const { chromium } = createRequire('/')('playwright');

const ARCADE = resolve(fileURLToPath(import.meta.url), '../../..');
const REFRESH_MS = 1000 / 60;
/** How many times slower the processor runs: a desktop, a mid-range phone, a slow phone. */
const SLOWDOWNS = [1, 4, 6];
const DEVICES = [
  { name: 'phone', viewport: { width: 390, height: 844 }, deviceScaleFactor: 3, hasTouch: true, isMobile: true },
  { name: 'desktop', viewport: { width: 1280, height: 800 }, deviceScaleFactor: 1, hasTouch: false, isMobile: false },
];
/** How many times the yardstick of plain arithmetic is run before it is trusted. */
const ARITHMETIC_WARMINGS = 8;
/** The same tower every time, so that every table is of the same flight. */
const SEED = 7;
const KINDS = { '.html': 'text/html', '.js': 'text/javascript', '.mjs': 'text/javascript', '.wasm': 'application/wasm', '.json': 'application/json', '.webmanifest': 'application/manifest+json', '.png': 'image/png', '.jpg': 'image/jpeg', '.webp': 'image/webp', '.mp3': 'audio/mpeg' };

// ---- the page, served ----------------------------------------------------

/** Serves arcade/ on a free port of localhost, cross-origin isolated; `wasm`, if given, is served as the game. */
async function serve(wasm) {
  const server = createServer(async (request, reply) => {
    const path = normalize(decodeURIComponent(new URL(request.url, 'http://localhost').pathname));
    const asked = join(ARCADE, path.endsWith('/') ? `${path}index.html` : path);
    const file = wasm && path === '/struthio.wasm' ? resolve(wasm) : asked;
    try {
      const body = await readFile(file);
      reply.writeHead(200, {
        'Content-Type': KINDS[extname(file)] ?? 'application/octet-stream',
        'Cross-Origin-Opener-Policy': 'same-origin',
        'Cross-Origin-Embedder-Policy': 'require-corp',
        'Cache-Control': 'no-store',
      });
      reply.end(body);
    } catch {
      reply.writeHead(404).end();
    }
  });
  await new Promise((listening) => server.listen(0, '127.0.0.1', listening));
  return server;
}

// ---- the stopwatch, inside the page ---------------------------------------

/** Runs in the page before struthio.js: wraps the three calls that make a frame. */
function stopwatch() {
  const lab = (window.struthioLab = { open: false, frame: [], put: [], whole: [], shown: [], frames: 0 });
  const timed = (times, call) => function (...given) {
    const started = performance.now();
    const answer = call.apply(this, given);
    if (lab.open) times.push(performance.now() - started);
    return answer;
  };

  // The module's exports cannot be changed, so the page is handed a copy with the one call wrapped.
  const instantiate = WebAssembly.instantiate.bind(WebAssembly);
  WebAssembly.instantiate = async (...given) => {
    const made = await instantiate(...given);
    const game = { ...made.instance.exports };
    game.struthio_frame = timed(lab.frame, (now) => { lab.frames++; return made.instance.exports.struthio_frame(now); });
    lab.game = game;
    return { module: made.module, instance: { exports: game } };
  };

  const pen = CanvasRenderingContext2D.prototype;
  pen.putImageData = timed(lab.put, pen.putImageData);

  // A fixed piece of arithmetic, timed a few times: how slow the processor really is just now.
  lab.sums = () => Array.from({ length: 7 }, () => {
    const started = performance.now();
    let sum = 0;
    for (let n = 0; n < 2e6; n++) sum = (sum + n * 7) | 0;
    lab.sum = sum; // kept, so that the sum cannot be optimised away
    return performance.now() - started;
  });

  const request = window.requestAnimationFrame.bind(window);
  window.requestAnimationFrame = (step) => request((now) => {
    const started = performance.now();
    step(now);
    if (lab.open) {
      lab.whole.push(performance.now() - started);
      lab.shown.push(now);
    }
  });
}

/** Opens the stopwatch for a while and returns what it timed. */
async function measure(page, seconds, whileOpen = async () => {}) {
  await page.evaluate(() => {
    const lab = window.struthioLab;
    for (const times of [lab.frame, lab.put, lab.whole, lab.shown]) times.length = 0;
    lab.open = true;
  });
  const until = Date.now() + seconds * 1000;
  while (Date.now() < until) await whileOpen();
  return page.evaluate(() => {
    const lab = window.struthioLab;
    lab.open = false;
    return { frame: lab.frame, put: lab.put, whole: lab.whole, shown: lab.shown, rows: lab.game.struthio_height() };
  });
}

/** The median time of the fixed piece of arithmetic, as the processor is just now. */
async function arithmetic(page) {
  return spread(await page.evaluate(() => window.struthioLab.sums())).median;
}

// ---- playing ---------------------------------------------------------------

const pause = (ms) => new Promise((done) => setTimeout(done, ms));

async function press(page, key, heldMs = 40) {
  await page.keyboard.down(key);
  await pause(heldMs);
  await page.keyboard.up(key);
}

/** Waits until the art is loaded: until frames come quickly again. */
async function untilAwake(page) {
  await page.waitForFunction(() => window.struthioLab.frames > 0, null, { timeout: 60_000 });
  let before = -100;
  for (;;) {
    const frames = await page.evaluate(() => window.struthioLab.frames);
    if (frames - before >= 20 && frames > 30) return;
    before = frames;
    await pause(500);
  }
}

/** Light flapping to either side: the bird hops about the floor. */
async function hop(page) {
  await press(page, 'ArrowRight');
  await pause(260);
  await press(page, 'ArrowLeft');
  await pause(260);
}

/** Flaps in a burst of climbing, and how long the bird then rests its wings, in flaps' time. */
const BURST = { flaps: 45, rest: 15 };

/**
 * A climber: each call is one beat of bursts of flapping to one side, which
 * carry the bird past the islands above it, and rests that give its wings
 * their strength back. A straight flap would only bump its head.
 */
function climber() {
  let beat = 0;
  return async (page) => {
    const within = beat % (BURST.flaps + BURST.rest);
    const side = Math.floor(beat / (BURST.flaps + BURST.rest)) % 2 ? 'ArrowRight' : 'ArrowLeft';
    beat++;
    if (within < BURST.flaps) {
      await press(page, side, 30);
      await pause(70);
    } else {
      await pause(250);
    }
  };
}

/**
 * The scenes, in the order they are played. `reach` gets the game there (at
 * full speed, so that the flight is the same however slow the measurement);
 * `during` keeps it there while the stopwatch is open.
 */
function scenes() {
  const climb = climber();
  return [
    { name: 'title', reach: async () => {}, during: async () => pause(100) },
    { name: 'flying, near the floor', reach: async (page) => { await press(page, 'Enter'); await pause(1500); }, during: hop },
    { name: 'flying, up the tower', reach: async (page) => { for (let beat = 0; beat < 20; beat++) await climb(page); }, during: climb },
    { name: 'paused', reach: async (page) => { await press(page, 'Escape'); await pause(500); }, during: async () => pause(100) },
  ];
}

// ---- the figures -------------------------------------------------------------

/** The middle, the 95th percentile and the worst of some times. */
function spread(times) {
  const sorted = [...times].sort((a, b) => a - b);
  const at = (share) => sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * share))] ?? NaN;
  return { median: at(0.5), p95: at(0.95), worst: sorted[sorted.length - 1] ?? NaN };
}

/** Refreshes of the screen that passed with no new picture, of all there were. */
function missed(shown) {
  let refreshes = 0, late = 0;
  for (let n = 1; n < shown.length; n++) {
    const passed = Math.max(1, Math.round((shown[n] - shown[n - 1]) / REFRESH_MS));
    refreshes += passed;
    late += passed - 1;
  }
  return { refreshes, late };
}

function figures(device, scene, slowdown, timed, sums) {
  const { refreshes, late } = missed(timed.shown);
  return {
    device, scene, slowdown, rows: timed.rows, frames: timed.frame.length, sums,
    frame: spread(timed.frame), put: spread(timed.put), whole: spread(timed.whole),
    over: timed.whole.filter((ms) => ms > REFRESH_MS).length, refreshes, late,
  };
}

const ms = (value) => value.toFixed(2).padStart(6);
const three = ({ median, p95, worst }) => `${ms(median)} ${ms(p95)} ${ms(worst)}`;

/** How much slower plain arithmetic really ran than at full speed in the same scene. */
function reallySlowed(row, rows) {
  const full = rows.find((other) => other.device === row.device && other.scene === row.scene && other.slowdown === 1);
  return `${row.slowdown}x ${(row.sums / full.sums).toFixed(1)}`;
}

function print(rows) {
  const line = '-'.repeat(123);
  console.log('Milliseconds: the median, the 95th percentile and the worst. "whole" is everything the page does in a frame.');
  console.log('"cpu" is the slowdown asked for, then how much slower plain arithmetic really ran in the page.');
  console.log('"over" counts frames whose work took longer than 16.7 ms; "missed" counts refreshes that got no new picture.');
  console.log(line);
  console.log(`${'device'.padEnd(8)}${'scene'.padEnd(24)}${'cpu'.padEnd(10)}${'struthio_frame'.padEnd(22)}${'putImageData'.padEnd(22)}${'whole'.padEnd(22)}${'over'.padEnd(6)}missed`);
  console.log(`${''.padEnd(42)}${'   med    p95  worst   '.repeat(3)}`);
  console.log(line);
  for (const row of rows) {
    const share = row.refreshes ? `${row.late}/${row.refreshes} (${(100 * row.late / row.refreshes).toFixed(0)}%)` : 'no frames';
    console.log(`${row.device.padEnd(8)}${row.scene.padEnd(24)}${reallySlowed(row, rows).padEnd(10)}${three(row.frame)}  ${three(row.put)}  ${three(row.whole)}  ${String(row.over).padEnd(6)}${share}`);
  }
  console.log(line);
  for (const device of new Set(rows.map((row) => row.device))) {
    const first = rows.find((row) => row.device === device);
    console.log(`${device}: a frame of 768 by ${first.rows}`);
  }
}

// ---- the run -------------------------------------------------------------------

function options() {
  const given = process.argv.slice(2);
  const after = (flag) => (given.includes(flag) ? given[given.indexOf(flag) + 1] : undefined);
  return {
    seconds: Number(after('--seconds') ?? 4), look: after('--look'), json: after('--json'),
    wasm: after('--wasm'), profile: given.includes('--profile'),
  };
}

/** How often the profiler looks at what is running, in microseconds. */
const PROFILER_LOOKS_EVERY_US = 100;
/** Functions that took less than this share of a frame's work are left out. */
const SMALLEST_SHARE_SHOWN = 0.01;

/** Plays a scene with the profiler on: the milliseconds of each frame spent in each function. */
async function profile(page, processor, seconds, during) {
  await processor.send('Profiler.enable');
  await processor.send('Profiler.setSamplingInterval', { interval: PROFILER_LOOKS_EVERY_US });
  await processor.send('Profiler.start');
  const { frame } = await measure(page, seconds, during);
  const { profile: { nodes } } = await processor.send('Profiler.stop');
  const spent = new Map();
  for (const { callFrame, hitCount } of nodes) {
    const name = readable(callFrame.functionName || '(nameless)');
    spent.set(name, (spent.get(name) ?? 0) + (hitCount ?? 0) * PROFILER_LOOKS_EVERY_US / 1000 / frame.length);
  }
  spent.delete('(idle)');
  const whole = [...spent.values()].reduce((sum, ms) => sum + ms, 0);
  return [...spent].filter(([, ms]) => ms >= whole * SMALLEST_SHARE_SHOWN).sort((a, b) => b[1] - a[1]);
}

function printProfiles(profiles) {
  for (const { device, scene, spent } of profiles) {
    console.log(`\n${device}, ${scene}, at full speed: milliseconds of each frame, by function`);
    for (const [name, ms] of spent) console.log(`${ms.toFixed(2).padStart(7)}  ${name}`);
  }
}

async function play(browser, address, device, { seconds, look, profile: profiling }) {
  const { name, ...shape } = device;
  const context = await browser.newContext(shape);
  await context.addInitScript(stopwatch);
  const page = await context.newPage();
  const processor = await context.newCDPSession(page);
  await page.goto(`${address}/index.html?seed=${SEED}`);
  await untilAwake(page);
  // Unmeasured at first: the engine compiles the arithmetic in stages, and a yardstick must not change length.
  for (let warming = 0; warming < ARITHMETIC_WARMINGS; warming++) await arithmetic(page);
  const rows = [];
  const profiles = [];
  for (const scene of scenes()) {
    await scene.reach(page);
    for (const slowdown of SLOWDOWNS) {
      await processor.send('Emulation.setCPUThrottlingRate', { rate: slowdown });
      await measure(page, 0.5, () => scene.during(page)); // settle: the first slowed frames are not typical
      const timed = await measure(page, seconds, () => scene.during(page));
      rows.push(figures(name, scene.name, slowdown, timed, await arithmetic(page)));
    }
    await processor.send('Emulation.setCPUThrottlingRate', { rate: 1 });
    if (profiling) profiles.push({ device: name, scene: scene.name, spent: await profile(page, processor, seconds, () => scene.during(page)) });
    if (look) await page.locator('#game').screenshot({ path: join(look, `${name}_${scene.name.replace(/[ ,]+/g, '_')}.png`) });
  }
  await context.close();
  return { rows, profiles };
}

async function main() {
  const wanted = options();
  if (wanted.look) await mkdir(wanted.look, { recursive: true });
  const server = await serve(wanted.wasm);
  const browser = await chromium.launch();
  try {
    const address = `http://127.0.0.1:${server.address().port}`;
    const rows = [];
    const profiles = [];
    for (const device of DEVICES) {
      const played = await play(browser, address, device, wanted);
      rows.push(...played.rows);
      profiles.push(...played.profiles);
    }
    console.log(`STRUTHIO speed lab: ${browser.browserType().name()} ${browser.version()}, headless, ${wanted.seconds} s a measurement`);
    print(rows);
    printProfiles(profiles);
    if (wanted.json) await writeFile(wanted.json, JSON.stringify(rows, null, 1));
  } finally {
    await browser.close();
    server.close();
  }
}

await main();
