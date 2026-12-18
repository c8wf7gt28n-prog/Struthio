/*
 * sim.js — the browser harness for the Kasandra core (kas.wasm, built from
 * core/*.c and sim/glue.c).
 *
 * The harness decides nothing. It feeds the core what the object would sense
 * (lift, face-down, a thumb on the pad, knocks, light on the face and on the
 * back, the wall clock and real milliseconds), shows the frame when the core
 * asks, and plays the tick when the core asks. Everything else is the core's.
 *
 * What it simulates of the object, honestly:
 *   - the panel: a partial change appears after about 0.4 s; a full cleanse
 *     flashes black and white for about 3 s; the look's warning (FLASH) blinks
 *     the frame for the three-second grace window; e-paper keeps its picture
 *     with the power off, so a restored life shows its last frame at once;
 *   - the sensors: face-down, the face sensor sees the table (0 lx); in the
 *     hand, the hand shades the solar cell on the back (a tenth of the light);
 *   - the wake: the device wakes at least every 15 minutes on its own, so the
 *     hours the page did not see (closed, asleep, skipped) are stepped through
 *     five minutes at a time with the room's light, never in one jump;
 *   - the reflective glass: with little light on the face it is hard to see.
 *
 * The clock: the simulated wall clock runs at x1, x60 or x600 and can skip to
 * her hour; the look's three-second hold always runs on real milliseconds.
 *
 * Storage: the state bytes go to localStorage every minute and when the page
 * is hidden, and come back on load. No network: kas.wasm is inlined
 * (dist/index.html), fetched from beside the page (http), or read from
 * kas.wasm.js beside the page (file://), or chosen by hand.
 */
'use strict';
(function () {

/* ---- The contract, as the page sees it ------------------------------------ */
const W = 800, H = 480, FB_BYTES = 48000;
const PARTIAL = 1, FULL = 2, FLASH = 3;
const STEP_MS = 100;                 // about ten steps a second, as kas.h says
const SLICE_S = 300;                 // unseen hours are stepped five minutes apart
const CATCHUP_MAX_S = 120 * 86400;   // past this a gap is one jump (unseen)
const SAVE_EVERY_MS = 60000;
const SKIP_INTO_MIN = 5;             // skip to five minutes into her hour: she is at the water
const KEY_LIFE = 'kasandra.life.v1';
const KEY_PREV = 'kasandra.life.v1.previous';
const KEY_DAMAGED = 'kasandra.life.v1.damaged';
const KEY_PREFS = 'kasandra.prefs.v1';

/* Byte offsets of kas_energy, kas_debug and kas_rec (asserted in sim/glue.c). */
const OFF = {
  en: { store: 0, tin: 4, tout: 8, changes: 12, walk: 14, look: 16, cover: 18, size: 20 },
  dbg: { day: 0, place: 4, act: 5, know: 6, view: 7, hour: 8, turn: 9, haunt: 10, caption: 12, capLen: 84, art: 96, artLen: 96, size: 192 },
  rec: { unix: 0, kind: 4, place: 5, glass: 6, value: 7, size: 8 },
};

/* Names, in the order of core/scene.h, core/state.h and core/kas.h. */
const PLACES = ['Wake Room', 'The Round', 'Cold Lock', 'Berth Hall', 'Tag Wall', 'Watch Desk',
  'Wake Ward', 'Stores', 'Wash Room', 'Lockers', 'Lamp Room', 'Brine Gallery', 'Parts Cage',
  'Stair Head', 'Trunk Door', 'Duct Mouth'];
const ACTS = ['nothing yet', 'waking', 'asleep', 'dressing', 'at camp', 'eating', 'walking',
  'at work', 'washing (her hour)', 'the map hour', 'waiting', 'covered, in her coat'];
const KNOWS = ['alone', 'uneasy', 'testing', 'knows', 'terms', 'holds the Eye'];
const VIEWS = ['stand', 'door', 'far glass', 'near glass', 'dark', 'face-down'];
const TURNS = ['none', 'warning beat', 'turned'];
const KINDS = ['', 'look', 'knock', 'face-down', 'caught', 'betrayal', 'lift'];
const REDRAW_NAMES = ['', 'partial change', 'full cleanse', 'flash'];

const $ = (id) => document.getElementById(id);
const pad2 = (n) => String(n).padStart(2, '0');

/* ---- State of the page ------------------------------------------------------ */
let X = null;                          // the wasm exports
const life = { on: false, seed: 0, ownerHour: 21, size: 0, lastUnix: 0 };
const hand = { lifted: false, faceDown: false, padKey: false, padPtr: false, knocks: 0 };
const room = { face: 120, back: 120, auto: true };
const prefs = { fit: false, sound: true, panel: false };
const stats = { steps: 0, ticks: 0, redraws: [0, 0, 0, 0], catchup: 0, saves: 0 };
let listening = false;
let lastSent = null;
let tickShownUntil = 0;
let msBase = 1000;                     // ms = msBase + performance.now(), as uint32

const clock = {
  sim: Date.now(), real: Date.now(), speed: 1,
  advance() {
    const r = Date.now();
    this.sim += (r - this.real) * this.speed;
    this.real = r;
    return this.sim;
  },
  offset() { return this.sim - this.real; },
};

function nowMs() {
  return Math.floor(msBase + performance.now()) >>> 0;
}

/* ---- The glass: an honest e-paper panel --------------------------------------- */
const glass = (function () {
  const canvas = $('glass');
  const ctx = canvas.getContext('2d', { alpha: false });
  const img = ctx.createImageData(W, H);
  const px = new Uint32Array(img.data.buffer);
  const rgba = (r, g, b) => ((255 << 24) | (b << 16) | (g << 8) | r) >>> 0;
  const PAPER = rgba(236, 232, 222), INK = rgba(27, 27, 26), GREY = rgba(150, 146, 138);
  let shown = new Uint8Array(FB_BYTES);   // what stands on the glass
  let meta = { art: '', caption: '' };
  let anim = null;

  function put() { ctx.putImageData(img, 0, 0); }

  function bits(b8, inv) {
    let i = 0;
    for (let n = 0; n < FB_BYTES; n++) {
      const b = inv ? ~b8[n] & 255 : b8[n];
      px[i]     = b & 128 ? INK : PAPER; px[i + 1] = b & 64 ? INK : PAPER;
      px[i + 2] = b & 32 ? INK : PAPER;  px[i + 3] = b & 16 ? INK : PAPER;
      px[i + 4] = b & 8 ? INK : PAPER;   px[i + 5] = b & 4 ? INK : PAPER;
      px[i + 6] = b & 2 ? INK : PAPER;   px[i + 7] = b & 1 ? INK : PAPER;
      i += 8;
    }
    put();
  }
  function fill(c) { px.fill(c); put(); }
  /* the moment of a partial change: the pixels that change are on their way */
  function mix(from, to) {
    let i = 0;
    for (let n = 0; n < FB_BYTES; n++) {
      const f = from[n], ch = f ^ to[n];
      for (let m = 128; m; m >>= 1)
        px[i++] = ch & m ? GREY : f & m ? INK : PAPER;
    }
    put();
  }

  function phases(kind, from, to) {
    switch (kind) {
    case FULL:      // the cleanse: black, white, black, white, about 3 s
      return [[350, () => bits(from, true)], [950, () => fill(INK)], [1550, () => fill(PAPER)],
              [2100, () => fill(INK)], [2650, () => fill(PAPER)], [3000, () => bits(to, true)],
              [Infinity, () => bits(to, false)]];
    case FLASH: {   // the warning: the frame blinks for the grace window
      const p = [[250, () => bits(from, false)]];
      for (let t = 750, k = 0; t <= 3250; t += 500, k++)
        p.push([t, (k & 1) ? () => bits(to, true) : () => bits(to, false)]);
      p.push([Infinity, () => bits(to, false)]);
      return p;
    }
    default:        // a one-bit partial change, about 0.4 s
      return [[200, () => bits(from, false)], [400, () => mix(from, to)], [Infinity, () => bits(to, false)]];
    }
  }

  function finish() {
    if (!anim) return;
    shown = anim.to;
    meta = anim.meta;
    anim = null;
    onShown();
  }

  return {
    /* the core asked for a redraw */
    show(kind, to, m) {
      finish();
      anim = { kind, from: shown, to, meta: m, t0: performance.now(), i: -1 };
      anim.p = phases(kind, anim.from, to);
      this.frame();
    },
    /* put a picture on the glass at once (a restored life: e-paper kept it) */
    set(to, m) {
      anim = null;
      shown = to;
      meta = m;
      bits(shown, false);
      onShown();
    },
    frame() {
      const a = anim;
      if (!a) return;
      const t = performance.now() - a.t0;
      let i = 0;
      while (t >= a.p[i][0]) i++;
      if (i !== a.i) {
        a.i = i;
        a.p[i][1]();
      }
      if (a.p[i][0] === Infinity) finish();
    },
    busy() { return anim ? anim.kind : 0; },
    meta() { return meta; },
    blank() { anim = null; shown = new Uint8Array(FB_BYTES); meta = { art: '', caption: '' }; bits(shown, false); },
    canvas,
  };
})();

/* ---- Reading the core ----------------------------------------------------------- */
const utf8 = new TextDecoder('utf-8');
function cstr(u8, off, len) {
  const b = u8.subarray(off, off + len);
  const z = b.indexOf(0);
  return utf8.decode(b.subarray(0, z < 0 ? len : z));
}
function readDebug() {
  const p = X.debug();
  const u = new Uint8Array(X.memory.buffer, p, OFF.dbg.size);
  const dv = new DataView(X.memory.buffer, p, OFF.dbg.size);
  return {
    day: dv.getUint32(OFF.dbg.day, true), place: u[OFF.dbg.place], act: u[OFF.dbg.act],
    know: u[OFF.dbg.know], view: u[OFF.dbg.view], hour: u[OFF.dbg.hour], turn: u[OFF.dbg.turn],
    haunt: u[OFF.dbg.haunt], caption: cstr(u, OFF.dbg.caption, OFF.dbg.capLen),
    art: cstr(u, OFF.dbg.art, OFF.dbg.artLen),
  };
}
function readEnergy() {
  const dv = new DataView(X.memory.buffer, X.energy(), OFF.en.size);
  return {
    store: dv.getInt32(OFF.en.store, true), tin: dv.getInt32(OFF.en.tin, true),
    tout: dv.getInt32(OFF.en.tout, true), changes: dv.getUint16(OFF.en.changes, true),
    walk: dv.getUint16(OFF.en.walk, true), look: dv.getUint16(OFF.en.look, true),
    cover: dv.getUint8(OFF.en.cover),
  };
}
function readRecord(i) {
  const p = X.rec_get(i);
  if (!p) return null;
  const dv = new DataView(X.memory.buffer, p, OFF.rec.size);
  return {
    unix: dv.getUint32(OFF.rec.unix, true), kind: dv.getUint8(OFF.rec.kind),
    place: dv.getUint8(OFF.rec.place), glass: dv.getUint8(OFF.rec.glass), value: dv.getUint8(OFF.rec.value),
  };
}
function fbCopy() { return new Uint8Array(X.memory.buffer, X.fb(), FB_BYTES).slice(); }
function stateBytes() { return new Uint8Array(X.memory.buffer, X.state(), life.size); }
function frameMeta() { const d = readDebug(); return { art: d.art, caption: d.caption }; }

/* ---- The room's light and what the sensors read ----------------------------------- */
/* "By the clock": a lived-in room, dark at night, a lamp morning and evening, a
 * bright desk by day. Only a guess at a room; the sliders are the truth when set. */
function roomAt(simMs) {
  if (!room.auto) return { face: room.face, back: room.back };
  const h = new Date(simMs).getHours();
  const l = h < 7 ? 0 : h < 9 ? 120 : h < 17 ? 500 : 120;
  return { face: l, back: l };
}
function sensed(simMs) {
  const r = roomAt(simMs);
  let face = r.face, back = r.back;
  if (hand.faceDown) face = 0;                       // the face sees the table
  else if (hand.lifted) back = Math.round(back / 10); // the hand shades the cell
  return { face, back };
}
function padOn() { return hand.padKey || hand.padPtr; }

/* ---- The step ---------------------------------------------------------------------- */
function coreStep(unix, simMs, ms, live) {
  const s = sensed(simMs);
  const tz = -new Date(unix * 1000).getTimezoneOffset();
  const pad = live && padOn() ? 1 : 0;
  const knocks = live ? Math.min(hand.knocks, 255) : 0;
  if (live) hand.knocks = 0;
  const r = X.step(unix >>> 0, tz, ms, hand.lifted ? 1 : 0, hand.faceDown ? 1 : 0, pad, knocks, s.face, s.back) >>> 0;
  stats.steps++;
  if (live) lastSent = { unix, tz, ms, lifted: hand.lifted ? 1 : 0, faceDown: hand.faceDown ? 1 : 0, pad, knocks, face: s.face, back: s.back };
  return r;
}

function mergeKind(a, b) {
  if (!b) return a;
  if (b === FLASH) return FLASH;
  if (a === FULL || b === FULL) return FULL;
  return b;
}

function loop() {
  if (!life.on) return;
  const simMs = clock.advance();
  const target = Math.floor(simMs / 1000);
  const ms = nowMs();
  let kind = 0;
  /* Hours the page did not see: the device would have woken on its own. */
  if (target - life.lastUnix > SLICE_S && target - life.lastUnix <= CATCHUP_MAX_S) {
    let t = life.lastUnix;
    while (target - t > SLICE_S) {
      t += SLICE_S;
      kind = mergeKind(kind, coreStep(t, t * 1000, ms, false) & 255);
      stats.catchup++;
    }
  }
  const r = coreStep(target, simMs, ms, true);
  life.lastUnix = target;
  kind = mergeKind(kind, r & 255);
  if (kind) {
    stats.redraws[kind]++;
    glass.show(kind, fbCopy(), frameMeta());
  }
  if (r & 256) tick();
  listening = !!(r & 512);
  glass.frame();
  renderLine();
}

/* ---- The tick: a short dry click ------------------------------------------------- */
let actx = null, tickBuf = null;
function audioUnlock() {
  try {
    if (!actx) {
      const AC = window.AudioContext || window.webkitAudioContext;
      if (!AC) return;
      actx = new AC();
    }
    if (actx.state === 'suspended') actx.resume();
  } catch (e) { /* no audio: the tick shows in the line under the glass */ }
}
function tick() {
  stats.ticks++;
  tickShownUntil = performance.now() + 700;
  if (!prefs.sound || !actx) return;
  try {
    if (!tickBuf) {
      const sr = actx.sampleRate, n = Math.floor(sr * 0.014);
      tickBuf = actx.createBuffer(1, n, sr);
      const d = tickBuf.getChannelData(0);
      let z = 0x2545F491;
      for (let i = 0; i < n; i++) {
        z ^= z << 13; z ^= z >>> 17; z ^= z << 5;
        d[i] = ((z >>> 0) / 2147483648 - 1) * Math.exp(-i / (sr * 0.0011));
      }
      d[0] = 0.9; d[1] = -0.7; d[2] = 0.4;
    }
    const src = actx.createBufferSource();
    src.buffer = tickBuf;
    const hp = actx.createBiquadFilter();
    hp.type = 'highpass';
    hp.frequency.value = 1500;
    const g = actx.createGain();
    g.gain.value = 0.6;
    src.connect(hp).connect(g).connect(actx.destination);
    src.start();
  } catch (e) { /* the tick still shows */ }
}

/* ---- Saving and restoring ----------------------------------------------------------- */
function toB64(u8) {
  let s = '';
  for (let i = 0; i < u8.length; i += 0x8000)
    s += String.fromCharCode.apply(null, u8.subarray(i, i + 0x8000));
  return btoa(s);
}
function fromB64(b64) {
  const s = atob(b64);
  const u8 = new Uint8Array(s.length);
  for (let i = 0; i < s.length; i++) u8[i] = s.charCodeAt(i);
  return u8;
}
let storeWarned = false;
function store(key, value) {
  try {
    localStorage.setItem(key, value);
    return true;
  } catch (e) {
    if (!storeWarned) note('This browser will not keep her life (' + e.message + '); it lasts while the page is open.');
    storeWarned = true;
    return false;
  }
}
function load(key) {
  try { return localStorage.getItem(key); } catch (e) { return null; }
}

function save() {
  if (!life.on || !X) return;
  clock.advance();
  const o = {
    v: 1, size: life.size, state: toB64(stateBytes()), savedReal: Date.now(),
    simOffset: clock.offset(), lastUnix: life.lastUnix, ms: nowMs(),
    seed: life.seed, ownerHour: life.ownerHour,
  };
  if (store(KEY_LIFE, JSON.stringify(o))) stats.saves++;
}
function savePrefs() {
  store(KEY_PREFS, JSON.stringify({ fit: prefs.fit, sound: prefs.sound, panel: prefs.panel, room }));
}
function loadPrefs() {
  const raw = load(KEY_PREFS);
  if (!raw) {
    prefs.fit = window.innerWidth < 880;   // a phone: fit the glass to the screen
    return;
  }
  try {
    const o = JSON.parse(raw);
    prefs.fit = !!o.fit; prefs.sound = o.sound !== false; prefs.panel = !!o.panel;
    if (o.room) {
      room.face = clampLux(o.room.face); room.back = clampLux(o.room.back); room.auto = !!o.room.auto;
    }
  } catch (e) { /* defaults */ }
}

function restore() {
  const raw = load(KEY_LIFE);
  if (!raw) return false;
  let o, bytes;
  try {
    o = JSON.parse(raw);
    bytes = fromB64(o.state);
  } catch (e) {
    return damaged(raw, 'it could not be read');
  }
  const size = X.state_size();
  if (o.size !== size || bytes.length !== size)
    return damaged(raw, 'it was saved by a core of another size (' + o.size + ' bytes, this one is ' + size + ')');
  new Uint8Array(X.memory.buffer, X.state(), size).set(bytes);
  if (!X.valid())
    return damaged(raw, 'it failed its checksum');
  life.on = true;
  life.size = size;
  life.seed = o.seed >>> 0;
  life.ownerHour = o.ownerHour | 0;
  life.lastUnix = o.lastUnix >>> 0;
  const now = Date.now();
  clock.real = now;
  clock.sim = now + (Number(o.simOffset) || 0);
  clock.speed = 1;
  /* real milliseconds go on from where they were, as if the device never slept */
  msBase = (Number(o.ms) || 0) + Math.max(0, now - (Number(o.savedReal) || now)) - performance.now();
  glass.set(fbCopy(), frameMeta());     // e-paper kept its picture with the power off
  return true;
}
function damaged(raw, why) {
  store(KEY_DAMAGED, raw);
  note('The saved life was not restored: ' + why + '. It is kept under "' + KEY_DAMAGED + '".');
  return false;
}

/* ---- A life begins ---------------------------------------------------------------- */
function firstRun() {
  life.on = false;
  const sel = $('hour');
  if (!sel.options.length)
    for (let h = 0; h < 24; h++) sel.add(new Option(pad2(h) + ':00', String(h), h === 21, h === 21));
  $('firstrun').hidden = false;
  setTimeout(() => { try { sel.focus(); } catch (e) { /* */ } }, 0);
}
function begin(hour) {
  const seed = crypto.getRandomValues(new Uint32Array(1))[0] >>> 0;
  X.init(seed, hour);
  if (!X.valid()) { note('The core did not start a valid life.'); return; }
  life.on = true;
  life.seed = seed;
  life.ownerHour = hour;
  life.size = X.state_size();
  clock.real = Date.now();
  clock.sim = clock.real;
  clock.speed = 1;
  life.lastUnix = Math.floor(clock.sim / 1000);
  msBase = 1000 - performance.now();   // power-on
  hand.lifted = hand.faceDown = hand.padKey = hand.padPtr = false;
  hand.knocks = 0;
  $('firstrun').hidden = true;
  glass.blank();
  recShown = -1;
  loop();
  save();
  syncUI();
}
function newLife() {
  save();
  const raw = load(KEY_LIFE);
  if (raw) store(KEY_PREV, raw);
  try { localStorage.removeItem(KEY_LIFE); } catch (e) { /* */ }
  life.on = false;
  clock.speed = 1;
  $('confirm').hidden = true;
  glass.blank();
  note('The old life is kept once, under "' + KEY_PREV + '".');
  firstRun();
  syncUI();
}

/* ---- Skip to her hour --------------------------------------------------------------- */
function skipToHerHour() {
  if (!life.on) return;
  const hh = readDebug().hour;
  const now = new Date(clock.advance());
  const start = new Date(now);
  start.setHours(hh, 0, 0, 0);
  const end = new Date(start);
  end.setHours(hh + 1);
  if (now >= start && now < end) { note('It is her hour now (' + pad2(hh) + ':00).'); return; }
  if (start <= now) start.setDate(start.getDate() + 1);
  start.setMinutes(SKIP_INTO_MIN);
  const gap = start.getTime() - now.getTime();
  /* the hours between are lived on the stand */
  hand.lifted = false;
  hand.padKey = hand.padPtr = false;
  hand.knocks = 0;
  clock.sim = start.getTime();
  msBase += gap;                       // the device was on through the skipped hours
  const t0 = performance.now();
  loop();
  save();
  syncUI();
  note('Skipped ' + fmtDur(gap) + ' to her hour, ' + pad2(hh) + ':00. The hours between were lived on the stand ('
       + Math.round(performance.now() - t0) + ' ms).');
}

/* ---- Skip to a date and time ------------------------------------------------------- */
/* Forward only: her life never runs backward. The object is put down first (on
 * its stand, or left face-down); the time between is stepped five minutes
 * apart with the room's light, as the device would wake on its own. */
function localInputValue(ms) {
  const d = new Date(ms);
  return d.getFullYear() + '-' + pad2(d.getMonth() + 1) + '-' + pad2(d.getDate()) + 'T' + fmtTime(d, false);
}
function skipTo(value) {
  if (!life.on) return;
  const m = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2})/.exec(String(value || ''));
  if (!m) { note('Give a date and a time to skip to.'); return; }
  const to = new Date(+m[1], +m[2] - 1, +m[3], +m[4], +m[5], 0, 0);
  const now = clock.advance();
  const gap = to.getTime() - now;
  if (!(gap > 0)) { note('The clock only goes forward: her life never runs back.'); return; }
  if (gap > CATCHUP_MAX_S * 1000) { note('At most ' + Math.round(CATCHUP_MAX_S / 86400) + ' days at a time.'); return; }
  hand.lifted = false;
  hand.padKey = hand.padPtr = false;
  hand.knocks = 0;
  clock.sim = to.getTime();
  msBase += gap;                       // the device was on through the skipped time
  const t0 = performance.now();
  loop();
  save();
  syncUI();
  note('Skipped ' + fmtDur(gap) + ' to ' + fmtDate(to) + ', ' + fmtTime(to, false) + ', lived '
       + (hand.faceDown ? 'face-down' : 'on the stand') + ' (' + Math.round(performance.now() - t0) + ' ms).');
}

/* ---- The hands ---------------------------------------------------------------------- */
function setLift(on) {
  hand.lifted = on;
  if (on) hand.faceDown = false;
  syncUI();
}
function setFaceDown(on) {
  hand.faceDown = on;
  if (on) hand.lifted = false;
  syncUI();
}
function setPadKey(on) { if (hand.padKey !== on) { hand.padKey = on; syncUI(); } }
function setPadPtr(on) { if (hand.padPtr !== on) { hand.padPtr = on; syncUI(); } }
function knock() {
  if (!life.on) return;
  hand.knocks++;
  const s = $('slab');
  s.classList.remove('knock');
  void s.offsetWidth;
  s.classList.add('knock');
}

/* ---- The room controls ------------------------------------------------------------------ */
function clampLux(v) { v = Math.round(Number(v) || 0); return Math.max(0, Math.min(65535, v)); }
const posToLux = (p) => Math.round(p * p / 20);
const luxToPos = (l) => Math.min(200, Math.round(Math.sqrt(l * 20)));
function setRoom(face, back, auto) {
  room.face = clampLux(face);
  room.back = clampLux(back);
  room.auto = !!auto;
  savePrefs();
  syncUI();
}

/* ---- Small helpers ---------------------------------------------------------------------- */
function fmtDur(ms) {
  const m = Math.round(Math.abs(ms) / 60000);
  if (m < 60) return m + ' min';
  const h = Math.floor(m / 60), r = m % 60;
  if (h < 48) return h + ' h' + (r ? ' ' + r + ' min' : '');
  const dd = Math.floor(h / 24), hh = h % 24;
  return dd + ' days' + (hh ? ' ' + hh + ' h' : '');
}
function fmtTz(min) {
  const s = min < 0 ? '-' : '+';
  min = Math.abs(min);
  return 'UTC' + s + pad2(Math.floor(min / 60)) + ':' + pad2(min % 60);
}
const DAYS = ['Sun', 'Mon', 'Tue', 'Wed', 'Thu', 'Fri', 'Sat'];
const MONTHS = ['Jan', 'Feb', 'Mar', 'Apr', 'May', 'Jun', 'Jul', 'Aug', 'Sep', 'Oct', 'Nov', 'Dec'];
function fmtDate(d) { return DAYS[d.getDay()] + ' ' + d.getDate() + ' ' + MONTHS[d.getMonth()] + ' ' + d.getFullYear(); }
function fmtShortDate(d) { return d.getDate() + ' ' + MONTHS[d.getMonth()] + ' ' + String(d.getFullYear()).slice(2); }
function fmtTime(d, sec) { return pad2(d.getHours()) + ':' + pad2(d.getMinutes()) + (sec ? ':' + pad2(d.getSeconds()) : ''); }
let noteTimer = 0;
function note(text) {
  $('note').textContent = text;
  clearTimeout(noteTimer);
  noteTimer = setTimeout(() => { $('note').textContent = ''; }, 9000);
}
function setText(el, text) { if (el.textContent !== text) el.textContent = text; }

/* ---- Drawing the page around the glass --------------------------------------------------- */
/* Shown smaller than its pixels (a phone), the glass is smoothed; shown at 1:1
 * or larger, each pixel stays square. */
function fitSharpness() {
  const c = glass.canvas;
  c.classList.toggle('smooth', c.clientWidth * (window.devicePixelRatio || 1) < W - 0.5);
}

function syncUI() {
  document.body.classList.toggle('fit', prefs.fit);
  fitSharpness();
  $('slab').classList.toggle('lifted', hand.lifted);
  $('back').hidden = !hand.faceDown || !life.on;
  $('b-lift').setAttribute('aria-pressed', String(hand.lifted));
  $('b-lift').firstChild.textContent = hand.lifted ? 'Put down' : 'Lift';
  $('b-face').setAttribute('aria-pressed', String(hand.faceDown));
  $('b-pad').setAttribute('aria-pressed', String(padOn()));
  $('b-pad').classList.toggle('down', padOn());
  $('b-auto').setAttribute('aria-pressed', String(room.auto));
  $('b-fit').setAttribute('aria-pressed', String(prefs.fit));
  $('b-sound').setAttribute('aria-pressed', String(prefs.sound));
  $('b-panel').setAttribute('aria-pressed', String(prefs.panel));
  $('panel').hidden = !prefs.panel;
  for (const b of document.querySelectorAll('[data-speed]'))
    b.setAttribute('aria-pressed', String(Number(b.dataset.speed) === clock.speed));
  const r = roomAt(clock.sim);
  for (const [k, v] of [['face', r.face], ['back', r.back]]) {
    const rng = $(k + '-r'), num = $(k + '-n');
    if (document.activeElement !== rng) rng.value = String(luxToPos(v));
    if (document.activeElement !== num) num.value = String(v);
  }
  const sk = $('skip-to');
  if (document.activeElement !== sk && !sk.dataset.touched) sk.value = localInputValue(clock.sim);
  renderLine();
  if (prefs.panel) updatePanel();
}

function renderLine() {
  const parts = [];
  if (!life.on) {
    setText($('line'), '');
  } else {
    parts.push(['on', hand.faceDown ? 'face-down' : hand.lifted ? 'in the hand' : 'on the stand']);
    if (padOn()) parts.push(['on', 'thumb on the pad']);
    if (listening) parts.push(['on', 'listening']);
    const busy = glass.busy();
    if (busy) parts.push(['', REDRAW_NAMES[busy] + '…']);
    if (performance.now() < tickShownUntil) parts.push(['tick', 'tick']);
    const key = parts.map((p) => p.join(':')).join('|');
    const line = $('line');
    if (line.dataset.key !== key) {
      line.dataset.key = key;
      line.replaceChildren(...parts.map(([c, t]) => {
        const s = document.createElement('span');
        if (c) s.className = c;
        s.textContent = t;
        return s;
      }));
    }
  }
  const d = new Date(clock.sim);
  setText($('clock'), fmtTime(d, true));
  setText($('clockdate'), fmtDate(d) + (clock.speed > 1 ? '  ·  x' + clock.speed : ''));
  $('listen-dot').classList.toggle('on', listening);
  /* the glass reflects the room: with little light on the face it is hard to see */
  const s = sensed(clock.sim);
  const lux = hand.faceDown ? 120 : s.face;
  const bright = lux >= 80 ? 1 : 0.25 + 0.75 * Math.sqrt(lux / 80);
  const f = bright >= 1 ? '' : 'brightness(' + bright.toFixed(2) + ')';
  if (glass.canvas.style.filter !== f) glass.canvas.style.filter = f;
  setText($('sent'), 'sent to the core: face ' + s.face + ' lx, back ' + s.back + ' lx'
    + (hand.faceDown ? ' (face to the table)' : hand.lifted ? ' (the hand shades the cell)' : '')
    + (room.auto ? '; the room follows the clock' : ''));
}

let recShown = -1;
function onShown() {
  if (prefs.panel) updatePanel();
}
function updatePanel() {
  if (!prefs.panel || !X) return;
  const d = new Date(clock.sim);
  const tz = -d.getTimezoneOffset();
  setText($('p-time'), fmtDate(d) + ', ' + fmtTime(d, true) + ' (' + fmtTz(tz) + ')');
  const off = clock.offset();
  setText($('p-clock'), 'x' + clock.speed + ', ' + (Math.abs(off) < 30000 ? 'the real clock'
    : fmtDur(off) + (off > 0 ? ' ahead of' : ' behind') + ' the real clock'));
  if (!life.on) return;
  const g = readDebug(), e = readEnergy();
  setText($('p-day'), String(g.day));
  setText($('p-place'), (PLACES[g.place] || '#' + g.place) + '  (B2-' + pad2(g.place + 1) + ')');
  setText($('p-act'), ACTS[g.act] || '#' + g.act);
  setText($('p-hour'), pad2(g.hour) + ':00 to ' + pad2((g.hour + 1) % 24) + ':00 (owner said ' + pad2(life.ownerHour) + ':00)');
  setText($('p-know'), KNOWS[g.know] || '#' + g.know);
  const hb = $('p-haunt');
  if (hb.dataset.v !== String(g.haunt)) {
    hb.dataset.v = String(g.haunt);
    hb.innerHTML = g.haunt + ' / 255<span class="bar"><i style="width:' + (g.haunt / 255 * 100).toFixed(1) + '%"></i></span>';
  }
  setText($('p-view'), VIEWS[g.view] || '#' + g.view);
  setText($('p-turn'), TURNS[g.turn] || '#' + g.turn);
  const m = glass.meta();
  setText($('art'), glass.busy() ? '(drawing) ' + m.art : (m.art || '(none)'));
  setText($('cap'), m.caption ? 'Caption: ' + m.caption : '');
  setText($('p-store'), e.store + '  (' + (e.store / 1000).toFixed(2) + ' mAh)');
  setText($('p-inout'), e.tin + ' / ' + e.tout);
  setText($('p-changes'), String(e.changes));
  setText($('p-walk'), e.walk + ' changes');
  setText($('p-look'), e.look + ' changes');
  setText($('p-cover'), e.cover ? 'paid for' : 'not paid for');
  const s = lastSent;
  setText($('p-in'), s ? 'unix ' + s.unix + ', tz ' + s.tz + ', ms ' + s.ms + ', lifted ' + s.lifted + ', face-down ' + s.faceDown
    + ', pad ' + s.pad + ', face ' + s.face + ' lx, back ' + s.back + ' lx' + (listening ? ', listening' : '')
    + '; steps ' + stats.steps + ' (' + stats.catchup + ' of them catching up, five minutes apart)' : '');
  const n = X.rec_count();
  if (n !== recShown) {
    recShown = n;
    setText($('p-reccount'), String(n));
    const body = $('rec').tBodies[0];
    const rows = [];
    for (let i = n - 1; i >= 0; i--) {
      const r = readRecord(i);
      if (!r) continue;
      const t = new Date(r.unix * 1000);
      const tr = document.createElement('tr');
      const kind = KINDS[r.kind] || '#' + r.kind;
      const isLook = r.kind === 1 || r.kind === 4;
      const val = isLook ? r.value + ' s' : r.kind === 2 ? r.value + (r.value === 1 ? ' knock' : ' knocks')
                : r.kind === 3 ? '' : String(r.value);
      for (const c of [fmtShortDate(t), fmtTime(t, false), kind, PLACES[r.place] || '#' + r.place,
                       isLook ? (r.glass ? 'near' : 'far') : '', val]) {
        const td = document.createElement('td');
        td.textContent = c;
        tr.appendChild(td);
      }
      rows.push(tr);
    }
    body.replaceChildren(...rows);
  }
}

/* ---- Wiring ------------------------------------------------------------------------------ */
function wire() {
  $('firstform').addEventListener('submit', (e) => {
    e.preventDefault();
    audioUnlock();
    begin(Number($('hour').value) | 0);
  });
  $('b-lift').addEventListener('click', () => { audioUnlock(); if (life.on) setLift(!hand.lifted); });
  $('b-face').addEventListener('click', () => { if (life.on) setFaceDown(!hand.faceDown); });
  $('b-knock').addEventListener('click', () => { audioUnlock(); knock(); });

  /* The pad: held while pressed, with a mouse, a pen or a finger. */
  const pad = $('b-pad');
  pad.addEventListener('pointerdown', (e) => {
    e.preventDefault();
    audioUnlock();
    try { pad.setPointerCapture(e.pointerId); } catch (err) { /* */ }
    if (life.on) setPadPtr(true);
  });
  for (const ev of ['pointerup', 'pointercancel', 'lostpointercapture'])
    pad.addEventListener(ev, () => setPadPtr(false));
  pad.addEventListener('touchstart', (e) => e.preventDefault(), { passive: false });
  pad.addEventListener('contextmenu', (e) => e.preventDefault());
  pad.addEventListener('click', (e) => e.preventDefault());

  for (const b of document.querySelectorAll('[data-preset]'))
    b.addEventListener('click', () => { const l = Number(b.dataset.preset); setRoom(l, l, false); });
  $('b-auto').addEventListener('click', () => setRoom(room.face, room.back, !room.auto));
  for (const k of ['face', 'back']) {
    $(k + '-r').addEventListener('input', (e) => {
      const r = roomAt(clock.sim);
      const v = posToLux(Number(e.target.value));
      setRoom(k === 'face' ? v : r.face, k === 'back' ? v : r.back, false);
      $(k + '-n').value = String(v);
    });
    $(k + '-n').addEventListener('change', (e) => {
      const r = roomAt(clock.sim);
      const v = clampLux(e.target.value);
      setRoom(k === 'face' ? v : r.face, k === 'back' ? v : r.back, false);
    });
  }
  for (const b of document.querySelectorAll('[data-speed]'))
    b.addEventListener('click', () => setSpeed(Number(b.dataset.speed)));
  $('b-skip').addEventListener('click', skipToHerHour);
  $('skipform').addEventListener('submit', (e) => {
    e.preventDefault();
    const sk = $('skip-to');
    skipTo(sk.value);
    delete sk.dataset.touched;
    syncUI();
  });
  $('skip-to').addEventListener('input', (e) => { e.target.dataset.touched = '1'; });
  $('b-fit').addEventListener('click', () => { prefs.fit = !prefs.fit; savePrefs(); syncUI(); });
  $('b-sound').addEventListener('click', () => { prefs.sound = !prefs.sound; audioUnlock(); savePrefs(); syncUI(); });
  $('b-panel').addEventListener('click', togglePanel);
  $('b-new').addEventListener('click', () => { $('confirm').hidden = false; });
  $('b-new-no').addEventListener('click', () => { $('confirm').hidden = true; });
  $('b-new-yes').addEventListener('click', newLife);
  $('b-real').addEventListener('click', () => {
    clock.advance();
    const ahead = clock.offset();
    clock.sim = clock.real;
    clock.speed = 1;
    note(ahead > 60000 ? 'On the real clock. Her life is ' + fmtDur(ahead) + ' ahead of it: she waits until the real clock catches up.'
                       : 'On the real clock.');
    save();
    syncUI();
  });

  /* The keyboard. */
  window.addEventListener('keydown', (e) => {
    if (e.ctrlKey || e.metaKey || e.altKey) return;
    const t = e.target;
    const typing = t && (t.tagName === 'SELECT' || t.tagName === 'TEXTAREA'
      || (t.tagName === 'INPUT' && t.type !== 'range'));
    if (e.code === 'Space' || e.key === ' ') {
      if (typing || !life.on) return;
      e.preventDefault();
      audioUnlock();
      setPadKey(true);
      return;
    }
    if (typing || e.repeat) return;
    const k = e.key.toLowerCase();
    const act = {
      l: () => { audioUnlock(); if (life.on) setLift(!hand.lifted); },
      f: () => { if (life.on) setFaceDown(!hand.faceDown); },
      k: () => { audioUnlock(); knock(); },
      d: () => setRoom(0, 0, false),
      e: () => setRoom(120, 120, false),
      b: () => setRoom(500, 500, false),
      w: () => setRoom(2000, 2000, false),
      r: () => setRoom(room.face, room.back, !room.auto),
      1: () => setSpeed(1),
      2: () => setSpeed(60),
      3: () => setSpeed(600),
      h: skipToHerHour,
      s: () => { prefs.fit = !prefs.fit; savePrefs(); syncUI(); },
      t: () => { prefs.sound = !prefs.sound; audioUnlock(); savePrefs(); syncUI(); },
      p: togglePanel,
    }[k];
    if (act) { e.preventDefault(); act(); }
  }, true);
  window.addEventListener('keyup', (e) => {
    if (e.code === 'Space' || e.key === ' ') {
      if (hand.padKey) e.preventDefault();
      setPadKey(false);
    }
  }, true);
  window.addEventListener('blur', () => { setPadKey(false); setPadPtr(false); });
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'hidden') {
      setPadKey(false);
      setPadPtr(false);
      save();
    }
  });
  window.addEventListener('pagehide', save);
  window.addEventListener('resize', fitSharpness);
}
function setSpeed(v) {
  clock.advance();
  clock.speed = v;
  syncUI();
}
function togglePanel() {
  prefs.panel = !prefs.panel;
  savePrefs();
  recShown = -1;
  syncUI();
}

/* ---- Loading the core ------------------------------------------------------------------------ */
function loadScript(src) {
  return new Promise((resolve, reject) => {
    const s = document.createElement('script');
    s.src = src;
    s.onload = resolve;
    s.onerror = () => reject(new Error('no ' + src));
    document.head.appendChild(s);
  });
}
function pickWasm() {
  return new Promise((resolve) => {
    const box = $('loading');
    box.replaceChildren();
    const p = document.createElement('p');
    p.textContent = 'This page cannot read kas.wasm from here by itself. Choose kas.wasm (it sits beside this page), or run "make wasm" to make kas.wasm.js.';
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = '.wasm,application/wasm';
    input.addEventListener('change', async () => {
      if (input.files && input.files[0]) resolve(new Uint8Array(await input.files[0].arrayBuffer()));
    });
    const wrap = document.createElement('div');
    wrap.append(p, input);
    box.append(wrap);
  });
}
async function wasmBytes() {
  if (window.KAS_WASM_B64) return fromB64(window.KAS_WASM_B64);         // inlined (dist)
  if (location.protocol !== 'file:') {                                   // beside the page, over http
    try {
      const r = await fetch('kas.wasm', { cache: 'no-cache' });
      if (r.ok) return new Uint8Array(await r.arrayBuffer());
    } catch (e) { /* try the script beside it */ }
  }
  try {                                                                  // beside the page, file://
    await loadScript('kas.wasm.js');
    if (window.KAS_WASM_B64) return fromB64(window.KAS_WASM_B64);
  } catch (e) { /* not built */ }
  return pickWasm();
}

async function main() {
  loadPrefs();
  wire();
  syncUI();
  try {
    const { instance } = await WebAssembly.instantiate(await wasmBytes(), {});
    X = instance.exports;
    for (const f of ['init', 'valid', 'step', 'fb', 'state', 'state_size', 'state_cap', 'energy', 'debug', 'rec_count', 'rec_get'])
      if (typeof X[f] !== 'function') throw new Error('kas.wasm does not export ' + f);
    if (X.state_size() > X.state_cap()) throw new Error('the state is larger than its buffer');
  } catch (e) {
    $('loading').textContent = 'Could not start the core: ' + e.message;
    return;
  }
  $('loading').hidden = true;
  if (!restore()) firstRun();
  syncUI();
  setInterval(loop, STEP_MS);
  setInterval(save, SAVE_EVERY_MS);
  setInterval(updatePanel, 500);
  const raf = () => { glass.frame(); requestAnimationFrame(raf); };
  requestAnimationFrame(raf);
  loop();
}

/* A window for the headless tests; the harness itself never reads it. */
window.kasSim = {
  stats, hand, room, prefs, clock, life,
  debug: () => (X ? readDebug() : null),
  energy: () => (X ? readEnergy() : null),
  record: () => { const out = []; if (X) for (let i = 0; i < X.rec_count(); i++) out.push(readRecord(i)); return out; },
  glassBusy: () => glass.busy(),
  shownArt: () => glass.meta().art,
};

main();
})();
