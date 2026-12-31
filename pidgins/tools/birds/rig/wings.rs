//! Flight geometry, from the independently banking feather fans to the ground contacts.
use super::*;
impl Bird {
    pub(super) fn tail(&self, studio: &mut Studio) {
        // Rectrices fan as an air brake, then tuck back into a single tapered wedge.
        let open = 0.32
            + 0.52 * self.pose.spread
            + (if (42..=43).contains(&self.frame) {
                0.33
            } else {
                0.0
            });
        let settle = if (4..=15).contains(&self.frame) {
            0.037 * f64::sin(f64::from(self.frame - 4) * PI / 6.0)
        } else {
            0.0
        };
        for k in -2..=2 {
            let u = f64::from(k) * 0.5;
            let root = v3(
                if self.boss { -9.0 } else { -8.0 },
                9.0 + f64::abs(u),
                u * (if self.boss { 9.0 } else { 7.6 }),
            );
            let mut end = v3(
                -42.0 + 5.0 * u * u,
                -5.6 + 4.75 * u * u,
                u * (6.0 + 11.0 * open),
            )
            .pitch(self.pose.tail + 0.071 + 0.058 * u + settle);
            if !self.boss {
                end.x *= 0.86 + 0.14 * self.pose.spread;
                end.z *= 0.82 + 0.18 * self.pose.spread;
                end.y += 5.0 * (1.0 - self.pose.spread);
            }
            self.span(
                studio,
                root,
                end,
                if self.boss { 5.56 } else { 4.9 },
                if self.boss { 3.64 } else { 3.25 },
                mix(self.shade, self.plum, 0.29 + 0.22 * u * u),
                Down,
                Y,
            );
            self.span(
                studio,
                root - Y * 0.41,
                mix(root, end, 0.81) - Y * 0.72,
                if self.boss { 5.38 } else { 4.7 },
                if self.boss { 3.16 } else { 2.96 },
                mix(self.plum, self.light, 0.061 + 0.09 * u * u),
                Down,
                Y,
            );
        }
    }
    pub(super) fn feet(&self, studio: &mut Studio) {
        for side in [-1.0, 1.0] {
            let stride = if self.pose.ground {
                side * self.pose.stride * 12.0
            } else {
                0.0
            };
            let lift = if self.pose.ground {
                if (31..=38).contains(&self.frame) {
                    f64::max(0.0, self.pose.lift * side) * 5.7
                } else {
                    0.0
                }
            } else {
                self.pose.lift * 6.0
            };
            let legroot: V =
                self.world(v3(-1.0, 17.0, side * (if self.boss { 6.9 } else { 5.72 })));
            let mut toe = v3(
                48.0 - side * (if self.boss { 5.7 } else { 5.15 })
                    + stride
                    + (if self.pose.ground {
                        -1.7
                    } else {
                        -11.0 * self.pose.lift
                    }),
                83.36 - lift,
                side * 7.0 + stride * 0.48,
            );
            if (54..=56).contains(&self.frame) {
                toe = self.world(v3(-5.0, 29.0, side * 7.0));
            }
            let bone = |studio: &mut Studio, a: V, b: V, w: f64, col: V| {
                let d = b - a;
                let v = d.unit().cross(Z).unit();
                let u = d.unit().cross(v);
                studio.ellipsoid((a + b) * 0.5, d * 0.58, v * w, u * w, col, Satin);
            };
            bone(studio, legroot, toe, 2.3 * self.scale, self.foot);
            for l in -1..2 {
                let mut end = toe
                    + v3(
                        (7.73 - f64::from(i32::abs(l)) * 1.87) * self.scale,
                        0.99,
                        f64::from(l) * 4.35 + 1.48,
                    );
                if !self.pose.ground {
                    end = toe + v3(-(4.0 + f64::from(i32::abs(l) * 2)), 1.9, f64::from(l) * 3.0);
                }
                bone(
                    studio,
                    toe - X * 1.57,
                    end,
                    1.729,
                    mix(self.foot, self.gold, if l == 0 { 0.35 } else { 0.18 }),
                );
            }
            studio.ellipsoid(toe, X * 3.9, Y * 2.15, Z * 3.4, self.foot, Satin);
        }
    }
    pub(super) fn wing(&self, studio: &mut Studio, side: f64) {
        let mut spread = self.pose.spread;
        let mut f = f64::clamp(self.pose.flap + self.pose.bank * side, -1.0, 1.0);
        let mut drag = 0.0;
        if self.frame == 59 {
            if self.pilot {
                spread = if side > 0.0 { 0.849 } else { 0.16 };
                f = if side > 0.0 { 0.986 } else { 0.12 };
            }
            if self.baby {
                spread = 0.58;
                f = 0.692;
            }
            if self.role == Captain || self.role == Veteran {
                spread = if side > 0.0 { 0.625 } else { 0.11 };
                f = if side > 0.0 { 0.81 } else { 0.05 };
            }
            if self.role == Bounder || self.role == Shadow {
                spread = 0.46;
            }
        }
        // Feather tips trail the wrist during the twelve-frame flight cycle.
        if (4..=15).contains(&self.frame) {
            let lag: [f64; 12] = [
                0.15, -0.14, -0.164, -0.094, 0.035, 0.185, 0.26, 0.13, 0.121, -0.083, -0.242,
                -0.156,
            ];
            drag = lag[(self.frame - 4) as usize];
            if self.frame == 14 {
                f = 0.145;
            }
        }
        // Folded primaries follow the slimmer rib cage. The outer fan still
        // opens to the full original spread during a stroke.
        let shoulder = v3(
            if self.boss { 2.0 } else { 1.5 },
            3.0 - 10.0 * self.breath,
            side * 19.0 * self.girth,
        );
        let wrist = mix(
            v3(
                if self.boss { -9.0 } else { -7.0 },
                8.2,
                side * (if self.boss {
                    23.5
                } else {
                    23.5 * self.girth + 1.0
                }),
            ),
            v3(-1.0, 1.0 - 14.0 * f, side * (32.0 - 8.0 * f64::abs(f))),
            spread,
        );
        let pole = v3(
            0.04,
            (if f < 0.0 { 0.94 } else { -0.49 }) * f * spread,
            side,
        )
        .unit();
        let mut dark = mix(self.shade, self.plum, 0.32);
        let mut slate = mix(self.shade, self.plum, 0.58);
        let pearl = mix(self.plum, self.light, 0.42);
        let pale = mix(self.plum, self.light, 0.87);
        if self.baby {
            dark = mix(self.plum, self.shade, 0.56);
            slate = mix(self.plum, self.shade, 0.27);
        }
        // Keep banking and landing poses clear of adjacent atlas cells and the toe line.
        let inside = |tip: V| {
            let d = self.world(tip);
            let margin = if self.pose.ground { 82.0 } else { 90.0 };
            let s = f64::min(
                1.0,
                f64::min(
                    42.5 / f64::max(1.0, f64::abs(d.x - 48.0)),
                    (if d.y < 52.0 { 46.0 } else { margin - 52.0 })
                        / f64::max(1.0, f64::abs(d.y - 52.0)),
                ),
            );
            tip * s
        };
        let point = |t: f64| {
            let c = f64::sin(t * PI);
            let mut folded = v3(
                -36.6 + 22.4 * t + 2.23 * c,
                3.86 + 10.6 * t + 5.13 * c - f * 5.7,
                side * (19.9 + 3.4 * t),
            );
            if !self.boss {
                folded.x *= 0.81;
                folded.y += 3.2;
                folded.z *= self.girth + 0.035;
            }
            let tip = f64::clamp(f + drag * (0.84 + 0.46 * t), -1.0, 1.0);
            let sweep = 1.0 - f64::abs(tip);
            let mut fan = v3(
                -6.0 - 18.0 * t - 8.8 * c - 7.0 * sweep * (1.0 - t),
                1.0 + (-45.0 + 42.0 * t - 5.0 * c) * tip + (-10.0 + 23.0 * t + 4.0 * c) * sweep,
                side * (35.0 - 13.0 * t + 6.0 * c + sweep * (18.0 - 11.0 * t)),
            );
            // Bow the trailing edge into a shallow cup during the power stroke.
            let curl = if tip < 0.0 { -f64::sin(PI * tip) } else { 0.0 };
            if tip < 0.0 {
                let shallow = curl * (1.0 + tip) * (1.0 + tip);
                fan.y = (fan.y + curl * (4.1 * c + 1.08 - 5.1 * t)) * 0.928;
                fan.x += curl * (1.2 * c - 1.3 * t + 3.84) + shallow * (18.1 - 21.0 * t);
                fan.z -= side * curl * (2.4 - t);
            }
            // Reach the far wing forward so both tips read at the three-quarter camera angle.
            if side < 0.0 {
                fan.x += (25.0 - 4.0 * curl) * (1.0 - t) + (25.0 + 6.0 * curl) * c;
                fan.z -= 13.0 * (1.0 - t) + 11.0 * c;
                fan.y -= curl * (5.8 * t + 8.5 * c);
            }
            inside(mix(folded, fan, spread))
        };
        let base = |t: f64| {
            mix(shoulder, wrist, 0.7 - 0.41 * t)
                + v3(6.0 - 13.0 * t, (2.0 * t - 1.0) * 5.0, side * 2.1)
        };
        self.span(
            studio,
            shoulder + X * 6.0 - Y * 1.9,
            wrist - X * 8.0,
            9.0,
            4.69,
            self.plum,
            Down,
            pole,
        );
        // Overlapping primary feathers with a single bar across their bases.
        for i in 0..=6 {
            let t = f64::from(i) / 6.0;
            let a = base(t);
            let b = point(t);
            let tangent = point(t + 0.025) - point(t - 0.025);
            let bend = tangent.unit() * (0.35 + spread * 2.16)
                + v3(0.0, (t - 0.44) * 6.0 * (1.0 - spread), 0.0);
            let n = pole * (0.23 + 0.3 * t);
            let scallop = f64::sin(PI * t);
            let mid = mix(a, b, 0.55) + bend;
            let width = 4.02 + spread * 0.20;
            self.span(
                studio,
                a,
                mid,
                width + 1.5,
                2.68,
                mix(slate, self.plum, 0.46 * t),
                Down,
                pole,
            );
            self.span(
                studio,
                mix(a, mid, 0.26),
                b,
                width * (0.93 + 0.16 * t),
                2.23,
                mix(slate, pearl, (0.68 + 0.08 * spread) * (1.0 - t)),
                Down,
                pole,
            );
            self.span(
                studio,
                a + n,
                mix(mid, b, 0.225 - 0.05 * spread + 0.07 * scallop) + n,
                width + 0.62,
                3.47 - 0.56 * spread,
                mix(dark, slate, 0.41 * (1.0 - t)),
                Down,
                pole,
            );
            self.span(
                studio,
                a + n * 1.4,
                mix(mid, b, -0.063 - 0.06 * spread + 0.055 * scallop) + n * 1.4,
                width + 0.84,
                3.05 - 0.44 * spread,
                mix(pearl, pale, 0.94 * (1.0 - t)),
                Down,
                pole,
            );
            let under = pole * 1.4;
            self.span(
                studio,
                a - under,
                mix(mid, b, 0.027) - under,
                width + 0.51,
                2.72,
                mix(self.plum, pearl, 0.81 * (1.0 - t)),
                Down,
                pole,
            );
        }
        // The short coverts flow from the shoulder down over the bar.
        self.span(
            studio,
            shoulder + X * 7.6,
            wrist + v3(-5.0 - spread, -1.0, side * 0.55),
            7.5 - 0.5 * spread,
            3.55,
            pearl,
            Down,
            pole,
        );
        for i in 0..=4 {
            let t = f64::from(i) / 4.0;
            let a = shoulder + v3(5.0 - 2.0 * t, -4.76 + 7.18 * t, side * 4.77);
            let b = mix(
                base(t),
                point(t),
                0.38 - 0.08 * spread + f64::sin(PI * t) * 0.103,
            ) + pole * 2.4
                + v3(0.0, 1.8 * t, 0.0);
            self.span(
                studio,
                a,
                b,
                4.28,
                3.6,
                mix(pale, self.plum, 0.36 + t * 0.58),
                Down,
                pole,
            );
        }
        // Soft shoulder feathers sit under the moving fan, above the vest.
        for j in 0..3 {
            let t = 0.5 * f64::from(j);
            let root = shoulder + v3(3.0 - 5.0 * t, -3.0 + 2.0 * t, side * 3.8);
            let mut end = v3(-11.8 - 8.4 * t, -7.2 + 11.0 * t, side * (26.0 - t))
                + v3(1.32 * spread, -2.9 * f * spread, side * 1.5 * spread);
            if !self.boss {
                end.z *= self.girth + 0.045;
                end.x *= 0.81;
            }
            self.span(
                studio,
                root,
                end,
                if self.boss { 3.64 } else { 3.36 },
                if self.boss { 2.73 } else { 2.51 },
                mix(pearl, slate, t * 0.85),
                Down,
                v3(0.0, -0.11, side),
            );
        }
    }
}
