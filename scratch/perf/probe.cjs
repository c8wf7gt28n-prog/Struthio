const { chromium } = require('playwright');
(async () => {
  const browser = await chromium.launch();
  console.log('chromium', browser.version());
  const page = await browser.newPage();
  const info = await page.evaluate(() => ({
    ua: navigator.userAgent, cores: navigator.hardwareConcurrency,
    isolated: globalThis.crossOriginIsolated,
    simd: WebAssembly.validate(new Uint8Array([0,97,115,109,1,0,0,0,1,5,1,96,0,1,123,3,2,1,0,10,10,1,8,0,65,0,253,15,253,98,11])),
    now: [performance.now(), performance.now()],
  }));
  console.log(info);
  const client = await page.context().newCDPSession(page);
  const spin = () => { const t0 = performance.now(); let x = 0; for (let i = 0; i < 2e8; i++) x = (x + i * 7) | 0; return performance.now() - t0; };
  for (const rate of [1, 4, 6, 1]) {
    await client.send('Emulation.setCPUThrottlingRate', { rate });
    const times = [];
    for (let i = 0; i < 3; i++) times.push((await page.evaluate(spin)).toFixed(1));
    console.log('rate', rate, times.join(' '));
  }
  await browser.close();
})();
