// Scenario 11b: interact before the engine is ready (4x CPU throttle): click Saves / press M during "Opening the glass…".
const L = require('./lib');
(async () => {
  const browser = await L.launch();
  const ctx = await browser.newContext({ viewport: { width: 1340, height: 900 }, deviceScaleFactor: 1 });
  const page = await ctx.newPage();
  const log = [];
  page.on('pageerror', e => log.push('[pageerror] ' + e.message));
  page.on('console', m => { if (m.type() === 'error') log.push('[console.error] ' + m.text()); });
  const cdp = await ctx.newCDPSession(page);
  await cdp.send('Emulation.setCPUThrottlingRate', { rate: 6 });
  await page.goto(L.URL, { waitUntil: 'domcontentloaded', timeout: 180000 });
  const states = [];
  for (let i = 0; i < 40; i++) {
    const s = await page.evaluate(() => ({ api: typeof api !== 'undefined' && !!api, copy: document.querySelector('#copy').innerText.slice(0, 40) })).catch(e => ({ err: e.message }));
    states.push(s);
    if (s.api) break;
    // try interactions while not ready
    await page.click('#files', { timeout: 2000 }).catch(e => log.push('click-files: ' + e.message.split('\n')[0]));
    await page.keyboard.press('Escape').catch(() => {});
    await page.keyboard.press('m').catch(() => {});
    await page.click('[data-tab="bell"]', { timeout: 2000 }).catch(() => {});
    await page.waitForTimeout(150);
  }
  await page.waitForFunction(() => typeof api !== 'undefined' && !!api && document.querySelector('#choices button, #choices p'), null, { timeout: 120000 });
  const final = await L.state(page);
  console.log('states', JSON.stringify(states.slice(0, 5)), '... n=', states.length);
  console.log('final', final.tab, final.title, JSON.stringify(final.turn), final.error);
  console.log('LOG', JSON.stringify(log.slice(0, 12)), 'total', log.length);
  L.save('s11b.json', { states, final, log });
  await browser.close();
})();
