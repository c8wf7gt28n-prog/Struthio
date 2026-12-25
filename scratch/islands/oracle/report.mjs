const ROOT = process.argv[2];
const { plate, masters, content, layout, islandGeometry, bakeIslandLayout, T } = await import('./layout.mjs');
console.log('MASTERS (after lip fit)');
for (const m of masters) console.log(m.id, 'x', m.x, 'y', m.y, 'w', m.w, 'h', m.h, 'capTop', m.capTop, 'topDecor', m.topDecor, 'box', JSON.stringify(m.box), 'trimL', m.x - m.box.x, 'trimR', m.box.x + m.box.w - (m.x + m.w), 'signal', m.signalRects.length);
console.log('ISLANDS');
let i = 0, bytes = 0;
for (const pl of T.TOWER_PLATFORMS) {
  const plan = layout.get(pl.id);
  const g = islandGeometry(plan, pl.rect[2]);
  bytes += g.W * (g.H + g.decorH) * 4;
  console.log(i++, pl.id, 'master', plan.id, 'mirror', plan.mirror, 'seed', plan.seed, 'clear', plan.clearance, 'natural', plan.naturalDepth.toFixed(3), 'depth', plan.depth.toFixed(3), 'W', g.W, 'H', g.H, 'capH', g.capH, 'decorH', g.decorH, plan.depth < plan.naturalDepth ? 'CLIPPED' : '');
}
console.log('bytes', bytes);
// the bake
const ATLAS = 2048;
const surface = { w: ATLAS, h: ATLAS, p: new Uint8Array(ATLAS * ATLAS * 4) };
for (let y = 0; y < plate.h; y++) surface.p.set(plate.p.subarray(y * plate.w * 4, (y + 1) * plate.w * 4), ((1280 + y) * ATLAS + 0) * 4);
const slots = bakeIslandLayout(layout, T.TOWER_PLATFORMS, surface, [0, 1280], [0, 0, 1024, 768]);
console.log('baked', slots.size, 'unique', new Set(slots.values()).size, 'of', T.TOWER_PLATFORMS.length);
const missing = T.TOWER_PLATFORMS.filter((p) => !slots.has(p.id)).map((p) => p.id);
console.log('not baked', missing.join(' '));
