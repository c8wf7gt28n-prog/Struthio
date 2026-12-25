const { chromium } = require('playwright');
(async () => {
  const browser = await chromium.launch();
  const page = await browser.newPage();
  const ticks = await page.evaluate(() => { const seen = new Set(); const end = performance.now() + 50; let now; while ((now = performance.now()) < end) seen.add(now); return [...seen].slice(0, 12); });
  console.log('about:blank clock', ticks.join(' '));
  await page.route('https://lab.test/**', (route) => route.fulfill({ contentType: 'text/html', headers: { 'Cross-Origin-Opener-Policy': 'same-origin', 'Cross-Origin-Embedder-Policy': 'require-corp' }, body: '<!doctype html><title>lab</title>' }));
  await page.goto('https://lab.test/');
  const info = await page.evaluate(() => { const seen = new Set(); const end = performance.now() + 5; let now; while ((now = performance.now()) < end) seen.add(now); return { isolated: crossOriginIsolated, ticks: [...seen].slice(0, 12) }; });
  console.log('isolated page', info.isolated, info.ticks.join(' '));
  await browser.close();
})();
