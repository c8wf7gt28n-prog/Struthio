// Scenario 5: away time. Same context (shared localStorage), new page per visit, faked Date.now (as tests/away.js does).
const L = require('./lib');
(async () => {
  const browser = await L.launch();
  const out = {};
  let now = 1797500000000;
  async function visitSeries(name, plan) {
    const context = await browser.newContext({ viewport: { width: 1340, height: 900 }, deviceScaleFactor: 1 });
    let page = null, log = [];
    const rows = [];
    async function open(min) {
      if (page) await page.close();
      now += Math.round(min * 60000);
      page = await context.newPage();
      page.on('pageerror', e => log.push('[pageerror] ' + e.message));
      page.on('console', m => { if (m.type() === 'error' || m.type() === 'warning') log.push('[console.' + m.type() + '] ' + m.text()); });
      await page.addInitScript(t => { window.fakeTime = t; Date.now = () => window.fakeTime; }, now);
      const t0 = Date.now();
      await page.goto(L.URL);
      await page.waitForFunction(() => typeof api !== 'undefined' && !!api && document.querySelector('#choices button, #choices p'), null, { timeout: 120000 });
      return Date.now() - t0;
    }
    for (const [i, s] of plan.entries()) {
      let ms = null, err = null;
      try {
        if (s.away !== undefined) ms = await open(s.away);
        if (s.act) await s.act(page);
      } catch (e) { err = String(e.message || e).split('\n')[0]; }
      await page.waitForTimeout(300);
      const st = await L.state(page);
      const extra = await page.evaluate(() => ({ awayTotal: read(14), goal: [...document.querySelectorAll('#choices .goal')].map(g => g.innerText).join(' | '), bellRinging: document.querySelector('[data-tab="bell"]').classList.contains('ringing') }));
      const file = await L.shot(page, `s5-${name}-${String(i).padStart(2, '0')}-${s.label.replace(/[^a-z0-9]+/gi, '-').toLowerCase()}`);
      rows.push({ label: s.label, ms, err, ...extra, ...st, file });
      console.log(name, i, s.label, ms ? ms + 'ms' : '', err || '', '| tab', st.tab, '|', st.chapter, '|', st.title, '|', (st.copy || '').slice(0, 150).replace(/\n/g, ' / '), '| turn', JSON.stringify(st.turn), st.clock, '| away', extra.awayTotal, '| goal:', extra.goal.slice(0, 200), '| ringing', extra.bellRinging);
    }
    out[name] = { rows, log };
    await context.close();
  }
  const btn = (p, name) => p.getByRole('button', { name, exact: true }).first().click({ timeout: 4000 });
  // A: first visit, close, come back after 8 hours; then 5 minutes; then 3 days
  await visitSeries('A', [
    { label: 'first-open', away: 0 },
    { label: 'walk', act: p => p.locator('#choices button.route', { hasText: 'Brass Landing' }).first().click() },
    { label: 'back-8h', away: 480 },
    { label: 'room-after-8h', act: p => p.keyboard.press('Escape') },
    { label: 'back-5min', away: 5 },
    { label: 'back-3days', away: 3 * 1440 },
    { label: 'history-after', act: p => p.keyboard.press('h') },
  ]);
  // B: pending decision (Rest to 02:14), then 8 hours away
  await visitSeries('B', [
    { label: 'open', away: 0 },
    { label: 'rest', act: p => btn(p, 'Rest to 02:14') },
    { label: 'back-8h-pending', away: 480 },
  ]);
  // C: 40 days away, and clock moved back
  await visitSeries('C', [
    { label: 'open', away: 0 },
    { label: 'back-40d', away: 40 * 1440 },
    { label: 'clock-back', away: -120 },
    { label: 'real-time-off', act: async p => { await p.keyboard.press('b'); await p.getByLabel('Count real time away').uncheck(); } },
    { label: 'back-2h-off', away: 120 },
  ]);
  // D: page stays open but hidden for 90 minutes (visibilitychange), then shown
  await visitSeries('D', [
    { label: 'open', away: 0 },
    { label: 'hide-show-90min', act: async p => {
      await p.evaluate(() => {
        Object.defineProperty(document, 'hidden', { configurable: true, get: () => true });
        document.dispatchEvent(new Event('visibilitychange'));
        window.fakeTime += 90 * 60000;
        Object.defineProperty(document, 'hidden', { configurable: true, get: () => false });
        document.dispatchEvent(new Event('visibilitychange'));
      });
    } },
  ]);
  L.save('s5.json', out);
  console.log('LOGS', JSON.stringify(Object.fromEntries(Object.entries(out).map(([k, v]) => [k, v.log]))));
  await browser.close();
})();
