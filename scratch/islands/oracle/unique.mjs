const { layout, islandGeometry, T } = await import('./layout.mjs');
const seen = new Map(); let all = 0;
for (const pl of T.TOWER_PLATFORMS) {
  const plan = layout.get(pl.id), g = islandGeometry(plan, pl.rect[2]);
  const key = `${plan.id}/${plan.mirror ? 1 : 0}/${g.W}x${g.H}+${g.decorH}`;
  const bytes = g.W * (g.H + g.decorH) * 4; all += bytes;
  if (!seen.has(key)) seen.set(key, { bytes, ids: [] });
  seen.get(key).ids.push(pl.id);
}
let unique = 0; for (const v of seen.values()) unique += v.bytes;
console.log('all', all, 'unique', unique, 'count', seen.size);
for (const [k, v] of seen) console.log(k, v.bytes, v.ids.join(','));
