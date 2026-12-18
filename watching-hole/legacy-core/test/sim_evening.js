/*
 * sim_evening.js — the scripted first evening, on the real one-file page
 * (build/sim/dist/index.html), headless in Chromium at deviceScaleFactor 1.
 *
 *   make simevening
 *   SHOTS=/some/dir node test/sim_evening.js
 *
 * The script (the integrator's brief):
 *   first-run question answered 21; skip to 20:55; the stand view; at her hour
 *   lift (the door); hold the pad 2 s and let go (no tick); hold 3.2 s (tick,
 *   far glass); let go; hold again (near glass) and keep holding until she
 *   pauses and turns (caught); put down; skip to the next morning (salt on the
 *   stand view); lift; night two, face-down inside her hour; lift; 31 days in a
 *   drawer at 0 lux; out, lift; a page reload restores the life.
 *
 * Each step is checked against what the core reports (kas_debug through
 * window.kasSim) and photographed twice: the whole page, and the glass alone
 * at its own 800 x 480 pixels. Any page error or console error fails the run.
 */
'use strict';
const path = require('path');
const fs = require('fs');
const { chromium } = require('playwright');

const ROOT = path.resolve(__dirname, '..');
const PAGE = path.join(ROOT, 'build', 'sim', 'dist', 'index.html');
const SHOTS = process.env.SHOTS || path.join(ROOT, 'build', 'shots');
fs.mkdirSync(SHOTS, { recursive: true });

/* 10:00 on Wednesday 16 December 2026 in Berlin (UTC+1), whatever the real time. */
const START = new Date(Date.UTC(2026, 11, 16, 9, 0, 0));
const TZ = 'Europe/Berlin';

let failures = 0;
const log = [];
function check(ok, what) {
  const line = (ok ? 'ok   ' : 'FAIL ') + what;
  console.log(line);
  log.push(line);
  if (!ok) failures++;
}
function say(text) { console.log('     ' + text); log.push('     ' + text); }
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

let page;
const sim = (fn, arg) => page.evaluate(fn, arg);
const dbg = () => sim(() => window.kasSim.debug());
const stats = () => sim(() => window.kasSim.stats);
const record = () => sim(() => window.kasSim.record());
const simTime = () => sim(() => { const d = new Date(window.kasSim.clock.sim); return d.toString().slice(0, 24); });

async function waitFor(fn, ms, what, arg) {
  try {
    await page.waitForFunction(fn, arg, { timeout: ms, polling: 50 });
    return true;
  } catch (e) {
    say('(timed out waiting: ' + what + ')');
    return false;
  }
}
const settled = () => waitFor(() => !window.kasSim.glassBusy(), 6000, 'the glass to settle');

async function shot(name, what) {
  const d = await dbg();
  const t = await simTime();
  const file = path.join(SHOTS, name + '.png');
  await page.screenshot({ path: file });
  const box = await page.locator('#glass').boundingBox();
  await page.screenshot({ path: path.join(SHOTS, name + '_glass.png'), clip: box });
  say('shot ' + name + ' (' + what + ') at ' + t + ': view ' + d.view + ', art "' + d.art + '"'
      + (d.caption ? ', caption "' + d.caption + '"' : ''));
}

async function skipTo(value) {
  await page.fill('#skip-to', value);
  await page.click('#b-skip-to');
  await sleep(300);
  await settled();
}

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM || undefined });
  const errors = [];
  try {
    const ctx = await browser.newContext({ viewport: { width: 1320, height: 1000 }, deviceScaleFactor: 1, timezoneId: TZ });
    page = await ctx.newPage();
    await page.clock.install({ time: START });
    page.on('pageerror', (e) => errors.push('pageerror: ' + e.message));
    page.on('console', (m) => { if (m.type() === 'error') errors.push('console: ' + m.text()); });
    await page.goto('file://' + PAGE);

    /* 1. The first-run question, answered 21 */
    await page.waitForSelector('#firstrun:not([hidden])', { timeout: 10000 });
    check(await page.isVisible('text=At what hour are you usually there?'), 'first run asks the one question');
    await page.screenshot({ path: path.join(SHOTS, 'E01_first_run.png') });
    say('shot E01_first_run (the question)');
    await page.selectOption('#hour', '21');
    await page.click('#firstrun button');
    await sleep(500);
    await settled();
    await page.keyboard.press('p');
    await sleep(600);
    let d = await dbg();
    check(d.hour === 21, 'her hour is the owner\'s answer, 21:00 (' + d.hour + ')');
    await shot('E02_she_wakes', 'the life begins at 10:00, a full cleanse');

    /* 2. Skip to 20:55: the stand view */
    await skipTo('2026-12-16T20:55');
    d = await dbg();
    check(d.view === 0 && d.act === 4 && d.place === 0, 'at 20:55 on the stand: her camp, she sits (activity ' + d.act + ', place ' + d.place + ')');
    check(!/unclothed/.test(d.art), 'nothing private on the stand');
    await shot('E03_stand_2055', 'the stand at 20:55');

    /* 3. Into her hour at x60; the stand shows her camp, empty, and steam */
    await page.keyboard.press('2');
    await waitFor(() => window.kasSim.debug().act === 8 && /steam/.test(window.kasSim.shownArt())
                        && new Date(window.kasSim.clock.sim).getMinutes() >= 4 && !window.kasSim.glassBusy(),
                  30000, 'her hour on the stand, four minutes in: she is at the water');
    await page.keyboard.press('1');
    await settled();
    d = await dbg();
    check(/camp, empty, steam/.test(d.art) && d.view === 0, 'at her hour the stand shows her camp, empty, steam at the door');
    await shot('E04_stand_her_hour', 'the stand in her hour');

    /* 4. Lift at her hour: the door */
    await page.keyboard.press('l');
    await sleep(700);
    await settled();
    d = await dbg();
    check(d.view === 1 && /door/.test(d.art), 'lifted at her hour: the door, her coat on the peg');
    await shot('E05_lift_door', 'lifted: the door');

    /* 5. Hold the pad 2 s and let go: the flash, no tick */
    const st0 = await stats();
    await page.keyboard.down('Space');
    await sleep(1350);
    await shot('E06_hold_2s_flash', 'thumb held 1.4 s: the warning flash, inverted phase');
    await sleep(650);
    await page.keyboard.up('Space');
    await sleep(800);
    await settled();
    let st = await stats();
    d = await dbg();
    check(st.redraws[3] === st0.redraws[3] + 1, 'the hold flashed (flash redraws ' + st0.redraws[3] + ' -> ' + st.redraws[3] + ')');
    check(st.ticks === st0.ticks, 'let go at 2 s: no tick');
    check(d.view === 1, 'let go at 2 s: the door again (view ' + d.view + ')');
    await shot('E07_let_go_door', 'let go at 2 s: the door');

    /* 6. Hold 3.2 s: the tick, then the far glass */
    await page.keyboard.down('Space');
    await sleep(3200);
    st = await stats();
    d = await dbg();
    check(st.ticks === st0.ticks + 1, 'held 3.2 s: one tick');
    check(d.view === 2, 'then the far glass (view ' + d.view + ')');
    await sleep(600);
    await shot('E08_far_glass', 'the far glass');
    await page.keyboard.up('Space');
    await sleep(800);
    await settled();
    d = await dbg();
    check(d.view === 1, 'let go: the door again (view ' + d.view + ')');
    await shot('E09_let_go_door', 'let go: the door');

    /* 7. Hold again: the near glass; keep holding until she pauses and turns */
    await page.keyboard.down('Space');
    await sleep(3700);
    d = await dbg();
    st = await stats();
    check(d.view === 3 && st.ticks === st0.ticks + 2, 'a second hold: its own tick, the near glass (view ' + d.view + ')');
    await sleep(300);
    await shot('E10_near_glass', 'the near glass');
    const tNear = Date.now();
    const paused = await waitFor(() => window.kasSim.debug().turn === 1, 120000, 'the warning beat');
    check(paused, 'held on: she pauses (the warning beat) after ' + ((Date.now() - tNear) / 1000 + 3.7).toFixed(1) + ' s on the near glass');
    await sleep(450);
    await shot('E11_pause', 'the warning beat: she stops, head lifting');
    // Five visible seconds plus a 600 ms panel allowance and browser scheduling.
    // The native suite also checks the exact transition on either side.
    const turned = await waitFor(() => window.kasSim.debug().turn === 2, 7000, 'the turn');
    check(turned, 'still holding: she turns (caught)');
    await sleep(450);
    await shot('E12_caught_turned', 'caught: she turns to the lit glass');
    await waitFor(() => /turned away/.test(window.kasSim.debug().art), 4000, 'the covered frame');
    await sleep(450);
    d = await dbg();
    check(/turned away, wrapped/.test(d.art), 'a covered frame follows');
    await shot('E13_covered', 'the covered frame');
    await waitFor(() => !/turned away/.test(window.kasSim.debug().art), 4000, 'the frame after the covered one');
    await sleep(450);
    d = await dbg();
    if (d.view === 1)
      check(/peg empty/.test(d.art), 'then the door, the peg empty: she has taken her coat');
    else
      check(d.place !== 8 && d.act === 6, 'then, a minute having turned, the hand view of her walking away (' + d.art + ')');
    check(d.caption === 'Who\'s there?', 'she says "Who\'s there?" (' + d.caption + ')');
    await shot('E14_door_after_catch', 'the door after the catch');
    await page.keyboard.up('Space');
    let rec = await record();
    check(rec.length === 3 && rec[0].kind === 1 && rec[0].glass === 0 && rec[1].kind === 1 && rec[1].glass === 1 && rec[2].kind === 4,
          'the record: LOOK far, LOOK near, CAUGHT (' + rec.map((r) => r.kind + '/' + r.glass + '/' + r.value).join(', ') + ')');
    d = await dbg();
    check(d.haunt === 48 && d.know === 1, 'she is uneasy and the place is haunted 48 (' + d.know + ', ' + d.haunt + ')');

    /* 8. Put down: ten seconds, then a full cleanse to the stand */
    const full0 = (await stats()).redraws[2];
    await page.keyboard.press('l');
    await sleep(10600);
    st = await stats();
    check(st.redraws[2] === full0 + 1, 'put down ten seconds: a full cleanse');
    await sleep(900);
    await shot('E15_putdown_cleanse', 'the cleanse, midway');
    await settled();
    d = await dbg();
    check(d.view === 0 && !/unclothed/.test(d.art), 'then the wide view, nothing private');
    await shot('E16_stand_after', 'on the stand after the look');

    /* 9. The next morning: the salt on the stand view; lifted, her line */
    await skipTo('2026-12-17T07:15');
    d = await dbg();
    check(d.place === 0 && d.view === 0, 'the next morning on the stand: her camp (' + d.art + ')');
    await shot('E17_morning_salt', 'the next morning: the salt by the door');
    await page.keyboard.press('l');
    await sleep(700);
    await settled();
    d = await dbg();
    check(d.caption === 'Salt by the door. Gran swore by it.', 'lifted, she says the salt line (' + d.caption + ')');
    await shot('E18_morning_lift', 'lifted in the morning');
    await page.keyboard.press('l');
    await sleep(10600);
    await settled();

    /* 10. Night two: face-down inside her hour; lifted, her line */
    await skipTo('2026-12-17T21:05');
    d = await dbg();
    check(/camp, empty, steam/.test(d.art), 'night two, her hour: the stand shows her camp and the steam');
    await shot('E19_night2_stand', 'night two, her hour, on the stand');
    await page.keyboard.press('f');
    await sleep(10800);
    rec = await record();
    check(rec.length === 4 && rec[3].kind === 3, 'face-down ten seconds inside her hour: written once (' + rec.length + ' entries)');
    await shot('E20_face_down', 'face-down');
    await page.keyboard.press('f');
    await sleep(500);
    await page.keyboard.press('l');
    await sleep(700);
    await settled();
    d = await dbg();
    check(d.caption === 'The glass went dark at nine.', 'the next lift: "The glass went dark at nine." (' + d.caption + ')');
    await shot('E21_after_face_down', 'lifted after the face-down');
    await page.keyboard.press('l');
    await sleep(10600);
    await settled();

    /* 11. A drawer: 0 lux for 31 days */
    const en0 = await sim(() => window.kasSim.energy());
    const day0 = (await dbg()).day;
    await page.keyboard.press('d');
    await sleep(800);
    await shot('E22_into_drawer', 'into the drawer: 0 lux');
    const tSkip = Date.now();
    await skipTo('2027-01-18T10:00');
    say('the 31-day skip took ' + (Date.now() - tSkip) + ' ms in the page');
    d = await dbg();
    let en = await sim(() => window.kasSim.energy());
    check(d.view === 4, 'after 31 days in the drawer the face is dark (view ' + d.view + ')');
    check(d.day <= day0 + 1, 'her walk did not move in the dark: only the day she went in was lit (lit day ' + day0 + ' -> ' + d.day + ')');
    say('energy into the drawer ' + en0.store + ' uAh, out ' + en.store + ' uAh');
    await shot('E23_drawer_31_days', '31 days later, still in the drawer');
    await page.keyboard.press('b');
    await waitFor(() => window.kasSim.debug().view === 0 && !window.kasSim.glassBusy(), 15000, 'the light back on the face');
    await settled();
    d = await dbg();
    await shot('E24_out_of_drawer', 'out of the drawer, on the stand at 500 lx');
    await page.keyboard.press('l');
    await sleep(700);
    await settled();
    d = await dbg();
    check(/^Thirty-one dark\. I washed when I liked\.$/.test(d.caption), 'lifted, she says "Thirty-one dark. I washed when I liked." (' + d.caption + ')');
    await shot('E25_drawer_line', 'lifted after the drawer');
    await page.keyboard.press('l');
    await sleep(10600);
    await settled();

    /* 12. A page reload restores the life */
    const before = { rec: await record(), art: await sim(() => window.kasSim.shownArt()), clock: await sim(() => window.kasSim.clock.sim),
                     fb: await sim(() => Array.from(new Uint8Array(document.getElementById('glass').getContext('2d').getImageData(0, 0, 800, 480).data.buffer)).filter((v, i) => i % 4 === 0).reduce((a, v) => (a * 31 + v) >>> 0, 7)) };
    await page.reload();
    await page.waitForFunction(() => window.kasSim && window.kasSim.life.on, null, { timeout: 10000 });
    await sleep(600);
    const after = { rec: await record(), art: await sim(() => window.kasSim.shownArt()), clock: await sim(() => window.kasSim.clock.sim),
                    fb: await sim(() => Array.from(new Uint8Array(document.getElementById('glass').getContext('2d').getImageData(0, 0, 800, 480).data.buffer)).filter((v, i) => i % 4 === 0).reduce((a, v) => (a * 31 + v) >>> 0, 7)) };
    check(await page.isHidden('#firstrun'), 'the reload restores the life (no first-run question)');
    check(JSON.stringify(after.rec) === JSON.stringify(before.rec), 'the record is the same after the reload (' + after.rec.length + ' entries)');
    check(after.art === before.art && after.fb === before.fb, 'the same frame stands on the glass');
    check(Math.abs(after.clock - before.clock) < 120000, 'the clock goes on where it was');
    await shot('E26_restored', 'after a page reload');

    check(errors.length === 0, 'no page errors' + (errors.length ? ': ' + errors.join('; ') : ''));
    await ctx.close();
  } finally {
    await browser.close();
  }
  fs.writeFileSync(path.join(SHOTS, 'E_log.txt'), log.join('\n') + '\n');
  console.log(failures ? failures + ' FAILED' : 'sim_evening: all passed');
  process.exit(failures ? 1 : 0);
})().catch((e) => { console.error(e); process.exit(1); });
