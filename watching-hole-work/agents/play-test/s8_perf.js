// Scenario 8: performance with a long history (Fourth Place · The long way, 10,724 turns) and repeated word book opens.
const L = require('./lib');
(async () => {
  const browser = await L.launch();
  const { context, page, log } = await L.newPage(browser);
  const out = {};
  const heap = () => page.evaluate(() => Math.round(performance.memory.usedJSHeapSize / 1e6));
  const timed = async (label, fn) => {
    const t0 = Date.now();
    await fn();
    // wait for two animation frames to let rendering settle
    await page.evaluate(() => new Promise(r => requestAnimationFrame(() => requestAnimationFrame(r))));
    const ms = Date.now() - t0;
    out[label] = ms;
    console.log(label, ms + 'ms');
    return ms;
  };
  try {
    await L.open(page);
    out.heapStart = await heap();
    // word book open/close x6 (fixed waits; time to iframe complete measured by polling)
    for (let i = 0; i < 6; i++) {
      const t0 = Date.now();
      await page.keyboard.press('w');
      let ok = false;
      for (let k = 0; k < 40 && !ok; k++) { await page.waitForTimeout(50); ok = await page.evaluate(() => { const f = document.querySelector('#dialogbody iframe'); return !!(f && f.contentDocument && f.contentDocument.readyState === 'complete' && f.contentDocument.querySelector('[data-mode]')); }); }
      out['wordbook-open-' + i] = Date.now() - t0;
      console.log('wordbook-open-' + i, out['wordbook-open-' + i], ok);
      await page.keyboard.press('Escape');
      await page.waitForTimeout(250);
    }
    await page.evaluate(() => window.gc && window.gc());
    out.heapAfterBooks = await heap();
    // long sample
    await page.click('#files');
    await page.getByRole('button', { name: 'Fourth Place · The long way', exact: true }).click();
    await timed('load-long-way', async () => { await page.getByRole('button', { name: 'Continue', exact: true }).click(); await page.waitForFunction(() => read(5) > 10000); });
    out.heapLong = await heap();
    await timed('history-tab', () => page.keyboard.press('h'));
    out.historyOptions = await page.evaluate(() => { const s = document.querySelector('#choices select'); return s ? s.options.length : null; });
    await timed('history-earlier', () => page.getByRole('button', { name: 'Earlier', exact: true }).click());
    await timed('history-arrow-left', () => page.keyboard.press('ArrowLeft'));
    await timed('history-jump-to-1000', async () => { await page.evaluate(() => seek(1000)); });
    await timed('history-live', () => page.getByRole('button', { name: 'Live', exact: true }).click());
    await timed('our-story-open', async () => { await page.click('#album'); await page.waitForTimeout(50); });
    out.albumPages = await page.evaluate(() => { const s = document.querySelector('#dialogbody select'); return s ? s.options.length : null; });
    const dl = page.waitForEvent('download', { timeout: 60000 });
    await timed('save-book', async () => { await page.getByRole('button', { name: 'Save book', exact: true }).click(); await dl; });
    const d = await dl;
    const p = L.OUT + '/book-' + d.suggestedFilename();
    await d.saveAs(p);
    out.bookBytes = require('fs').statSync(p).size;
    await page.keyboard.press('Escape');
    await timed('compare-open', async () => { const b = page.locator('#lenses button', { hasText: 'Compare' }); if (await b.count()) await b.first().click(); else await page.evaluate(() => openStrata()); await page.waitForTimeout(50); });
    await page.keyboard.press('Escape');
    await timed('map-tab', () => page.keyboard.press('m'));
    await timed('room-tab', () => page.keyboard.press('Escape'));
    await timed('knock', () => page.keyboard.press('1'));
    out.heapEnd = await heap();
    // export size
    out.tapeBytes = await page.evaluate(() => api.encode());
  } catch (e) { out.err = String(e.stack || e); }
  out.log = log;
  console.log(JSON.stringify(out, null, 1));
  L.save('s8.json', out);
  await browser.close();
})();
