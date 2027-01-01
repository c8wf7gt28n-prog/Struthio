//! Orthographic rasterization of a skinned surface with a depth buffer.
//! Alpha is accumulated in premultiplied form before resolving the samples.
use super::*;

#[derive(Clone, Copy, Default)]
struct Pixel {
    rgb: V,
    alpha: f64,
    z: f64,
}
struct Film {
    size: usize,
    pixels: Vec<Pixel>,
}

#[derive(Clone, Copy)]
struct Vertex {
    screen: V,
    uv: V,
    light: f64,
}

impl Film {
    fn triangle(&mut self, a: Vertex, b: Vertex, c: Vertex, part: Part, act: &Action, art: &Plate) {
        let (p, q, r) = (a.screen, b.screen, c.screen);
        let u = q - p;
        let v = r - p;
        let area = u.x * v.y - v.x * u.y;
        if area.abs() < 1e-8 {
            return;
        }
        let inv = 1. / area;
        let min_x = p.x.min(q.x).min(r.x) as usize;
        let max_x = (p.x.max(q.x).max(r.x).ceil() as usize).min(self.size);
        let min_y = p.y.min(q.y).min(r.y) as usize;
        let max_y = (p.y.max(q.y).max(r.y).ceil() as usize).min(self.size);
        let du = b.uv - a.uv;
        let dv = c.uv - a.uv;
        for y in min_y..max_y {
            let dy = y as f64 + 0.5 - p.y;
            for x in min_x..max_x {
                let dx = x as f64 + 0.5 - p.x;
                let s = (dx * v.y - dy * v.x) * inv;
                let t = (dy * u.x - dx * u.y) * inv;
                if s < -1e-7 || t < -1e-7 || s + t > 1.0000001 {
                    continue;
                }
                let z = p.z + s * u.z + t * v.z;
                let pixel = &mut self.pixels[y * self.size + x];
                if z <= pixel.z + 1e-6 {
                    continue;
                }
                let uv = a.uv + du * s + dv * t;
                let Some((mut col, alpha)) = art.sample(part, uv) else {
                    continue;
                };
                if let (Body, Some(lids)) = (part, &art.lids) {
                    let shut = lids.shut(act.blink);
                    if shut > 0. {
                        col = expression::eyelids(uv.x, uv.y, col, shut, lids.frown, &art.feathers);
                    }
                }
                let light = a.light + s * (b.light - a.light) + t * (c.light - a.light);
                pixel.rgb = pixel.rgb * (1. - alpha) + col * (light * alpha);
                pixel.alpha = pixel.alpha * (1. - alpha) + alpha;
                pixel.z = z;
            }
        }
    }
    fn resolve(self, ss: usize, grounded: bool) -> Vec<u8> {
        let side = self.size / ss;
        let mut out = vec![0u8; side * side * 4];
        let stop = if grounded { 87 * side / 96 } else { side };
        for j in 0..stop {
            for i in 0..side {
                let mut sum = V::default();
                let mut alpha = 0.;
                for y in j * ss..(j + 1) * ss {
                    for x in i * ss..(i + 1) * ss {
                        let p = self.pixels[y * self.size + x];
                        sum = sum + p.rgb;
                        alpha += p.alpha;
                    }
                }
                if alpha > 0. {
                    let rgb = sum * (1. / alpha);
                    let k = (j * side + i) * 4;
                    out[k..k + 4].copy_from_slice(&[
                        rgb.x.round() as u8,
                        rgb.y.round() as u8,
                        rgb.z.round() as u8,
                        (255. * alpha / ((ss * ss) as f64)).round() as u8,
                    ]);
                }
            }
        }
        out
    }
}

impl Action {
    /// How the pose carries the body, whichever bird is drawn in it.
    pub(crate) fn carriage(&self) -> [f64; 4] {
        joints::Skeleton::new(self).carriage()
    }
    /// The pose, drawn from the role's own plate.
    pub(crate) fn draw(&self, role: Role, side: usize, ss: usize) -> Vec<u8> {
        let size = ss * side;
        let mut frame = Film {
            size,
            pixels: vec![Pixel::default(); size * size],
        };
        let art = plate(role);
        let pose = joints::Skeleton::new(self);
        for part in ORDER {
            // The folded far wing sits behind the torso except during landing.
            if part == DistantWing && self.grounded && !matches!(self.frame, 42 | 43) {
                continue;
            }
            let [low_x, low_y, high_x, high_y] = art.extent[part as usize];
            let delta = if part == Body { 5 } else { 8 };
            let rows = (high_y - low_y + delta - 1) / delta;
            let cols = ((high_x - low_x + delta - 1) / delta) as usize;
            let mut band = Vec::with_capacity((cols + 1) * 2);
            for y in 0..=rows {
                for x in 0..=cols {
                    let uv = v3(
                        f64::from(low_x + x as i32 * delta),
                        f64::from(low_y + y * delta),
                        0.,
                    );
                    let (mut p, light) = pose.deform(part, uv);
                    p.x *= size as f64 / 96.;
                    p.y *= size as f64 / 96.;
                    p.z += 1200. * (part as usize + 1) as f64;
                    band.push(Vertex {
                        screen: p,
                        uv,
                        light,
                    });
                }
                if y == 0 {
                    continue;
                }
                for i in 0..cols {
                    let q = i + cols + 1;
                    frame.triangle(band[i], band[i + 1], band[q], part, self, art);
                    frame.triangle(band[q], band[i + 1], band[q + 1], part, self, art);
                }
                band.drain(0..cols + 1);
            }
        }
        frame.resolve(ss, self.grounded)
    }
}
