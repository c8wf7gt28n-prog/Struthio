// Scenario 3b: phone flow - after tapping a passage low on the page, where does the viewport land? Are the new text and choices visible?
const L = require('./lib');
(async () => {
  const browser = await L.launch();
  const { context, page, log } = await L.newPage(browser, { width: 390, height: 844, isMobile: true, hasTouch: true });
  const out = [];
  const where = (label) => page.evaluate((label) => {
    const r = s => { const e = document.querySelector(s); if (!e) return null; const b = e.getBoundingClientRect(); return [Math.round(b.top), Math.round(b.bottom)]; };
    return { label, scrollY: Math.round(scrollY), canvas: r('#screen'), title: r('#title'), copy: r('#copy'), firstChoice: r('#choices button'), lastChoice: (() => { const a = document.querySelectorAll('#choices button'); if (!a.length) return null; const b = a[a.length - 1].getBoundingClientRect(); return [Math.round(b.top), Math.round(b.bottom)]; })(), focus: document.activeElement && (document.activeElement.id || document.activeElement.tagName + ':' + (document.activeElement.innerText || '').slice(0, 20)), title_t: document.querySelector('#title').innerText, vh: innerHeight };
  }, label);
  try {
    await L.open(page);
    out.push(await where('start'));
    // turn on route, then tap passages repeatedly as a phone player would (scrolling to the passage first)
    await page.getByRole('button', { name: 'Show route', exact: true }).tap();
    for (let i = 0; i < 4; i++) {
      const b = page.locator('#choices button.route', { hasText: 'Route' }).first();
      await b.scrollIntoViewIfNeeded();
      out.push(await where('before-tap-' + i));
      await b.tap();
      await page.waitForTimeout(400);
      out.push(await where('after-tap-' + i));
      await L.shot(page, 's3b-after-tap-' + i);
    }
    // knock at the bottom of a room
    const k = page.getByRole('button', { name: 'Knock 3 times', exact: true });
    await k.scrollIntoViewIfNeeded();
    await k.tap();
    await page.waitForTimeout(400);
    out.push(await where('after-knock'));
    await L.shot(page, 's3b-after-knock');
  } catch (e) { out.push({ err: String(e.stack || e) }); }
  for (const o of out) console.log(JSON.stringify(o));
  L.save('s3b.json', { out, log });
  console.log('LOG', JSON.stringify(log));
  await browser.close();
})();
