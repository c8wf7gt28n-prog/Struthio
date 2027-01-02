// STRUTHIO without a network.
//
// This service worker keeps a copy of the game, all of it of one version, and
// answers with that when the network does not. The page names its script, and
// the script its module, with the version in the address (?v=...), so no page
// can ever run the code of another version. tools/build.sh works the version
// out from the files and writes it here and into index.html.
const VERSION = '2956431288';
/** Every copy's name begins so, whatever its version. */
const COPIES = 'struthio-arcade-';
const COPY = COPIES + VERSION;
const FILES = [
  './',
  `./struthio.js?v=${VERSION}`,
  `./struthio.wasm?v=${VERSION}`,
  './manifest.webmanifest',
  './licences.txt',
  './assets/audio/tarmac-at-midnight-loop.mp3',
  './assets/icons/apple-touch-icon.png',
  './assets/icons/icon-192.png',
  './assets/icons/icon-512.png',
  './assets/icons/icon-maskable-512.png',
];
/** How long the network is waited for before the page comes from the copy. */
const PATIENCE_MS = 4000;

self.addEventListener('install', (event) => event.waitUntil(keepAll()));
self.addEventListener('activate', (event) => event.waitUntil(takeOver()));
self.addEventListener('fetch', (event) => {
  const { request } = event;
  const isOurs = new URL(request.url).origin === location.origin;
  if (request.method !== 'GET' || !isOurs) return;
  const answer = request.mode === 'navigate' ? page : file;
  event.respondWith(answer(request));
});

/**
 * For some minutes after an update a host may still give out the page of an
 * older version, which names files that are not in this copy. Then the older
 * copy stays in use, and the next visit tries again.
 */
async function keepAll() {
  const copy = await caches.open(COPY);
  await Promise.all(FILES.map((address) => keep(copy, address)));
  const start = await kept('./');
  if (!(await start.text()).includes(`?v=${VERSION}`)) {
    throw new Error('The host still gives out an older page.');
  }
  await self.skipWaiting();
}

async function keep(copy, address) {
  const reply = await fetch(address, { cache: 'no-cache' });
  if (!reply.ok) throw new Error(`${address} cannot be kept: ${reply.status}`);
  await copy.put(address, direct(reply));
}

/** No browser takes a page from a service worker if a redirect led to it. */
function direct(reply) {
  return reply.redirected ? new Response(reply.body, reply) : reply;
}

/** Forgets the copies of other versions. */
async function takeOver() {
  const copies = await caches.keys();
  const old = copies.filter((name) => name.startsWith(COPIES) && name !== COPY);
  await Promise.all(old.map((name) => caches.delete(name)));
  await self.clients.claim();
}

/**
 * A page comes from the network, so that everybody plays the newest version. It
 * comes from the copy if the host has none any more, if the line is cut, or if
 * it is late. So do the licences, which are visited as a page is.
 */
async function page(request) {
  // What follows a ? is for the game, and index.html is another name of ./
  const { pathname } = new URL(request.url);
  const copy = await kept(pathname.replace(/index\.html$/, ''));
  if (!copy) return fetch(request);
  const late = new Promise((done) => setTimeout(done, PATIENCE_MS, copy));
  return Promise.race([wholePage(request), late]).catch(() => copy);
}

/** From the first byte to the last, or an error. */
async function wholePage(request) {
  const reply = await fetch(request);
  // From 400 on, a status says that what is sent is not the page.
  if (reply.status >= 400) throw new Error(`The host says ${reply.status}.`);
  await reply.clone().blob();
  return reply;
}

/** All else comes from the copy, where everything is of one version. */
async function file(request) {
  return (await kept(request)) ?? fetch(request);
}

async function kept(what) {
  const copy = await caches.open(COPY);
  return copy.match(what);
}
