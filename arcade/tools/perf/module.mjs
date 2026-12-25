// STRUTHIO: the game module's stopwatch, with no browser around it.
//
//     node arcade/tools/perf/module.mjs [module.wasm]
//
// Runs the built game in Node, which has the same engine as Chrome, and times
// struthio_frame alone: how long the game itself takes to fly and draw a
// frame, without the page, the canvas or the compositor. Ten seconds and
// steady figures, where run.mjs measures everything and takes minutes.
import { readFile } from 'node:fs/promises';
import { fileURLToPath } from 'node:url';

const FRAME_MS = 1000 / 60;
const FRAMES = 900;
const ROOMS = { phone: [390, 844], desktop: [1280, 800] };

/** One signal as src/web/wire.rs lays it out. */
const signals = {
  flag: (name, value) => [0, ...words(name), ...words(value)],
  entropy: (number) => [3, ...long(number)],
  viewport: (width, height) => [4, ...real(width), ...real(height)],
  thumb: (x, y, down) => [5, ...long(1), down ? 0 : 2, 0, ...real(x), ...real(y)],
  key: (code, down) => [6, down ? 1 : 0, 0, ...words(code)],
};
const long = (value) => [...new Uint8Array(new Uint32Array([value]).buffer)];
const real = (value) => [...new Uint8Array(new Float32Array([value]).buffer)];
const words = (text) => [...long(text.length), ...new TextEncoder().encode(text)];

class Game {
  constructor(module, [width, height], touch) {
    this.game = new WebAssembly.Instance(module, {}).exports;
    this.now = 0;
    this.game.struthio_start();
    this.tell(signals.flag('seed', '7'), signals.entropy(7), signals.viewport(width, height));
    if (touch) this.tell(signals.flag('touch', '1'));
    this.frames(60);
  }

  tell(...told) {
    const bytes = told.flat();
    new Uint8Array(this.game.memory.buffer, this.game.struthio_inbox(bytes.length), bytes.length).set(bytes);
    this.game.struthio_signals(bytes.length);
  }

  press(code) {
    this.tell(signals.key(code, true));
    this.frames(2);
    this.tell(signals.key(code, false));
    this.frames(2);
  }

  /** Runs some frames, and says how long each took. `fly` is told the number of each before it runs. */
  frames(count, fly = () => {}) {
    return Array.from({ length: count }, (_, number) => {
      fly(number);
      this.now += FRAME_MS;
      const from = performance.now();
      this.game.struthio_frame(this.now);
      const took = performance.now() - from;
      this.game.struthio_requests();
      return took;
    });
  }
}

function report(scene, times) {
  const sorted = times.slice(times.length / 3).sort((a, b) => a - b); // the first third warms the engine up
  const at = (share) => sorted[Math.floor(share * (sorted.length - 1))].toFixed(2).padStart(8);
  console.log(`${scene.padEnd(30)}${at(0.5)}${at(0.95)}${at(1)}`);
}

/** Left wing, right wing, and so on up the tower: by thumbs on the deck, or by keys. */
const thumbs = (turn, down) => signals.thumb(turn % 2 ? 190 : 578, 1440, down);
const keys = (turn, down) => signals.key(['ArrowUp', 'ArrowRight', 'ArrowUp', 'ArrowLeft'][turn % 4], down);

const file = process.argv[2] ?? fileURLToPath(new URL('../../struthio.wasm', import.meta.url));
const module = new WebAssembly.Module(await readFile(file));
console.log(`${'milliseconds a frame'.padEnd(30)}  median     95%   worst`);
for (const [room, size] of Object.entries(ROOMS)) {
  const game = new Game(module, size, room === 'phone');
  report(`${room}, title`, game.frames(FRAMES));
  game.press('Enter');
  const beat = room === 'phone' ? thumbs : keys;
  const flap = (number) => {
    if (number % 8 === 0) game.tell(beat(number >> 3, true));
    if (number % 8 === 3) game.tell(beat(number >> 3, false));
  };
  report(`${room}, flying`, game.frames(FRAMES, flap));
  game.press('Escape');
  report(`${room}, paused`, game.frames(FRAMES));
}
