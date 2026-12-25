// Oracle: every island baked by the old game's own resampler (through a copy of
// islands.mjs that also exports its private functions), then coloured by a
// transcription of the shader's islandPalette. Writes one raw file per island:
// premultiplied RGBA at frame size, decoration, cap and body in one piece.
import fs from 'node:fs';
const ROOT = process.argv[2];
const OUT = process.argv[3];
const source = fs.readFileSync(ROOT + '/src/render/islands.mjs', 'utf8') + '\nexport{resampleSlice,areaTaps,lipFit};\n';
fs.writeFileSync(new URL('./islands-open.mjs', import.meta.url), source);
const open = await import('./islands-open.mjs');
const { plate, layout, T } = await import('./layout.mjs');
const CAP_ROWS = 22;
const smooth = (a, b, x) => { const t = Math.min(1, Math.max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t); };
const f = Math.fround;
export function islandPalette([r, g, b]) {
  const mx = Math.max(r, g, b), d = mx - Math.min(r, g, b);
  if (d < 0.0001) return [r, g, b];
  let h;
  if (mx === r) h = (g - b) / d * 60; else if (mx === g) h = ((b - r) / d + 2) * 60; else return [r, g, b];
  const s = d / mx, lit = smooth(0.10, 0.20, mx);
  const wr = smooth(-48, -32, h) * (1 - smooth(20, 32, h)) * smooth(0.28, 0.45, s) * lit;
  const wy = smooth(34, 42, h) * (1 - smooth(66, 76, h)) * smooth(0.25, 0.40, s) * lit;
  h = h * (1 - wr) + 18 * wr - 8 * wy;
  const s2 = s * (1 - 0.14 * wr);
  return [5, 3, 1].map((n) => { const k = (n + (h + 360) / 60) % 6; return mx - mx * s2 * Math.min(1, Math.max(0, Math.min(k, 4 - k))); });
}
export function glowShare([r, g, b]) {
  const red = r > 0.55 && g < 0.40 && r > b * 1.4 ? 1 : 0;
  const core = Math.min(1, Math.max(0, (Math.min(g, b) - r - 0.15) / 0.35)) * (b >= 0.6 ? 1 : 0);
  return Math.max(red, core);
}
const index = [];
let n = 0;
for (const pl of T.TOWER_PLATFORMS) {
  const plan = layout.get(pl.id), m = plan.master, g = open.islandGeometry(plan, pl.rect[2]);
  const W = g.W, tall = g.decorH + g.H;
  const dst = { w: W, h: tall, p: new Uint8Array(W * tall * 4) };
  const capY = m.y + m.capTop;
  open.resampleSlice(dst, 0, 0, W, g.decorH, plate, m.x, m.y, m.w, m.topDecor, plan.mirror);
  open.resampleSlice(dst, 0, g.decorH, W, g.capH, plate, m.x, capY, m.w, CAP_ROWS, plan.mirror);
  open.resampleSlice(dst, 0, g.decorH + g.capH, W, g.H - g.capH, plate, m.x, capY + CAP_ROWS, m.w, m.h - m.capTop - CAP_ROWS, plan.mirror);
  const straight = Buffer.from(dst.p);
  const picture = new Uint8Array(W * tall * 4), glow = new Uint8Array(W * tall * 4);
  for (let i = 0; i < W * tall; i++) {
    const o = i * 4, a = dst.p[o + 3];
    if (!a) continue;
    const c = [dst.p[o] / 255, dst.p[o + 1] / 255, dst.p[o + 2] / 255];
    const c0 = islandPalette(c), share = glowShare(c);
    for (let k = 0; k < 3; k++) {
      picture[o + k] = Math.round(c0[k] * a);
      glow[o + k] = Math.round(c0[k] * share * a);
    }
    picture[o + 3] = a;
    glow[o + 3] = Math.round(share * a);
  }
  fs.writeFileSync(`${OUT}/js_${String(n).padStart(2, '0')}.straight`, straight);
  fs.writeFileSync(`${OUT}/js_${String(n).padStart(2, '0')}.picture`, picture);
  fs.writeFileSync(`${OUT}/js_${String(n).padStart(2, '0')}.glow`, glow);
  index.push({ n, id: pl.id, look: m.id, mirror: plan.mirror, W, H: g.H, capH: g.capH, decorH: g.decorH, lip: [m.x - m.box.x, m.x - m.box.x + m.w], box: [m.box.x, m.y, m.box.w, m.h], capTop: m.capTop });
  n++;
}
fs.writeFileSync(`${OUT}/index.json`, JSON.stringify(index));
console.log('baked', n);
