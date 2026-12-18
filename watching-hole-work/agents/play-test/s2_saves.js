// Scenario 2: the Saves dialog - list offered samples; load several and check they start correctly (fresh context each).
const L = require('./lib');
const SAMPLES = process.argv.slice(2).length ? process.argv.slice(2) : ['First spring', 'The Night Rounds', 'The Long Years', 'Four years', 'Four nights', 'Fourth Place · The long way', 'A month apart', 'The Inner Life'];
(async () => {
  const browser = await L.launch();
  const out = { list: null, samples: [] };
  {
    const { context, page, log } = await L.newPage(browser);
    await L.open(page);
    await page.click('#files');
    await page.waitForTimeout(300);
    out.list = await page.evaluate(() => ({
      paras: [...document.querySelectorAll('#dialogbody p')].map(p => p.innerText),
      buttons: [...document.querySelectorAll('#dialogbody button')].map(b => (b.className.includes('primary') ? '*' : '') + b.innerText.replace(/\s+/g, ' ').trim()),
      bodyH: document.querySelector('#dialogbody').scrollHeight, popupH: document.querySelector('#popup').getBoundingClientRect().height,
    }));
    await L.shot(page, 's2-saves-dialog');
    // scroll inside the dialog to the bottom and shoot again
    await page.evaluate(() => { const p = document.querySelector('#popup'); p.scrollTop = p.scrollHeight; const b = document.querySelector('#dialogbody'); b.scrollTop = b.scrollHeight; });
    await L.shot(page, 's2-saves-dialog-bottom');
    out.listLog = log;
    await context.close();
  }
  console.log(JSON.stringify(out.list, null, 1));
  for (const name of SAMPLES) {
    const { context, page, log } = await L.newPage(browser);
    const rec = { name };
    try {
      await L.open(page);
      await page.click('#files');
      await page.getByRole('button', { name, exact: true }).first().click({ timeout: 5000 });
      await page.waitForTimeout(200);
      rec.confirmTitle = await page.evaluate(() => document.querySelector('#dtitle').innerText);
      rec.confirmText = await page.evaluate(() => document.querySelector('#dialogbody').innerText.replace(/\n+/g, ' / '));
      const t0 = Date.now();
      await page.getByRole('button', { name: 'Continue', exact: true }).click({ timeout: 5000 });
      // wait until the UI has settled: turn count non-zero and no long task
      await page.waitForFunction(() => read(5) > 0, null, { timeout: 120000 });
      rec.loadMs = Date.now() - t0;
      await page.waitForTimeout(800);
      rec.state = await L.state(page);
      rec.afterDialog = rec.state.dialogOpen ? await page.evaluate(() => document.querySelector('#dialogbody').innerText.slice(0, 900)) : null;
      rec.shot1 = await L.shot(page, 's2-' + name.replace(/[^a-z0-9]+/gi, '-').toLowerCase() + '-1');
      if (rec.state.dialogOpen) {
        await page.keyboard.press('Escape');
        await page.waitForTimeout(500);
        rec.state2 = await L.state(page);
        rec.shot2 = await L.shot(page, 's2-' + name.replace(/[^a-z0-9]+/gi, '-').toLowerCase() + '-2');
      }
      rec.storage = await page.evaluate(() => { const v = localStorage.getItem('wh.tape.v17.0'); return v ? v.length : null; });
      // reload and check the sample persisted
      const t1 = Date.now();
      await page.reload();
      await page.waitForFunction(() => typeof api !== 'undefined' && !!api && document.querySelector('#choices button, #choices p'), null, { timeout: 120000 });
      rec.reloadMs = Date.now() - t1;
      rec.afterReload = await L.state(page);
    } catch (e) { rec.err = String(e.message || e).split('\n')[0]; }
    rec.log = log;
    out.samples.push(rec);
    console.log('\n==', name, 'load', rec.loadMs, 'ms; reload', rec.reloadMs, 'ms', rec.err || '');
    console.log('  confirm:', rec.confirmTitle, '|', rec.confirmText);
    if (rec.state) console.log('  state:', rec.state.chapter, '|', rec.state.title, '|', (rec.state.copy || '').slice(0, 160), '| turn', JSON.stringify(rec.state.turn), rec.state.clock, '| dlg', rec.state.dialogTitle);
    if (rec.afterDialog) console.log('  dialog text:', rec.afterDialog.replace(/\n+/g, ' / ').slice(0, 500));
    if (rec.state2) console.log('  after esc:', rec.state2.chapter, '|', rec.state2.title, '|', (rec.state2.copy || '').slice(0, 160), '| buttons', JSON.stringify(rec.state2.buttons).slice(0, 300));
    if (rec.afterReload) console.log('  after reload: turn', JSON.stringify(rec.afterReload.turn), rec.afterReload.title, rec.afterReload.clock, '| err', rec.afterReload.error);
    console.log('  log:', JSON.stringify(log));
    await context.close();
  }
  L.save('s2.json', out);
  await browser.close();
})();
