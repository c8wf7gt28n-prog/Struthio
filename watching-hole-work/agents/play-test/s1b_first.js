// Scenario 1b: the first ~40 actions of a fresh game at 1340x900, as a newcomer would.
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
    await page.waitForTimeout(250);
    const ms = Date.now() - t0;
    const st = await L.state(page);
    let file = null;
    if (shoot) file = await L.shot(page, `s1b-${String(n).padStart(2, '0')}-${name.replace(/[^a-z0-9]+/gi, '-').toLowerCase()}`, { fullPage: full });
    steps.push({ n, name, ms, err, file, logLen: log.length, ...st });
    console.log(n, name, ms + 'ms', err || '', '|', st.title, '|', (st.copy || '').slice(0, 160).replace(/\n/g, ' / '), '| dlg:', st.dialogTitle);
  }
  const btn = (name, exact = true) => page.getByRole('button', { name, exact }).first().click({ timeout: 4000 });
  try {
    await L.open(page);
    await step('start', async () => {});
    // Guide
    await step('guide', () => page.click('#help'), { full: false });
    const guide = await page.evaluate(() => ({ text: document.querySelector('#dialogbody').innerText, h: document.querySelector('#dialogbody').scrollHeight, sections: [...document.querySelectorAll('#dialogbody b')].map(b => b.innerText) }));
    L.save('s1b-guide.json', guide);
    await step('guide-escape', () => page.keyboard.press('Escape'));
    // Knock
    await step('knock-once', () => btn('Knock once'));
    await step('knock-three', () => btn('Knock 3 times'));
    // Views
    await step('arrow-right', () => page.keyboard.press('ArrowRight'));
    await step('arrow-right-2', () => page.keyboard.press('ArrowRight'));
    await step('arrow-left', () => page.keyboard.press('ArrowLeft'));
    // Ways forward
    await step('ways-forward', () => btn('Ways forward'));
    const ways = await page.evaluate(() => document.querySelector('#popup').open ? document.querySelector('#dialogbody').innerText : null);
    L.save('s1b-ways.txt', ways || '(no dialog)');
    await step('ways-close', () => page.keyboard.press('Escape'));
    // Show route
    await step('show-route', () => btn('Show route'));
    // Walk
    await step('walk-brass-landing', () => page.locator('#choices button.route', { hasText: 'Brass Landing' }).first().click());
    await step('look-around', () => page.keyboard.press('ArrowRight'));
  } catch (e) { steps.push({ fatal: String(e.stack || e) }); }
  L.save('s1b.json', { steps, log });
  console.log('LOG', JSON.stringify(log));
  await browser.close();
})();
