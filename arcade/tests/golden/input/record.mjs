// STRUTHIO · the controls oracle. Plays scripted and random streams of touches,
// keys and pad readings through the old game's input code (input.mjs and
// controls.mjs, unchanged) and writes down what it answered, tick by tick.
// arcade/tests/input_oracle.rs replays the same streams through the Rust
// Controls and must hear the same answers.
//
//     node arcade/tests/golden/input/record.mjs      (rewrites flights.txt beside it)
//
// A flight is a list of lines:
//     at 1016.5                    the time of the frame, in milliseconds
//     pads x y w h x y w h         the left and right wing pads, in frame pixels
//     ptr 3 down 100 1000          a finger: down, move, up or cancel, at a place
//     key ArrowLeft down           a key: down, repeat or up
//     pad 0 1 0003 0.5,-1          a pad: index, standard layout?, buttons (hex), axes
//     gone 0                       a pad was unplugged
//     mode fly | mode menu         the session changed what the controls are for
//     letgo                        the bird died
//     blur                         the game was hidden
//     tick 1 R                     one tick: can the bird flap, and the way it faces
//     = 2c L- A,P                  the old game's answer to that tick: the input
//                                  byte (hex), the wings lit, the moves since the
//                                  last tick (Up Down Left Right Accept Pause)
//
// What stands in for the old page and session (the parts that cannot run here):
//   - a page of two buttons in a box, at half the frame's scale (a phone 384
//     points wide), which is where controls.mjs measures its 18 point slop;
//   - the session's glue, as session.mjs has it: Down or S darts and Escape
//     pauses in flight; a pause cleans the deck up; a pad's Start pauses or
//     accepts and its directions move a menu; a menu drains the flap queue.
//   - Two things are done the new way, on purpose. Pads are read one at a time
//     and joined here (the Rust hears one Signal a pad), and a pad unplugged
//     takes what was learnt about it along. A flap button on a menu is an
//     accept, not a flap that the menu then reads as one.
import fs from 'node:fs';
import R from '../../../src/data/rules.mjs';
import { InputNormalizer, GamepadReader } from '../../../src/input/input.mjs';
import { installSmartControls } from '../../../src/ui/controls.mjs';

const POINTS = 2; // frame pixels to one point of the old page
const CLASSIC_PADS = [24, 912, 336, 216, 408, 912, 336, 216];
const NO_PAD = { left: false, right: false, up: false, down: false, flap: false, start: false };
const KINDS = { LEFT: 1, RIGHT: 2, STRAIGHT: 3 };

function page() {
  const rect = () => ({ left: 0, top: 0, right: 0, bottom: 0, width: 0, height: 0 });
  const button = (control) => ({
    dataset: { control }, rect: rect(), style: { setProperty() {} }, classList: { toggle() {} }, disabled: false,
    getBoundingClientRect() { return this.rect; }, hasAttribute: () => false, removeAttribute() {}, getAttribute: () => null, setAttribute() {},
  });
  const buttons = [button('LEFT_WING'), button('RIGHT_WING')];
  const listeners = {};
  const root = {
    rect: rect(), classList: { add() {}, remove() {} }, ownerDocument: null,
    querySelectorAll: () => buttons, getBoundingClientRect() { return this.rect; },
    addEventListener(type, heard) { listeners[type] = heard; }, setPointerCapture() {},
  };
  const place = (pads) => {
    const [l, r] = [pads.slice(0, 4), pads.slice(4)].map(([x, y, w, h]) => {
      const left = x / POINTS, top = y / POINTS, width = w / POINTS, height = h / POINTS;
      return { left, top, right: left + width, bottom: top + height, width, height };
    });
    buttons[0].rect = l; buttons[1].rect = r;
    root.rect = { left: Math.min(l.left, r.left), top: Math.min(l.top, r.top), right: Math.max(l.right, r.right), bottom: Math.max(l.bottom, r.bottom) };
  };
  const send = (type, pointerId, x, y) => {
    const clientX = x / POINTS, clientY = y / POINTS;
    const under = buttons.find(({ rect: b }) => clientX >= b.left && clientX < b.right && clientY >= b.top && clientY < b.bottom) || null;
    listeners[type]({ pointerId, clientX, clientY, pointerType: 'touch', button: 0, buttons: 1, cancelable: true, preventDefault() {}, target: { closest: () => under } });
  };
  return { root, buttons, place, send };
}

function cockpit() {
  const input = new InputNormalizer(R.input);
  const reader = new GamepadReader();
  const { root, buttons, place, send } = page();
  let clock = 0, mode = 'menu', moves = [], said = NO_PAD;
  const readings = new Map();
  input.now = () => clock;
  input.setMode('PAUSE');
  place(CLASSIC_PADS);
  const deck = installSmartControls({
    root, input, shellActive: () => mode === 'menu',
    onShellAction: (action) => moves.push({ BOTH: 'A', PREV: 'L', NEXT: 'R' }[action]),
  });
  function pads() {
    const was = said;
    said = { ...NO_PAD };
    for (const one of readings.values()) for (const k of Object.keys(NO_PAD)) said[k] = said[k] || one[k];
    const edge = (k) => said[k] && !was[k];
    if (mode === 'menu') for (const [k, move] of [['left', 'L'], ['right', 'R'], ['up', 'U'], ['down', 'D']]) if (edge(k)) moves.push(move);
    if (edge('start')) moves.push(mode === 'fly' ? 'P' : 'A');
    const flapWasHeld = input.padHeld.has('BOTH_WINGS');
    input.gamepad({ left: said.left, right: said.right, flap: said.flap });
    if (mode === 'menu' && !flapWasHeld && input.padHeld.has('BOTH_WINGS')) moves.push('A');
  }
  const does = {
    at([ms]) { clock = Number(ms); },
    pads(numbers) { place(numbers.map(Number)); },
    ptr([id, phase, x, y]) { send({ down: 'pointerdown', move: 'pointermove', up: 'pointerup', cancel: 'pointercancel' }[phase], Number(id), Number(x), Number(y)); },
    key([code, phase], facing) {
      if (phase === 'up') { input.keyUp(code); return; }
      if (mode !== 'fly') return;
      const repeat = phase === 'repeat';
      if (!repeat && (code === 'ArrowDown' || code === 'KeyS')) input.keyDart(facing === 'L' ? 'LEFT_WING' : 'RIGHT_WING');
      else if (!repeat && code === 'Escape') moves.push('P');
      else input.keyDown(code, repeat);
    },
    pad([index, standard, buttons, axes]) {
      const bits = parseInt(buttons, 16);
      const one = {
        index: Number(index), id: '', mapping: standard === '1' ? 'standard' : '',
        buttons: Array.from({ length: 32 }, (_, i) => ({ pressed: !!(bits >>> i & 1) })),
        axes: axes === '-' ? [] : axes.split(',').map((v) => Math.fround(Number(v))),
      };
      readings.set(one.index, reader.read([one]));
      pads();
    },
    gone([index]) { readings.delete(Number(index)); reader.profiles.delete(`${Number(index)}:`); pads(); },
    mode([next]) {
      if (next === mode) return;
      mode = next;
      if (mode === 'fly') { input.setMode('PLAY'); deck.sync(); } else { input.setMode('PAUSE'); deck.cleanup(); }
    },
    letgo() { input.cleanup(); },
    blur() { deck.cleanup(); input.cleanup(); deck.sync(); },
  };
  function tick(canFlap) {
    const f = input.frame({ acceptFlap: canFlap === '1' });
    const byte = mode !== 'fly' ? 0 : (f.left ? 1 : 0) | (f.right ? 2 : 0) | (f.flapEdge ? 4 | KINDS[f.flapKind] << 3 : 0) | (f.chordEdge ? 32 : 0) | (f.dartEdge ? 64 | (f.dartSide === 'RIGHT' ? 128 : 0) : 0);
    deck.sync();
    const lit = buttons.map((b, i) => (b.dataset.held === 'true' ? 'LR'[i] : '-')).join('');
    const made = moves.join(',') || '-';
    moves = [];
    return `= ${byte.toString(16).padStart(2, '0')} ${lit} ${made}`;
  }
  return { does, tick, dartsWaiting: () => input.dartQueue.length };
}

// Plays a flight's lines and returns them with the answers written in. The
// bird a key finds is the bird of the next tick: nothing but a tick turns it.
function play(lines) {
  const { does, tick } = cockpit();
  const out = [];
  lines.forEach((line, i) => {
    const [word, ...rest] = line.split(' ');
    out.push(line);
    if (word === 'tick') { out.push(tick(rest[0])); return; }
    const nextTick = lines.slice(i).find((later) => later.startsWith('tick '));
    does[word](rest, nextTick ? nextTick.split(' ')[2] : 'R');
  });
  return out;
}

// ---- the scripted flights: one for each rule --------------------------------
const L = [100, 1000], RT = [600, 1000];
const touch = (id, [x, y]) => `ptr ${id} down ${x} ${y}`;
const lift = (id, [x, y]) => `ptr ${id} up ${x} ${y}`;
const ticks = (n, can = 1, facing = 'R') => Array(n).fill(`tick ${can} ${facing}`);
const fly = ['mode fly'];
const quarter = (v) => Math.round(v * 4) / 4;

const scripted = {
  chords_inside_the_window: [...fly,
    'at 1000', touch(1, L), 'at 1100', touch(2, RT), ...ticks(2), lift(1, L), lift(2, RT), ...ticks(1),
    'at 2000', touch(1, RT), 'at 2000', touch(2, L), ...ticks(2), lift(1, RT), lift(2, L), ...ticks(1),
    'at 3000', 'key ArrowLeft down', 'at 3099.5', 'key KeyD down', ...ticks(2), 'key ArrowLeft up', 'key KeyD up', ...ticks(1),
    'at 4000', 'pad 0 1 4000 0,0', 'at 4050', 'pad 0 1 c000 0,0', ...ticks(2), 'pad 0 1 0 0,0', ...ticks(1),
    'at 5000', 'pad 0 1 c000 0,0', ...ticks(2), 'pad 0 1 0 0,0', ...ticks(1)],
  chords_outside_the_window: [...fly,
    'at 1000', touch(1, L), 'at 1100.5', touch(2, RT), ...ticks(3), lift(1, L), lift(2, RT), ...ticks(1),
    'at 2000', 'key KeyA down', 'at 2101', 'key ArrowRight down', ...ticks(3), 'key KeyA up', 'key ArrowRight up',
    'at 3000', touch(1, L), 'at 3050', lift(1, L), touch(1, L), ...ticks(3), lift(1, L), ...ticks(1)],
  a_second_wing_after_the_first_has_flown: [...fly,
    'at 1000', touch(1, L), ...ticks(1), 'at 1050', touch(2, RT), ...ticks(2), lift(1, L), lift(2, RT), ...ticks(1),
    'at 2000', touch(1, L), 'at 2010', touch(2, RT), 'at 2020', touch(3, L), ...ticks(3), lift(1, L), lift(2, RT), lift(3, L), ...ticks(1)],
  the_queue_holds_four_flaps: [...fly,
    ...[0, 1, 2, 3, 4, 5, 6].flatMap((i) => [`at ${1000 + i * 300}`, touch(1, i % 2 ? L : RT), lift(1, L)]), ...ticks(6),
    ...[0, 1, 2, 3, 4, 5].flatMap(() => ['key Space down', 'key Space up']), ...ticks(6)],
  a_flap_the_bird_cannot_take_expires: [...fly,
    'key Space down', 'key Space up', ...ticks(7, 0), ...ticks(2, 1),
    'key Space down', 'key Space up', ...ticks(8, 0), ...ticks(2, 1),
    'key Space down', 'key Space up', ...ticks(5, 0), 'key Enter down', 'key Enter up', ...ticks(7, 0), ...ticks(3, 1),
    'key Space down', 'key Space up', ...ticks(4, 0), ...ticks(1, 1), ...ticks(7, 0), ...ticks(2, 1)],
  every_dart_cone: [...fly,
    ...[L, RT].flatMap(([x, y], wing) => Array.from({ length: 72 }, (_, i) => i * 5).flatMap((degrees) => {
      const to = [quarter(x + 60 * Math.sin(degrees * Math.PI / 180)), quarter(y + 60 * Math.cos(degrees * Math.PI / 180))];
      return [`at ${10000 + wing * 1000000 + degrees * 1000}`, touch(1, [x, y]), ...ticks(1), `ptr 1 move ${to[0]} ${to[1]}`, ...ticks(2), lift(1, to), ...ticks(2)];
    }))],
  a_dart_needs_a_tenth_of_the_pad: [...fly,
    ...[20, 21.5, 21.75, 22, 40].flatMap((down, i) => [`at ${1000 + i * 1000}`, touch(1, L), ...ticks(1), `ptr 1 move 100 ${1000 + down}`, ...ticks(2), lift(1, [100, 1000 + down]), ...ticks(2)]),
    'pads 0 1300 384 80 384 1300 384 300',
    ...[7.75, 8, 29.75, 30].flatMap((down, i) => [`at ${9000 + i * 1000}`, touch(1, [100 + (i > 1 ? 400 : 0), 1310]), ...ticks(1), `ptr 1 move ${100 + (i > 1 ? 400 : 0)} ${1310 + down}`, ...ticks(2), lift(1, [100, 1310 + down]), ...ticks(2)])],
  a_flick_that_lifts_early_still_darts_and_a_finger_darts_once: [...fly,
    'at 1000', touch(1, L), ...ticks(1), lift(1, [100, 1060]), ...ticks(2),
    'at 2000', touch(1, RT), ...ticks(1), 'ptr 1 move 600 1050', 'ptr 1 move 600 1000', 'ptr 1 move 560 1090', ...ticks(3), lift(1, [540, 1100]), ...ticks(2),
    'at 3000', touch(1, RT), ...ticks(1), 'ptr 1 cancel 600 1090', ...ticks(2),
    ...[1, 2, 3, 4, 5, 6].flatMap((id) => [`at ${4000 + id * 500}`, touch(id, L), `ptr ${id} move 100 1050`]), ...ticks(7), 'ptr 5 move 100 1060', 'ptr 6 move 60 1060', ...ticks(3),
    ...[1, 2, 3, 4, 5, 6].map((id) => lift(id, [100, 1070])), ...ticks(2)],
  sliding_from_one_wing_to_the_other: [...fly,
    'at 1000', touch(1, L), ...ticks(2), 'ptr 1 move 300 1000', ...ticks(1), 'ptr 1 move 384 1000', ...ticks(1), 'ptr 1 move 600 1000', ...ticks(2),
    'ptr 1 move 100 1000', ...ticks(1), lift(1, RT), ...ticks(2),
    'at 2000', touch(1, RT), touch(2, L), ...ticks(2), 'ptr 1 move 100 990', 'ptr 2 move 600 990', ...ticks(2), lift(2, RT), ...ticks(2), lift(1, L), ...ticks(1)],
  which_wing_a_touch_means: [...fly,
    ...[0, 24, 359.5, 360, 376, 383.5, 384, 392, 407.5, 408, 743.5, 744, 767, 780, 780.5].flatMap((x) => [876, 911.5, 1000, 1128, 1164, 1164.5].map((y) => [x, y]))
      .concat([[-1, 887], [-2, 886], [100, 875.5], [384, 500], [0, 0], [-12, 1000], [-12.5, 1000]])
      .flatMap((at, i) => [`at ${1000 + i * 1000}`, touch(1, at), ...ticks(1), lift(1, at), ...ticks(1)]),
    'pads 40 1300 300 250 428 1250 300 350',
    ...[[20, 1320], [3.5, 1320], [370, 1260], [384.5, 1280], [383.5, 1280], [384, 1620], [760, 1620], [200, 1586], [200, 1586.5], [200, 1270], [200, 1263.5]]
      .flatMap((at, i) => [`at ${200000 + i * 1000}`, touch(1, at), ...ticks(1), lift(1, at), ...ticks(1)])],
  a_mode_change_lets_go_of_everything: [...fly,
    'at 1000', touch(1, L), 'key ArrowRight down', 'pad 0 1 4001 0,0', ...ticks(1), 'at 1500', touch(2, L), 'key KeyW down', 'mode menu', ...ticks(3),
    'key ArrowRight repeat', 'pad 0 1 4001 0,0', 'ptr 1 move 100 1080', ...ticks(2), 'mode fly', 'key ArrowRight repeat', 'pad 0 1 4001 0,0', 'ptr 1 move 100 1100', ...ticks(3),
    'pad 0 1 4000 0,0', ...ticks(1), 'pad 0 1 4001 0,0', ...ticks(2), 'pad 0 1 0001 0,0', ...ticks(1), 'pad 0 1 4001 0,0', ...ticks(2),
    lift(1, [100, 1100]), 'key ArrowRight up', 'key ArrowRight down', ...ticks(2), 'pad 0 1 0 0,0', 'key ArrowRight up', ...ticks(1)],
  the_bird_dies_under_a_finger: [...fly,
    'at 1000', touch(1, L), 'key KeyD down', 'pad 0 1 0002 0,0', 'key Space down', ...ticks(1), 'at 2000', touch(2, RT), 'letgo', ...ticks(3),
    'ptr 1 move 100 1060', ...ticks(2), 'ptr 1 move 100 1090', lift(1, [100, 1090]), lift(2, [640, 1090]), ...ticks(3),
    'pad 0 1 0002 0,0', 'key KeyD repeat', ...ticks(1), 'pad 0 1 0 0,0', 'pad 0 1 0002 0,0', 'key KeyD up', 'key KeyD down', ...ticks(3),
    'key KeyD up', 'key Space up', 'gone 0', ...ticks(1)],
  the_game_is_hidden: [...fly,
    'at 1000', touch(1, L), 'key KeyD down', 'pad 0 1 8000 0,0', ...ticks(1), 'blur', ...ticks(2), 'ptr 1 move 100 1090', lift(1, [100, 1090]), 'pad 0 1 8000 0,0', ...ticks(2),
    'mode menu', touch(2, L), touch(3, RT), 'blur', lift(2, L), lift(3, RT), ...ticks(2)],
  the_both_wings_keys: [...fly,
    'at 1000', 'key Space down', ...ticks(2), 'key Space repeat', 'key Enter down', 'key KeyW down', 'key ArrowUp down', ...ticks(2), 'key Space up', ...ticks(1), 'key Enter down', ...ticks(2), 'key Enter up',
    'at 2000', 'key ArrowLeft down', ...ticks(2), 'at 2500', 'key ArrowUp down', ...ticks(2), 'key ArrowUp up', ...ticks(1), 'key ArrowLeft repeat', ...ticks(1), 'key ArrowLeft up', 'key ArrowLeft down', ...ticks(2), 'key ArrowLeft up',
    'at 3000', 'key KeyA down', 'key KeyD down', ...ticks(2), 'key KeyW down', ...ticks(2), 'key KeyA up', 'key KeyW down', ...ticks(2), 'key KeyW up', 'key KeyD up', ...ticks(1),
    'at 4000', 'key KeyA down', 'key ArrowLeft down', ...ticks(2), 'key ArrowLeft up', ...ticks(1), 'key KeyA up', 'key KeyQ down', 'key ShiftLeft down', 'key  down', ...ticks(2)],
  the_meta_key_clears_held_keys: [...fly,
    'at 1000', 'key ArrowLeft down', 'key MetaLeft down', ...ticks(2), 'key MetaLeft up', ...ticks(1), 'key ArrowLeft repeat', ...ticks(1), 'key ArrowLeft up', 'key ArrowLeft down', ...ticks(2),
    'at 2000', 'key Space down', 'key MetaRight up', ...ticks(1), 'key Space down', ...ticks(2), 'key Space up', 'key ArrowLeft up', ...ticks(1)],
  the_keyboard_dart: [...fly,
    'at 1000', 'key ArrowDown down', ...ticks(1, 1, 'L'), ...ticks(1), 'key ArrowDown repeat', ...ticks(1), 'key ArrowDown up', 'key KeyS down', ...ticks(2), 'key KeyS up',
    'at 2000', 'key ArrowRight down', ...ticks(1, 1, 'L'), 'key KeyS down', ...ticks(2, 1, 'L'), 'key KeyS up', 'key ArrowRight up',
    'at 3000', 'key KeyA down', ...ticks(1), 'key ArrowDown down', ...ticks(2), 'key ArrowDown up',
    'at 4000', 'key ArrowRight down', ...ticks(1, 1, 'L'), 'key ArrowDown down', ...ticks(2, 1, 'L'), 'key ArrowDown up', 'key KeyA up', 'key ArrowRight up',
    'at 5000', 'key Space down', ...ticks(1, 1, 'L'), 'key KeyS down', ...ticks(2, 1, 'L'), 'key KeyS up', 'key Space up',
    'at 6000', touch(1, RT), ...ticks(1, 1, 'L'), 'key KeyS down', ...ticks(2, 1, 'L'), 'key KeyS up', lift(1, RT),
    ...[1, 2, 3, 4, 5, 6].flatMap(() => ['key KeyS down', 'key KeyS up']), ...ticks(6),
    'key Escape down', 'key Escape repeat', 'key Escape up', ...ticks(1)],
  a_pad_axis_that_never_centred: [...fly,
    ...Array.from({ length: 50 }, (_, i) => [`at ${1000 + i * 16}`, 'pad 0 1 0 1,0', ...ticks(1)]).flat(),
    'pad 0 1 0 -1,0', ...ticks(1), 'pad 0 1 0 0.2,0', ...ticks(1), 'pad 0 1 0 -1,0', ...ticks(2), 'pad 0 1 0 0,0', ...ticks(1),
    ...Array.from({ length: 50 }, (_, i) => [`at ${9000 + i * 16}`, 'pad 0 1 0 0,0,0.3,0.3,1,-1', ...ticks(1)]).flat(),
    ...Array.from({ length: 60 }, (_, i) => [`at ${19000 + i * 16}`, `pad 1 0 0 ${i < 20 ? -0.6 : i < 40 ? 0.24 : -0.6},0.9`, ...ticks(1)]).flat(),
    'gone 1', ...ticks(1), 'pad 1 0 0 0.6,0.9', ...ticks(2), 'pad 0 1 0 0.5,-0.5', ...ticks(1), 'pad 0 1 0 0.51,0.3', 'gone 1', ...ticks(2), 'gone 0', ...ticks(1)],
  pad_hats_buttons_and_start: [
    ...[-1, -0.71429, -0.42857, -0.14286, 0.14286, 0.42857, 0.71429, 1, 1.28571, 0, 1.001, 1.01, 1.04, -1.002, -3]
      .flatMap((hat, i) => [`at ${1000 + i * 1000}`, `pad 0 0 0 0,0,0,${i ? hat : 1.28571}`, ...ticks(1), `pad 0 0 0 0,0,0,${hat}`, ...ticks(1), 'mode fly', ...ticks(2), 'mode menu', 'pad 0 0 0 0,0,0,1.28571', ...ticks(1)]),
    'gone 0', 'pad 0 0 0 3.5,0', 'pad 0 0 0 -1,0.9', ...ticks(1), 'gone 0',
    ...Array.from({ length: 18 }, (_, button) => [true, false].flatMap((standard) => ['fly', 'menu'].flatMap((mode) =>
      [`mode ${mode}`, `at ${50000 + button * 1000}`, `pad 2 ${standard ? 1 : 0} ${(1 << button).toString(16)} 0,0`, ...ticks(2), `pad 2 ${standard ? 1 : 0} 0 0,0`, ...ticks(1)]))).flat(),
    'mode menu', 'pad 2 1 0 -0.6,0', 'pad 2 1 0 -0.6,-0.6', 'pad 2 1 0 0.6,0.6', ...ticks(1), 'pad 2 1 0 0,0', 'pad 2 1 f000 0,0', ...ticks(1), 'pad 2 1 0200 0,0', 'pad 2 1 0300 0,0', 'pad 2 1 0100 0,0', ...ticks(1),
    'pad 3 0 0001 -', ...ticks(1), 'pad 2 1 0001 0,0', ...ticks(1), 'pad 3 0 0 -', ...ticks(1), 'pad 2 1 0 0,0', 'pad 3 0 0001 -', ...ticks(1), 'gone 3', 'gone 2', ...ticks(1)],
  a_pad_button_held_into_a_menu_and_out: [...fly,
    'at 1000', 'pad 0 1 0001 0,0', ...ticks(2), 'mode menu', 'pad 0 1 0001 0,0', ...ticks(2), 'pad 0 1 0 0,0', 'pad 0 1 0001 0,0', ...ticks(1),
    'mode fly', 'pad 0 1 0001 0,0', ...ticks(2), 'pad 0 1 4001 0,0', ...ticks(2), 'pad 0 1 4000 0,0', 'pad 0 1 4001 0,0', ...ticks(2),
    'mode menu', 'pad 0 1 4201 0,0', ...ticks(1), 'mode fly', 'pad 0 1 4201 0,0', ...ticks(2), 'pad 0 1 0 0,0', 'pad 0 1 0200 0,0', ...ticks(1), 'gone 0'],
  wings_on_a_menu: [
    'at 1000', touch(1, L), ...ticks(1), lift(1, L), ...ticks(1), touch(1, RT), ...ticks(1), lift(1, [100, 1060]), ...ticks(1),
    touch(1, L), touch(2, RT), ...ticks(1), lift(1, L), ...ticks(1), touch(1, L), ...ticks(1), lift(1, L), lift(2, RT), ...ticks(1),
    touch(1, L), touch(2, L), ...ticks(1), lift(1, L), lift(2, L), ...ticks(1),
    touch(1, L), 'ptr 1 cancel 100 1000', ...ticks(1), touch(1, L), touch(2, RT), 'ptr 2 cancel 600 1000', lift(1, L), ...ticks(1),
    touch(1, L), touch(2, L), 'ptr 1 cancel 100 1000', lift(2, L), touch(3, RT), lift(3, RT), ...ticks(1),
    touch(1, [384, 1000]), 'ptr 1 move 100 1090', lift(1, [100, 1090]), touch(1, [383.5, 1000]), lift(1, L), ...ticks(1),
    touch(1, L), touch(2, RT), ...ticks(1), 'mode fly', ...ticks(2), 'ptr 1 move 100 1090', ...ticks(2), lift(1, [100, 1090]), ...ticks(2), 'at 5000', touch(3, L), ...ticks(2), lift(2, RT), lift(3, L), ...ticks(1),
    'mode menu', touch(1, L), ...ticks(1), 'mode fly', ...ticks(1), 'mode menu', lift(1, L), ...ticks(1)],
  the_pads_move_under_a_finger: [...fly,
    'at 1000', touch(1, L), ...ticks(1), 'pads 0 1300 384 300 384 1300 384 300', ...ticks(1), 'ptr 1 move 100 1030', ...ticks(2), lift(1, [100, 1030]), ...ticks(1),
    'at 2000', touch(1, L), ...ticks(1), touch(1, [500, 1400]), ...ticks(1), 'ptr 1 move 500 1429.5', ...ticks(2), 'ptr 1 move 500 1430', ...ticks(2), lift(1, [500, 1430]), ...ticks(1)],
};

// ---- the wild flights: long random streams ----------------------------------
function wild(seed, length) {
  let state = seed >>> 0;
  const random = () => { state = state + 0x6D2B79F5 | 0; let t = Math.imul(state ^ state >>> 15, 1 | state); t = t + Math.imul(t ^ t >>> 7, 61 | t) ^ t; return ((t ^ t >>> 14) >>> 0) / 4294967296; };
  const pick = (list) => list[Math.floor(random() * list.length)];
  const { does, tick, dartsWaiting } = cockpit();
  const out = [];
  const say = (line) => { out.push(line); const [word, ...rest] = line.split(' '); if (word === 'tick') out.push(tick(rest[0])); else does[word](rest, facing); };
  let clock = 1000, mode = 'menu', facing = 'R';
  const down = new Map(), keys = new Set(), plugged = new Set();
  const place = () => (random() < 0.8
    ? [pick([60, 100, 200, 340, 372, 384, 396, 430, 600, 700, 760]) + Math.round(random() * 40) / 2, pick([890, 920, 1000, 1060, 1120, 1150]) + Math.round(random() * 40) / 2]
    : [Math.round(random() * 1800 - 100) / 2, Math.round(random() * 3400 - 100) / 2]);
  const FLIGHT_KEYS = ['ArrowLeft', 'ArrowRight', 'KeyA', 'KeyD', 'Space', 'ArrowUp', 'KeyW', 'Enter', 'ArrowDown', 'KeyS', 'Escape', 'MetaLeft', 'KeyQ'];
  const AXES = ['0', '0', '0.2', '-0.3', '0.6', '-0.6', '1', '-1', '0.51', '-0.5', '1.28571', '-0.42857', '0.71429', '3'];
  const acts = [
    [30, () => say(`tick ${random() < 0.75 ? 1 : 0} ${facing}`)],
    [10, () => { clock += pick([0, 8, 16.5, 16.5, 33, 50, 99.5, 100.5, 250]); say(`at ${clock}`); }],
    [12, () => { const id = 1 + Math.floor(random() * 4); if (down.has(id)) return; const at = place(); down.set(id, at); say(`ptr ${id} down ${at[0]} ${at[1]}`); }],
    [12, () => { const id = pick([...down.keys()]); if (!id) return; const [x, y] = down.get(id); const at = [x + Math.round(random() * 240 - 120) / 2, y + Math.round(random() * 240 - 60) / 2]; down.set(id, at); say(`ptr ${id} move ${at[0]} ${at[1]}`); }],
    [10, () => { const id = pick([...down.keys()]); if (!id) return; const [x, y] = down.get(id); down.delete(id); say(`ptr ${id} ${random() < 0.85 ? 'up' : 'cancel'} ${x + (random() < 0.3 ? 20 : 0)} ${y + (random() < 0.3 ? 30.5 : 0)}`); }],
    [10, () => { const code = pick(FLIGHT_KEYS); if (mode !== 'fly') return; say(`key ${code} ${keys.has(code) ? 'repeat' : 'down'}`); keys.add(code); }],
    [9, () => { const code = pick([...keys]); if (!code) return; keys.delete(code); say(`key ${code} up`); }],
    [9, () => { const index = pick([0, 0, 0, 1]); plugged.add(index); const buttons = random() < 0.5 ? 0 : (1 << Math.floor(random() * 16)) | (random() < 0.3 ? 1 << Math.floor(random() * 16) : 0); say(`pad ${index} ${index ? 0 : 1} ${buttons.toString(16)} ${pick(AXES)},${pick(AXES)},${pick(AXES)}`); }],
    [0.6, () => { const index = pick([...plugged]); if (index === undefined) return; plugged.delete(index); say(`gone ${index}`); }],
    [1.5, () => { mode = mode === 'fly' ? 'menu' : 'fly'; say(`mode ${mode}`); }],
    [0.8, () => say('letgo')],
    [0.4, () => say('blur')],
    [0.5, () => say(`pads ${pick(['24 912 336 216 408 912 336 216', '0 1300 384 300 384 1300 384 300', '24 912 300 216 444 900 300 240'])}`)],
    [3, () => { if (dartsWaiting() === 0) facing = pick(['L', 'R']); }],
  ];
  const total = acts.reduce((sum, [weight]) => sum + weight, 0);
  while (out.length < length) {
    let roll = random() * total;
    acts.find(([weight]) => (roll -= weight) < 0)[1]();
  }
  // Everything is released at the end, and nothing may be left held.
  for (const [id, [x, y]] of down) say(`ptr ${id} up ${x} ${y}`);
  for (const code of keys) say(`key ${code} up`);
  for (const index of plugged) say(`gone ${index}`);
  say(`tick 1 ${facing}`);
  say(`tick 1 ${facing}`);
  return out;
}

const flights = Object.entries(scripted).map(([name, lines]) => [name, play(lines)]);
for (const [i, seed] of [7, 1982, 30000, 0xD1CE].entries()) flights.push([`wild_${i + 1}`, wild(seed, 6000)]);
const text = flights.map(([name, lines]) => `flight ${name}\n${lines.join('\n')}\n`).join('');
fs.writeFileSync(new URL('./flights.txt', import.meta.url), text);
console.log(`${flights.length} flights, ${text.split('\n').length - 1} lines, ${text.length} bytes`);
