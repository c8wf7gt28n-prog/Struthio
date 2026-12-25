use std::time::Instant;

const W: usize = 768;
const H: usize = 1152;

fn median(mut times: Vec<f64>) -> f64 {
    times.sort_by(|a, b| a.partial_cmp(b).unwrap());
    times[times.len() / 2]
}

fn bench(name: &str, mut f: impl FnMut()) {
    for _ in 0..5 {
        f();
    }
    let mut times = Vec::new();
    for _ in 0..61 {
        let t = Instant::now();
        f();
        times.push(t.elapsed().as_secs_f64() * 1e3);
    }
    println!("{name:40} {:.3} ms", median(times));
}

fn rng(state: &mut u32) -> u32 {
    let mut x = *state;
    x ^= x << 13;
    x ^= x >> 17;
    x ^= x << 5;
    *state = x;
    x
}

// ---- LUT pass, packed
fn lut_packed(src: &[u32], dst: &mut [u32], lr: &[u32; 256], lg: &[u32; 256], lb: &[u32; 256]) {
    for (d, &s) in dst.iter_mut().zip(src) {
        *d = lr[(s & 255) as usize] | lg[(s >> 8 & 255) as usize] | lb[(s >> 16 & 255) as usize];
    }
}

fn lut_packed_bytes(src: &[u32], dst: &mut [u32], lut: &[[u8; 256]; 3]) {
    for (d, &s) in dst.iter_mut().zip(src) {
        let [r, g, b, _] = s.to_le_bytes();
        *d = u32::from_le_bytes([lut[0][r as usize], lut[1][g as usize], lut[2][b as usize], 255]);
    }
}

// ---- LUT pass, planar out
fn lut_planar(src: &[u32], r: &mut [u8], g: &mut [u8], b: &mut [u8], lut: &[[u8; 256]; 3]) {
    for (((&s, r), g), b) in src.iter().zip(r.iter_mut()).zip(g.iter_mut()).zip(b.iter_mut()) {
        let [sr, sg, sb, _] = s.to_le_bytes();
        *r = lut[0][sr as usize];
        *g = lut[1][sg as usize];
        *b = lut[2][sb as usize];
    }
}

// ---- vignette multiply AoS via bytes
fn vignette_aos(row: &mut [u32], factor: &[u8]) {
    for (p, &f) in row.iter_mut().zip(factor) {
        let f = f as u16 + 1;
        let [r, g, b, a] = p.to_le_bytes();
        let m = |c: u8| ((c as u16 * f) >> 8) as u8;
        *p = u32::from_le_bytes([m(r), m(g), m(b), a]);
    }
}

// ---- blue cone math, planar u8
#[inline(always)]
fn half(x: u8) -> u8 {
    // (x + 1) >> 1 without overflow: pavgb with zero
    ((x as u16 + 1) >> 1) as u8
}

fn blue_planar(r: &mut [u8], g: &mut [u8], b: &mut [u8]) {
    for ((r, g), b) in r.iter_mut().zip(g.iter_mut()).zip(b.iter_mut()) {
        let (cr, cg, cb) = (*r, *g, *b);
        let v = cr.max(cg).max(cb);
        let n = cr.min(cg).min(cb);
        let d = v - n;
        let t = cg.saturating_sub(cb);
        let h1 = d.saturating_sub(t.saturating_add(t).saturating_add(t));
        let e = cg.saturating_sub(cr);
        let e2 = e.saturating_add(e);
        let h2 = e2.saturating_add(e2);
        let s1 = d.saturating_sub(v >> 3);
        let hs = s1.saturating_add(s1);
        let k = h1.min(h2).min(hs);
        let pw = e.min(k);
        let delta = half(k.min(v >> 2));
        let k2 = half(k);
        let k4 = half(k2);
        let k8 = half(k4);
        let k16 = half(k8);
        let pw8 = half(half(half(pw)));
        let vr = (v - cr) >> 4;
        let vg = (v - cg) >> 4;
        let vb = (v - cb) >> 4;
        *r = cr.saturating_add(vr).saturating_add(k4.saturating_add(k8)).saturating_sub(delta);
        *g = cg
            .saturating_add(vg)
            .saturating_add(k2.saturating_add(k16))
            .saturating_sub((pw - pw8).saturating_add(delta));
        *b = cb.saturating_add(vb).saturating_sub(delta);
    }
}

fn vignette_planar(c: &mut [u8], factor: &[u8]) {
    for (c, &f) in c.iter_mut().zip(factor) {
        *c = ((*c as u16 * (f as u16 + 1)) >> 8) as u8;
    }
}

fn interleave(dst: &mut [u32], r: &[u8], g: &[u8], b: &[u8]) {
    for (((d, &r), &g), &b) in dst.iter_mut().zip(r).zip(g).zip(b) {
        *d = u32::from_le_bytes([r, g, b, 255]);
    }
}

fn main() {
    let mut seed = 0x1234_5678u32;
    let src: Vec<u32> = (0..W * H).map(|_| rng(&mut seed) | 0xff00_0000).collect();
    let mut dst = vec![0u32; W * H];
    let mut lut = [[0u8; 256]; 3];
    for c in 0..3 {
        for i in 0..256 {
            let x = i as f32 / 255.0 * 1.8;
            let t = x * (1.0 + x / 2.56) / (1.0 + x);
            lut[c][i] = (t.min(1.0) * 255.0 + 0.5) as u8;
        }
    }
    let lr: [u32; 256] = std::array::from_fn(|i| lut[0][i] as u32 | 0xff00_0000);
    let lg: [u32; 256] = std::array::from_fn(|i| (lut[1][i] as u32) << 8);
    let lb: [u32; 256] = std::array::from_fn(|i| (lut[2][i] as u32) << 16);
    let factor: Vec<u8> = (0..W).map(|x| 230 + (x % 26) as u8).collect();

    bench("memcpy frame", || {
        for (d, s) in dst.chunks_exact_mut(W).zip(src.chunks_exact(W)) {
            d.copy_from_slice(s);
        }
    });
    bench("lut packed u32 tables", || {
        for (d, s) in dst.chunks_exact_mut(W).zip(src.chunks_exact(W)) {
            lut_packed(s, d, &lr, &lg, &lb);
        }
    });
    bench("lut packed byte tables", || {
        for (d, s) in dst.chunks_exact_mut(W).zip(src.chunks_exact(W)) {
            lut_packed_bytes(s, d, &lut);
        }
    });
    bench("lut packed + vignette aos", || {
        for (d, s) in dst.chunks_exact_mut(W).zip(src.chunks_exact(W)) {
            lut_packed(s, d, &lr, &lg, &lb);
            vignette_aos(d, &factor);
        }
    });
    let (mut r, mut g, mut b) = (vec![0u8; W], vec![0u8; W], vec![0u8; W]);
    bench("lut planar + interleave", || {
        for (d, s) in dst.chunks_exact_mut(W).zip(src.chunks_exact(W)) {
            lut_planar(s, &mut r, &mut g, &mut b, &lut);
            interleave(d, &r, &g, &b);
        }
    });
    bench("lut planar + vignette + interleave", || {
        for (d, s) in dst.chunks_exact_mut(W).zip(src.chunks_exact(W)) {
            lut_planar(s, &mut r, &mut g, &mut b, &lut);
            vignette_planar(&mut r, &factor);
            vignette_planar(&mut g, &factor);
            vignette_planar(&mut b, &factor);
            interleave(d, &r, &g, &b);
        }
    });
    bench("lut planar + blue + vig + interleave", || {
        for (d, s) in dst.chunks_exact_mut(W).zip(src.chunks_exact(W)) {
            lut_planar(s, &mut r, &mut g, &mut b, &lut);
            blue_planar(&mut r, &mut g, &mut b);
            vignette_planar(&mut r, &factor);
            vignette_planar(&mut g, &factor);
            vignette_planar(&mut b, &factor);
            interleave(d, &r, &g, &b);
        }
    });
    bench("blue planar only (x1152 rows)", || {
        for _ in 0..H {
            blue_planar(&mut r, &mut g, &mut b);
        }
    });
    bench("vignette planar only x3", || {
        for _ in 0..H {
            vignette_planar(&mut r, &factor);
            vignette_planar(&mut g, &factor);
            vignette_planar(&mut b, &factor);
        }
    });
    bench("interleave only", || {
        for d in dst.chunks_exact_mut(W) {
            interleave(d, &r, &g, &b);
        }
    });
    println!("{}", dst[12345]);
}
