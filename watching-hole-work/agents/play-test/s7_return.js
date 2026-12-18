// Scenario 7: returning player in later chapters - load a sample, close, return after 3 hours and after 2 days.
// Also: clean two-tab check (open 2nd tab with no action), Rest-to-02:14 loop, knock in Bell tab.
const L = require('./lib');
const SAMPLES = ['First spring', 'The Night Rounds', 'Hours · The Second Cup', 'A Life of Her Own', 'The Inner Life'];
(async () => {
  const browser = await L.launch();
  const out = { returns: [], misc: {} };
  for (const name of SAMPLES) {
    let now = 1797500000000;
    const context = await browser.newContext({ viewport: { width: 1340, height: 900 }, deviceScaleFactor: 1 });
    const log = [];
    let page = null;
    async function open(min) {
      if (page) await page.close();
      now += Math.round(min * 60000);
      page = await context.newPage();
      page.on('pageerror', e => log.push('[pageerror] ' + e.message));
      page.on('console', m => { if (m.type() === 'error') log.push('[console.error] ' + m.text()); });
      await page.addInitScript(t => { window.fakeTime = t; Date.now = () => window.fakeTime; }, now);
      await page.goto(L.URL);
      await page.waitForFunction(() => typeof api !== 'undefined' && !!api && document.querySelector('#choices button, #choices p'), null, { timeout: 120000 });
    }
    const rec = { name, rows: [] };
    try {
      await open(0);
      await page.click('#files');
      await page.getByRole('button', { name, exact: true }).click();
      await page.getByRole('button', { name: 'Continue', exact: true }).click();
      await page.waitForFunction(() => read(5) > 0);
      await page.waitForTimeout(500);
      if (await page.evaluate(() => document.querySelector('#popup').open)) await page.keyboard.press('Escape');
      for (const [label, mins] of [['loaded', null], ['back-3h', 180], ['back-2d', 2880]]) {
        if (mins !== null) await open(mins);
        await page.waitForTimeout(400);
        const st = await L.state(page);
        const extra = await page.evaluate(() => ({ goal: [...document.querySelectorAll('#choices .goal')].map(g => g.innerText).join(' | ').slice(0, 300), dlgText: document.querySelector('#popup').open ? document.querySelector('#dialogbody').innerText.replace(/\n+/g, ' / ').slice(0, 300) : null }));
        const file = await L.shot(page, 's7-' + name.replace(/[^a-z0-9]+/gi, '-').toLowerCase() + '-' + label);
        rec.rows.push({ label, ...st, ...extra, file });
        console.log(name, label, '| tab', st.tab, '|', st.chapter, '|', st.title, '|', (st.copy || '').slice(0, 140).replace(/\n/g, ' / '), '| turn', JSON.stringify(st.turn), st.clock, '| dlg', st.dialogTitle, extra.dlgText ? extra.dlgText.slice(0, 200) : '', '| goal', extra.goal.slice(0, 160));
        if (st.dialogOpen) { await page.keyboard.press('Escape'); await page.waitForTimeout(200); }
      }
    } catch (e) { rec.err = String(e.message || e).split('\n')[0]; console.log(name, 'ERR', rec.err); }
    rec.log = log;
    out.returns.push(rec);
    await context.close();
  }
  // clean two-tab check
  {
    const context = await browser.newContext({ viewport: { width: 1340, height: 900 } });
    const p1 = await context.newPage();
    await p1.goto(L.URL);
    await p1.waitForFunction(() => typeof api !== 'undefined' && !!api && document.querySelector('#choices button'));
    await p1.getByRole('button', { name: 'Knock once', exact: true }).click();
    const before = await p1.evaluate(() => document.querySelector('#saveState').innerText);
    const p2 = await context.newPage();
    await p2.goto(L.URL);
    await p2.waitForFunction(() => typeof api !== 'undefined' && !!api && document.querySelector('#choices button'));
    await p1.waitForTimeout(500);
    const after = await p1.evaluate(() => ({ saveState: document.querySelector('#saveState').innerText, error: document.querySelector('#error').hidden ? null : document.querySelector('#error').innerText, errorTop: Math.round(document.querySelector('#error').getBoundingClientRect().top), vh: innerHeight }));
    // continue playing in p1, then close p2, reload p1: is p1's progress there?
    await p1.getByRole('button', { name: 'Knock 2 times', exact: true }).click();
    await p1.getByRole('button', { name: 'Knock 3 times', exact: true }).click();
    const p1turns = await p1.evaluate(() => read(5));
    await p2.close();
    await p1.reload();
    await p1.waitForFunction(() => typeof api !== 'undefined' && !!api && document.querySelector('#choices button'));
    const reloaded = await p1.evaluate(() => read(5));
    out.misc.twoTabs = { before, after, p1turnsBeforeReload: p1turns, p1turnsAfterReload: reloaded };
    console.log('TWO TABS', JSON.stringify(out.misc.twoTabs));
    await context.close();
  }
  // Rest-to-02:14 after the decision; knock in bell tab
  {
    const { context, page, log } = await L.newPage(browser);
    await L.open(page);
    const b = n => page.getByRole('button', { name: n, exact: true }).first().click();
    await b('Rest to 02:14');
    await b('Cover the glass');
    const s1 = await L.state(page);
    await b('Rest to 02:14');
    const s2 = await L.state(page);
    await L.shot(page, 's7-rest-again');
    out.misc.restAgain = { afterCover: [s1.clock, s1.copy, s1.turn], afterRestAgain: [s2.clock, s2.copy, s2.turn, s2.buttons] };
    console.log('REST AGAIN', JSON.stringify(out.misc.restAgain));
    await page.keyboard.press('b');
    const k0 = await L.state(page);
    await page.keyboard.press('2');
    await page.waitForTimeout(300);
    const k1 = await L.state(page);
    await L.shot(page, 's7-knock-in-bell');
    out.misc.knockInBell = { before: [k0.turn, k0.clock, k0.copy], after: [k1.turn, k1.clock, k1.copy] };
    console.log('KNOCK IN BELL', JSON.stringify(out.misc.knockInBell));
    out.misc.log = log;
    await context.close();
  }
  L.save('s7.json', out);
  console.log('LOGS', JSON.stringify(out.returns.map(r => [r.name, r.log])));
  await browser.close();
})();
