// Scenario 1c: continue a fresh game - follow the route, open every tab by keyboard, word book, Loupe, album, lenses.
const L = require('./lib');
(async () => {
  const browser = await L.launch();
  const steps = [];
  const { context, page, log } = await L.newPage(browser);
  let n = 0;
  async function step(name, fn, { shoot = true, full = false } = {}) {
    n++;
    const t0 = Date.now();
    let err = null;
    try { await fn(); } catch (e) { err = String(e.message || e).split('\n')[0]; }
    await page.waitForTimeout(300);
    const ms = Date.now() - t0;
    const st = await L.state(page);
    let file = null;
    if (shoot) file = await L.shot(page, `s1c-${String(n).padStart(2, '0')}-${name.replace(/[^a-z0-9]+/gi, '-').toLowerCase()}`, { fullPage: full });
    steps.push({ n, name, ms, err, file, logLen: log.length, ...st });
    console.log(n, name, ms + 'ms', err || '', '|', st.tab, '|', st.title, '|', (st.copy || '').slice(0, 140).replace(/\n/g, ' / '), '| dlg:', st.dialogTitle, '| turn', JSON.stringify(st.turn), st.clock);
  }
  const btn = (name, exact = true) => page.getByRole('button', { name, exact }).first().click({ timeout: 4000 });
  const routeStep = () => page.locator('#choices button.route', { hasText: 'Route' }).first().click({ timeout: 4000 });
  try {
    await L.open(page);
    await step('show-route', () => btn('Show route'), { shoot: false });
    for (let i = 0; i < 6; i++) {
      const has = await page.locator('#choices button.route', { hasText: 'Route' }).count();
      if (!has) break;
      await step('follow-route-' + i, routeStep);
    }
    // keyboard tabs
    for (const k of ['m', 'c', 'b', 'p', 'h']) await step('key-' + k, () => page.keyboard.press(k));
    await step('key-escape-room', () => page.keyboard.press('Escape'));
    // word book
    await step('key-w-wordbook', () => page.keyboard.press('w'));
    const wb = await page.evaluate(() => { const f = document.querySelector('#dialogbody iframe'); if (!f || !f.contentDocument) return null; return { text: f.contentDocument.body.innerText.slice(0, 1500), h: f.getBoundingClientRect().toJSON() }; });
    L.save('s1c-wordbook.json', wb);
    await step('wordbook-escape', () => page.keyboard.press('Escape'));
    // Loupe
    await step('key-l-loupe', () => page.keyboard.press('l'));
    const lp = await page.evaluate(() => document.querySelector('#popup').open ? document.querySelector('#dialogbody').innerText.slice(0, 1500) : null);
    L.save('s1c-loupe.txt', lp || '(none)');
    await step('loupe-escape', () => page.keyboard.press('Escape'));
    // Album / Our story
    await step('our-story', () => page.click('#album'));
    const al = await page.evaluate(() => document.querySelector('#popup').open ? document.querySelector('#dialogbody').innerText.slice(0, 1500) : null);
    L.save('s1c-album.txt', al || '(none)');
    await step('album-escape', () => page.keyboard.press('Escape'));
    // Enlarge
    await step('expand', () => page.click('#expand'));
    await step('expand-escape', () => page.keyboard.press('Escape'));
    // Lens bar
    for (const lens of ['Windows', 'Cutaway', 'Compare', 'Story']) {
      await step('lens-' + lens, () => page.locator('#lenses button', { hasText: lens }).first().click({ timeout: 4000 }));
      if (lens === 'Compare') await step('compare-escape', () => page.keyboard.press('Escape'));
    }
  } catch (e) { steps.push({ fatal: String(e.stack || e) }); }
  L.save('s1c.json', { steps, log });
  console.log('LOG', JSON.stringify(log));
  await browser.close();
})();
