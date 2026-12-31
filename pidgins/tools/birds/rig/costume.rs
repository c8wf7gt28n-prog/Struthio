//! Fitted torso geometry, layered feathers and uniforms.
use super::*;
impl Bird {
    pub(super) fn body(&self, studio: &mut Studio) {
        // Every layer shares the breathing torso's coordinate frame.
        let width: [f64; 10] = [0.0, 27.5, 24.0, 23.0, 24.0, 28.6, 23.2, 24.5, 27.45, 26.6];
        let depth: [f64; 10] = [0.0, 24.6, 20.0, 20.7, 21.0, 24.4, 20.0, 21.0, 24.0, 24.0];
        let cy: [f64; 10] = [0.0, 9.0, 6.0, 6.0, 6.5, 6.0, 6.0, 7.0, 6.0, 9.0];
        let cx: [f64; 10] = [0.0, -1.0, 0.0, 1.0, 0.0, 0.0, 1.0, -1.0, 0.0, 0.0];
        let t = 1.0 + self.breath;
        let h = 1.0 - self.breath;
        let b = cy[self.role as usize];
        let w = width[self.role as usize] * t;
        let d = depth[self.role as usize] * t;
        let height = (if self.role == Bounder || self.role == CartKing || self.role == Veteran {
            30.0
        } else if self.baby {
            29.5
        } else {
            28.7
        }) - b;
        let o = cx[self.role as usize];
        let at = |a: f64, y: f64, thick: f64| {
            let v = (y - b) / height;
            let rad = f64::sqrt(f64::max(0.0001, 1.0 - v * v));
            let n = v3(
                f64::cos(a) * rad / w,
                v / (height * h),
                f64::sin(a) * rad / d,
            )
            .unit();
            v3(
                o + w * rad * f64::cos(a),
                b + h * (y - b),
                d * rad * f64::sin(a),
            ) + n * thick
        };
        let pin = |studio: &mut Studio,
                   a: f64,
                   y: f64,
                   pad: f64,
                   x: f64,
                   z: f64,
                   thick: f64,
                   color: V,
                   mat: Finish| {
            let pt = at(a, y, pad);
            let n = (pt - at(a, y, pad - 1.0)).unit();
            let u = Y.cross(n).unit();
            studio.ellipsoid(
                self.world(pt),
                self.axis(u * x),
                self.axis(n.cross(u) * z),
                self.axis(n * thick),
                color,
                mat,
            );
        };
        let wire = |studio: &mut Studio, a: V, z: V, thickness: f64, color: V, mat: Finish| {
            let q = (z - a) * 0.26;
            self.span(studio, a - q, z + q, thickness, thickness, color, mat, Z);
        };
        // Overlapping scalloped feathers lie tangent to the breast.
        let ruff = |studio: &mut Studio,
                    count: i32,
                    width: f64,
                    bottom: f64,
                    sides: f64,
                    radius: f64,
                    pad: f64,
                    color: V,
                    end: V| {
            for i in -count..=count {
                let f = f64::from(i) / f64::from(count);
                let a = f * width;
                let y = bottom - f64::abs(f) * sides - f64::from(i & 1) * 0.88;
                let n = at(a, y, 1.0) - at(a, y, 0.0);
                let u = at(0.84 * a, y - 11.0, pad - 2.2);
                let v = at(a, y, pad);
                self.span(
                    studio,
                    u,
                    v,
                    radius,
                    1.83,
                    mix(color, end, 0.18 * f64::from(i & 1) + 0.48 * f64::abs(f)),
                    Down,
                    n,
                );
            }
        };
        let ivory = rgb(0xfff6dd);
        let brass = rgb(0xffbf31);
        let blue = rgb(0x0769f6);
        let ink = rgb(0x091c58);
        if !self.boss {
            let back = if self.baby {
                rgb(0xfff4ee)
            } else if self.role == Bounder {
                rgb(0xc46730)
            } else if self.role == Hunter {
                rgb(0xed2435)
            } else {
                rgb(0x49309b)
            };
            self.egg(
                studio,
                v3(o, b, 0.0),
                w,
                height * h,
                d,
                back,
                Down,
                0.0,
                0.0,
            );
            if self.baby || self.role == Bounder {
                let cream = if self.baby {
                    rgb(0xfffbf3)
                } else {
                    rgb(0xffdf95)
                };
                self.egg(
                    studio,
                    v3(3.4, b + 1.0, 0.0),
                    w * 0.897,
                    (height - 0.95) * h,
                    d * 0.95,
                    cream,
                    Down,
                    -0.064,
                    0.0,
                );
                ruff(
                    studio,
                    5,
                    1.17,
                    if self.baby { 14.35 } else { 13.45 },
                    4.05,
                    4.62,
                    1.95,
                    cream,
                    ivory,
                );
                ruff(
                    studio,
                    4,
                    1.11,
                    11.1,
                    3.0,
                    4.79,
                    2.72,
                    if self.baby { self.white } else { ivory },
                    cream,
                );
                if self.baby {
                    ruff(studio, 5, 1.32, 8.46, 1.9, 3.87, 3.17, cream, self.white);
                }
                if self.baby {
                    for side in [-1.0, 1.0] {
                        for i in 0..5 {
                            let a = (1.03 + f64::from(i) * 0.29) * side;
                            let tip: V =
                                at(a + 0.233 * side, 16.12 + f64::from(i % 2) * 1.94, 1.18);
                            self.span(
                                studio,
                                at(a, 5.0, -0.19),
                                tip,
                                4.91,
                                1.65,
                                cream,
                                Down,
                                at(a, 18.0, 1.0) - at(a, 18.0, 0.0),
                            );
                        }
                    }
                }
            } else if self.role == Hunter {
                self.egg(
                    studio,
                    v3(4.0, 8.2, 0.0),
                    w * 0.88,
                    19.9 * h,
                    d * 0.90,
                    rgb(0xff553d),
                    Down,
                    -0.17,
                    0.0,
                );
                ruff(studio, 5, 1.21, 19.0, 6.0, 4.0, 1.4, rgb(0xb60730), back);
                ruff(
                    studio,
                    4,
                    1.14,
                    15.0,
                    8.3,
                    4.2,
                    2.2,
                    rgb(0x421336),
                    rgb(0x941730),
                );
                ruff(
                    studio,
                    3,
                    0.88,
                    11.7,
                    6.0,
                    4.8,
                    2.9,
                    rgb(0x280e26),
                    rgb(0x73112f),
                );
            } else {
                self.egg(
                    studio,
                    v3(4.0, 9.5, 0.0),
                    w * 0.868,
                    19.3 * h,
                    d * 0.937,
                    rgb(0x251955),
                    Down,
                    0.0,
                    0.0,
                );
                ruff(
                    studio,
                    5,
                    1.38,
                    14.6,
                    6.0,
                    4.12,
                    1.1,
                    rgb(0xeccaff),
                    rgb(0x7e51c9),
                );
                ruff(
                    studio,
                    4,
                    1.35,
                    11.34,
                    6.0,
                    4.59,
                    2.0,
                    rgb(0x875acc),
                    rgb(0x472783),
                );
                // A little crescent resting on a patch of midnight plumage.
                for i in 0..=20 {
                    let u = f64::from(i) / 20.0;
                    let a = 0.54 + 0.163 * f64::cos(-1.87 + 4.10 * u);
                    let y = 18.1 + 3.59 * f64::sin(-1.87 + 4.10 * u);
                    self.ball(
                        studio,
                        at(a, y, 0.56),
                        0.45 + 1.17 * f64::sin(PI * u),
                        rgb(0xffe098),
                        Down,
                    );
                }
                pin(
                    studio,
                    0.128,
                    17.1,
                    1.43,
                    1.39,
                    1.54,
                    0.87,
                    rgb(0xcab6ee),
                    Down,
                );
            }

            return;
        }
        // The five bosses use distinct coats and fastenings from the flock portraits.
        let jacket = if self.role == Watcher {
            rgb(0x153ad9)
        } else if self.role == CartKing {
            rgb(0xe94813)
        } else if self.role == Doorkeeper {
            rgb(0x0a7f96)
        } else if self.role == Captain {
            rgb(0xe91026)
        } else {
            rgb(0x302697)
        };
        // The five bosses retain their full builds. Give their uniforms
        // a shaded seam and a narrow line of gold braid at the lower hem.
        self.egg(
            studio,
            v3(o, b, 0.0),
            w,
            height * h,
            d,
            jacket,
            BossCoat,
            0.0,
            0.0,
        );
        let bib = if self.role == Watcher {
            rgb(0x139aac)
        } else if self.role == CartKing {
            rgb(0xd7cfe1)
        } else if self.role == Doorkeeper {
            rgb(0x15bfbb)
        } else if self.role == Captain {
            rgb(0x6d618d)
        } else {
            rgb(0xf9f1e9)
        };
        let under = if self.role == Watcher {
            rgb(0x8c20b7)
        } else if self.role == CartKing {
            rgb(0x9186a1)
        } else if self.role == Doorkeeper {
            rgb(0x944bbe)
        } else if self.role == Captain {
            rgb(0x982b6b)
        } else {
            rgb(0xb1a4c8)
        };
        let neckline = if self.role == Watcher {
            14.6
        } else if self.role == CartKing {
            13.0
        } else if self.role == Doorkeeper {
            15.0
        } else if self.role == Captain {
            16.0
        } else {
            14.0
        };
        ruff(
            studio,
            5,
            1.18,
            neckline + 1.0,
            6.0,
            4.6,
            1.0,
            under,
            self.plum,
        );
        ruff(studio, 4, 1.09, neckline - 2.6, 5.0, 4.9, 2.0, bib, under);
        ruff(
            studio,
            3,
            0.88,
            neckline - 6.0,
            3.7,
            5.0,
            2.5,
            mix(bib, self.light, 0.2),
            bib,
        );
        for side in [-1.0, 1.0] {
            if self.role == Watcher {
                // An ultramarine flyer's jacket with a single zip and rolled collar.
                for i in 0..=22 {
                    let a = f64::from(i) * 0.067;
                    let y = 14.65 - 10.66 * f64::sin(a);
                    self.ball(studio, at(a * side, y, 1.0), 2.25, ink, Satin);
                    self.ball(studio, at(a * side, y + 0.45, 2.76), 1.63, brass, Gold);
                }
                pin(
                    studio,
                    side * 0.59,
                    15.28,
                    0.82,
                    2.26,
                    2.26,
                    1.29,
                    brass,
                    Gold,
                );
            } else if self.role == CartKing {
                // Two broad braces wrap from the back into the basket rail.
                for i in 0..=19 {
                    let a = 0.72 + f64::from(i) * 0.059;
                    let y = 13.7 - 1.12 * f64::from(i);
                    pin(studio, a * side, y, 0.75, 3.81, 3.67, 1.53, blue, Satin);
                    self.ball(
                        studio,
                        at(a * side - 0.126 * side, y, 1.88),
                        1.54,
                        brass,
                        Gold,
                    );
                    self.ball(
                        studio,
                        at(a * side + 0.126 * side, y, 1.88),
                        1.54,
                        brass,
                        Gold,
                    );
                }
                for i in 0..13 {
                    let a = 0.062 * f64::from(i);
                    self.ball(studio, at(a * side, 13.75, 1.04), 1.51, brass, Gold);
                    self.ball(studio, at(a * side, 20.67, 0.86), 1.36, brass, Gold);
                }
                for i in 1..=3 {
                    let a = 0.223 * f64::from(i) * side;
                    wire(
                        studio,
                        at(a, 15.2, 1.09),
                        at(a, 19.6, 1.12),
                        1.0,
                        ivory,
                        Satin,
                    );
                }
                pin(
                    studio,
                    0.703 * side,
                    13.5,
                    1.8,
                    3.65,
                    3.65,
                    1.67,
                    ink,
                    Satin,
                );
                pin(
                    studio,
                    0.703 * side,
                    13.5,
                    2.64,
                    3.19,
                    3.19,
                    1.67,
                    brass,
                    Gold,
                );
            } else if self.role == Doorkeeper {
                // A swept velvet collar and crossed lapels.
                let upper = v3(-7.0, -9.0, side * 24.2);
                let lower = v3(19.0, 11.0, side * 13.0);
                self.span(studio, lower, upper, 8.1, 3.2, rgb(0x31216b), Satin, Z);
                self.arc(
                    studio,
                    upper,
                    v3(9.0, -13.0, side * 27.0),
                    lower,
                    1.32,
                    1.22,
                    brass,
                    Gold,
                    25,
                );
                for i in 0..=19 {
                    let a = f64::from(i) * 0.059;
                    let y = 15.0 - 9.0 * a;
                    self.ball(studio, at(a * side, y, 0.35), 3.13, ink, Satin);
                    self.ball(studio, at(a * side, y, 2.9), 1.49, brass, Gold);
                }
                pin(
                    studio,
                    side * 0.67,
                    14.9,
                    0.67,
                    1.69,
                    1.69,
                    1.17,
                    brass,
                    Gold,
                );
            } else if self.role == Captain {
                // A blue racing chevron between white and gold braid.
                for i in 0..=21 {
                    let a = f64::from(i) * 0.068;
                    let y = 18.65 - 9.18 * a;
                    pin(studio, a * side, y, 0.36, 2.28, 4.3, 1.28, ink, Satin);
                    self.ball(studio, at(a * side, y - 2.5, 1.18), 1.32, ivory, Satin);
                    self.ball(studio, at(a * side, y + 2.57, 1.11), 1.57, brass, Gold);
                }
            } else {
                // Full dress uniform with a gold fringe and braided double chain.
                for i in 0..=23 {
                    let a = f64::from(i) * 0.056;
                    self.ball(
                        studio,
                        at(a * side, 19.0 - 6.45 * a * a, 0.94),
                        1.44,
                        brass,
                        Gold,
                    );
                    self.ball(
                        studio,
                        at(a * side, 14.0 - 5.3 * a * a, 1.04),
                        1.41,
                        brass,
                        Gold,
                    );
                }
                let tip = v3(2.0, 3.0, side * 23.21);
                self.egg(studio, tip, 11.3, 3.2, 6.1, ink, Satin, 0.16, 0.0);
                for i in -3..=3 {
                    let q = tip
                        + v3(
                            f64::from(i) * 2.76,
                            1.48 + 0.35 * f64::from(i),
                            side * (5.74 - 0.29 * f64::from(i) * f64::from(i)),
                        );
                    self.span(
                        studio,
                        q,
                        q + v3(1.0, 7.16 - f64::from(i32::abs(i)) * 0.42, side * 1.71),
                        1.57,
                        1.3,
                        brass,
                        Gold,
                        Z,
                    );
                    self.ball(studio, q, 1.94, brass, Gold);
                }
                pin(
                    studio,
                    0.62 * side,
                    15.18,
                    1.0,
                    2.24,
                    2.24,
                    1.34,
                    brass,
                    Gold,
                );
            }
        }
        if self.role == Watcher {
            for i in 0..=14 {
                self.ball(
                    studio,
                    at(0.0, 15.0 + 0.82 * f64::from(i), 0.46),
                    1.09,
                    brass,
                    Gold,
                );
            }
            pin(studio, 0.0, 15.88, 1.18, 1.85, 2.4, 1.64, brass, Gold);
        }
        if self.role == CartKing {
            wire(
                studio,
                at(0.0, 15.2, 1.09),
                at(0.0, 19.6, 1.12),
                1.0,
                ivory,
                Satin,
            );
        }
        if self.role == Doorkeeper {
            pin(studio, 0.0, 15.8, 1.82, 4.7, 5.24, 2.68, brass, Gold);
            pin(
                studio,
                0.0,
                15.8,
                3.32,
                3.32,
                4.13,
                1.85,
                rgb(0xdb2cf4),
                Glass,
            );
        }
    }
}
