// Scenario 1a: first open at 1340x900 - timing, first screen, opening text, layout.
const L = require('./lib');
(async () => {
  const browser = await L.launch();
  const out = {};
  try {
    // three cold opens for timing (fresh context each)
    out.timings = [];
    for (let i = 0; i < 3; i++) {
      const { context, page, log } = await L.newPage(browser);
      const t = await L.open(page);
      // perf metrics
      const nav = await page.evaluate(() => { const n = performance.getEntriesByType('navigation')[0]; return { domContentLoaded: Math.round(n.domContentLoadedEventEnd), load: Math.round(n.loadEventEnd), transfer: n.transferSize, decoded: n.decodedBodySize }; });
      const heap = await page.evaluate(() => performance.memory ? Math.round(performance.memory.usedJSHeapSize / 1e6) : null);
      out.timings.push({ ...t, nav, heapMB: heap });
      if (i === 0) {
        await page.waitForTimeout(500);
        await L.shot(page, 's1a-first-screen');
        await L.shot(page, 's1a-first-screen-full', { fullPage: true });
        out.state = await L.state(page);
        out.layout = await page.evaluate(() => ({
          scrollW: document.documentElement.scrollWidth, scrollH: document.documentElement.scrollHeight, innerW: innerWidth, innerH: innerHeight,
          canvas: document.querySelector('#screen').getBoundingClientRect().toJSON(),
          desk: document.querySelector('.desk').getBoundingClientRect().toJSON(),
          choices: document.querySelector('#choices').getBoundingClientRect().toJSON(),
          nav: document.querySelector('nav').getBoundingClientRect().toJSON(),
          header: document.querySelector('header').getBoundingClientRect().toJSON(),
          title: document.title,
          localStorageKeys: Object.keys(localStorage),
          wordCount: document.querySelector('#wordCount').innerText,
          disabledHeader: [...document.querySelectorAll('header button')].map(b => b.id + ':' + (b.disabled ? 'disabled' : 'enabled')),
          bodyText: document.body.innerText.slice(0, 2500),
        }));
        out.log = log;
      }
      await context.close();
    }
  } catch (e) { out.fatal = String(e && e.stack || e); }
  L.save('s1a.json', out);
  console.log(JSON.stringify(out, null, 1).slice(0, 6000));
  await browser.close();
})();
