/*
 * sim_page.js — drives the browser proof headless (Playwright, Chromium) and
 * takes screenshots at deviceScaleFactor 1.
 *
 *   make simtest            (builds the wasm and the one-file page first)
 *   SHOTS=/some/dir node test/sim_page.js
 *
 * Three runs against the rebuilt files in build/:
 *   A. desktop, sim/index.html opened from disk (kas.wasm.js beside it): the
 *      first-run question, the stand, the side panel, skip to her hour, a lift,
 *      two holds (flash, tick, far glass, near glass), the record, putting it
 *      down (full cleanse), knocks and listening, x600, a reload that restores
 *      the life, face-down, a new life;
 *   B. phone, sim/dist/index.html (everything inlined), a finger held on the pad;
 *   C. sim/index.html over http from localhost, kas.wasm fetched beside it.
 * Any page error or console error fails the run.
 */
'use strict';
const path = require('path');
const fs = require('fs');
const http = require('http');
const { chromium } = require('playwright');

const ROOT = path.resolve(__dirname, '..');
const SIM = path.join(ROOT, 'build', 'sim');
const SHOTS = process.env.SHOTS || path.join(ROOT, 'build', 'shots');
fs.mkdirSync(SHOTS, { recursive: true });

let failures = 0;
function check(ok, what) {
  console.log((ok ? 'ok   ' : 'FAIL ') + what);
  if (!ok) failures++;
}
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));

function watch(page, label) {
  const errors = [];
  page.on('pageerror', (e) => errors.push(label + ' pageerror: ' + e.message));
  page.on('console', (m) => { if (m.type() === 'error') errors.push(label + ' console: ' + m.text()); });
  return errors;
}
async function shot(page, name) {
  const file = path.join(SHOTS, name + '.png');
  await page.screenshot({ path: file });
  console.log('     shot ' + file);
}
const sim = (page, expr) => page.evaluate(expr);

/* Every run starts its life at 10:00 in Berlin (UTC+1 in December), whatever
 * the real time, so her first evening is ahead of it. Time then flows. */
const START = new Date(Date.UTC(2026, 11, 16, 9, 0, 0));
const TZ = 'Europe/Berlin';

async function waitFor(page, fn, ms, what) {
  try {
    await page.waitForFunction(fn, null, { timeout: ms, polling: 100 });
    return true;
  } catch (e) {
    console.log('     (timed out waiting: ' + what + ')');
    return false;
  }
}

async function runDesktop(browser) {
  console.log('== A. desktop, from disk');
  const ctx = await browser.newContext({ viewport: { width: 1320, height: 940 }, deviceScaleFactor: 1, timezoneId: TZ });
  const page = await ctx.newPage();
  await page.clock.install({ time: START });
  const errors = watch(page, 'A');
  await page.goto('file://' + path.join(SIM, 'index.html'));
  await page.waitForSelector('#firstrun:not([hidden])', { timeout: 10000 });
  check(await page.isVisible('text=At what hour are you usually there?'), 'first run asks the one question');
  check(await page.inputValue('#hour') === '21', 'the default hour is 21:00');
  check(await page.isHidden('#panel'), 'the side panel is off by default');
  await shot(page, 'A01_first_run');

  await page.selectOption('#hour', '21');
  await page.click('#firstrun button');
  await sleep(700);
  await shot(page, 'A02_first_cleanse_midway');
  await sleep(3000);
  let st = await sim(page, () => window.kasSim.stats);
  check(st.redraws[2] >= 1, 'the first frame is a full cleanse (' + JSON.stringify(st.redraws) + ')');
  check(await sim(page, () => window.kasSim.life.on), 'a life has begun');
  await shot(page, 'A03_stand');

  await page.keyboard.press('p');
  await sleep(700);
  check(await page.isVisible('#panel'), 'P opens the side panel');
  await shot(page, 'A04_panel');

  check(await sim(page, () => new Date(window.kasSim.clock.sim).getHours()) === 10, 'the life begins at 10:00 local');
  await page.keyboard.press('h');
  await sleep(600);
  let d = await sim(page, () => window.kasSim.debug());
  const hourNow = await sim(page, () => new Date(window.kasSim.clock.sim).getHours());
  check(hourNow === d.hour, 'skip to her hour puts the clock in her hour (' + hourNow + ' = ' + d.hour + ')');
  check(await waitFor(page, () => window.kasSim.debug().act === 8, 15000, 'her wash'), 'at her hour she is at the water (activity 8)');
  await waitFor(page, () => !window.kasSim.glassBusy(), 5000, 'the glass to settle');
  d = await sim(page, () => window.kasSim.debug());
  console.log('     her hour: place ' + d.place + ', activity ' + d.act + ', art "' + d.art + '"');
  check(/steam/.test(d.art) && !/unclothed/.test(d.art), 'the stand shows her camp and the steam, nothing private');
  await shot(page, 'A05_her_hour_stand');

  await page.keyboard.press('l');
  await sleep(1200);
  d = await sim(page, () => window.kasSim.debug());
  check(d.view === 1, 'lifted at her hour: the door (view ' + d.view + ')');
  check(await sim(page, () => document.getElementById('b-lift').textContent.startsWith('Put down')), 'the lift button now says Put down');
  await shot(page, 'A06_door');

  const ticks0 = (await sim(page, () => window.kasSim.stats)).ticks;
  await page.keyboard.down('Space');
  await sleep(1300);
  st = await sim(page, () => window.kasSim.stats);
  check(st.redraws[3] >= 1, 'a held thumb gives the warning flash');
  await shot(page, 'A07_flash');
  await sleep(2300);
  st = await sim(page, () => window.kasSim.stats);
  d = await sim(page, () => window.kasSim.debug());
  check(st.ticks === ticks0 + 1, 'one tick at three seconds');
  check(d.view === 2, 'then the far glass (view ' + d.view + ')');
  await sleep(600);
  await shot(page, 'A08_far_glass');
  await sleep(600);
  await page.keyboard.up('Space');
  await sleep(1000);
  d = await sim(page, () => window.kasSim.debug());
  check(d.view === 1, 'thumb off: the door again (view ' + d.view + ')');

  await page.keyboard.down('Space');
  await sleep(3700);
  d = await sim(page, () => window.kasSim.debug());
  check(d.view === 3, 'a second hold: the near glass (view ' + d.view + ')');
  await sleep(500);
  const art = await sim(page, () => window.kasSim.shownArt());
  console.log('     near glass art_slot: "' + art + '"');
  check(/near glass/i.test(art), 'the frame on the glass names its plate');
  await shot(page, 'A09_near_glass');
  await page.keyboard.up('Space');
  await sleep(1000);
  const rec = await sim(page, () => window.kasSim.record());
  check(rec.some((r) => r.kind === 1), 'a completed look is in the record (' + rec.length + ' entries)');
  check(await page.locator('#rec tbody tr').count() === rec.length, 'the record table shows every entry');
  await shot(page, 'A10_record');

  await page.keyboard.press('k');
  await sleep(300);
  check(await sim(page, () => document.getElementById('listen-dot').classList.contains('on')), 'listening for knocks after a lift');

  const full0 = (await sim(page, () => window.kasSim.stats)).redraws[2];
  await page.keyboard.press('l');
  await sleep(10700);
  st = await sim(page, () => window.kasSim.stats);
  check(st.redraws[2] === full0 + 1, 'put down ten seconds: a full cleanse');
  await shot(page, 'A11_putdown_cleanse');
  await sleep(3000);
  d = await sim(page, () => window.kasSim.debug());
  check(d.view === 0, 'then the wide view (view ' + d.view + ')');
  await shot(page, 'A12_stand_after');

  const t0 = await sim(page, () => window.kasSim.clock.sim);
  await page.keyboard.press('3');
  await sleep(2000);
  await page.keyboard.press('1');
  const t1 = await sim(page, () => window.kasSim.clock.sim);
  check(t1 - t0 > 15 * 60000, 'x600 runs the clock fast (' + Math.round((t1 - t0) / 60000) + ' min in 2 s)');

  await page.keyboard.press('d');
  await sleep(300);
  await shot(page, 'A13_drawer_dim');
  await page.keyboard.press('e');

  const before = await sim(page, () => ({ n: window.kasSim.record().length, art: window.kasSim.shownArt(), clock: window.kasSim.clock.sim }));
  await page.reload();
  await page.waitForFunction(() => window.kasSim && window.kasSim.life.on, null, { timeout: 10000 });
  await sleep(500);
  const after = await sim(page, () => ({ n: window.kasSim.record().length, art: window.kasSim.shownArt(), clock: window.kasSim.clock.sim }));
  check(await page.isHidden('#firstrun'), 'a reload restores the life (no first run)');
  check(after.n === before.n, 'the record survives the reload (' + after.n + ')');
  check(after.art.length > 0, 'the last frame stands at once after the reload');
  check(Math.abs(after.clock - before.clock) < 120000, 'the simulated clock goes on where it was');
  await shot(page, 'A14_restored');

  await page.keyboard.press('f');
  await sleep(400);
  check(await page.isVisible('#back'), 'face-down shows the back of the slab');
  await shot(page, 'A15_face_down');
  await page.keyboard.press('f');

  await page.click('#b-new');
  check(await page.isVisible('#confirm'), 'a new life asks to confirm');
  await shot(page, 'A16_new_life_confirm');
  await page.click('#b-new-yes');
  await sleep(300);
  check(await page.isVisible('#firstrun'), 'after confirming, the first-run question again');
  check(await sim(page, () => localStorage.getItem('kasandra.life.berths2.previous') !== null), 'the old life is kept once as a backup');

  check(errors.length === 0, 'no page errors' + (errors.length ? ': ' + errors.join('; ') : ''));
  await ctx.close();
}

async function runPhone(browser) {
  console.log('== B. phone, the one-file page');
  const ctx = await browser.newContext({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 1, isMobile: true, hasTouch: true, timezoneId: TZ });
  const page = await ctx.newPage();
  await page.clock.install({ time: START });
  const errors = watch(page, 'B');
  await page.goto('file://' + path.join(SIM, 'dist', 'index.html'));
  await page.waitForSelector('#firstrun:not([hidden])', { timeout: 10000 });
  check(await sim(page, () => document.body.classList.contains('fit')), 'on a narrow screen the glass is scaled to fit');
  await shot(page, 'B01_phone_first_run');
  await page.tap('#firstrun button');
  await sleep(3600);
  await page.tap('#b-skip');
  await waitFor(page, () => window.kasSim.debug().act === 8, 15000, 'her wash');
  await waitFor(page, () => !window.kasSim.glassBusy(), 5000, 'the glass to settle');
  await page.tap('#b-lift');
  await sleep(1200);
  const box = await page.locator('#b-pad').boundingBox();
  const cdp = await ctx.newCDPSession(page);
  const pt = { x: Math.round(box.x + box.width / 2), y: Math.round(box.y + box.height / 2) };
  const ticks0 = (await sim(page, () => window.kasSim.stats)).ticks;
  await cdp.send('Input.dispatchTouchEvent', { type: 'touchStart', touchPoints: [pt] });
  await sleep(500);
  check(await sim(page, () => window.kasSim.hand.padPtr), 'a finger held on the pad is a thumb on the pad');
  await sleep(3300);
  const st = await sim(page, () => window.kasSim.stats);
  const d = await sim(page, () => window.kasSim.debug());
  check(st.ticks === ticks0 + 1 && d.view === 2, 'held three seconds by touch: tick and far glass (view ' + d.view + ')');
  await sleep(500);
  await shot(page, 'B02_phone_far_glass');
  await cdp.send('Input.dispatchTouchEvent', { type: 'touchEnd', touchPoints: [] });
  await sleep(400);
  check(!(await sim(page, () => window.kasSim.hand.padPtr)), 'lifting the finger lets go of the pad');
  await page.evaluate(() => window.scrollTo(0, document.body.scrollHeight));
  await shot(page, 'B03_phone_controls');
  check(errors.length === 0, 'no page errors' + (errors.length ? ': ' + errors.join('; ') : ''));
  await ctx.close();
}

async function runHttp(browser) {
  console.log('== C. over http, kas.wasm fetched');
  const types = { '.html': 'text/html', '.js': 'text/javascript', '.wasm': 'application/wasm' };
  let wasmFetched = false;
  const server = http.createServer((req, res) => {
    const name = decodeURIComponent(req.url.split('?')[0]).replace(/^\/+/, '') || 'index.html';
    const file = path.join(SIM, path.normalize(name));
    if (!file.startsWith(SIM) || !fs.existsSync(file) || fs.statSync(file).isDirectory()) { res.writeHead(404); res.end(); return; }
    if (name === 'kas.wasm') wasmFetched = true;
    res.writeHead(200, { 'Content-Type': types[path.extname(file)] || 'application/octet-stream' });
    fs.createReadStream(file).pipe(res);
  });
  await new Promise((r) => server.listen(0, '127.0.0.1', r));
  const ctx = await browser.newContext({ viewport: { width: 1000, height: 800 }, deviceScaleFactor: 1 });
  const page = await ctx.newPage();
  const errors = watch(page, 'C');
  await page.goto('http://127.0.0.1:' + server.address().port + '/index.html');
  await page.waitForSelector('#firstrun:not([hidden])', { timeout: 10000 });
  await page.click('#firstrun button');
  await sleep(3500);
  check(wasmFetched, 'kas.wasm was fetched from beside the page');
  check((await sim(page, () => window.kasSim.stats)).redraws[2] >= 1, 'the first frame was drawn');
  check(errors.length === 0, 'no page errors' + (errors.length ? ': ' + errors.join('; ') : ''));
  await ctx.close();
  server.close();
}

(async () => {
  const browser = await chromium.launch({ executablePath: process.env.CHROMIUM || undefined });
  try {
    await runDesktop(browser);
    await runPhone(browser);
    await runHttp(browser);
  } finally {
    await browser.close();
  }
  console.log(failures ? failures + ' FAILED' : 'sim_page: all passed');
  process.exit(failures ? 1 : 0);
})().catch((e) => { console.error(e); process.exit(1); });
