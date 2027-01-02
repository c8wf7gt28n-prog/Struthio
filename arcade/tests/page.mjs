// STRUTHIO: the page, tested in a real browser.
//
//     node tests/page.mjs
//
// The game itself is tested in Rust. This is about what only a browser can
// show: that the page starts without a word on the console, that the box it
// shows meanwhile is where the game draws it, that the sky goes on above the
// picture beside a phone's camera, that it plays by touch and by key and is
// heard, that what it stores is still there after a reload and is not undone
// by another tab, that a photograph of a run can be kept, that all this works
// inside another page too, that it plays on without a network and without a
// host, and that a browser too old for it, a script that does not come, or a
// game that has stopped, is told of in words; and that docs, which GitHub Pages
// can serve, holds the same page. It needs Playwright and its Chromium.
import assert from 'node:assert/strict';
import { mkdtemp, readFile, writeFile } from 'node:fs/promises';
import { createRequire } from 'node:module';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { serve } from '../tools/serve.mjs';

const { chromium } = createRequire('/')('playwright');
const PHONE = { viewport: { width: 390, height: 844 }, deviceScaleFactor: 3, hasTouch: true, isMobile: true };
const DESKTOP = { viewport: { width: 1280, height: 800 } };
/** Places on a phone's screen: the title's first choice, the left wing, and the button that pauses. */
const FIRST_CHOICE = [195, 731];
const LEFT_WING = [96, 736];
const PAUSE = [365, 26];
/** So many visits at a time: each is a whole game, and one machine draws them all. */
const VISITS_AT_ONCE = 4;

const { address, close } = await serve();
const browser = await chromium.launch();

/** In every page, `turn('hidden')` is the player turning to another tab, and `turn('visible')` coming back. */
const canTurn = () => {
  window.turn = (state) => {
    Object.defineProperty(document, 'visibilityState', { get: () => state, configurable: true });
    document.dispatchEvent(new Event('visibilitychange'));
  };
};

/** In every page, `sounds` holds all that the game has begun to play and has not called off. */
const canListen = () => {
  window.sounds = new Set();
  const { start, stop } = AudioBufferSourceNode.prototype;
  AudioBufferSourceNode.prototype.start = function () {
    window.sounds.add(this);
    start.call(this);
  };
  AudioBufferSourceNode.prototype.stop = function (...when) {
    window.sounds.delete(this);
    stop.apply(this, when);
  };
};

let visits = 0;

/** A visit to the game with `check`, which fails if the page has said anything on its console but `words`. */
async function visit(name, device, check, words = []) {
  while (visits === VISITS_AT_ONCE) await new Promise((done) => setTimeout(done, 100));
  visits += 1;
  const context = await browser.newContext(device);
  await context.addInitScript(canTurn);
  await context.addInitScript(canListen);
  const page = await context.newPage();
  const said = [];
  page.on('console', (message) => said.push(message.text()));
  page.on('pageerror', (error) => said.push(String(error)));
  await check(page, context);
  assert.deepEqual(said, words, `${name}: what the console says`);
  await context.close();
  visits -= 1;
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

/** Flies the run that has begun, ends it, and has it photographed. `view` holds the game: the page or a frame in it. */
async function photographTheRun(page, view = page) {
  const press = async (...keys) => {
    for (const key of keys) await page.keyboard.press(key, { delay: 50 });
  };
  await page.waitForTimeout(5500); // a run shorter than five seconds is not worth one
  await press('Escape');
  await announced(view, 'PAUSED');
  await press('ArrowUp', 'Enter'); // END RUN
  await announced(view, 'GAME OVER');
  await page.waitForTimeout(500);
  await press('ArrowDown', 'Enter'); // PHOTO
  await announced(view, 'FLIGHT PHOTO');
  await page.waitForTimeout(4500);
}

/** The two files that name their version, with an older one in them: for each path of the site, where its file lies. */
async function olderSite() {
  const folder = await mkdtemp(join(tmpdir(), 'struthio-'));
  const files = {};
  for (const [path, name] of [['/', 'index.html'], ['/sw.js', 'sw.js']]) {
    const file = await readFile(new URL(`../${name}`, import.meta.url), 'utf8');
    files[path] = join(folder, name);
    await writeFile(files[path], file.replaceAll(/\d{8,10}/g, '1982'));
  }
  return files;
}

const stored = (page) => page.evaluate(() => Object.keys(localStorage).sort());

/** Before there is a game, the page shows its box out of focus: just where the game then draws it, in a room of any shape. */
async function theBoxComesIntoFocusWhereItIs(page, rooms) {
  const place = (id) => page.locator(id).evaluate((element) => {
    const { x, y, width, height } = element.getBoundingClientRect();
    return [x, y, width, height];
  });
  for (const [width, height] of rooms) {
    await page.setViewportSize({ width, height });
    await open(page, '/');
    const [waking, game] = [await place('#waking'), await place('#game')];
    const away = Math.max(...waking.map((side, n) => Math.abs(side - game[n])));
    assert.ok(away <= 1, `in a room ${width} by ${height} the box is at ${waking} and the game at ${game}`);
  }
}

/** docs holds the whole site once more, for GitHub Pages: tools/build.sh keeps the two alike. */
async function theCopyIsTheSame() {
  for (const name of ['index.html', 'licences.txt', 'manifest.webmanifest', 'struthio.js', 'struthio.wasm', 'sw.js']) {
    const [here, there] = await Promise.all(['../', '../../docs/'].map((folder) => readFile(new URL(folder + name, import.meta.url))));
    assert.ok(here.equals(there), `docs/${name} is of another build: run tools/build.sh`);
  }
  console.log('ok  docs holds the same page');
}

try {
  await theCopyIsTheSame();
  await Promise.all([
    visit('a phone plays by touch, and the run is still there after a reload', PHONE, async (page) => {
      await open(page, '/');
      await page.touchscreen.tap(...FIRST_CHOICE); // START
      await page.waitForTimeout(500);
      for (let beat = 0; beat < 6; beat++) await page.touchscreen.tap(...LEFT_WING);
      await page.touchscreen.tap(...PAUSE);
      await announced(page, 'PAUSED');
      assert.ok((await stored(page)).includes('struthio.arcade.v1.run.active'));
      await open(page, '/');
      await page.touchscreen.tap(...FIRST_CHOICE); // CONTINUE
      await announced(page, 'PAUSED');
    }),

    visit('sound is asked for as the finger is lifted, for a phone allows none before', PHONE, async (page) => {
      await page.addInitScript(() => {
        window.askedOn = [];
        Object.defineProperty(BaseAudioContext.prototype, 'state', { get: () => 'suspended' });
        AudioContext.prototype.resume = async () => { window.askedOn.push(window.event.type); };
      });
      await open(page, '/');
      await page.touchscreen.tap(...FIRST_CHOICE);
      assert.ok((await page.evaluate(() => window.askedOn)).includes('touchend'));
    }),

    visit('what nobody can hear while the phone rings is not heard later', PHONE, async (page) => {
      await open(page, '/');
      await page.touchscreen.tap(...FIRST_CHOICE); // START
      await page.waitForFunction(() => window.sounds.size > 0);
      await page.evaluate(async () => {
        const [{ context }] = window.sounds;
        context.resume = async () => {};
        await context.suspend();
        window.sounds.clear();
      });
      await page.touchscreen.tap(...LEFT_WING);
      await page.waitForFunction(() => window.sounds.size > 0);
      await page.waitForFunction(() => window.sounds.size === 0);
    }),

    visit('a player who has only a controller hears the game', DESKTOP, async (page) => {
      await page.addInitScript(() => {
        const start = { pressed: false };
        const pad = { index: 0, connected: true, mapping: 'standard', axes: [], buttons: [start] };
        navigator.getGamepads = () => [pad];
        window.pressStart = () => { start.pressed = true; };
      });
      await open(page, '/');
      await page.evaluate(() => window.pressStart());
      await page.waitForFunction(() => window.sounds.size > 0);
    }),

    visit('a run begun while the music of the last one fades goes on with it', DESKTOP, async (page) => {
      const press = async (...keys) => {
        for (const key of keys) await page.keyboard.press(key, { delay: 30 });
      };
      await open(page, '/');
      await press('Enter'); // START
      await page.waitForFunction(() => [...window.sounds].some(({ loop }) => loop));
      await press('Escape');
      await announced(page, 'PAUSED');
      await page.evaluate(() => { window.before = [...window.sounds]; });
      await press('ArrowUp', 'Enter'); // END RUN
      await announced(page, 'GAME OVER');
      await page.waitForTimeout(600);
      await press('ArrowDown', 'ArrowRight', 'Enter'); // TITLE
      await announced(page, 'STRUTHIO');
      await press('Enter'); // START
      await page.waitForTimeout(1500);
      const areOld = await page.evaluate(() =>
        [...window.sounds].filter(({ loop }) => loop).map((music) => window.before.includes(music)));
      assert.deepEqual(areOld, [true]);
    }),

    visit('the music begins as bright as it was recorded', DESKTOP, async (page) => {
      await page.addInitScript(() => {
        window.BiquadFilterNode = class extends BiquadFilterNode {
          constructor(...given) {
            super(...given);
            window.standsAt = this.frequency.value;
          }
        };
      });
      await open(page, '/');
      await page.keyboard.press('Enter');
      assert.equal(await page.evaluate(() => window.standsAt), 20_000);
    }),

    visit('a phone with no room left says that the run is not saved', PHONE, async (page) => {
      await page.addInitScript(() => {
        Storage.prototype.setItem = () => { throw new DOMException('no room', 'QuotaExceededError'); };
      });
      await open(page, '/');
      await page.touchscreen.tap(...FIRST_CHOICE); // START
      await page.waitForTimeout(500);
      await page.touchscreen.tap(...PAUSE);
      await page.waitForFunction(() => /^PAUSED.+NOT SAVED/.test(document.getElementById('spoken').textContent));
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

    visit('on a phone the box comes into focus where it is', PHONE, (page) =>
      theBoxComesIntoFocusWhereItIs(page, [[390, 844], [393, 659], [360, 900], [844, 390]])),

    visit('the picture reaches the foot of a phone, and beside its camera the sky goes on', PHONE, async (page, context) => {
      await open(page, '/');
      const phone = await context.newCDPSession(page);
      await phone.send('Emulation.setSafeAreaInsetsOverride', { insets: { top: 59, bottom: 34 } });
      await page.waitForTimeout(500);
      const [sky, game] = await page.evaluate(() => ['sky', 'game'].map((id) => {
        const canvas = document.getElementById(id);
        const { left, top, right, bottom } = canvas.getBoundingClientRect();
        return { left, top, right, bottom, row: [...canvas.getContext('2d').getImageData(0, 0, canvas.width, 1).data] };
      }));
      assert.ok(game.top >= 59 && game.top < 60, `the picture begins at ${game.top}`);
      assert.ok(Math.abs(game.bottom - PHONE.viewport.height) <= 1, `the picture ends at ${game.bottom}`);
      assert.ok(game.left < 1 && game.right > PHONE.viewport.width - 1, `its sides are at ${game.left} and ${game.right}`);
      assert.deepEqual([sky.left, sky.top, sky.right, sky.bottom], [game.left, 0, game.right, game.top]);
      assert.deepEqual(sky.row, game.row);
    }),

    visit('on a desktop the box comes into focus where it is', DESKTOP, (page) =>
      theBoxComesIntoFocusWhereItIs(page, [[1280, 800], [700, 1100]])),

    visit('a photograph of a run is a picture on the disk', DESKTOP, async (page) => {
      await open(page, '/');
      await page.keyboard.press('Enter');
      await photographTheRun(page);
      const [picture] = await Promise.all([page.waitForEvent('download'), page.keyboard.press('Enter', { delay: 50 })]);
      assert.match(picture.suggestedFilename(), /^struthio-\d{4}-\d\d-\d\d-\d+\.png$/);
      const file = await readFile(await picture.path());
      assert.deepEqual([file.readUInt32BE(16), file.readUInt32BE(20)], [1080, 1919]);
    }),

    visit('inside another page a click gives the game the keyboard, and that page keeps its pictures', DESKTOP, async (page) => {
      await page.addInitScript(() => {
        window.pictureKeeper = Promise.resolve(async (file) => { window.kept = file.name; });
      });
      const body = '<body style="margin:0"><iframe src="/" style="border:0;width:100vw;height:100vh"></iframe>';
      await page.route('**/around', (route) => route.fulfill({ contentType: 'text/html', body }));
      await page.goto(`${address}/around`);
      const game = page.frames()[1];
      await announced(game, 'STRUTHIO');
      await page.mouse.click(640, 300); // on the painting, where there is no button
      await page.keyboard.press('Enter');
      await photographTheRun(page, game);
      await page.keyboard.press('Enter', { delay: 50 }); // SAVE PICTURE
      await game.waitForFunction(() => window.kept);
      assert.match(await game.evaluate(() => window.kept), /^struthio-.+\.png$/);
    }),

    visit('a tab begins afresh if the game was played in another meanwhile', DESKTOP, async (page) => {
      await open(page, '/');
      await page.evaluate(() => { window.isOld = true; window.turn('hidden'); window.turn('visible'); });
      await page.waitForTimeout(500);
      assert.ok(await page.evaluate(() => window.isOld), 'nothing was stored meanwhile');
      await page.evaluate(() => {
        window.turn('hidden');
        localStorage.setItem('struthio.arcade.v1.settings', '{"sound":3}'); // as another tab may
        window.turn('visible');
      });
      await page.waitForFunction(() => !window.isOld);
      await announced(page, 'STRUTHIO');
    }),

    visit('a page that may not ask for controllers plays without them', DESKTOP, async (page) => {
      await page.route(`${address}/`, async (route) => {
        const response = await route.fetch();
        const headers = { ...response.headers(), 'Permissions-Policy': 'gamepad=()' };
        await route.fulfill({ response, headers });
      });
      await open(page, '/');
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

    visit('the copy is played if the host has no page any more, or only the beginning of one', PHONE, async (page, context) => {
      await open(page, '/');
      await page.waitForFunction(() => navigator.serviceWorker.controller);
      const [worker] = context.serviceWorkers();
      for (const reply of [
        () => new Response('Nothing here.', { status: 404 }),
        () => new Response(new ReadableStream({ pull: (rest) => rest.error('The line is cut.') })),
      ]) {
        await worker.evaluate(`self.fetch = async () => (${reply})()`);
        for (const path of ['/', '/?desk', '/index.html']) await open(page, path);
      }
    }),

    visit('the licences go with the page, and are there without a network too', DESKTOP, async (page, context) => {
      await open(page, '/');
      await page.waitForFunction(() => navigator.serviceWorker.controller);
      await context.setOffline(true);
      await page.goto(await page.evaluate(() => document.querySelector('link[rel=license]').href));
      assert.match(await page.textContent('body'), /^STRUTHIO: WHAT OTHERS WROTE/);
    }),

    visit('an update takes the place of the copy only when all of it is there', PHONE, async (page, context) => {
      const older = await olderSite();
      const host = await serve({ instead: older });
      await page.goto(`${host.address}/`);
      await page.waitForFunction(() => navigator.serviceWorker.controller);
      delete older['/sw.js']; // the host has the new worker by now, but not the new page
      await page.evaluate(async () => {
        const registration = await navigator.serviceWorker.ready;
        await registration.update();
        while (registration.installing || registration.waiting) await new Promise((done) => setTimeout(done, 100));
      });
      await context.setOffline(true);
      await page.reload();
      await announced(page, 'STRUTHIO');
      host.close();
    }),

    visit('a browser too old to play is told so, and offered another try', DESKTOP, async (page) => {
      await page.addInitScript(() => { WebAssembly.validate = () => false; });
      await page.goto(address);
      await page.locator('#trouble button').waitFor();
      assert.match(await page.locator('#trouble-words').textContent(), /too old/);
    }),

    visit('a page whose script does not come, or is not understood, says so, and a finger tries again', PHONE, async (page) => {
      for (const reply of [
        (route) => route.abort(),
        (route) => route.fulfill({ contentType: 'text/javascript', body: 'words of ten years later' }),
      ]) {
        await page.route('**/struthio.js*', reply, { times: 1 });
        await page.goto(address);
        await page.locator('#trouble button').waitFor();
        assert.match(await page.locator('#trouble-words').textContent(), /could not be fetched.+too old/s);
      }
      await page.locator('#trouble button').tap();
      await announced(page, 'STRUTHIO');
    }, ['Failed to load resource: net::ERR_FAILED']),

    visit('a game that has stopped goes on saying why, and a finger tries again', PHONE, async (page) => {
      await page.addInitScript(() => {
        // Once `stopNow` is set, the game is asked for more room than there is.
        const { instantiate } = WebAssembly;
        WebAssembly.instantiate = async (code) => {
          const game = (await instantiate(code)).instance.exports;
          const struthio_inbox = (length) => game.struthio_inbox(window.stopNow ? -1 : length);
          return { instance: { exports: { ...game, struthio_inbox } } };
        };
      });
      for (const stop of [
        () => { window.stopNow = true; }, // in the next frame
        () => { window.stopNow = true; window.turn('hidden'); }, // before it
      ]) {
        await open(page, '/');
        await page.evaluate(stop);
        await page.locator('#trouble button').waitFor();
        await page.evaluate(() => window.turn('hidden'));
        await page.waitForTimeout(100);
        assert.match(await page.locator('#trouble-words').textContent(), /capacity overflow/);
        await page.locator('#trouble button').tap();
        await page.waitForFunction(() => !window.stopNow);
      }
      await announced(page, 'STRUTHIO');
    }),
  ]);
} finally {
  await browser.close();
  close();
}
