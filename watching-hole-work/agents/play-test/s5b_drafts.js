// Scenario 5b: does a short absence (tab hidden > 1 min) or Escape in the draft editor close the word book and lose drafts?
const L = require('./lib');
(async () => {
  const browser = await L.launch();
  const out = {};
  for (const variant of ['hidden-2min', 'escape-in-textarea', 'hidden-30s']) {
    const { context, page, log } = await L.newPage(browser, { initTime: 1797500000000 });
    const r = { variant };
    try {
      await L.open(page);
      await page.keyboard.press('w');
      await page.waitForTimeout(500);
      const fr = page.frameLocator('#dialogbody iframe');
      await fr.locator('[data-mode="build"]').click();
      await page.waitForTimeout(300);
      await fr.getByRole('button', { name: 'Edit line', exact: true }).click();
      await fr.locator('textarea.editor').fill('I folded it for her and kept the burnt corner warm');
      await fr.getByRole('button', { name: 'Keep line', exact: true }).click();
      r.before = await fr.locator('body').evaluate(b => ({ kept: [...b.querySelectorAll('.saved p')].map(p => p.innerText), draft: (b.querySelector('textarea.editor') || {}).value }));
      await L.shot(page, 's5b-' + variant + '-before');
      if (variant.startsWith('hidden')) {
        const mins = variant === 'hidden-2min' ? 2 : 0.5;
        await page.evaluate((mins) => {
          Object.defineProperty(document, 'hidden', { configurable: true, get: () => true });
          document.dispatchEvent(new Event('visibilitychange'));
          window.fakeTime += mins * 60000;
          Object.defineProperty(document, 'hidden', { configurable: true, get: () => false });
          document.dispatchEvent(new Event('visibilitychange'));
        }, mins);
      } else {
        await fr.locator('textarea.editor').focus();
        await page.keyboard.press('Escape');
      }
      await page.waitForTimeout(400);
      r.after = await page.evaluate(() => ({ popupOpen: document.querySelector('#popup').open, iframe: !!document.querySelector('#dialogbody iframe'), tab, turn: [read(4), read(5)], title: document.querySelector('#title').innerText, chapter: document.querySelector('#chapter').innerText }));
      await L.shot(page, 's5b-' + variant + '-after');
      // reopen book and check kept lines
      if (!r.after.popupOpen) {
        await page.keyboard.press('w');
        await page.waitForTimeout(500);
        await fr.locator('[data-mode="build"]').click();
        await page.waitForTimeout(300);
        r.reopened = await fr.locator('body').evaluate(b => ({ kept: [...b.querySelectorAll('.saved p')].map(p => p.innerText) }));
      }
    } catch (e) { r.err = String(e.message || e).split('\n')[0]; }
    r.log = log;
    out[variant] = r;
    console.log(JSON.stringify(r));
    await context.close();
  }
  L.save('s5b.json', out);
  await browser.close();
})();
