// Scenario 4b: keyboard scrolling inside long dialogs (Guide, Saves) and focus return.
const L = require('./lib');
(async () => {
  const browser = await L.launch();
  const { context, page, log } = await L.newPage(browser);
  const out = {};
  const pos = () => page.evaluate(() => ({ popup: Math.round(document.querySelector('#popup').scrollTop), body: Math.round(document.querySelector('#dialogbody').scrollTop), max: document.querySelector('#popup').scrollHeight - document.querySelector('#popup').clientHeight, scrollBehavior: getComputedStyle(document.querySelector('#popup')).scrollBehavior, focus: document.activeElement.id || document.activeElement.tagName }));
  try {
    await L.open(page);
    for (const which of ['#help', '#files']) {
      await page.focus(which);
      await page.keyboard.press('Enter');
      await page.waitForTimeout(300);
      const r = { open: await pos() };
      for (const k of ['PageDown', 'ArrowDown', 'Space', 'End']) {
        await page.keyboard.press(k);
        await page.waitForTimeout(500);
        r[k] = await pos();
      }
      // Tab once and try again
      await page.keyboard.press('Tab');
      await page.waitForTimeout(100);
      r.afterTab = await pos();
      await page.keyboard.press('PageDown');
      await page.waitForTimeout(500);
      r.afterTabPageDown = await pos();
      await page.keyboard.press('Escape');
      await page.waitForTimeout(200);
      r.focusAfterClose = await page.evaluate(() => document.activeElement.id || document.activeElement.tagName);
      out[which] = r;
    }
  } catch (e) { out.err = String(e.stack || e); }
  console.log(JSON.stringify(out, null, 1));
  L.save('s4b.json', out);
  await browser.close();
})();
