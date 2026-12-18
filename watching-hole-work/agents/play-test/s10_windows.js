// Scenario 10: Windows lens at the Warm Wall on day 1 (what does a newcomer see?) and cutaway controls before the story allows.
const L = require('./lib');
(async () => {
  const browser = await L.launch();
  const { context, page, log } = await L.newPage(browser);
  await L.open(page);
  const out = [];
  const snap = async (label) => { const st = await L.state(page); out.push({ label, title: st.title, chapter: st.chapter, copy: st.copy, turn: st.turn, clock: st.clock, view: st.viewText, buttons: st.buttons }); await L.shot(page, 's10-' + label); console.log(label, '|', st.chapter, '|', st.title, '|', (st.copy || '').slice(0, 160), '| turn', JSON.stringify(st.turn), st.clock, '| view', (st.viewText || '').replace(/\n/g, ' '), '\n   ', JSON.stringify(st.buttons).slice(0, 500)); };
  await page.locator('#lenses button', { hasText: 'Windows' }).click();
  await page.waitForTimeout(300);
  await snap('windows-1');
  for (let i = 2; i <= 4; i++) { await page.keyboard.press('ArrowRight'); await page.waitForTimeout(250); await snap('windows-' + i); }
  // try a cutaway control at turn ~5: relay
  await page.locator('#lenses button', { hasText: 'Cutaway' }).click();
  await page.waitForTimeout(300);
  await snap('cutaway');
  const relay = page.locator('#choices button', { hasText: 'Relay' });
  if (await relay.count()) { const dis = await relay.first().isDisabled(); console.log('relay disabled?', dis); if (!dis) { await relay.first().click(); await page.waitForTimeout(300); await snap('relay-clicked'); } }
  const water = page.locator('#choices button', { hasText: 'Water' });
  if (await water.count()) { const dis = await water.first().isDisabled(); console.log('water disabled?', dis); if (!dis) { await water.first().click(); await page.waitForTimeout(300); await snap('water-clicked'); } }
  console.log('LOG', JSON.stringify(log));
  L.save('s10.json', out);
  await browser.close();
})();
