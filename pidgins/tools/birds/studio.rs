//! A depth-tested, supersampled software renderer. Intersect each primitive
//! only inside its projected bounds and light the visible surfaces afterward.

use super::*;

const EMPTY: f64 = -200.0;

#[derive(Clone, Copy, Debug)]
struct Pixel {
    depth: f64,
    normal: V,
    color: V,
    finish: Finish,
}

impl Default for Pixel {
    fn default() -> Self {
        Self {
            depth: EMPTY,
            normal: V::default(),
            color: V::default(),
            finish: Satin,
        }
    }
}

pub(super) struct Studio {
    ss: usize,
    size: usize,
    pixels: Vec<Pixel>,
    contour: Vec<u8>,
    // The fitted torso uses skew bases for the pins and piping.
    pub fitted: bool,
}

// A quadratic bend carries the jaw from both corners to its tip. March
// inside the proxy ellipsoid, then bisect the first surface crossing.
fn bill_hit(origin: V, ray: V, extent: f64, bend: u8, near: f64) -> Option<(f64, V)> {
    let flex = f64::from(bend) * 0.01;
    let at = |t: f64| {
        let mut p = (origin + ray * t) * 1.48;
        p.y = (p.y - flex * (1.0 - 2.0 * p.z * p.z)) / (1.0 - flex);
        p
    };
    let far = near - extent;
    let mut outer = near;
    for j in 1..=44 {
        let t = near - (near - far) * (f64::from(j) / 44.0);
        let q = at(t);
        if q.dot(q) <= 1.0 {
            let mut inner = t;
            for _ in 0..11 {
                let mid = 0.5 * (outer + inner);
                let p = at(mid);
                if p.dot(p) > 1.0 {
                    outer = mid
                } else {
                    inner = mid
                }
            }
            let hit = 0.5 * (outer + inner);
            let mut slope = at(hit);
            slope.y /= 1.0 - flex;
            slope.z += 4.0 * flex * slope.y * slope.z;
            return Some((hit, slope));
        }
        outer = t;
    }
    None
}

impl Studio {
    pub fn samples(&self) -> usize {
        self.ss
    }
    pub fn new(samples: usize) -> Self {
        let size = 96 * samples;
        Self {
            ss: samples,
            size,
            pixels: vec![Pixel::default(); size * size],
            contour: vec![0; size * size],
            fitted: false,
        }
    }
    pub fn clear(&mut self) {
        self.pixels.fill(Pixel::default());
        self.contour.fill(0);
        self.fitted = false;
    }

    fn range(&self, center: f64, radius: f64) -> std::ops::Range<usize> {
        let ss = self.ss as f64;
        // Float-to-usize casts saturate the lower bound at zero.
        let lo = (ss * (center - radius)) as usize;
        let hi = (ss * (center + radius) + 1.0) as usize;
        lo..hi.min(self.size)
    }

    pub fn ellipsoid(&mut self, p: V, a: V, b: V, c: V, col: V, finish: Finish) {
        let hh = (a.y * a.y + b.y * b.y + c.y * c.y).sqrt();
        let hw = (a.x * a.x + b.x * b.x + c.x * c.x).sqrt();
        let (u, v, w) = if self.fitted {
            let det = a.dot(b.cross(c));
            if det.abs() < 1e-12 {
                return;
            }
            (
                b.cross(c) * (1.0 / det),
                c.cross(a) * (1.0 / det),
                a.cross(b) * (1.0 / det),
            )
        } else {
            (
                a * (1.0 / a.dot(a)),
                b * (1.0 / b.dot(b)),
                c * (1.0 / c.dot(c)),
            )
        };
        let du = v3(u.x, v.x, w.x);
        let dv = v3(u.y, v.y, w.y);
        let ray = v3(u.z, v.z, w.z);
        let aa = ray.dot(ray);
        let xs = self.range(p.x, hw);
        let ss = self.ss as f64;
        for y in self.range(p.y, hh) {
            let o = dv * ((y as f64 + 0.5) / ss - p.y);
            for x in xs.clone() {
                let d = du * ((x as f64 + 0.5) / ss - p.x) + o;
                let bb = d.dot(ray);
                let disc = bb * bb - aa * (d.dot(d) - 1.0);
                if disc <= 0.0 {
                    continue;
                }
                let t = (disc.sqrt() - bb) / aa;
                let dst = &mut self.pixels[y * self.size + x];
                if p.z + t <= dst.depth {
                    continue;
                }
                let (hit, slope) = if let Bill(bend) = finish {
                    let Some((hit, slope)) = bill_hit(d, ray, 2.0 * disc.sqrt() / aa, bend, t)
                    else {
                        continue;
                    };
                    if p.z + hit <= dst.depth {
                        continue;
                    }
                    (hit, slope)
                } else {
                    (t, d + ray * t)
                };
                let normal = (u * slope.x + v * slope.y + w * slope.z).unit();
                let mut mat = finish;
                let color = match finish {
                    BossCoat => {
                        let hem = 0.802 - 0.074 * slope.x + 0.025 * slope.z * slope.z;
                        let dist = (slope.y - hem).abs();
                        mat = Satin;
                        let mut coat = col * (1.0 + 0.078 * slope.x - 0.108 * slope.y);
                        if dist < 0.061 {
                            coat = mix(coat, rgb(0x141534), 0.69);
                        }
                        if dist < 0.027 {
                            coat = rgb(0xffc448);
                            mat = Gold
                        }
                        coat
                    }
                    Face(role, mood) => surface::face_paint(role, mood, col, &mut mat, slope),
                    Bill(_) => {
                        mat = if col.x < 160.0 { Down } else { Satin };
                        col
                    }
                    _ => col,
                };
                *dst = Pixel {
                    depth: p.z + hit,
                    normal,
                    color,
                    finish: mat,
                };
            }
        }
    }
    #[inline]
    fn depth(&self, x: i32, y: i32) -> f64 {
        if (x as usize) >= self.size || (y as usize) >= self.size {
            EMPTY
        } else {
            self.pixels[y as usize * self.size + x as usize].depth
        }
    }

    fn shade(&self, x: i32, y: i32, p: Pixel) -> V {
        if p.finish == Glow {
            return p.color;
        }
        let n = p.normal;
        let l = v3(-0.44, -0.79, 0.53).unit();
        let half = (Z + l).unit();
        let ss = self.ss as i32;
        let mut oc = 0.0;
        let mut shadow = 0.0_f64;
        // Contact and directional occlusion, sampled in object space.
        for (dx, dy) in [
            (1, 0),
            (1, 1),
            (0, 1),
            (-1, 1),
            (-1, 0),
            (-1, -1),
            (0, -1),
            (1, -1),
        ] {
            for j in [1, 3] {
                let dz = self.depth(x + dx * ss * j, y + dy * ss * j) - p.depth;
                if dz > 0.1 {
                    oc += sat((dz - 0.5 * f64::from(j)) / f64::from(2 * j)) * sat(1.3 - dz * 0.038);
                }
            }
        }
        for j in [2, 4, 7, 11] {
            let v = self.depth(x - j * ss / 2, y - j * ss) - p.depth;
            shadow = shadow.max(sat((v - 0.85 * f64::from(j)) / 3.0) * sat((25.0 - v) * 0.10));
        }
        let k = sat((n.dot(l) + 0.14) / 1.14) * (1.0 - 0.39 * shadow);
        if p.finish == Eye {
            return p.color * (0.968 + 0.032 * k);
        }
        let edge = (1.0 - sat(n.z)).powi(2);
        let rim = sat(n.dot(v3(0.85, -0.47, 0.12))).powf(4.0);
        let (hardness, bright) = match p.finish {
            Gold => (20.0, 210.0),
            Glass => (70.0, 45.0),
            Down => (13.0, 20.0),
            _ => (13.0, 39.0),
        };
        let spec = sat(n.dot(half)).powf(hardness);
        let mut lit = p.color
            * (v3(0.43, 0.435, 0.56)
                + v3(0.7, 0.68, 0.6) * k
                + v3(0.18, 0.22, 0.24) * sat(-n.y)
                + v3(0.07, 0.09, 0.15) * sat(n.y));
        if p.finish == Gold {
            lit = lit * v3(1.22, 1.0, 0.69) + v3(88., 79., 27.) * sat(n.y).powf(6.0)
        }
        if p.finish == Glass {
            lit = p.color * (0.84 + 0.37 * k) + v3(45., 66., 88.) * sat((-n.y - 0.1) * 1.6)
        }
        lit = lit + v3(1., 0.99, 0.97) * (spec * bright);
        lit = lit
            + v3(119., 96., 66.) * rim
            + v3(76., 91., 118.) * (edge * if p.finish == Glass { 0.28 } else { 0.94 });
        lit = lit * (1.0 - (oc * 0.035).min(0.46)) + v3(6., 4., 11.) * sat(oc * 0.2);
        if p.finish != Down {
            return lit;
        }
        // Soft shoulder keeps white feathers legible in direct light.
        let soft = |v: f64| {
            let q = (v - 208.0).max(0.0);
            v.min(208.0) + 52.0 * q / (52.0 + q)
        };
        v3(soft(lit.x), soft(lit.y), soft(lit.z))
    }
    fn trace_contour(&mut self) {
        let radius = (1.59 * self.ss as f64).ceil() as i32;
        let square = (self.ss * self.ss) as f64;
        let size = self.size as i32;
        for y in 0..size {
            for x in 0..size {
                if self.depth(x, y) < -150.0 {
                    continue;
                }
                if self.depth(x, y - 1) > -150.0
                    && self.depth(x, y + 1) > -150.0
                    && self.depth(x + 1, y) > -150.0
                    && self.depth(x - 1, y) > -150.0
                {
                    continue;
                }
                for j in (y - radius).max(0)..=(y + radius).min(size - 1) {
                    for i in (x - radius).max(0)..=(x + radius).min(size - 1) {
                        let d = f64::from((i - x) * (i - x) + (j - y) * (j - y));
                        let value = &mut self.contour[(j * size + i) as usize];
                        if d <= square * 1.22 {
                            *value = 2
                        } else if *value == 0 && d <= square * 2.54 {
                            *value = 1
                        }
                    }
                }
            }
        }
    }
    pub fn paint(&mut self, ground: bool, scale: usize) -> Vec<u8> {
        self.trace_contour();
        let samples = self.ss / scale;
        let size = 96 * scale;
        let mut out = vec![0; size * size * 4];
        let rows = if ground { 87 * scale } else { size };
        for j in 0..rows {
            for i in 0..size {
                let mut sum = V::default();
                let mut alpha = 0.0;
                for y in j * samples..(j + 1) * samples {
                    for x in i * samples..(i + 1) * samples {
                        let offset = y * self.size + x;
                        let pixel = self.pixels[offset];
                        if pixel.depth > -150.0 {
                            let v = self.shade(x as i32, y as i32, pixel);
                            sum = sum + v3(v.x.min(255.), v.y.min(255.), v.z.min(255.));
                            alpha += 1.0;
                        } else if self.contour[offset] == 2 {
                            sum = sum + v3(29., 19., 56.);
                            alpha += 1.0;
                        } else if self.contour[offset] == 1 {
                            sum = sum + v3(244., 251., 255.) * 0.82;
                            alpha += 0.82;
                        }
                    }
                }
                if alpha == 0.0 {
                    continue;
                }
                let rgb = sum * (1.0 / alpha);
                let k = (j * size + i) * 4;
                out[k..k + 4].copy_from_slice(&[
                    rgb.x.round() as u8,
                    rgb.y.round() as u8,
                    rgb.z.round() as u8,
                    (alpha * 255.0 / (samples * samples) as f64).round() as u8,
                ]);
            }
        }
        out
    }
}
