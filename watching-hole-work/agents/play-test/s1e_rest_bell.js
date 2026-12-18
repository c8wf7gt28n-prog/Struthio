// Scenario 1e: (a) Rest to 02:14 from a fresh start and face the first decision; (b) Bell: leave for 8 hours, answer.
const L = require('./lib');
(async () => {
  const browser = await L.launch();
  const all = {};
  for (const variant of ['rest', 'bell']) {
    const steps = [];
    const { context, page, log } = await L.newPage(browser);
    let n = 0;
    async function step(name, fn, { shoot = true } = {}) {
      n++;
      let err = null;
      try { await fn(); } catch (e) { err = String(e.message || e).split('\n')[0]; }
      await page.waitForTimeout(250);
      const st = await L.state(page);
      let file = null;
      if (shoot) file = await L.shot(page, `s1e-${variant}-${String(n).padStart(2, '0')}-${name.replace(/[^a-z0-9]+/gi, '-').toLowerCase()}`);
      steps.push({ n, name, err, file, ...st });
      console.log(variant, n, name, err || '', '|', st.tab, '|', st.chapter, '|', st.title, '|', (st.copy || '').slice(0, 200).replace(/\n/g, ' / '), '| turn', JSON.stringify(st.turn), st.clock, '\n     buttons:', JSON.stringify(st.buttons).slice(0, 400));
    }
    const btn = (name, exact = true) => page.getByRole('button', { name, exact }).first().click({ timeout: 4000 });
    try {
      await L.open(page);
      if (variant === 'rest') {
        await step('rest', () => btn('Rest to 02:14'));
        // try the other tabs while the decision is pending
        await step('bell-while-pending', () => page.keyboard.press('b'));
        await step('back-room', () => page.keyboard.press('Escape'));
        await step('primary', () => page.locator('#choices button.primary:not([disabled])').first().click({ timeout: 3000 }));
        await step('after-1', () => page.waitForTimeout(10));
      } else {
        await step('bell-tab', () => page.keyboard.press('b'));
        await step('leave-8h', () => btn('Leave for 8 hours'));
        await step('listen', () => btn('Listen'));
        await step('knock-three', () => btn('Knock three times'));
        await step('plus-2h', () => btn('+ 2h'));
        await step('room', () => page.keyboard.press('Escape'));
        await step('map', () => page.keyboard.press('m'));
      }
    } catch (e) { steps.push({ fatal: String(e.stack || e) }); }
    all[variant] = { steps, log };
    await context.close();
  }
  L.save('s1e.json', all);
  console.log('LOGS', JSON.stringify([all.rest.log, all.bell.log]));
  await browser.close();
})();
