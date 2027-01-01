// STRUTHIO without a network.
//
// This service worker keeps a copy of the game, all of it of one version, and
// answers with that when the network does not. The page names its script, and
// the script its module, with the version in the address (?v=...), so no page
// can ever run the code of another version. tools/build.sh works the version
// out from the files and writes it here and into index.html.
const VERSION = '1698149023';
const COPY = `struthio-arcade-${VERSION}`;
const FILES = [
  './',
  `./struthio.js?v=${VERSION}`,
  `./struthio.wasm?v=${VERSION}`,
  './manifest.webmanifest',
  './assets/audio/tarmac-at-midnight-loop.mp3',
  './assets/icons/apple-touch-icon.png',
  './assets/icons/icon-192.png',
  './assets/icons/icon-512.png',
  './assets/icons/icon-maskable-512.png',
];
/** How long a slow network is waited for before the copy of the page is shown. */
const PATIENCE_MS = 4000;

self.addEventListener('install', (event) => event.waitUntil(keepAll()));
self.addEventListener('activate', (event) => event.waitUntil(takeOver()));
self.addEventListener('fetch', (event) => {
  const { request } = event;
  if (request.method !== 'GET' || new URL(request.url).origin !== location.origin) return;
  event.respondWith(request.mode === 'navigate' ? page(request) : file(request));
});

async function keepAll() {
  const copy = await caches.open(COPY);
  await Promise.all(FILES.map(async (address) => {
    const reply = await fetch(address, { cache: 'no-cache' });
    if (!reply.ok) throw new Error(`${address} cannot be kept: ${reply.status}`);
    await copy.put(address, direct(reply));
  }));
  await self.skipWaiting();
}

/** Forgets the copies of older versions, the first of which was the game before this one. */
async function takeOver() {
  const others = (await caches.keys()).filter((name) => name.startsWith('struthio-arcade-') && name !== COPY);
  await Promise.all(others.map((name) => caches.delete(name)));
  await self.clients.claim();
}

/** The page comes from the network, so that everyone plays the newest version, or else from the copy. */
async function page(request) {
  const late = new Promise((resolve) => setTimeout(resolve, PATIENCE_MS));
  const reply = await Promise.race([fetch(request), late]).catch(() => undefined);
  return reply && reply.status < 500 ? reply : kept('./');
}

async function file(request) {
  return (await kept(request)) ?? fetch(request);
}

async function kept(what) {
  const copy = await caches.open(COPY);
  return copy.match(what);
}

/** Safari refuses a page from a service worker if a redirect led to it, as some hosts do. */
function direct(reply) {
  return reply.redirected ? new Response(reply.body, { status: reply.status, headers: reply.headers }) : reply;
}
