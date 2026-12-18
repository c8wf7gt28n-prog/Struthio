// Scenario 1d: play the opening puzzle chain as a newcomer who follows hints; then rest, bell and decision.
const L = require('./lib');
(async () => {
  const browser = await L.launch();
  const steps = [];
  const { context, page, log } = await L.newPage(browser);
  let n = 0;
  async function step(name, fn, { shoot = true } = {}) {
    n++;
    const t0 = Date.now();
    let err = null;
    try { await fn(); } catch (e) { err = String(e.message || e).split('\n')[0]; }
    await page.waitForTimeout(250);
    const ms = Date.now() - t0;
    const st = await L.state(page);
    let file = null;
    if (shoot) file = await L.shot(page, `s1d-${String(n).padStart(2, '0')}-${name.replace(/[^a-z0-9]+/gi, '-').toLowerCase()}`);
    steps.push({ n, name, ms, err, file, logLen: log.length, ...st });
    console.log(n, name, ms + 'ms', err || '', '|', st.tab, '|', st.title, '|', (st.copy || '').slice(0, 170).replace(/\n/g, ' / '), '| turn', JSON.stringify(st.turn), st.clock, '| goal:', await page.evaluate(() => (document.querySelector('.goal') || {}).innerText || '').then(s => s.replace(/\n/g, ' / ').slice(0, 160)));
  }
  const btn = (name, exact = true) => page.getByRole('button', { name, exact }).first().click({ timeout: 4000 });
  const routeStep = () => page.locator('#choices button.route', { hasText: 'Route' }).first().click({ timeout: 4000 });
  const primary = async () => {
    const t = await page.locator('#choices button.primary:not([disabled])').first().innerText({ timeout: 2000 });
    await page.locator('#choices button.primary:not([disabled])').first().click({ timeout: 2000 });
    return t;
  };
  try {
    await L.open(page);
    await step('show-route', () => btn('Show route'), { shoot: false });
    // Follow the hints greedily for up to 30 actions: primary action if any, else route passage, else knock 3.
    for (let i = 0; i < 34; i++) {
      const prim = await page.locator('#choices button.primary:not([disabled])').count();
      const rt = await page.locator('#choices button.route', { hasText: 'Route' }).count();
      const wheel = await page.locator('#choices .section', { hasText: 'Shut a wheel' }).count();
      const drain = await page.locator('#choices .section', { hasText: 'Select a drain' }).count();
      if (wheel) { await step('wheel-4', () => page.locator('#choices button[data-cmd="526"]').click({ timeout: 3000 })); continue; }
      if (drain) { await step('drain-H3', () => page.locator('#choices button[data-cmd="529"]').click({ timeout: 3000 })); continue; }
      if (prim) {
        let label = '';
        await step('primary', async () => { label = await primary(); });
        steps[steps.length - 1].label = label;
        console.log('   clicked primary:', label);
        continue;
      }
      if (rt) { await step('route', routeStep); continue; }
      // At listening door etc: three knocks
      const k3 = await page.getByRole('button', { name: 'Knock 3 times', exact: true }).count();
      if (k3) { await step('knock3', () => btn('Knock 3 times')); continue; }
      break;
    }
  } catch (e) { steps.push({ fatal: String(e.stack || e) }); }
  L.save('s1d.json', { steps, log });
  console.log('LOG', JSON.stringify(log));
  await browser.close();
})();
