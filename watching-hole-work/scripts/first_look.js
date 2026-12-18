const { chromium } = require('playwright');
const path = require('path');
(async () => {
  const file = process.argv[2];
  const out = process.argv[3];
  const browser = await chromium.launch();
  const ctx = await browser.newContext({ viewport: { width: 1340, height: 900 }, deviceScaleFactor: 1 });
  const page = await ctx.newPage();
  const logs = [];
  page.on('console', m => logs.push(`[${m.type()}] ${m.text()}`));
  page.on('pageerror', e => logs.push(`[pageerror] ${e.message}`));
  const t0 = Date.now();
  await page.goto('file://' + file, { waitUntil: 'load', timeout: 120000 });
  const tLoad = Date.now() - t0;
  await page.waitForTimeout(3000);
  await page.screenshot({ path: path.join(out, 'desktop-start.png') });
  const text = await page.evaluate(() => document.body.innerText.slice(0, 3000));
  console.log('LOAD_MS', tLoad);
  console.log('TEXT\n' + text);
  // phone width
  await page.setViewportSize({ width: 390, height: 844 });
  await page.waitForTimeout(800);
  await page.screenshot({ path: path.join(out, 'phone-start.png'), fullPage: true });
  console.log('LOGS\n' + logs.join('\n'));
  await browser.close();
})();
