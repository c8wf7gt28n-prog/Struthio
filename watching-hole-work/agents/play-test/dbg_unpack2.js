const L = require('./lib');
(async () => {
  const browser = await L.launch();
  const rows = [];
  for (let i = 0; i < 3; i++) {
    const ctx = await browser.newContext();
    const page = await ctx.newPage();
    await page.goto(L.URL);
    await page.waitForFunction(() => typeof api !== 'undefined' && !!api && document.querySelector('#choices button'));
    const readyAt = await page.evaluate(() => Math.round(performance.now()));
    const r = await page.evaluate(() => {
      const out = {};
      let t0 = performance.now(); const a = unpack(plates); out.unpack = Math.round(performance.now() - t0);
      t0 = performance.now(); const s = atob(plates); const b = new Uint8Array(s.length); for (let i = 0; i < s.length; i++) b[i] = s.charCodeAt(i); out.loop = Math.round(performance.now() - t0);
      let same = a.length === b.length; for (let i = 0; same && i < a.length; i += 997) same = a[i] === b[i];
      out.same = same;
      t0 = performance.now(); const c = Uint8Array.fromBase64(plates); out.fromBase64 = Math.round(performance.now() - t0);
      return out;
    });
    rows.push({ readyAt, ...r });
    await ctx.close();
  }
  console.log(JSON.stringify(rows));
  await browser.close();
})();
