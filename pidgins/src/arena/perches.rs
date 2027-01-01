//! The perches, each painted at its own width, and what turns, rolls and
//! glows on them.
use super::*;

impl View<'_> {
    pub(super) fn platform(&self, room: &str, p: &Perch) {
        if p.phase == Motion::Removed {
            return;
        }
        let box_ = outline(p.rect);
        let (y, w) = (self.y(box_.y), box_.w);
        if y > self.h + 24. || y < -96. {
            return;
        }
        if p.id == "GROUND" {
            if y + 13. < self.h {
                draw_rectangle(
                    0.,
                    self.top + (y + 13.) * K,
                    390.,
                    (self.h - y - 13.) * K,
                    hex(0x476983),
                );
            }
            self.stamp(
                &format!("floor{}", self.stage),
                128.,
                y + 7.,
                256.,
                14.,
                0.,
                1.,
            );
            return;
        }
        let deck = self.arena.decks.of(room, &p.id);
        let (uv, cap) = (deck.plate(), deck.cap);
        let pitch = if self.still {
            0.84
        } else {
            0.46 + 0.54 * (y / self.h).clamp(0., 1.)
        };
        let landing = self
            .arena
            .bursts
            .iter()
            .rev()
            .find(|b| matches!(&b.mark, Mark::Landing { perch, .. } if *perch == p.id));
        let age = landing.map_or(100., |b| (self.tick - b.start).max(0.));
        let spring = if self.still {
            0.
        } else {
            (age * 0.45).sin() * (-age * 0.16).exp()
        };
        let rise = cap / 3. * pitch * (1. + spring * 0.16);
        let depth = (uv.h - cap) / 3. * (1. - spring * 0.15);
        let t = self.t;
        let seed = deck.seed;
        // A perch stands in the light the birds fly in: sun on its top, and
        // the room's shade on its front.
        let light = self.art.light();
        let (sunlit, shaded) = (
            Light::falling(light.above, 0.35),
            Light::falling(light.below, 0.08),
        );
        for shift in [-256., 0., 256.] {
            let x = box_.x + shift;
            if x + w <= 0. || x >= 256. {
                continue;
            }
            self.stamp("haze", x + w / 2., y + depth, w * 1.24, 18., 0., 1.);
            self.stamp("haze", x + w / 2., y + depth, w * 1.026, 9., 0., 1.);
            self.sprite(
                &self.arena.decks.sheet,
                Rect::new(uv.x, uv.y, uv.w, cap),
                Rect::new(x, y - rise, w, rise + 0.08),
                0.,
                sunlit,
            );
            self.sprite(
                &self.arena.decks.sheet,
                Rect::new(uv.x, uv.y + cap, uv.w, uv.h - cap),
                Rect::new(x, y, w, depth),
                0.,
                shaded,
            );
            for &[q, j, r] in &deck.rotors {
                let cx = x + w * q / 100.;
                let cy = y + depth * j / deck.foot;
                let d = 2. * w * r / 100.;
                self.stamp(
                    "mill",
                    cx,
                    cy,
                    d,
                    d,
                    (t * 0.042 + seed * 0.47) * if q > 50. { -1. } else { 1. },
                    1.,
                );
                self.icon("hub", cx, cy, d * 0.34);
            }
            for &q in &deck.fans {
                let cx = x + w * (q + (deck.rear - q) * 0.255 * 0.495) / 100.;
                let cy = y - rise * 0.495 * deck.back;
                // Rotate the vanes in the sloping roof plane.
                for blade in 0..7 {
                    let theta = blade as f32 * TAU / 7.
                        + (t * 0.042 + seed) * if q < 50. { 1. } else { -1. };
                    let point = |a: f32, r: f32| {
                        vec2(
                            (cx + (theta + a).cos() * w * 0.13 * r) * K,
                            self.top + (cy + (theta + a).sin() * rise * 0.26 * r) * K,
                        )
                    };
                    draw_triangle(
                        point(0., 0.16),
                        point(-0.3, 1.),
                        point(0.38, 0.93),
                        hex(0x82a7cb),
                    );
                }
                self.stamp("hub", cx, cy, w * 0.088, rise * 0.2, 0., 1.);
            }
            for &roller in &deck.rollers {
                let mut belt = self.arena.fx.at("belt");
                belt.x += (t * 0.8) % 24.;
                belt.w = 144.;
                self.sprite(
                    &self.arena.fx.sheet,
                    belt,
                    Rect::new(x + w * roller / 100., y + w * 0.018, w * 0.25, w * 0.036),
                    0.,
                    WHITE,
                );
            }
            let sweep = (t * 0.018 + seed * 3.54 + y * 0.0014).sin();
            if deck.make.shines() {
                self.stamp(
                    "satin",
                    x + w * (0.49 + 0.22 * sweep),
                    y - rise * 0.56,
                    w * 0.44,
                    rise * 0.84,
                    0.,
                    0.76,
                );
            }
            self.stamp(
                if deck.make == Make::Duel {
                    "landing"
                } else {
                    "mount"
                },
                x + w / 2.,
                y + 0.35,
                w,
                1.42,
                0.,
                1.,
            );
            self.stamp(
                "glow",
                x + w * (0.49 + 0.39 * sweep),
                y + w * 0.016,
                w * 0.19,
                w * 0.046,
                0.,
                0.93,
            );
            // Carry the contact light out to both ends of the lip, keeping
            // the specular streaks inside the actual landing surface.
            if let Some(hit) = landing.filter(|_| !self.still && age < 18.) {
                let local = (0.5 + distance(hit.x - x - 0.5 * w) / w).clamp(0.1, 0.9);
                let q = age / 18.;
                for edge in [0.1, 0.9] {
                    let cx = x + w * interp(local, edge, 1. - (1. - q).powi(2));
                    self.stamp("glint", cx, y + 0.45, 0.2 * w, 4.5, 0., 1. - q);
                    self.stamp("star", cx, y, 4.5, 4.5, 0., 0.77 * (1. - q));
                }
            }
            for u in [0.052, 0.948] {
                self.stamp(
                    "spill",
                    x + w * u,
                    y,
                    w * 0.12,
                    2.5 + (t * 0.033 + seed).cos() * 0.7,
                    0.,
                    1.,
                );
            }
            if p.phase == Motion::Transition {
                draw_rectangle(x * K, self.top + y * K, w * K, 1.4, hex(0xff7f45));
            }
        }
    }
}
