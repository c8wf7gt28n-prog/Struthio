// Scenario 4: keyboard-only. Tab order, focus visibility, Escape, documented shortcuts.
const L = require('./lib');
const desc = () => {
  const e = document.activeElement;
  if (!e || e === document.body) return { el: 'BODY' };
  const cs = getComputedStyle(e);
  const r = e.getBoundingClientRect();
  const inFrame = e.tagName === 'IFRAME';
  return {
    el: e.tagName + (e.id ? '#' + e.id : '') + (e.dataset && e.dataset.tab ? '[tab=' + e.dataset.tab + ']' : ''),
    text: (e.innerText || e.getAttribute('aria-label') || e.value || '').replace(/\s+/g, ' ').trim().slice(0, 40),
    outline: cs.outlineStyle + ' ' + cs.outlineWidth + ' ' + cs.outlineColor,
    shadow: cs.boxShadow === 'none' ? '' : cs.boxShadow.slice(0, 60),
    visible: r.width > 0 && r.height > 0, inView: r.bottom > 0 && r.top < innerHeight,
    inDialog: !!e.closest('dialog'), inFrame,
  };
};
(async () => {
  const browser = await L.launch();
  const { context, page, log } = await L.newPage(browser);
  const out = {};
  const active = () => page.evaluate(desc);
  try {
    await L.open(page);
    // 1. Tab order from load
    const seq = [];
    for (let i = 0; i < 45; i++) { await page.keyboard.press('Tab'); seq.push(await active()); }
    out.tabOrder = seq;
    await L.shot(page, 's4-tab-focus-sample');
    // 2. how many tabs from body to the first passage button
    await page.evaluate(() => { document.activeElement && document.activeElement.blur(); });
    let toPassage = -1;
    for (let i = 1; i < 60; i++) { await page.keyboard.press('Tab'); const a = await active(); if (/Brass Landing/.test(a.text)) { toPassage = i; break; } }
    out.tabsToFirstPassage = toPassage;
    // 3. Activate it with Enter and see where focus lands
    await page.keyboard.press('Enter');
    await page.waitForTimeout(300);
    out.afterEnter = { focus: await active(), title: await page.locator('#title').innerText(), turn: await page.evaluate(() => read(5)) };
    let toNext = -1;
    for (let i = 1; i < 60; i++) { await page.keyboard.press('Tab'); const a = await active(); if (a.text && /^B5-\d\d|^B\d|Manifold|Warm Wall/.test(a.text) && a.el.startsWith('BUTTON') && !a.inDialog) { toNext = i; out.nextFocusText = a.text; break; } }
    out.tabsBackToPassagesAfterMove = toNext;
    // 4. Shortcuts from Room with focus on body
    await page.evaluate(() => { document.activeElement && document.activeElement.blur(); });
    const sc = [];
    async function key(k, note) {
      const before = await page.evaluate(() => ({ tab, turn: read(5), dlg: document.querySelector('#popup').open ? document.querySelector('#dtitle').innerText : null }));
      await page.keyboard.press(k);
      await page.waitForTimeout(300);
      const after = await page.evaluate(() => ({ tab, turn: read(5), dlg: document.querySelector('#popup').open ? document.querySelector('#dtitle').innerText : null, title: document.querySelector('#title').innerText, copy: document.querySelector('#copy').innerText.slice(0, 80) }));
      const f = await active();
      sc.push({ key: k, note, before, after, focus: f.el + ' ' + (f.text || '') });
      console.log('KEY', k, note || '', JSON.stringify(before), '->', JSON.stringify(after), '| focus', f.el, f.text || '');
    }
    for (const k of ['m', 'c', 'b', 'p', 'h', 'Escape']) await key(k);
    await key('ArrowRight', 'room view');
    await key('ArrowLeft', 'room view');
    await key('1', 'knock');
    await key('2', 'knock');
    await key('3', 'knock');
    await key('w', 'word book');
    await key('Escape', 'close word book (focus inside iframe?)');
    await key('w', 'word book again');
    // click into the iframe search field then Escape
    const frame = page.frameLocator('#dialogbody iframe');
    try { await frame.locator('input[type=search]').first().click({ timeout: 2000 }); } catch (e) { sc.push({ note: 'no search in frame ' + e.message.split('\n')[0] }); }
    await key('Escape', 'Escape with focus in empty word book search');
    await key('l', 'loupe');
    await key('ArrowRight', 'arrow inside loupe');
    await key('Escape', 'close loupe');
    await key('h', 'history');
    await key('ArrowLeft', 'history earlier');
    await key('ArrowLeft', 'history earlier 2');
    await key('1', 'knock in history (should be ignored)');
    await key('Escape', 'live');
    await key('b', 'bell');
    await key('ArrowRight', 'bell arrow');
    await key('3', 'knock in bell');
    await key('Escape', 'room');
    // Uppercase / caps lock and with focus on a text-like control
    await key('M', 'uppercase M');
    await key('Escape');
    // Focus a button then press m
    await page.locator('#choices button').first().focus();
    await key('m', 'm with focus on a choice button');
    await key('Escape');
    // 5. Dialog focus management
    await page.evaluate(() => { document.activeElement && document.activeElement.blur(); });
    await page.click('#files');
    out.dialogInitialFocus = await active();
    const dseq = [];
    for (let i = 0; i < 6; i++) { await page.keyboard.press('Shift+Tab'); dseq.push(await active()); }
    out.dialogShiftTab = dseq;
    await page.keyboard.press('Escape');
    await page.waitForTimeout(200);
    out.focusAfterDialogClose = await active();
    // 6. Guide dialog: is it scrollable by keyboard?
    await page.click('#help');
    out.guideInitialFocus = await active();
    await page.keyboard.press('PageDown');
    out.guideScrollAfterPageDown = await page.evaluate(() => [document.querySelector('#popup').scrollTop, document.querySelector('#dialogbody').scrollTop]);
    await page.keyboard.press('Escape');
    // 7. Focus visibility sample on nav and route
    await page.evaluate(() => { document.activeElement && document.activeElement.blur(); });
  } catch (e) { out.err = String(e.stack || e); }
  out.log = log;
  L.save('s4.json', out);
  console.log('TAB ORDER:');
  (out.tabOrder || []).forEach((a, i) => console.log(i + 1, a.el, '|', a.text, '|', a.outline, '|', a.shadow, a.inView ? '' : '(offscreen)'));
  console.log('tabsToFirstPassage', out.tabsToFirstPassage, 'afterEnter', JSON.stringify(out.afterEnter), 'tabsBack', out.tabsBackToPassagesAfterMove, out.nextFocusText);
  console.log('dialogInitialFocus', JSON.stringify(out.dialogInitialFocus));
  console.log('dialogShiftTab', JSON.stringify(out.dialogShiftTab));
  console.log('focusAfterDialogClose', JSON.stringify(out.focusAfterDialogClose));
  console.log('guide', JSON.stringify(out.guideInitialFocus), JSON.stringify(out.guideScrollAfterPageDown));
  console.log('ERR', out.err, 'LOG', JSON.stringify(log));
  await browser.close();
})();
