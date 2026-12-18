// Scenario 11: phone-class CPU (4x throttle) cold start at 390x844: what is shown while loading, and how long until ready?
const L = require('./lib');
(async () => {
  const browser = await L.launch();
  const out = [];
  for (const rate of [1, 4]) {
    const ctx = await browser.newContext({ viewport: { width: 390, height: 844 }, deviceScaleFactor: 1, isMobile: true, hasTouch: true });
    const page = await ctx.newPage();
    const cdp = await ctx.newCDPSession(page);
    await cdp.send('Emulation.setCPUThrottlingRate', { rate });
    const t0 = Date.now();
    const nav = page.goto(L.URL, { waitUntil: 'commit', timeout: 180000 });
    await nav;
    // sample screenshots while loading
    const shots = [];
    let ready = false, readyAt = null;
    for (let i = 0; i < 60 && !ready; i++) {
      await page.waitForTimeout(500);
      try {
        ready = await page.evaluate(() => typeof api !== 'undefined' && !!api && !!document.querySelector('#choices button'));
      } catch (e) { ready = false; }
      if (ready) readyAt = Date.now() - t0;
      if (i === 2 && rate === 4) { shots.push(await L.shot(page, 's11-loading-x' + rate)); }
    }
    const perf = await page.evaluate(() => { const n = performance.getEntriesByType('navigation')[0]; return { dcl: Math.round(n.domContentLoadedEventEnd), load: Math.round(n.loadEventEnd), copy: document.querySelector('#copy').innerText }; });
    out.push({ rate, readyAt, perf, shots });
    console.log('rate', rate, 'readyAt', readyAt, JSON.stringify(perf));
    await ctx.close();
  }
  L.save('s11.json', out);
  await browser.close();
})();
