// Oracle: runs the old game's island layout and bake under node.
import fs from 'node:fs';
const ROOT = process.argv[2];
const { measureIslands, buildIslandLayout, bakeIslandLayout, islandGeometry } = await import(ROOT + '/src/render/islands.mjs');
const T = await import(ROOT + '/src/sim/tower.mjs');
const raw = new Uint8Array(fs.readFileSync(new URL('./islands.rgba', import.meta.url)));
// what a 2D canvas hands back: premultiplied storage, read back straight
const p = new Uint8Array(raw.length);
for (let i = 0; i < raw.length; i += 4) {
  const a = raw[i + 3];
  for (let c = 0; c < 3; c++) {
    const pm = Math.floor((raw[i + c] * a + 127) / 255);
    p[i + c] = a === 0 ? 0 : a === 255 ? pm : Math.min(255, Math.floor((pm * 255 + (a >> 1)) / a));
  }
  p[i + 3] = a;
}
const plate = { w: 1920, h: 480, p };
const metadata = JSON.parse(fs.readFileSync(ROOT + '/assets/art/islands.json', 'utf8'));
const masters = measureIslands(plate, metadata);
const content = { platforms: T.TOWER_PLATFORMS, contentId: 'TOWER', hazard: T.TOWER_HAZARD };
const layout = buildIslandLayout(content, masters, 2);
export { plate, masters, content, layout, islandGeometry, bakeIslandLayout, T, metadata, raw };
