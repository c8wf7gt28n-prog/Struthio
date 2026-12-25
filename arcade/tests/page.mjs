// STRUTHIO: the page, tested in a real browser.
//
//     node tests/page.mjs
//
// The game itself is tested in Rust. This is about what only a browser can
// show: that the page starts without a word on the console, that it plays by
// touch and by key, that what it stores is still there after a reload, that a
// photograph of a run can be kept, that it plays on without a network, and
// that a browser too old for it says so in words. It needs Playwright and its
// Chromium.
import assert from 'node:assert/strict';
import { readFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { serve } from '../tools/serve.mjs';

const { chromium } = createRequire('/')('playwright');
const PHONE = { viewport: { width: 390, height: 844 }, deviceScaleFactor: 3, hasTouch: true, isMobile: true };
const DESKTOP = { viewport: { width: 1280, height: 800 } };
/** Places on a phone's screen: the left wing, and the button that pauses. */
const LEFT_WING = [96, 736];
const PAUSE = [365, 26];

const { address, close } = await serve();
const browser = await chromium.launch();

/** A visit to the game with `check`, which fails if the page has said anything on its console. */
async function visit(name, device, check) {
  const context = await browser.newContext(device);
  const page = await context.newPage();
  const said = [];
  page.on('console', (message) => said.push(message.text()));
  page.on('pageerror', (error) => said.push(String(error)));
  await check(page, context);
  assert.deepEqual(said, [], `${name}: the console is quiet`);
  await context.close();
  console.log(`ok  ${name}`);
}

/** Opens the game and waits until it is up: the title, or at the desk the run that waits, has been announced. */
async function open(page, path) {
  await page.goto(address + path);
  await announced(page, 'STRUTHIO');
  assert.ok(await page.locator('#trouble').isHidden());
}

/** Waits until the game has announced a screen by this name. */
const announced = (page, name) =>
  page.waitForFunction((start) => document.getElementById('spoken').textContent.startsWith(start), name, { timeout: 20_000 });

const stored = (page) => page.evaluate(() => Object.keys(localStorage).sort());

try {
  await Promise.all([
    visit('a phone plays by touch, and the run is still there after a reload', PHONE, async (page) => {
      await open(page, '/');
      await page.touchscreen.tap(195, 731); // START
      await page.waitForTimeout(500);
      for (let beat = 0; beat < 6; beat++) await page.touchscreen.tap(...LEFT_WING);
      await page.touchscreen.tap(...PAUSE);
      await announced(page, 'PAUSED');
      assert.ok((await stored(page)).includes('struthio.arcade.v1.run.active'));
      await open(page, '/');
      await page.touchscreen.tap(195, 731); // CONTINUE
      await page.waitForTimeout(500);
      await page.touchscreen.tap(...PAUSE);
      await announced(page, 'PAUSED');
    }),

    visit('a desktop plays by key, and the desk opens on a run that waits', DESKTOP, async (page) => {
      await open(page, '/');
      await page.keyboard.press('Enter');
      await page.waitForTimeout(300);
      await page.keyboard.press('Escape');
      await announced(page, 'PAUSED');
      await open(page, '/?desk');
      await page.keyboard.press('ArrowUp');
      await page.waitForTimeout(300);
      await page.keyboard.press('Escape');
      await announced(page, 'PAUSED');
      assert.ok((await stored(page)).includes('struthio.arcade.v1.desk.run.active'));
    }),

    visit('a photograph of a run is a picture on the disk', DESKTOP, async (page) => {
      await open(page, '/');
      await page.keyboard.press('Enter');
      await page.waitForTimeout(5500); // a run shorter than five seconds is not worth one
      await page.keyboard.press('Escape');
      await announced(page, 'PAUSED');
      for (const key of ['ArrowUp', 'Enter']) await page.keyboard.press(key, { delay: 50 }); // END RUN
      await announced(page, 'GAME OVER');
      await page.waitForTimeout(500);
      for (const key of ['ArrowDown', 'Enter']) await page.keyboard.press(key, { delay: 50 }); // PHOTO
      await announced(page, 'FLIGHT PHOTO');
      await page.waitForTimeout(4500);
      const [picture] = await Promise.all([page.waitForEvent('download'), page.keyboard.press('Enter', { delay: 50 })]);
      assert.match(picture.suggestedFilename(), /^struthio-\d{4}-\d\d-\d\d-\d+\.png$/);
      const file = await readFile(await picture.path());
      assert.deepEqual([file.readUInt32BE(16), file.readUInt32BE(20)], [1080, 1918]);
    }),

    visit('the game plays without a network, and clears away the copy of an older version', PHONE, async (page, context) => {
      await page.goto(`${address}/manifest.webmanifest`);
      await page.evaluate(() => caches.open('struthio-arcade-of-old'));
      await open(page, '/');
      await page.waitForFunction(() => navigator.serviceWorker.controller);
      const [version, ...others] = await page.evaluate(() => caches.keys());
      assert.match(version, /^struthio-arcade-\d+$/);
      assert.deepEqual(others, []);
      await context.setOffline(true);
      for (const path of ['/', '/?desk']) await open(page, path);
      const music = await page.evaluate(() => fetch('./assets/audio/tarmac-at-midnight-loop.mp3').then((reply) => reply.ok));
      assert.ok(music);
    }),

    visit('a browser too old to play is told so, and offered another try', DESKTOP, async (page) => {
      await page.addInitScript(() => { WebAssembly.validate = () => false; });
      await page.goto(address);
      await page.locator('#trouble-again').waitFor();
      assert.match(await page.locator('#trouble-words').textContent(), /too old/);
    }),
  ]);
} finally {
  await browser.close();
  close();
}
