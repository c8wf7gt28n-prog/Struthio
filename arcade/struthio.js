// STRUTHIO: the page's side of the game.
//
// The game is one WebAssembly module, written in Rust, that draws every pixel
// itself. This script is its host and does four plain things: it tells the
// game what happened (touches, keys, pads, the size of the room, what was
// stored), asks it for a frame, copies the picture to the canvas, and carries
// out what the game asks for (sounds, music, things to remember).
//
// There is no WebGL and no WebGPU here: a frame is bytes, shown with
// putImageData. The byte layout of every signal and request is the table in
// src/web/wire.rs; `tell` and `carryOut` below follow it line for line.

const canvas = document.getElementById('game');
const room = document.getElementById('room');
const pen = canvas.getContext('2d', { alpha: false });
const sky = document.getElementById('sky');
const skyPen = sky.getContext('2d', { alpha: false });
const MUSIC_FILE = './assets/audio/tarmac-at-midnight-loop.mp3';
/** The module is asked for by this script's own version: the two are only ever used together. */
const GAME_FILE = `./struthio.wasm${new URL(import.meta.url).search}`;
const STORED_UNDER = 'struthio.';
const GAME_KEYS = new Set(['ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown', 'Space', 'Enter', 'Escape', 'KeyA', 'KeyD', 'KeyW', 'KeyS']);

// ---- telling the game what happened -------------------------------------

/** The signals waiting to be delivered before the next frame. */
const waiting = { bytes: new Uint8Array(1 << 12), length: 0 };
const words = new TextEncoder();

function room_for(count) {
  if (waiting.length + count > waiting.bytes.length) {
    const larger = new Uint8Array(Math.max(waiting.bytes.length * 2, waiting.length + count));
    larger.set(waiting.bytes.subarray(0, waiting.length));
    waiting.bytes = larger;
  }
  const view = new DataView(waiting.bytes.buffer, waiting.length, count);
  waiting.length += count;
  return view;
}
const u8 = (value) => room_for(1).setUint8(0, value);
const u32 = (value) => room_for(4).setUint32(0, value, true);
const f32 = (value) => room_for(4).setFloat32(0, value, true);
const f64 = (value) => room_for(8).setFloat64(0, value, true);
function text(value) {
  const bytes = words.encode(value);
  u32(bytes.length);
  const start = waiting.length;
  room_for(bytes.length);
  waiting.bytes.set(bytes, start);
}

const PHASE = { down: 0, move: 1, up: 2, cancel: 3 };
const TOOL = { touch: 0, pen: 1, mouse: 2 };
const tell = {
  flag(name, value) { u8(0); text(name); text(value); },
  stored(key, value) { u8(1); text(key); text(value); },
  forgetful() { u8(2); },
  entropy(number) { u8(3); u32(number); },
  viewport(width, height) { u8(4); f32(width); f32(height); },
  pointer(id, phase, tool, x, y) { u8(5); u32(id); u8(phase); u8(tool); f32(x); f32(y); },
  key(code, down, repeat) { u8(6); u8(down ? 1 : 0); u8(repeat ? 1 : 0); text(code); },
  pad(index, standard, buttons, axes) { u8(7); u8(index); u8(standard ? 1 : 0); u32(buttons); u8(axes.length); axes.forEach(f32); },
  padGone(index) { u8(8); u8(index); },
  focus(here) { u8(9); u8(here ? 1 : 0); },
  musicAt(ms) { u8(10); f64(ms); },
  keepsPictures(keeps) { u8(11); u8(keeps ? 1 : 0); },
  notStored(key) { u8(12); text(key); },
};

/** The day where the player is. Told again whenever the player is back: it may be another by then. */
function tellTheDay() {
  const today = new Date();
  const two = (number) => String(number).padStart(2, '0');
  tell.flag('date', `${today.getFullYear()}-${two(today.getMonth() + 1)}-${two(today.getDate())}`);
}

function tellTheStart() {
  for (const [name, value] of new URLSearchParams(location.search)) tell.flag(name, value);
  tellTheDay();
  if (navigator.maxTouchPoints > 0) tell.flag('touch', '1');
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) tell.flag('calm', '1');
  try {
    for (let i = 0; i < localStorage.length; i++) {
      const key = localStorage.key(i);
      if (key.startsWith(STORED_UNDER)) tell.stored(key, localStorage.getItem(key));
    }
    localStorage.setItem(`${STORED_UNDER}probe`, '1');
    localStorage.removeItem(`${STORED_UNDER}probe`);
  } catch {
    tell.forgetful();
  }
  tell.entropy(crypto.getRandomValues(new Uint32Array(1))[0]);
  tellTheRoom();
}

function tellTheRoom() {
  tell.viewport(room.clientWidth, room.clientHeight);
}

/** A place on the page as a place on the frame. */
function onFrame(event) {
  const box = canvas.getBoundingClientRect();
  return [(event.clientX - box.left) * canvas.width / box.width, (event.clientY - box.top) * canvas.height / box.height];
}

function listen() {
  const pointer = (phase) => (event) => {
    // As the browser is told below to do nothing of its own, it does not do this: and inside another page, a game
    // without the focus hears no keys.
    if (phase === PHASE.down) canvas.focus({ preventScroll: true });
    tell.pointer(event.pointerId, phase, TOOL[event.pointerType] ?? TOOL.mouse, ...onFrame(event));
    event.preventDefault();
  };
  addEventListener('pointerdown', pointer(PHASE.down), { passive: false });
  addEventListener('pointermove', pointer(PHASE.move), { passive: false });
  addEventListener('pointerup', pointer(PHASE.up), { passive: false });
  addEventListener('pointercancel', pointer(PHASE.cancel));
  for (const kind of ['touchstart', 'touchmove', 'contextmenu', 'gesturestart', 'dblclick']) {
    addEventListener(kind, (event) => event.preventDefault(), { passive: false });
  }
  // Browsers allow sound only once the player has done something. A key or a button counts when it goes down, but a
  // finger only when it is lifted.
  for (const kind of ['keydown', 'pointerdown', 'pointerup', 'touchend']) addEventListener(kind, wakeTheSound);
  addEventListener('keydown', (event) => {
    if (event.ctrlKey || event.metaKey || event.altKey) return;
    if (GAME_KEYS.has(event.code)) event.preventDefault();
    tell.key(event.code, true, event.repeat);
  });
  addEventListener('keyup', (event) => tell.key(event.code, false, false));
  addEventListener('resize', tellTheRoom);
  addEventListener('blur', () => tell.focus(false));
  addEventListener('focus', () => tell.focus(true));
  document.addEventListener('visibilitychange', () => {
    tellTheDay();
    tell.focus(document.visibilityState === 'visible');
    hushWhileHidden();
  });
  addEventListener('gamepaddisconnected', (event) => tell.padGone(event.gamepad.index));
}

function tellThePads() {
  for (const pad of navigator.getGamepads?.() ?? []) {
    if (!pad?.connected) continue;
    const buttons = pad.buttons.reduce((bits, button, n) => (n < 32 && button.pressed ? bits | (1 << n) : bits), 0);
    tell.pad(pad.index, pad.mapping === 'standard', buttons >>> 0, [...pad.axes].slice(0, 16));
  }
}

// ---- sound --------------------------------------------------------------

const sound = { context: null, out: null, learnt: new Map() };
const music = { wanted: null, loading: null, buffer: null, playing: null, gain: null, tone: null, startedAt: 0 };

/** To be called for everything the player does: makes the sound at first, and starts it whenever it is not running. */
function wakeTheSound() {
  if (!sound.context) {
    const Context = window.AudioContext ?? window.webkitAudioContext;
    if (!Context) return;
    sound.context = new Context({ latencyHint: 'interactive' });
    sound.out = sound.context.createDynamicsCompressor();
    sound.out.connect(sound.context.destination);
    for (const [id, samples] of sound.learnt) sound.learnt.set(id, asBuffer(samples));
    if (music.wanted) setMusic(music.wanted);
  }
  if (sound.context.state !== 'running') sound.context.resume().catch(() => {});
}

/** A page nobody can see makes no sound. */
function hushWhileHidden() {
  if (!sound.context) return;
  const hidden = document.visibilityState === 'hidden';
  (hidden ? sound.context.suspend() : sound.context.resume()).catch(() => {});
}

function asBuffer({ rate, samples }) {
  const buffer = sound.context.createBuffer(1, Math.max(1, samples.length), rate);
  buffer.copyToChannel(samples, 0);
  return buffer;
}

function learn(id, rate, samples) {
  sound.learnt.set(id, sound.context ? asBuffer({ rate, samples }) : { rate, samples });
}

function play(id, gain, pan, pitch) {
  const buffer = sound.learnt.get(id);
  if (!sound.context || !(buffer instanceof AudioBuffer)) return;
  const source = sound.context.createBufferSource();
  const level = sound.context.createGain();
  source.buffer = buffer;
  source.playbackRate.value = pitch;
  level.gain.value = gain;
  let last = source.connect(level);
  if (sound.context.createStereoPanner) {
    const side = sound.context.createStereoPanner();
    side.pan.value = pan;
    last = last.connect(side);
  }
  last.connect(sound.out);
  source.start();
}

/** Muffled at 0, as recorded at 1: where the low-pass filter closes. */
const brightnessAsHertz = (brightness) => 300 * (20000 / 300) ** Math.min(1, Math.max(0, brightness));

function setMusic(wanted) {
  music.wanted = wanted;
  if (!sound.context) return;
  if (!music.gain) {
    music.gain = sound.context.createGain();
    music.gain.gain.value = 0;
    music.tone = sound.context.createBiquadFilter();
    music.tone.type = 'lowpass';
    music.tone.connect(music.gain).connect(sound.context.destination);
  }
  const now = sound.context.currentTime;
  const glide = Math.max(0.01, wanted.glideMs / 3000);
  music.gain.gain.setTargetAtTime(wanted.playing ? wanted.gain : 0, now, glide);
  music.tone.frequency.setTargetAtTime(brightnessAsHertz(wanted.brightness), now, glide);
  if (wanted.playing && !music.playing) startMusic();
  if (!wanted.playing && music.playing) {
    music.playing.stop(now + glide * 4);
    music.playing = null;
  }
}

async function startMusic() {
  music.loading ??= fetch(MUSIC_FILE).then((reply) => reply.arrayBuffer()).then((file) => sound.context.decodeAudioData(file));
  try {
    music.buffer = await music.loading;
  } catch {
    music.loading = null;
    return;
  }
  if (music.playing || !music.wanted?.playing) return;
  music.playing = sound.context.createBufferSource();
  music.playing.buffer = music.buffer;
  music.playing.loop = true;
  music.playing.connect(music.tone);
  music.startedAt = sound.context.currentTime;
  music.playing.start();
}

function tellTheMusic() {
  if (music.playing) tell.musicAt(((sound.context.currentTime - music.startedAt) % music.buffer.duration) * 1000);
}

// ---- carrying out what the game asks -------------------------------------

const said = new TextDecoder();

function carryOut(memory, start, length) {
  const view = new DataView(memory.buffer, start, length);
  let at = 0;
  const byte = () => view.getUint8(at++);
  const u16 = () => view.getUint16((at += 2) - 2, true);
  const long = () => view.getUint32((at += 4) - 4, true);
  const real = () => view.getFloat32((at += 4) - 4, true);
  const bytes = (count) => new Uint8Array(memory.buffer.slice(start + at, start + (at += count)));
  const line = () => said.decode(bytes(long()));
  while (at < length) {
    const request = read();
    if (!request) return; // a request this page does not know: the rest cannot be read
    try {
      request();
    } catch (error) {
      console.warn('STRUTHIO: a request could not be carried out', error); // a sound that fails must not stop the game
    }
  }

  /** Reads one request and returns what carries it out. */
  function read() {
    switch (byte()) {
      case 0: { const id = u16(), rate = long(), samples = new Float32Array(bytes(long() * 4).buffer); return () => learn(id, rate, samples); }
      case 1: { const id = u16(), gain = real(), pan = real(), pitch = real(); return () => play(id, gain, pan, pitch); }
      case 2: { const wanted = { playing: byte() === 1, gain: real(), brightness: real(), glideMs: u16() }; return () => setMusic(wanted); }
      case 3: { const key = line(), value = line(); return () => remember(key, value); }
      case 4: { const key = line(); return () => localStorage.removeItem(key); }
      case 5: { const ms = u16(); return () => navigator.vibrate?.(ms); }
      case 6: { const words = line(); return () => { document.getElementById('spoken').textContent = words; }; }
      case 7: { const name = line(), width = long(), pixels = new Uint8ClampedArray(bytes(width * long() * 4).buffer); return () => { album.picture = asFile(name, new ImageData(pixels, width)); }; }
      case 8: return () => keepThePicture();
      default: return null;
    }
  }
}

/** The game is told when there was no room, so that it can tell the player. */
function remember(key, value) {
  try {
    localStorage.setItem(key, value);
  } catch {
    tell.notStored(key);
  }
}

// ---- pictures to keep ----------------------------------------------------

/** What keeps a picture for the player, if anything does, and the last picture: a promise of its file. */
const album = { keeper: null, picture: null };

/**
 * A page of its own can always keep one. A page inside another may not be allowed to, but the one around it may offer
 * a way: a promise of a function that takes the file, left in `window.pictureKeeper` before this script runs.
 */
async function findAKeeper() {
  album.keeper = window.parent === window ? shareOrDownload : await Promise.resolve(window.pictureKeeper).catch(() => null);
  if (album.keeper) tell.keepsPictures(true);
}

/** The file is made as soon as there is a picture: a phone opens its share sheet only right after a touch. */
function asFile(name, picture) {
  const sheet = document.createElement('canvas');
  sheet.width = picture.width;
  sheet.height = picture.height;
  sheet.getContext('2d').putImageData(picture, 0, 0);
  return new Promise((done) => sheet.toBlob((png) => done(new File([png], name, { type: 'image/png' })), 'image/png'));
}

async function keepThePicture() {
  try {
    await album.keeper(await album.picture);
  } catch (error) {
    console.info('STRUTHIO: pictures cannot be kept here', error);
    tell.keepsPictures(false);
  }
}

/** To the photographs of a phone by its share sheet, to a computer as a download. */
async function shareOrDownload(file) {
  if (matchMedia('(pointer: coarse)').matches && navigator.canShare?.({ files: [file] })) {
    try {
      return await navigator.share({ files: [file] });
    } catch (error) {
      if (error.name === 'AbortError') return; // the player closed the sheet
    }
  }
  const link = document.createElement('a');
  link.href = URL.createObjectURL(file);
  link.download = file.name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 10_000);
}

// ---- the loop ------------------------------------------------------------

/** Shows the picture as large as the room allows, in its own shape. True if the canvas had to change, which wipes it. */
function fitTheCanvas(width, height) {
  const another = canvas.width !== width || canvas.height !== height;
  if (another) {
    canvas.width = width;
    canvas.height = height;
  }
  const scale = Math.min(room.clientWidth / width, room.clientHeight / height);
  canvas.style.width = `${Math.floor(width * scale)}px`;
  canvas.style.height = `${Math.floor(height * scale)}px`;
  return another;
}

/** What is free above the picture, beside a phone's camera, shows its sky going on: the uppermost row, drawn out. */
function goOnAbove(picture) {
  const { left, top, width } = canvas.getBoundingClientRect();
  sky.hidden = top <= 0;
  if (sky.hidden) return;
  Object.assign(sky.style, { left: `${left}px`, width: `${width}px`, height: `${top}px` });
  skyPen.putImageData(picture, 0, 0, 0, 0, picture.width, 1);
}

function run(game) {
  const { memory } = game;
  const deliver = () => {
    new Uint8Array(memory.buffer, game.struthio_inbox(waiting.length), waiting.length).set(waiting.bytes.subarray(0, waiting.length));
    game.struthio_signals(waiting.length);
    waiting.length = 0;
  };
  const obey = () => {
    // The outbox may move as it is written: ask how much first, then where.
    const length = game.struthio_requests();
    carryOut(memory, game.struthio_outbox(), length);
  };
  const frame = (now) => {
    tellThePads();
    tellTheMusic();
    deliver();
    if (game.struthio_frame(now)) {
      const width = game.struthio_width(), height = game.struthio_height();
      const picture = new ImageData(new Uint8ClampedArray(memory.buffer, game.struthio_picture(), width * height * 4), width, height);
      const rows = fitTheCanvas(width, height) ? height : game.struthio_fresh_rows();
      pen.putImageData(picture, 0, 0, 0, 0, width, rows);
      goOnAbove(picture);
      document.getElementById('waking').hidden = true;
    }
    obey();
    requestAnimationFrame(guarded(frame, game));
  };
  game.struthio_start();
  tellTheStart();
  listen();
  findAKeeper();
  // A hidden page is given no frames and may be closed without another word: the run is saved at once.
  document.addEventListener('visibilitychange', guarded(() => {
    if (document.visibilityState !== 'hidden') return;
    deliver();
    obey();
  }, game));
  requestAnimationFrame(guarded(frame, game));
}

/** Never a blank page: whatever stops the game is said in words. */
function guarded(step, game) {
  return (now) => {
    try {
      step(now);
    } catch (error) {
      const length = game.struthio_trouble_len?.() ?? 0;
      const trouble = length ? said.decode(new Uint8Array(game.memory.buffer, game.struthio_trouble(), length)) : String(error);
      stopWith(trouble);
    }
  };
}

function stopWith(trouble) {
  document.getElementById('trouble-words').textContent = trouble;
  document.getElementById('trouble').hidden = false;
  document.getElementById('waking').hidden = true;
  document.getElementById('trouble-again').onclick = () => location.reload();
}

async function load() {
  const file = await fetch(GAME_FILE).catch(() => ({ ok: false, status: 'no network' }));
  if (!file.ok) throw new Error(`The game could not be fetched (${file.status}).`);
  const code = await file.arrayBuffer();
  if (!globalThis.WebAssembly?.validate(code)) throw new Error('This browser is too old to play. Any from 2023 or later will do.');
  const { instance } = await WebAssembly.instantiate(code, {});
  return instance.exports;
}

/** Has sw.js keep a copy of the game for when there is no network. A page inside another page is a guest and keeps nothing. */
async function keepACopy() {
  if (window.parent !== window) return;
  try {
    await navigator.serviceWorker?.register('./sw.js', { updateViaCache: 'none' });
  } catch (error) {
    console.info('STRUTHIO: no copy could be kept, so the game needs a network', error);
  }
}

load().then(run, (error) => stopWith(String(error.message ?? error))).then(keepACopy);
