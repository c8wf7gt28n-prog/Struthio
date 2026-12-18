// Scenario 3: phone width 390x844 (touch). Overflow, tap targets, dialogs.
const L = require('./lib');
async function audit(page, label) {
  return page.evaluate((label) => {
    const vw = innerWidth, vh = innerHeight;
    const res = { label, scrollW: document.documentElement.scrollWidth, vw, scrollH: document.documentElement.scrollHeight };
    // elements wider than viewport or extending past right edge
    const over = [];
    for (const el of document.querySelectorAll('body *')) {
      const r = el.getBoundingClientRect();
      if (!r.width || !r.height) continue;
      const cs = getComputedStyle(el);
      if (cs.visibility === 'hidden' || cs.display === 'none') continue;
      if (r.right > vw + 1 || r.left < -1) {
        // ignore descendants of scrollable containers
        let p = el.parentElement, scrolled = false;
        while (p && p !== document.body) { const s = getComputedStyle(p); if (/(auto|scroll|hidden)/.test(s.overflowX) && p.scrollWidth > p.clientWidth + 1) { scrolled = true; break; } p = p.parentElement; }
        over.push({ tag: el.tagName, id: el.id, cls: String(el.className && el.className.baseVal !== undefined ? el.className.baseVal : el.className).slice(0, 40), left: Math.round(r.left), right: Math.round(r.right), w: Math.round(r.width), text: (el.innerText || '').slice(0, 40).replace(/\n/g, ' '), inScroller: scrolled });
      }
    }
    res.overflowCount = over.length;
    res.overflow = over.filter(o => !o.inScroller).slice(0, 15);
    // small tap targets (visible, in viewport flow), WCAG 2.5.8 min 24x24, recommend 44x44
    const small = [];
    const root = document.querySelector('#popup').open ? document.querySelector('#popup') : document;
    for (const el of root.querySelectorAll('button, a[href], input, select, summary, [role=button], [tabindex]')) {
      const r = el.getBoundingClientRect();
      if (!r.width || !r.height) continue;
      const cs = getComputedStyle(el);
      if (cs.visibility === 'hidden' || cs.display === 'none') continue;
      if (el.closest('[hidden]')) continue;
      if (r.width < 44 || r.height < 44) small.push({ tag: el.tagName, id: el.id, w: Math.round(r.width), h: Math.round(r.height), text: (el.innerText || el.getAttribute('aria-label') || el.value || '').slice(0, 30).replace(/\n/g, ' '), under24: r.width < 24 || r.height < 24 });
    }
    res.smallCount = small.length;
    res.under24 = small.filter(s => s.under24);
    res.small = small.slice(0, 40);
    // text clipped (scrollWidth > clientWidth) on visible elements with overflow hidden
    const clipped = [];
    for (const el of document.querySelectorAll('#choices *, header *, nav *, .viewbar *, #lenses *, #dialogbody *')) {
      if (!(el.scrollWidth > el.clientWidth + 2) || !el.clientWidth) continue;
      const cs = getComputedStyle(el);
      if (cs.overflowX === 'hidden' || cs.textOverflow === 'ellipsis' || cs.whiteSpace === 'nowrap') clipped.push({ tag: el.tagName, cls: String(el.className).slice(0, 30), text: (el.innerText || '').slice(0, 50).replace(/\n/g, ' '), sw: el.scrollWidth, cw: el.clientWidth });
    }
    res.clipped = clipped.slice(0, 20);
    if (document.querySelector('#popup').open) {
      const p = document.querySelector('#popup').getBoundingClientRect();
      res.popup = { x: Math.round(p.x), y: Math.round(p.y), w: Math.round(p.width), h: Math.round(p.height), title: document.querySelector('#dtitle').innerText };
      const f = document.querySelector('#dialogbody iframe');
      if (f) { const fr = f.getBoundingClientRect(); res.iframe = { w: Math.round(fr.width), h: Math.round(fr.height), innerScrollW: f.contentDocument ? f.contentDocument.documentElement.scrollWidth : null, innerW: f.contentWindow ? f.contentWindow.innerWidth : null }; }
    }
    const c = document.querySelector('#screen').getBoundingClientRect();
    res.canvas = { w: Math.round(c.width), h: Math.round(c.height), top: Math.round(c.top) };
    res.choicesTop = Math.round(document.querySelector('#choices').getBoundingClientRect().top);
    res.navTop = Math.round(document.querySelector('nav').getBoundingClientRect().top);
    return res;
  }, label);
}
(async () => {
  const browser = await L.launch();
  const { context, page, log } = await L.newPage(browser, { width: 390, height: 844, isMobile: true, hasTouch: true });
  const out = [];
  async function check(label, fn, shootFull = true) {
    let err = null;
    try { if (fn) await fn(); } catch (e) { err = String(e.message || e).split('\n')[0]; }
    await page.waitForTimeout(400);
    const a = await audit(page, label);
    a.err = err;
    a.shot = await L.shot(page, 's3-' + label, { fullPage: shootFull });
    out.push(a);
    console.log(label, err || '', '| scrollW', a.scrollW, '| overflow', a.overflowCount, JSON.stringify(a.overflow.slice(0, 4)), '| small', a.smallCount, 'under24', a.under24.length, JSON.stringify(a.under24.slice(0, 6)), '| popup', JSON.stringify(a.popup || null), '| iframe', JSON.stringify(a.iframe || null), '| clipped', JSON.stringify(a.clipped.slice(0, 3)));
  }
  try {
    const t = await L.open(page);
    console.log('open', JSON.stringify(t));
    await check('start');
    await check('guide', () => page.tap('#help'), false);
    await page.keyboard.press('Escape');
    await check('saves', () => page.tap('#files'), false);
    await page.keyboard.press('Escape');
    await check('words', () => page.tap('#words'), false);
    await page.keyboard.press('Escape');
    await check('album', () => page.tap('#album'), false);
    await page.keyboard.press('Escape');
    await check('expand', () => page.tap('#expand'), false);
    await page.keyboard.press('Escape');
    await check('loupe', () => page.locator('#lenses button', { hasText: 'Loupe' }).first().tap(), false);
    await page.keyboard.press('Escape');
    await check('ways', () => page.getByRole('button', { name: 'Ways forward', exact: true }).first().tap(), false);
    await page.keyboard.press('Escape');
    await check('compare', () => page.locator('#lenses button', { hasText: 'Compare' }).first().tap(), false);
    await page.keyboard.press('Escape');
    for (const tb of ['map', 'coat', 'bell', 'post', 'past']) await check('tab-' + tb, () => page.tap(`[data-tab="${tb}"]`));
    await check('tab-scene', () => page.tap('[data-tab="scene"]'));
    await check('cutaway', () => page.locator('#lenses button', { hasText: 'Cutaway' }).first().tap());
    await check('windows', () => page.locator('#lenses button', { hasText: 'Windows' }).first().tap());
    await check('story', () => page.locator('#lenses button', { hasText: 'Story' }).first().tap());
  } catch (e) { out.push({ fatal: String(e.stack || e) }); }
  L.save('s3.json', { out, log });
  console.log('LOG', JSON.stringify(log));
  await browser.close();
})();
