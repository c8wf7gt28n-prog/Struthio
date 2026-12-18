// Scenario 2b: README / LIVING-ENGRAVINGS walk-through: First spring -> close journal -> L -> D2-01 Last Landing -> NE -> compare.
const L = require('./lib');
(async () => {
  const browser = await L.launch();
  const { context, page, log } = await L.newPage(browser);
  const out = {};
  try {
    await L.open(page);
    await page.click('#files');
    await page.getByRole('button', { name: 'First spring', exact: true }).click();
    await page.getByRole('button', { name: 'Continue', exact: true }).click();
    await page.waitForFunction(() => read(5) > 0);
    await page.waitForTimeout(600);
    if (await page.evaluate(() => document.querySelector('#popup').open)) await page.keyboard.press('Escape');
    await page.waitForTimeout(300);
    out.beforeTurn = await page.evaluate(() => [read(4), read(5)]);
    const t0 = Date.now();
    await page.keyboard.press('l');
    await page.waitForTimeout(600);
    out.loupeOpenMs = Date.now() - t0;
    out.dlg = await page.evaluate(() => document.querySelector('#popup').open ? document.querySelector('#dtitle').innerText : null);
    // list the room select options
    out.options = await page.evaluate(() => {
      const s = document.querySelector('#dialogbody select');
      if (!s) return null;
      const res = [];
      for (const el of s.children) {
        if (el.tagName === 'OPTGROUP') res.push({ group: el.label, opts: [...el.children].map(o => o.textContent) });
        else res.push(el.textContent);
      }
      return res;
    });
    await L.shot(page, 's2b-loupe-open');
    // select D2-01 Last Landing under The Long Years
    const val = await page.evaluate(() => {
      const s = document.querySelector('#dialogbody select');
      for (const g of s.querySelectorAll('optgroup')) if (/Long Years/i.test(g.label)) for (const o of g.children) if (/D2-01/.test(o.textContent)) return o.value;
      return null;
    });
    out.d201value = val;
    if (val !== null) {
      await page.selectOption('#dialogbody select', val);
      await page.waitForTimeout(600);
      await page.getByRole('button', { name: 'NE', exact: true }).click().catch(() => {});
      await page.waitForTimeout(400);
      out.afterSelect = await page.evaluate(() => document.querySelector('#dialogbody').innerText.replace(/\n+/g, ' / ').slice(0, 800));
      await L.shot(page, 's2b-loupe-last-landing');
      // find a range slider (compare) and move it to the middle
      const hasRange = await page.locator('#dialogbody input[type=range]').count();
      out.hasRange = hasRange;
      if (hasRange) {
        const r = page.locator('#dialogbody input[type=range]').first();
        out.rangeAttrs = await r.evaluate(e => ({ min: e.min, max: e.max, value: e.value, label: e.getAttribute('aria-label') }));
        await r.evaluate(e => { e.value = String(Math.round((+e.min + +e.max) / 2)); e.dispatchEvent(new Event('input', { bubbles: true })); e.dispatchEvent(new Event('change', { bubbles: true })); });
        await page.waitForTimeout(500);
        await L.shot(page, 's2b-loupe-last-landing-split');
      }
      // other angles
      for (const a of ['SE', 'SW', 'NW']) {
        await page.getByRole('button', { name: a, exact: true }).click().catch(() => {});
        await page.waitForTimeout(250);
      }
      await L.shot(page, 's2b-loupe-last-landing-NW');
      // keyboard inside loupe: arrows, + zoom
      await page.getByRole('button', { name: '2×', exact: true }).click().catch(() => {});
      await page.waitForTimeout(300);
      await L.shot(page, 's2b-loupe-2x');
    }
    await page.keyboard.press('Escape');
    await page.waitForTimeout(300);
    out.afterTurn = await page.evaluate(() => [read(4), read(5)]);
    out.afterState = await L.state(page);
  } catch (e) { out.err = String(e.stack || e); }
  out.log = log;
  L.save('s2b.json', out);
  console.log(JSON.stringify(out, null, 1).slice(0, 5000));
  await browser.close();
})();
