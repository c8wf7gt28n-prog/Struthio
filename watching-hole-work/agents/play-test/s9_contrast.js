// Scenario 9: text contrast audit (WCAG ratio) on the main screen, Bell and History tabs.
const L = require('./lib');
(async () => {
  const browser = await L.launch();
  const { context, page, log } = await L.newPage(browser);
  const out = {};
  await L.open(page);
  const audit = () => page.evaluate(() => {
    const parse = c => { const m = c.match(/rgba?\(([^)]+)\)/); if (!m) return null; const p = m[1].split(',').map(Number); return { r: p[0], g: p[1], b: p[2], a: p.length > 3 ? p[3] : 1 }; };
    const lum = ({ r, g, b }) => { const f = v => { v /= 255; return v <= 0.03928 ? v / 12.92 : Math.pow((v + 0.055) / 1.055, 2.4); }; return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b); };
    const bgOf = el => { let e = el; while (e) { const c = parse(getComputedStyle(e).backgroundColor); if (c && c.a > 0.5) return c; e = e.parentElement; } return { r: 20, g: 21, b: 18 }; };
    const rows = [];
    const seen = new Set();
    for (const el of document.querySelectorAll('body *')) {
      if (el.closest('dialog') || el.closest('svg')) continue;
      const own = [...el.childNodes].filter(n => n.nodeType === 3 && n.textContent.trim()).map(n => n.textContent.trim()).join(' ');
      if (!own) continue;
      const r = el.getBoundingClientRect(); if (!r.width) continue;
      const cs = getComputedStyle(el);
      if (cs.visibility === 'hidden') continue;
      const fg = parse(cs.color), bg = bgOf(el);
      if (!fg) continue;
      const L1 = lum(fg), L2 = lum(bg);
      const ratio = (Math.max(L1, L2) + 0.05) / (Math.min(L1, L2) + 0.05);
      const size = parseFloat(cs.fontSize), bold = +cs.fontWeight >= 700;
      const large = size >= 24 || (bold && size >= 18.66);
      const need = large ? 3 : 4.5;
      const disabled = !!el.closest('button[disabled]');
      const key = own.slice(0, 30) + cs.color;
      if (seen.has(key)) continue; seen.add(key);
      if (ratio < need && !disabled) rows.push({ text: own.slice(0, 40), ratio: Math.round(ratio * 100) / 100, need, size, color: cs.color, bg: `rgb(${bg.r},${bg.g},${bg.b})`, where: el.id || el.className || el.tagName });
    }
    return rows;
  });
  out.room = await audit();
  await page.keyboard.press('b'); out.bell = await audit();
  await page.keyboard.press('h'); out.history = await audit();
  await page.keyboard.press('m'); out.map = await audit();
  console.log(JSON.stringify(out, null, 1));
  L.save('s9.json', out);
  await browser.close();
})();
