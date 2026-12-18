// Scenario 6: file IO and multi-tab. Export save, load a .whs from the shipped folder, load garbage, back up/restore, two tabs.
const L = require('./lib');
const fs = require('fs');
const path = require('path');
const ROOT = '/tmp/claude-0/s/708282960787/scratchpad/wh0/Watching-Hole-0.21.0';
(async () => {
  const browser = await L.launch();
  const out = {};
  const { context, page, log } = await L.newPage(browser);
  const txt = () => page.evaluate(() => ({ dlg: document.querySelector('#popup').open ? document.querySelector('#dtitle').innerText + ' :: ' + document.querySelector('#dialogbody').innerText.replace(/\n+/g, ' / ').slice(0, 400) : null, turn: [read(4), read(5)], title: document.querySelector('#title').innerText, saveState: document.querySelector('#saveState').innerText, error: document.querySelector('#error').hidden ? null : document.querySelector('#error').innerText }));
  try {
    await L.open(page);
    await page.getByRole('button', { name: 'Knock 3 times', exact: true }).click();
    // export
    await page.click('#files');
    const dl = page.waitForEvent('download');
    await page.getByRole('button', { name: 'Export save', exact: true }).click();
    const d = await dl;
    const p = path.join(L.OUT, 'export-' + d.suggestedFilename());
    await d.saveAs(p);
    out.export = { name: d.suggestedFilename(), bytes: fs.statSync(p).size, head: [...fs.readFileSync(p).subarray(0, 8)] };
    // backup
    const dl2 = page.waitForEvent('download');
    await page.getByRole('button', { name: 'Back up everything', exact: true }).click();
    const d2 = await dl2;
    const p2 = path.join(L.OUT, 'backup-' + d2.suggestedFilename());
    await d2.saveAs(p2);
    out.backup = { name: d2.suggestedFilename(), bytes: fs.statSync(p2).size };
    await page.keyboard.press('Escape');
    // load a shipped .whs (The-Night-Rounds.whs) via Load save file
    await page.click('#files');
    const fc = page.waitForEvent('filechooser');
    await page.getByRole('button', { name: 'Load save file', exact: true }).click();
    await (await fc).setFiles(path.join(ROOT, 'The-Night-Rounds.whs'));
    await page.waitForTimeout(300);
    out.loadConfirm = await txt();
    const t0 = Date.now();
    await page.getByRole('button', { name: 'Continue', exact: true }).click();
    await page.waitForTimeout(500);
    out.loadMs = Date.now() - t0;
    out.afterLoad = await txt();
    await L.shot(page, 's6-after-load-night-rounds');
    // load garbage
    const junk = path.join(L.OUT, 'junk.whs');
    fs.writeFileSync(junk, Buffer.from('WHS\x11this is not a valid tape at all, just bytes'));
    await page.click('#files');
    const fc2 = page.waitForEvent('filechooser');
    await page.getByRole('button', { name: 'Load save file', exact: true }).click();
    await (await fc2).setFiles(junk);
    await page.waitForTimeout(300);
    await page.getByRole('button', { name: 'Continue', exact: true }).click().catch(() => {});
    await page.waitForTimeout(300);
    out.afterJunk = await txt();
    await L.shot(page, 's6-after-junk');
    await page.keyboard.press('Escape');
    // a .whb chosen in the .whs loader and a .whs chosen in Restore backup
    await page.click('#files');
    const fc3 = page.waitForEvent('filechooser');
    await page.getByRole('button', { name: 'Load save file', exact: true }).click();
    await (await fc3).setFiles(p2);
    await page.waitForTimeout(300);
    out.whbInWhsLoader = await txt();
    await page.keyboard.press('Escape');
    // Restore backup with our .whb -> preview
    await page.click('#files');
    const fc4 = page.waitForEvent('filechooser');
    await page.getByRole('button', { name: 'Restore backup', exact: true }).click();
    await (await fc4).setFiles(p2);
    await page.waitForTimeout(500);
    out.restorePreview = await txt();
    await L.shot(page, 's6-restore-preview');
    await page.keyboard.press('Escape');
    // Two tabs: open a second page in the same context, act in page2, then act in page1
    const page2 = await context.newPage();
    const log2 = [];
    page2.on('pageerror', e => log2.push(e.message));
    await page2.goto(L.URL);
    await page2.waitForFunction(() => typeof api !== 'undefined' && !!api && document.querySelector('#choices button, #choices p'));
    out.page2Start = await page2.evaluate(() => [read(4), read(5), document.querySelector('#title').innerText]);
    await page2.keyboard.press('ArrowRight');
    await page2.waitForTimeout(300);
    out.page1AfterPage2Acts = await txt();
    await page.keyboard.press('ArrowRight');
    await page.waitForTimeout(300);
    out.page1AfterOwnAct = await txt();
    await L.shot(page, 's6-two-tabs-page1');
    await page.reload();
    await page.waitForFunction(() => typeof api !== 'undefined' && !!api && document.querySelector('#choices button, #choices p'));
    out.page1AfterReload = await txt();
    out.log2 = log2;
  } catch (e) { out.err = String(e.stack || e); }
  out.log = log;
  console.log(JSON.stringify(out, null, 1));
  L.save('s6.json', out);
  await browser.close();
})();
