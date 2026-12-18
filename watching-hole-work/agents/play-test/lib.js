// Shared helpers for the play-test scenarios. Read-only use of the shipped game file.
const { chromium } = require('playwright');
const path = require('path');
const fs = require('fs');
const OUT = '/tmp/claude-0/s/708282960787/scratchpad/agents/play-test';
const URL = 'file:///tmp/claude-0/s/708282960787/scratchpad/wh0/Watching-Hole-0.21.0/The-Watching-Hole.html';

async function launch() { return chromium.launch(); }

async function newPage(browser, { width = 1340, height = 900, initTime = null, ctx = null, isMobile = false, hasTouch = false } = {}) {
  const context = ctx || await browser.newContext({ viewport: { width, height }, deviceScaleFactor: 1, acceptDownloads: true, isMobile, hasTouch });
  const page = await context.newPage();
  const log = [];
  page.on('console', m => { if (m.type() === 'error' || m.type() === 'warning') log.push(`[console.${m.type()}] ${m.text()}`); });
  page.on('pageerror', e => log.push(`[pageerror] ${e.message}`));
  page.on('dialog', d => { log.push(`[dialog] ${d.type()} ${d.message()}`); d.dismiss().catch(() => {}); });
  if (initTime !== null) {
    await page.addInitScript(t => { window.fakeTime = t; Date.now = () => window.fakeTime; }, initTime);
  }
  return { context, page, log };
}

async function open(page) {
  const t0 = Date.now();
  await page.goto(URL, { waitUntil: 'load', timeout: 180000 });
  const tLoad = Date.now() - t0;
  await page.waitForFunction(() => typeof api !== 'undefined' && !!api && document.querySelector('#choices button'), null, { timeout: 180000 });
  const tReady = Date.now() - t0;
  return { tLoad, tReady };
}

async function state(page) {
  return page.evaluate(() => {
    const q = s => document.querySelector(s);
    const txt = s => (q(s) ? q(s).innerText.trim() : null);
    const buttons = [...document.querySelectorAll('#choices button, #choices select, #choices input, #choices label')].map(b => {
      const t = (b.innerText || b.getAttribute('aria-label') || b.value || '').replace(/\s+/g, ' ').trim();
      return (b.disabled ? '[x] ' : '') + t;
    });
    return {
      chapter: txt('#chapter'), title: txt('#title'), copy: txt('#copy'), clock: txt('#clock'), status: txt('#status'),
      viewText: txt('#viewText'), saveState: txt('#saveState'), error: q('#error') && !q('#error').hidden ? txt('#error') : null,
      canvasLabel: q('#screen') && q('#screen').getAttribute('aria-label'),
      tab: (typeof tab !== 'undefined') ? tab : null,
      turn: (typeof read === 'function') ? [read(4), read(5)] : null,
      room: (typeof read === 'function') ? read(0) : null,
      buttons,
      dialogOpen: q('#popup').open, dialogTitle: q('#popup').open ? txt('#dtitle') : null,
    };
  });
}

async function shot(page, name, opts = {}) {
  const p = path.join(OUT, name + '.png');
  await page.screenshot({ path: p, ...opts });
  return p;
}

function save(name, obj) {
  fs.writeFileSync(path.join(OUT, name), typeof obj === 'string' ? obj : JSON.stringify(obj, null, 1));
}

module.exports = { launch, newPage, open, state, shot, save, OUT, URL };
