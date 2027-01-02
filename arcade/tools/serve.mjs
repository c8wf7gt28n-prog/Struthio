// STRUTHIO: serves the game from this folder, as a web host would.
//
//     node tools/serve.mjs [port]
//
// Then open the address it prints. The page needs a server: browsers load
// neither modules nor WebAssembly from a file opened by hand.
import { createServer } from 'node:http';
import { readFile } from 'node:fs/promises';
import { extname, join, normalize, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';

const ARCADE = resolve(fileURLToPath(import.meta.url), '../..');
const KINDS = {
  '.html': 'text/html',
  '.txt': 'text/plain',
  '.js': 'text/javascript',
  '.json': 'application/json',
  '.webmanifest': 'application/manifest+json',
  '.wasm': 'application/wasm',
  '.mp3': 'audio/mpeg',
  '.png': 'image/png',
  '.jpg': 'image/jpeg',
};

/**
 * Serves the game on localhost until the server is closed.
 *
 * port     0 for any that is free
 * instead  files to serve in place of the game's own, by their path: { '/struthio.wasm': 'another.wasm' }
 * headers  headers to send with every file, besides its kind
 */
export async function serve({ port = 0, instead = {}, headers = {} } = {}) {
  const server = createServer(async (request, reply) => {
    const path = normalize(decodeURIComponent(new URL(request.url, 'http://localhost').pathname));
    const file = instead[path] ?? join(ARCADE, path.endsWith('/') ? `${path}index.html` : path);
    try {
      const body = await readFile(file);
      reply.writeHead(200, { 'Content-Type': KINDS[extname(file)] ?? 'application/octet-stream', 'Cache-Control': 'no-store', ...headers });
      reply.end(body);
    } catch {
      reply.writeHead(404).end();
    }
  });
  await new Promise((listening) => server.listen(port, '127.0.0.1', listening));
  return { address: `http://127.0.0.1:${server.address().port}`, close: () => server.close() };
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const { address } = await serve({ port: Number(process.argv[2] ?? 8000) });
  console.log(`${address}/`);
}
