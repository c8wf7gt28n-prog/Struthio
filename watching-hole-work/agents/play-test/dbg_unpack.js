const L = require('./lib');
(async () => {
  const browser = await L.launch();
  const { context, page, log } = await L.newPage(browser);
  await L.open(page);
  const r = await page.evaluate(() => {
    const out = {};
    let t0 = performance.now(); const a = unpack(plates); out.unpackPlatesMs = Math.round(performance.now() - t0); out.platesBytes = a.length;
    t0 = performance.now(); const s = atob(plates); out.atobOnlyMs = Math.round(performance.now() - t0);
    t0 = performance.now(); const b = new Uint8Array(s.length); for (let i = 0; i < s.length; i++) b[i] = s.charCodeAt(i); out.atobPlusLoopMs = Math.round(performance.now() - t0) + out.atobOnlyMs;
    out.fromBase64Available = typeof Uint8Array.fromBase64 === 'function';
    if (out.fromBase64Available) { t0 = performance.now(); Uint8Array.fromBase64(plates); out.fromBase64Ms = Math.round(performance.now() - t0); }
    t0 = performance.now(); unpack(binary); out.unpackBinaryMs = Math.round(performance.now() - t0);
    const nav = performance.getEntriesByType('navigation')[0];
    out.loadEventEnd = Math.round(nav.loadEventEnd);
    return out;
  });
  console.log(JSON.stringify(r));
  // measure time from navigation start to first drawUI (ready) precisely
  const p2 = await context.newPage();
  await p2.goto(L.URL);
  await p2.waitForFunction(() => typeof api !== 'undefined' && !!api && document.querySelector('#choices button'));
  console.log('ready at (ms since nav start)', await p2.evaluate(() => Math.round(performance.now())));
  await browser.close();
})();
