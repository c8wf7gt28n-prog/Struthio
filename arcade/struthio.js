// STRUTHIO: the page's side of the game.
//
// The game is one WebAssembly module, written in Rust, that draws every pixel
// itself. This script is its host. It tells the game what happened (touches,
// keys, controllers, the size of the room, what was stored), asks it for a
// frame, copies the picture to the canvas, and carries out what the game asks
// for (sounds, music, things to remember).
//
// There is no WebGL and no WebGPU here: a frame is bytes, shown with
// putImageData. src/web/wire.rs says how signals and requests are written in
// bytes; `tell` and `REQUESTS` below follow it line for line.

const byId = (id) => document.getElementById(id);
const canvas = byId('game');
const room = byId('room');
const sky = byId('sky');
const pen = canvas.getContext('2d', { alpha: false });
const skyPen = sky.getContext('2d', { alpha: false });

/** A page inside another page is a guest there. */
const isGuest = window.parent !== window;

// ---- from the first byte to the last frame --------------------------------

/** The module of this script's own version: the two only ever go together. */
const GAME_FILE = `./struthio.wasm${new URL(import.meta.url).search}`;

async function start() {
  try {
    run(await load());
  } catch (error) {
    stopWith(error.message);
  }
  keepACopy();
}

async function load() {
  const offline = { ok: false, status: 'no network' };
  const file = await fetch(GAME_FILE).catch(() => offline);
  if (!file.ok) {
    throw new Error(`The game could not be fetched (${file.status}).`);
  }
  const code = await file.arrayBuffer();
  if (!globalThis.WebAssembly?.validate(code)) {
    throw new Error(
      'This browser is too old to play. Any from 2023 or later will do.',
    );
  }
  const { instance } = await WebAssembly.instantiate(code);
  return instance.exports;
}

function run(game) {
  game.struthio_start();
  tellTheStart();
  listen(game);
  findAKeeper();
  // Every frame asks for the one after it.
  const next = guarded(game, (now) => {
    frame(game, now);
    requestAnimationFrame(next);
  });
  requestAnimationFrame(next);
}

function frame(game, now) {
  tellTheRoom();
  tellThePads();
  tellTheMusic();
  deliver(game);
  if (game.struthio_frame(now)) show(game);
  obey(game);
}

/**
 * To make room for the inbox, the game's memory may have to grow, and every
 * view of it that was taken before is then empty. So first where, then a view.
 */
function deliver(game) {
  const inbox = game.struthio_inbox(waiting.length);
  new Uint8Array(game.memory.buffer, inbox, waiting.length).set(waiting);
  game.struthio_signals();
  waiting.length = 0;
}

function show(game) {
  const width = game.struthio_width();
  const height = game.struthio_height();
  const pixels = new Uint8ClampedArray(
    game.memory.buffer,
    game.struthio_picture(),
    width * height * 4,
  );
  const picture = new ImageData(pixels, width, height);
  fitTheCanvas(width, height);
  pen.putImageData(picture, 0, 0, 0, 0, width, game.struthio_fresh_rows());
  goOnAbove(picture);
  byId('waking').hidden = true;
}

/**
 * The memory may grow as the game writes, too. So first how much it wrote,
 * then where, and then a view.
 */
function obey(game) {
  const length = game.struthio_requests();
  const address = game.struthio_outbox();
  const outbox = new Outbox(
    new Uint8Array(game.memory.buffer, address, length),
  );
  while (outbox.unread.length > 0) {
    const request = REQUESTS[outbox.u8()];
    if (!request) return; // what follows cannot be read
    const [carryOut, ...kinds] = request;
    const parts = kinds.map((kind) => outbox[kind]());
    try {
      carryOut(...parts);
    } catch (error) {
      // A sound that fails must not stop the game.
      console.warn('STRUTHIO: a request could not be carried out', error);
    }
  }
}

// ---- telling the game what happened ---------------------------------------

/** What will be delivered before the next frame, as bytes. */
const waiting = [];

function write(...parts) {
  for (const byte of parts.flat()) waiting.push(byte);
}

/** The lowest byte first, as in every machine that has a browser. */
const bytesOf = (numbers) => [...new Uint8Array(numbers.buffer)];
const u8 = (number) => [number];
const bool = (yes) => [yes ? 1 : 0];
const u32 = (number) => bytesOf(Uint32Array.of(number));
const f32 = (number) => bytesOf(Float32Array.of(number));
const f64 = (number) => bytesOf(Float64Array.of(number));
const sticks = (axes) => [axes.length, ...axes.flatMap(f32)];
const text = (words) => {
  const bytes = [...new TextEncoder().encode(words)];
  return [...u32(bytes.length), ...bytes];
};

const tell = {
  flag: (name, value) => write(u8(0), text(name), text(value)),
  stored: (key, value) => write(u8(1), text(key), text(value)),
  forgetful: () => write(u8(2)),
  entropy: (number) => write(u8(3), u32(number)),
  room: (width, height) => write(u8(4), f32(width), f32(height)),
  pointer: (id, phase, tool, x, y) =>
    write(u8(5), u32(id), u8(phase), u8(tool), f32(x), f32(y)),
  key: (down, repeat, code) =>
    write(u8(6), bool(down), bool(repeat), text(code)),
  pad: (index, standard, buttons, axes) =>
    write(u8(7), u8(index), bool(standard), u32(buttons), sticks(axes)),
  padGone: (index) => write(u8(8), u8(index)),
  focus: (here) => write(u8(9), bool(here)),
  musicAt: (ms) => write(u8(10), f64(ms)),
  keepsPictures: (keeps) => write(u8(11), bool(keeps)),
  notStored: (key) => write(u8(12), text(key)),
};

function tellTheStart() {
  for (const [name, value] of new URLSearchParams(location.search)) {
    tell.flag(name, value);
  }
  tellTheDay();
  if (navigator.maxTouchPoints > 0) tell.flag('touch', '1');
  if (matchMedia('(prefers-reduced-motion: reduce)').matches) {
    tell.flag('calm', '1');
  }
  tellWhatIsStored();
  tell.entropy(crypto.getRandomValues(new Uint32Array(1))[0]);
}

/**
 * The day where the player is. It is told again whenever the player is back:
 * it may be another by then.
 */
function tellTheDay() {
  const today = new Date();
  const two = (number) => String(number).padStart(2, '0');
  const month = two(today.getMonth() + 1);
  tell.flag('date', `${today.getFullYear()}-${month}-${two(today.getDate())}`);
}

/** Other pages of the same address may keep things too. */
const STORED_UNDER = 'struthio.';

/** Every key with its value. To ask may be forbidden: then there is nothing. */
function whatIsStored() {
  try {
    return Object.entries(localStorage)
      .filter(([key]) => key.startsWith(STORED_UNDER))
      .sort();
  } catch {
    return [];
  }
}

function tellWhatIsStored() {
  for (const [key, value] of whatIsStored()) tell.stored(key, value);
  try {
    // Whether anything more can be kept shows only when it is tried.
    localStorage.setItem(`${STORED_UNDER}probe`, '1');
    localStorage.removeItem(`${STORED_UNDER}probe`);
  } catch {
    tell.forgetful();
  }
}

/** No event tells of every change: a phone may move the edges of its screen. */
function tellTheRoom() {
  tell.room(room.clientWidth, room.clientHeight);
}

/** A signal has one bit for each button. */
const MOST_BUTTONS = 32;
/** A stick has two axes, and eight sticks are plenty. */
const MOST_AXES = 16;

function tellThePads() {
  for (const pad of gamepads()) {
    if (!pad?.connected) continue;
    const buttons = held(pad.buttons);
    if (buttons) wakeTheSound();
    const standard = pad.mapping === 'standard';
    const axes = pad.axes.slice(0, MOST_AXES);
    tell.pad(pad.index, standard, buttons, axes);
  }
}

/** None if the browser knows none, or if this page may not ask for them. */
function gamepads() {
  try {
    return navigator.getGamepads();
  } catch {
    return [];
  }
}

/** Which buttons are down: bit `n` is button `n`. */
function held(buttons) {
  return buttons
    .slice(0, MOST_BUTTONS)
    .reduce((bits, { pressed }, n) => bits | (pressed ? 1 << n : 0), 0);
}

// ---- listening to the player ----------------------------------------------

const PHASES = ['pointerdown', 'pointermove', 'pointerup', 'pointercancel'];
const TOOLS = { touch: 0, pen: 1, mouse: 2 };
/** The page would scroll by some of these. */
const GAME_KEYS = [
  'ArrowLeft', 'ArrowRight', 'ArrowUp', 'ArrowDown',
  'KeyA', 'KeyD', 'KeyW', 'KeyS',
  'Space', 'Enter', 'Escape',
];
/** A browser would answer these by scrolling, zooming or opening a menu. */
const UNWANTED = [
  'touchstart', 'touchmove', 'contextmenu', 'gesturestart', 'dblclick',
];
/**
 * Browsers allow sound only once the player has done something. A key or a
 * button counts when it goes down, but a finger only when it is lifted. Of a
 * controller's buttons there is no event: see `tellThePads`.
 */
const ALLOWS_SOUND = ['keydown', 'pointerdown', 'pointerup', 'touchend'];

/** Called off once the game has stopped: then this is a page like any other. */
const listening = new AbortController();

function listen(game) {
  // What is not passive can keep the browser from what it would do itself.
  const options = { passive: false, signal: listening.signal };
  const hear = (kind, act) => addEventListener(kind, act, options);
  const prevent = (event) => event.preventDefault();
  for (const kind of PHASES) hear(kind, tellThePointer);
  for (const kind of UNWANTED) hear(kind, prevent);
  for (const kind of ALLOWS_SOUND) hear(kind, wakeTheSound);
  hear('keydown', pressAKey);
  hear('keyup', (event) => tell.key(false, false, event.code));
  hear('blur', () => tell.focus(false));
  hear('focus', () => tell.focus(true));
  hear('gamepaddisconnected', (event) => tell.padGone(event.gamepad.index));
  const comesOrGoes = guarded(game, () => comeOrGo(game));
  document.addEventListener('visibilitychange', comesOrGoes);
}

function tellThePointer(event) {
  // A browser that is told to do nothing of its own gives no focus either, and
  // without it a game inside another page hears no keys.
  if (event.type === 'pointerdown') canvas.focus({ preventScroll: true });
  const phase = PHASES.indexOf(event.type);
  const tool = TOOLS[event.pointerType] ?? TOOLS.mouse;
  tell.pointer(event.pointerId, phase, tool, ...onPicture(event));
  event.preventDefault();
}

/** A place on the page as a place on the picture. */
function onPicture(event) {
  const box = canvas.getBoundingClientRect();
  return [
    ((event.clientX - box.left) * canvas.width) / box.width,
    ((event.clientY - box.top) * canvas.height) / box.height,
  ];
}

function pressAKey(event) {
  if (event.ctrlKey || event.metaKey || event.altKey) return;
  if (GAME_KEYS.includes(event.code)) event.preventDefault();
  tell.key(true, event.repeat, event.code);
}

/** What was stored when this page began, or when the player turned away. */
let storedBefore = String(whatIsStored());

/** The player turned to another page, or is back. */
function comeOrGo(game) {
  const here = document.visibilityState === 'visible';
  if (here && String(whatIsStored()) !== storedBefore) {
    // The game was played in another tab. This one would store what it knows
    // of records and settings over the new ones: so it begins afresh.
    location.reload();
    return;
  }
  tellTheDay();
  tell.focus(here);
  if (here) {
    sound.context?.resume();
    return;
  }
  sound.context?.suspend();
  // A hidden page is given no frames, and may be closed without another word:
  // the run is saved at once.
  deliver(game);
  obey(game);
  storedBefore = String(whatIsStored());
}

// ---- carrying out what the game asks --------------------------------------

/** Every request by its number: what carries it out, and what comes with it. */
const REQUESTS = [
  [learn, 'u16', 'u32', 'samples'],
  [play, 'u16', 'f32', 'f32', 'f32'],
  [setMusic, 'bool', 'f32', 'f32', 'u16'],
  [store, 'text', 'text'],
  [forget, 'text'],
  [buzz, 'u16'],
  [announce, 'text'],
  [develop, 'text', 'picture'],
  [keepThePicture],
];

/** What the game wrote, read from the front. */
class Outbox {
  constructor(unread) {
    this.unread = unread;
  }

  /**
   * The next bytes, in a copy. A number is only read from a place that its
   * size divides: the start of a copy is one.
   */
  take(count) {
    const taken = this.unread.slice(0, count);
    this.unread = this.unread.subarray(count);
    return taken;
  }

  u8() {
    return this.take(1)[0];
  }

  bool() {
    return this.u8() !== 0;
  }

  u16() {
    return new Uint16Array(this.take(2).buffer)[0];
  }

  u32() {
    return new Uint32Array(this.take(4).buffer)[0];
  }

  f32() {
    return new Float32Array(this.take(4).buffer)[0];
  }

  text() {
    return new TextDecoder().decode(this.take(this.u32()));
  }

  samples() {
    return new Float32Array(this.take(this.u32() * 4).buffer);
  }

  picture() {
    const width = this.u32();
    const height = this.u32();
    const pixels = this.take(width * height * 4);
    return new ImageData(new Uint8ClampedArray(pixels.buffer), width, height);
  }
}

/** The game is told when there was no room: so it can tell the player. */
function store(key, value) {
  try {
    localStorage.setItem(key, value);
  } catch {
    tell.notStored(key);
  }
}

function forget(key) {
  localStorage.removeItem(key);
}

function buzz(ms) {
  navigator.vibrate?.(ms);
}

function announce(words) {
  byId('spoken').textContent = words;
}

// ---- sound ----------------------------------------------------------------

/** The sounds the game has taught, by number, and what they are played on. */
const sound = { learnt: new Map(), context: null, out: null };

/**
 * Called whenever the player does something: a browser may stop the sound at
 * any time.
 */
function wakeTheSound() {
  if (!sound.context) makeTheSound();
  if (sound.context.state !== 'running') sound.context.resume();
}

function makeTheSound() {
  const context = new AudioContext();
  sound.context = context;
  sound.out = new DynamicsCompressorNode(context);
  sound.out.connect(context.destination);
  music.tone = new BiquadFilterNode(context, {
    type: 'lowpass',
    frequency: BRIGHT_HERTZ,
  });
  music.level = new GainNode(context, { gain: 0 });
  music.tone.connect(music.level).connect(context.destination);
  if (music.wanted) glideTheMusic();
}

function learn(id, rate, samples) {
  const buffer = new AudioBuffer({ length: samples.length, sampleRate: rate });
  buffer.copyToChannel(samples, 0);
  sound.learnt.set(id, buffer);
}

/**
 * A sound that still cannot be heard after this is called off. The phone was
 * ringing, say, and what it tells of is over.
 */
const TOO_LATE_MS = 250;

function play(id, gain, pan, pitch) {
  const { learnt, context, out } = sound;
  if (!context) return; // the player has not done anything yet
  const source = new AudioBufferSourceNode(context, {
    buffer: learnt.get(id),
    playbackRate: pitch,
  });
  source
    .connect(new GainNode(context, { gain }))
    .connect(new StereoPannerNode(context, { pan }))
    .connect(out);
  source.start();
  // While the sound stands still, so does its clock: all that is asked for
  // would be heard at once in the end.
  const callOff = () => {
    if (context.state !== 'running') source.stop();
  };
  setTimeout(callOff, TOO_LATE_MS);
}

// ---- music ----------------------------------------------------------------

const MUSIC_FILE = './assets/audio/tarmac-at-midnight-loop.mp3';
/** Where the filter closes when the music is most muffled, and when not. */
const MUFFLED_HERTZ = 300;
const BRIGHT_HERTZ = 20_000;
/** Anything quicker clicks. */
const QUICKEST_GLIDE_S = 0.01;

/** What the game wants of the loop, and what it is played on. */
const music = {
  wanted: null,
  loading: null,
  source: null,
  startedAt: 0,
  end: null,
  tone: null,
  level: null,
};

function setMusic(playing, gain, brightness, glideMs) {
  music.wanted = { playing, gain, brightness, glideMs };
  if (sound.context) glideTheMusic();
}

function glideTheMusic() {
  const { playing, gain, brightness, glideMs } = music.wanted;
  const now = sound.context.currentTime;
  // The browser asks in how many seconds nearly two thirds of the way are to be
  // done. In three times as long 95 % are, and for the game that is a glide.
  const glide = Math.max(QUICKEST_GLIDE_S, glideMs / 3000);
  const hertz = MUFFLED_HERTZ * (BRIGHT_HERTZ / MUFFLED_HERTZ) ** brightness;
  music.level.gain.setTargetAtTime(playing ? gain : 0, now, glide);
  music.tone.frequency.setTargetAtTime(hertz, now, glide);
  clearTimeout(music.end);
  if (playing && !music.source) startTheMusic();
  if (!playing) music.end = setTimeout(endTheMusic, glide * 7000);
}

/** When a thousandth of it is left, and it was not wanted again meanwhile. */
function endTheMusic() {
  music.source?.stop();
  music.source = null;
}

async function startTheMusic() {
  music.loading ??= loadTheMusic();
  const buffer = await music.loading;
  // By now the game may want something else.
  if (!buffer || music.source || !music.wanted.playing) return;
  music.source = new AudioBufferSourceNode(sound.context, {
    buffer,
    loop: true,
  });
  music.source.connect(music.tone);
  music.startedAt = sound.context.currentTime;
  music.source.start();
}

async function loadTheMusic() {
  try {
    const file = await fetch(MUSIC_FILE);
    return await sound.context.decodeAudioData(await file.arrayBuffer());
  } catch {
    music.loading = null; // to be tried again when music is next wanted
  }
}

function tellTheMusic() {
  if (!music.source) return;
  const played = sound.context.currentTime - music.startedAt;
  tell.musicAt((played % music.source.buffer.duration) * 1000);
}

// ---- pictures to keep -----------------------------------------------------

/** The last picture, as a promise of its file, and what can keep it, if any. */
const album = { picture: null, keeper: null };

/**
 * A page of its own can always keep one. A guest may not be allowed to, but
 * the page around it may offer a way: a promise of a function that takes the
 * file, left in `window.pictureKeeper` before this script runs.
 */
async function findAKeeper() {
  album.keeper = isGuest
    ? await window.pictureKeeper?.catch(() => null)
    : shareOrDownload;
  if (album.keeper) tell.keepsPictures(true);
}

/**
 * The file is made as soon as there is a picture: a phone opens its share
 * sheet only right after a touch.
 */
function develop(name, picture) {
  const paper = document.createElement('canvas');
  paper.width = picture.width;
  paper.height = picture.height;
  paper.getContext('2d').putImageData(picture, 0, 0);
  album.picture = new Promise((done) => {
    paper.toBlob((png) => done(new File([png], name, { type: 'image/png' })));
  });
}

async function keepThePicture() {
  try {
    await album.keeper(await album.picture);
  } catch (error) {
    console.info('STRUTHIO: pictures cannot be kept here', error);
    tell.keepsPictures(false);
  }
}

/** To the photographs of a phone by its share sheet, or as a download. */
async function shareOrDownload(file) {
  const onAPhone = matchMedia('(pointer: coarse)').matches;
  if (onAPhone && navigator.canShare?.({ files: [file] })) {
    try {
      return await navigator.share({ files: [file] });
    } catch (error) {
      if (error.name === 'AbortError') return; // the player closed the sheet
    }
  }
  download(file);
}

/** How long a browser may take to begin to read what it is to download. */
const DOWNLOAD_MS = 10_000;

function download(file) {
  const link = document.createElement('a');
  link.href = URL.createObjectURL(file);
  link.download = file.name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), DOWNLOAD_MS);
}

// ---- the canvas in its room -----------------------------------------------

/** As large as the room allows, in the picture's own shape. */
function fitTheCanvas(width, height) {
  // This wipes it: so only when it must be.
  if (canvas.width !== width || canvas.height !== height) {
    canvas.width = width;
    canvas.height = height;
  }
  const scale = Math.min(room.clientWidth / width, room.clientHeight / height);
  canvas.style.width = `${Math.floor(width * scale)}px`;
  canvas.style.height = `${Math.floor(height * scale)}px`;
}

/**
 * What is free above the picture, beside a phone's camera, shows its sky going
 * on: the uppermost row, drawn out.
 */
function goOnAbove(picture) {
  const { left, top, width } = canvas.getBoundingClientRect();
  sky.hidden = top <= 0;
  if (sky.hidden) return;
  sky.style.left = `${left}px`;
  sky.style.width = `${width}px`;
  sky.style.height = `${top}px`;
  skyPen.putImageData(picture, 0, 0, 0, 0, picture.width, 1);
}

// ---- when something goes wrong --------------------------------------------

/**
 * Never a blank page: whatever stops the game is said in words. And what has
 * stopped is not asked again: it would only stop once more, with other words.
 */
function guarded(game, step) {
  return (given) => {
    if (listening.signal.aborted) return;
    try {
      step(given);
    } catch (error) {
      stopWith(lastWords(game) || String(error));
    }
  };
}

/** What the game said of its own end, if it was the game that ended. */
function lastWords(game) {
  const words = new Uint8Array(
    game.memory.buffer,
    game.struthio_trouble(),
    game.struthio_trouble_len(),
  );
  return new TextDecoder().decode(words);
}

/** While the page listens, no finger and no key can press TRY AGAIN. */
function stopWith(trouble) {
  listening.abort();
  sound.context?.close();
  byId('trouble-words').textContent = trouble;
  byId('trouble').hidden = false;
  byId('waking').hidden = true;
  byId('trouble-again').onclick = () => location.reload();
}

// ---- a copy for when there is no network ----------------------------------

/** Kept by sw.js. A guest keeps nothing. */
async function keepACopy() {
  if (isGuest) return;
  try {
    await navigator.serviceWorker?.register('./sw.js', {
      updateViaCache: 'none',
    });
  } catch (error) {
    console.info(
      'STRUTHIO: no copy could be kept, so the game needs a network',
      error,
    );
  }
}

start();
