const L = require('./lib');
(async () => {
  const browser = await L.launch();
  const { context, page, log } = await L.newPage(browser);
  await L.open(page);
  const r = await page.evaluate(() => {
    const t0 = performance.now();
    const s = decoder.decode(unpack(bookHTML));
    const t1 = performance.now();
    return { b64: bookHTML.length, html: s.length, decodeMs: Math.round(t1 - t0), binary: typeof binary !== 'undefined' ? binary.length : null, plates: typeof plates !== 'undefined' ? plates.length : null, atlasRooms: atlas.rooms.length };
  });
  console.log(JSON.stringify(r));
  // time the full open via performance marks
  const t = await page.evaluate(async () => {
    const t0 = performance.now();
    document.getElementById('words').click();
    const f = document.querySelector('#dialogbody iframe');
    await new Promise(res => f.addEventListener('load', res, { once: true }));
    return Math.round(performance.now() - t0);
  });
  console.log('open-to-load ms', t);
  await browser.close();
})();
