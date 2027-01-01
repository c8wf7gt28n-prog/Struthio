//! The Sparks of a room or a trial, and the arrows to what is out of sight.
use super::*;

impl View<'_> {
    /// Whether a row is under the bar or the wings, or nearer than that to
    /// them.
    fn beyond(&self, y: f32, margin: f32) -> bool {
        y < self.field.0 + margin || y > self.field.1 - margin
    }

    fn pointer(&self, x: f32, above: bool, egg: bool) {
        let x = x.rem_euclid(256.).clamp(14., 242.);
        let d = if above { -1. } else { 1. };
        let cy = (if above {
            self.field.0 + 19.
        } else {
            self.field.1 - 19.
        }) + d * (self.t * 0.12).sin() * 1.5;
        let y = self.top + cy * K;
        for (r, col) in [
            (12., hex(0x10234d)),
            (10.9, hex(0xffda67)),
            (9.6, hex(0x0e4084)),
        ] {
            disc(x * K, y, r * K, col);
            let a = vec2((x - r * 0.62) * K, y + r * d * 0.6 * K);
            let b = vec2((x + r * 0.62) * K, a.y);
            draw_triangle(a, b, vec2(x * K, y + r * d * 1.58 * K), col);
        }
        self.icon(if egg { "egg0" } else { "spark1" }, x, cy, 15.);
    }

    pub(super) fn sparks(&self, s: &State, c: &sim::Arena) {
        let trial = c.as_lair().is_some();
        if trial && s.boss.phase != Showdown::Rings {
            return;
        }
        let mask = if trial {
            s.boss.rings_mask
        } else {
            s.objectives.ring_mask
        } as u32;
        let gate = c.headway(&s.objectives);
        for (i, ring) in c.rings.iter().enumerate() {
            let x = ring.center[0] as f32;
            let y = self.y(ring.center[1] as f32);
            if mask & (1 << i) != 0 {
                if trial {
                    self.stamp("locked", x, y, 22., 22., 0., 0.7)
                }
                continue;
            }
            // The Sparks of a trial are all open. A room's wait on its rivals.
            if !trial && i > gate {
                self.icon("locked", x, y, 24.);
                let fallen =
                    |rival: &&Rival| matches!(rival.lifecycle, Life::Egg | Life::Dismounted);
                if let Some(rival) = s.actors.iter().find(fallen) {
                    let at = place(&rival.body);
                    let y = self.y(at.y + 18.);
                    if self.beyond(y, 6.) {
                        self.pointer(at.x + 14., y < self.field.0 + 6., true)
                    }
                }
                break;
            }
            if self.beyond(y, 8.) {
                self.pointer(x, y < self.field.0 + 8., false);
            }
            let t = self.t + i as f32 * 7.;
            let pulse = 0.5 + 0.5 * (TAU * (t / 80. - 0.125)).cos();
            let frame = if self.still {
                1
            } else {
                (t / 4.) as usize % 20
            };
            for cx in [x, x - 256., x + 256.] {
                if !(-28.0..284.).contains(&cx) {
                    continue;
                }
                let glow = 58. + pulse * 9.;
                self.stamp("light1", cx, y, glow, glow, 0., 0.44 + 0.14 * pulse);
                self.icon(
                    &format!("aura{}", (pulse * 3.).round() as usize),
                    cx,
                    y,
                    50. + 6. * pulse,
                );
                self.icon(&format!("spark{frame}"), cx, y, 35. + 3. * pulse);
                for j in 0..2 {
                    let a = t * TAU / 160. + j as f32 * PI - 0.8;
                    let flash = (0.5 + 0.5 * (2. * a - 0.34 + j as f32 * 2.3).cos()).powi(3);
                    let r = 21. - 6. * flash;
                    self.icon("star", cx + r * a.cos(), y + r * a.sin(), 3. + 8. * flash);
                }
            }
            if !trial {
                break;
            }
        }
    }
}
