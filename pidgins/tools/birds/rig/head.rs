//! Articulated head, bill, brows and character-specific accessories.
use super::*;
impl Bird {
    // Plumes have a broad shoulder and a tapered, wind-bent end. Direction
    // comes from the head pose. A short delay at each tip follows the stroke.
    #[allow(clippy::too_many_arguments)]
    fn plume(
        &self,
        studio: &mut Studio,
        a: V,
        b: V,
        c: V,
        root: f64,
        middle: f64,
        color: V,
        pole: V,
        mut count: i32,
    ) {
        // Aligned sweeps with long overlapping roots and a tapered terminal tuft.
        // The tangent at each sample follows the quadratic bend of the shaft.
        count = i32::max(5, count - 1);
        for i in 0..count {
            let t = (f64::from(i) + 0.5) / f64::from(count);
            let left = mix(a, b, t);
            let right = mix(b, c, t);
            let pos = mix(left, right, t);
            let tangent = (right - left) * 2.0;
            let radius = root * (1.0 - t) + middle * f64::sin(t * PI);
            let d = tangent.unit()
                * f64::max(
                    radius * 1.39,
                    tangent.norm() * f64::min(0.31, (1.0 - t) * 0.998),
                );
            self.span(
                studio,
                pos - d,
                pos + d,
                radius,
                0.90 * radius,
                mix(color, self.light, 0.14 * t),
                Down,
                pole,
            );
        }
    }
    // The Bounder's tuft width is an authored distance in studio units.
    #[allow(clippy::approx_constant)]
    fn crest(&self, studio: &mut Studio) {
        let drift = self.tufts * 0.88;
        if self.role == Bounder {
            // The Bounder has a quail's bouncing comma and two honey patches.
            let warm = rgb(0xf49725);
            self.plume(
                studio,
                v3(-7.0, -19.0, 0.0),
                v3(-0.6, -32.0 + drift, 0.0),
                v3(9.0, -26.0 + drift, 0.0),
                2.76,
                0.8,
                self.shade,
                Z,
                6,
            );
            self.egg(
                studio,
                v3(10.0, -25.8 + drift, 0.0),
                6.28,
                3.99,
                4.88,
                warm,
                Down,
                0.47,
                0.0,
            );
            for side in [-1.0, 1.0] {
                self.plume(
                    studio,
                    v3(4.0, -18.0, side * 6.0),
                    v3(-10.0, -23.0, side * 9.0),
                    v3(-22.0, -13.0 + drift, side * 10.0),
                    4.0,
                    1.36,
                    mix(warm, self.plum, 0.4),
                    Z,
                    6,
                );
                self.plume(
                    studio,
                    v3(3.0, -4.0, side * 22.8),
                    v3(-8.0, -7.0, side * 23.0),
                    v3(-20.0, -12.0 + drift, side * 15.0),
                    2.65,
                    1.7,
                    mix(warm, self.light, 0.61),
                    Z,
                    6,
                );
                for j in 0..3 {
                    let u = 1.04 + 0.142 * f64::from(j);
                    let v = 0.236 + 0.072 * f64::from(i32::abs(j - 1));
                    let dot = v3(
                        f64::cos(u) * f64::cos(v),
                        f64::sin(v),
                        side * f64::sin(u) * f64::cos(v),
                    );
                    self.ball(studio, dot * (self.skull - 0.53), 1.4, rgb(0xffdb85), Down);
                }
            }
        }
        if self.role == Hunter {
            // A cardinal's red pennant sweeps back into a dark, forked fan.
            for i in -1..=1 {
                let h = f64::from(i32::abs(i));
                let z = f64::from(i) * 6.0;
                self.plume(
                    studio,
                    v3(8.0, -13.0, z),
                    v3(-1.0, -24.0 + h * 5.0, z * 1.4),
                    v3(-19.0 - h * 5.0, -31.0 + 8.0 * h + drift, z * 1.6),
                    5.74,
                    2.59,
                    if h != 0.0 {
                        rgb(0x9d1e3c)
                    } else {
                        rgb(0xff4645)
                    },
                    Z,
                    6,
                );
            }
            for s in [-1.0, 1.0] {
                self.plume(
                    studio,
                    v3(6.0, -3.0, 19.86 * s),
                    v3(-7.0, -2.0, 24.1 * s),
                    v3(-27.0, -10.0 + drift, 11.0 * s),
                    2.9,
                    1.64,
                    rgb(0x67152a),
                    Z,
                    6,
                );
                self.plume(
                    studio,
                    v3(7.0, 0.12, 20.4 * s),
                    v3(-9.0, 7.0, 22.5 * s),
                    v3(-24.0, -0.33 + drift, 14.0 * s),
                    2.2,
                    1.1,
                    rgb(0xff9b6b),
                    Z,
                    6,
                );
            }
        }
        if self.role == Shadow {
            // The Shadow's two violet ear tufts are visible from the back.
            for s in [-1.0, 1.0] {
                self.plume(
                    studio,
                    v3(0.0, -14.0, s * 11.0),
                    v3(-2.0, -11.0, s * 20.0),
                    v3(-19.0, -26.0 + drift, s * 24.0),
                    6.43,
                    2.44,
                    rgb(0x372252),
                    X,
                    6,
                );
                self.plume(
                    studio,
                    v3(-3.0, -11.0, s * 15.0),
                    v3(-7.0, -8.0, s * 20.0),
                    v3(-22.0, -17.0 + drift, s * 22.0),
                    3.73,
                    1.93,
                    rgb(0x5c388c),
                    X,
                    6,
                );
                self.plume(
                    studio,
                    v3(5.0, -13.0, s * 11.0),
                    v3(2.0, -11.0, s * 21.0),
                    v3(-11.0, -21.0 + drift, s * 23.0),
                    3.26,
                    2.64,
                    rgb(0xbf92ff),
                    X,
                    6,
                );
                self.plume(
                    studio,
                    v3(4.0, 1.0, s * 19.6),
                    v3(-6.0, 7.0, s * 23.6),
                    v3(-12.0, 1.0, s * 24.0),
                    3.0,
                    1.4,
                    rgb(0xb68afa),
                    Z,
                    6,
                );
            }
        }
    }
    fn coronet(&self, studio: &mut Studio) {
        // The royal house shares a jewelled band. Diameter, cap, points,
        // setting and rake vary with the bird wearing it.
        let rake = if self.role == Watcher {
            -0.24
        } else if self.role == CartKing {
            -0.31
        } else if self.role == Doorkeeper {
            0.18
        } else if self.role == Captain {
            0.08
        } else {
            0.07
        };
        let w = if self.role == Watcher {
            9.44
        } else if self.role == CartKing {
            12.8
        } else if self.role == Doorkeeper {
            11.3
        } else if self.role == Captain {
            9.7
        } else {
            14.11
        };
        let gem = rgb(if self.role == Watcher {
            0x149cff
        } else if self.role == CartKing {
            0xff0342
        } else if self.role == Doorkeeper {
            0xb01dff
        } else if self.role == Captain {
            0xfd182a
        } else {
            0x6e46ff
        });
        let mount = v3(
            if self.role == Watcher {
                -4.0
            } else if self.role == CartKing {
                -5.0
            } else if self.role == Captain {
                -0.3
            } else if self.role == Doorkeeper {
                3.8
            } else {
                0.0
            },
            if self.role == Captain {
                -22.6
            } else if self.role == Doorkeeper {
                -20.47
            } else {
                -18.69
            },
            if self.role == CartKing { -1.0 } else { 0.0 },
        );
        let gild = rgb(0xffbe2d);
        let q = |x: f64, y: f64, z: f64| mount + v3(x, y, z).pitch(rake);
        let flat = |studio: &mut Studio, y: f64, a: f64, h: f64, col: V, mat: Finish| {
            self.egg(studio, q(0.0, y, 0.0), a, h, a, col, mat, rake, 0.0);
        };
        if self.role != Doorkeeper {
            flat(
                studio,
                -2.3,
                w - 0.75,
                if self.role == CartKing { 7.5 } else { 3.74 },
                if self.role == CartKing {
                    rgb(0xe40f32)
                } else {
                    rgb(0x672465)
                },
                Satin,
            );
        }
        flat(studio, -1.0, w, 3.98, gild, Gold);
        flat(studio, 0.68, w + 0.52, 1.48, rgb(0xf49712), Gold);
        let points = if self.role == Doorkeeper {
            5
        } else if self.role == CartKing {
            6
        } else {
            7
        };
        for j in 0..points {
            let a = 2.0 * PI * f64::from(j) / f64::from(points) + 0.47;
            let f = f64::cos(a);
            let s = f64::sin(a);
            let front = j == 0;
            let h = if front {
                if self.role == Doorkeeper {
                    12.3
                } else if self.role == Captain {
                    8.7
                } else {
                    10.4
                }
            } else if self.role == CartKing {
                8.1
            } else if self.role == Captain {
                7.1
            } else {
                8.4
            };
            let l = w + (if self.role == Doorkeeper { 2.3 } else { 0.88 });
            let tip = q(l * f, -h, l * s);
            let dir = v3(f, 0.0, s).pitch(rake);
            self.span(
                studio,
                q((w - 2.0) * f, 1.0, (w - 2.0) * s),
                tip,
                if self.role == Doorkeeper { 3.1 } else { 3.85 },
                2.07,
                gild,
                Gold,
                dir,
            );
            if self.role != Doorkeeper {
                self.ball(
                    studio,
                    tip,
                    if self.role == Veteran { 1.32 } else { 1.65 },
                    gild,
                    Gold,
                );
            }
            if front || self.role == CartKing || self.role == Doorkeeper {
                let spot = q(w * f, if front { -4.02 } else { -3.35 }, w * s);
                let sz = if front {
                    if self.role == Doorkeeper {
                        4.31
                    } else {
                        3.61
                    }
                } else {
                    1.86
                };
                let along = v3(-s, 0.0, f).pitch(rake);
                let up = Y.pitch(rake);
                studio.ellipsoid(
                    self.world(spot),
                    self.axis(along * sz),
                    self.axis(dir * 1.82),
                    self.axis(up * (sz * 1.23)),
                    gild,
                    Gold,
                );
                studio.ellipsoid(
                    self.world(spot + dir * 0.92),
                    self.axis(along * (sz * 0.79)),
                    self.axis(dir * 1.75),
                    self.axis(up * sz),
                    gem,
                    Glass,
                );
                if front {
                    self.ball(
                        studio,
                        spot + dir * 2.5 - up * 1.31 + along * 0.74,
                        0.82,
                        self.white,
                        Glow,
                    );
                }
            }
        }
        if self.role == Veteran {
            for s in [-1.0, 1.0] {
                for j in 0..4 {
                    let h = f64::from(j) * 1.73;
                    let l = s * (w - 2.1 + f64::from(j) * 1.13);
                    self.span(
                        studio,
                        q(6.0, -h, l),
                        q(6.0, -h - 3.95, l + s * (5.05 - f64::from(j) * 0.89)),
                        1.8,
                        1.08,
                        gild,
                        Gold,
                        X,
                    );
                }
            }
        }
    }
    fn aviators(&self, studio: &mut Studio) {
        // Peer over the rims while perched, pull them up in a dive.
        let mut rise = sat((self.pose.spread - 0.28) * 1.45);
        if self.frame == 42 {
            rise = 0.74;
        } else if self.frame == 43 {
            rise = 0.24;
        } else if self.pose.ground {
            rise = 0.0;
        }

        let slide = 2.14 - 8.55 * rise + self.tufts * 0.23;
        let glass = rgb(0x271635);
        for s in [-1.0, 1.0] {
            let out = v3(0.91, 0.0, 0.415 * s);
            let across = v3(-0.415, 0.0, 0.91 * s);
            let mid = out * 22.94 + Y * (3.35 + slide);
            let lens = |studio: &mut Studio,
                        q: V,
                        width: f64,
                        high: f64,
                        depth: f64,
                        color: V,
                        mat: Finish| {
                studio.ellipsoid(
                    self.world(q),
                    self.axis(out * depth),
                    self.axis(across * width),
                    self.axis(Y * high),
                    color,
                    mat,
                );
            };
            lens(studio, mid, 10.79, 6.14, 1.61, self.gold, Gold);
            lens(studio, mid + out * 0.61, 9.48, 4.93, 1.73, glass, Glass);
            lens(
                studio,
                mid + out * 1.02 + Y * 2.27,
                8.11,
                2.22,
                1.27,
                rgb(0x614085),
                Glass,
            );
            self.span(
                studio,
                mid + out * 2.14 - Y * 2.47 + across * 2.23,
                mid + out * 2.36 + Y * 0.44 - across * 3.65,
                0.73,
                0.51,
                rgb(0xb4e9ff),
                Glow,
                Z,
            );
            self.ball(
                studio,
                mid + out * 2.00 - Y * 2.69 + across * 4.05,
                0.94,
                self.white,
                Glow,
            );
            self.arc(
                studio,
                mid + across * 9.81 - Y * 2.12,
                v3(4.0, -5.0, 26.0 * s),
                v3(-8.0, -3.0, 18.0 * s),
                1.19,
                0.89,
                self.gold,
                Gold,
                28,
            );
        }
        self.arc(
            studio,
            v3(24.35, 0.86 + slide, 4.0),
            v3(26.0, -1.17 + slide, 0.0),
            v3(24.35, 0.86 + slide, -4.0),
            0.96,
            0.96,
            self.gold,
            Gold,
            8,
        );
    }
    fn whiskers(&self, studio: &mut Studio) {
        let old = self.role == Veteran;
        let base = if old { rgb(0xf8ebdb) } else { rgb(0xca3018) };
        for s in [-1.0, 1.0] {
            let f = |x: f64, y: f64, z: f64| v3(x, y, z * s);
            let root = f(self.skull - 1.7, 6.54, 6.55);
            let breeze = self.tufts * 0.88;
            if old {
                self.plume(
                    studio,
                    f(0.0, -6.0, 16.5),
                    f(-14.0, 2.0, 24.0),
                    f(-23.0, -9.0 + breeze, 17.0),
                    6.4,
                    3.16,
                    base,
                    Z,
                    6,
                );
                self.plume(
                    studio,
                    f(3.0, 1.0, 16.5),
                    f(-14.0, 9.8, 23.0),
                    f(-26.0, 0.4 + breeze, 17.0),
                    6.3,
                    2.36,
                    self.white,
                    Z,
                    6,
                );
                self.plume(
                    studio,
                    f(4.0, 7.0, 16.0),
                    f(-14.0, 17.8, 22.0),
                    f(-27.0, 8.0 + breeze, 14.0),
                    4.5,
                    2.44,
                    base,
                    Z,
                    6,
                );
                for j in -2..=2 {
                    let k = f64::from(i32::abs(j));
                    let end = f(
                        9.22 - f64::from(j) * 1.39,
                        1.84 + 2.91 * k + breeze,
                        28.29 - k * 2.27,
                    );
                    self.plume(
                        studio,
                        root + Y * (f64::from(j) * 0.89),
                        f(
                            18.0 - f64::from(j) * 1.26,
                            20.25 - k * 1.43,
                            24.22 - f64::from(j) * 1.12,
                        ),
                        end,
                        2.39,
                        2.07,
                        mix(base, rgb(0xb08dac), 0.128 * f64::from(i32::max(0, j))),
                        X,
                        13,
                    );
                }
            } else {
                for j in -2..=2 {
                    let end = f(
                        6.0 - f64::from(j) * 1.28,
                        5.36 + f64::from(j) * 3.6 + breeze + 0.88 * f64::from(i32::abs(j)),
                        28.91 - f64::from(i32::abs(j)) * 1.99,
                    );
                    self.plume(
                        studio,
                        root + Y * (f64::from(j) * 0.86),
                        f(
                            14.0 + f64::from(j) * 0.38,
                            11.96 + f64::from(j) * 2.22,
                            23.0 - f64::from(j) * 0.88,
                        ),
                        end,
                        2.65,
                        2.03,
                        mix(base, rgb(0xff8f30), 0.36 - f64::from(j) * 0.141),
                        X,
                        8,
                    );
                }
            }
        }
    }
    fn regalia(&self, studio: &mut Studio) {
        if self.enemy {
            self.crest(studio);
            return;
        }
        if !self.boss {
            return;
        }
        if self.role == Watcher {
            self.aviators(studio);
        }
        if self.role == CartKing || self.role == Veteran {
            self.whiskers(studio);
        }
        if self.role == Doorkeeper {
            for side in [-1.0, 1.0] {
                for i in 0..4 {
                    let q = v3(
                        7.5 - f64::from(i * 2),
                        -15.0 + f64::from(i * 4),
                        side * (7.0 + f64::from(i) * 1.33),
                    );
                    let end = v3(
                        -24.0 - f64::from(i) * 2.47,
                        -25.0 + f64::from(i) * 6.06 + self.tufts,
                        side * (13.0 + 1.84 * f64::from(i)),
                    );
                    let dark = mix(rgb(0x282142), rgb(0x593b88), 0.07 * f64::from(i));
                    self.plume(
                        studio,
                        q,
                        v3(
                            -12.0,
                            -22.0 + f64::from(i) * 13.0,
                            side * (19.0 + f64::from(i) * 0.56),
                        ),
                        end,
                        5.65,
                        4.37,
                        dark,
                        Z,
                        6,
                    );
                    self.plume(
                        studio,
                        q - Y * 1.33,
                        v3(
                            -12.0,
                            -24.0 + f64::from(i) * 13.0,
                            side * (25.0 + f64::from(i) * 0.56),
                        ),
                        end + v3(1.0, -1.94, side * 1.19),
                        2.16,
                        1.89,
                        mix(dark, self.light, 0.22),
                        Z,
                        6,
                    );
                }
                let stud = v3(8.91, 1.29, side * 18.54);
                let pearl = stud + v3(self.tufts * 0.49, 4.12, side * 1.17);
                self.ball(studio, stud, 1.81, self.gold, Gold);
                self.span(studio, stud, pearl, 1.0, 0.91, self.gold, Gold, Z);
                self.ball(studio, pearl, 3.36, self.gold, Gold);
                self.ball(
                    studio,
                    pearl + v3(1.44, -0.43, 1.95 * side),
                    1.90,
                    rgb(0x942acf),
                    Glass,
                );
                self.ball(
                    studio,
                    pearl + v3(2.22, -1.32, 3.12 * side),
                    0.64,
                    self.white,
                    Glow,
                );
            }
        }
        if self.role == Captain {
            for i in -2..=2 {
                let start = v3(11.0, -15.86, 5.1 * f64::from(i));
                self.plume(
                    studio,
                    start,
                    v3(-4.0, -26.0 + f64::from(i32::abs(i)), f64::from(i) * 7.8),
                    v3(
                        -29.0,
                        -18.0 + f64::from(i * 3) + self.tufts,
                        5.9 * f64::from(i),
                    ),
                    4.7,
                    3.11,
                    rgb(0x201b3e),
                    Z,
                    6,
                );
            }
            let crimson = rgb(0xee1032);
            for i in 0..44 {
                let a = f64::from(i) * PI / 22.0;
                self.egg(
                    studio,
                    v3(
                        18.7 * f64::cos(a),
                        -12.3 + 0.48 * f64::cos(a),
                        18.7 * f64::sin(a),
                    ),
                    2.22,
                    3.09,
                    6.3,
                    crimson,
                    Satin,
                    0.0,
                    a,
                );
            }
            self.ball(studio, v3(-19.0, -10.0, 5.0), 4.63, rgb(0xb60b31), Satin);
            for k in [-1, 1] {
                self.plume(
                    studio,
                    v3(-18.0, -10.0, 5.0),
                    v3(-32.0, -10.0 + f64::from(k * 10), 7.0),
                    v3(-39.0, -11.0 + f64::from(k) * 8.32 + self.tufts * 2.6, 9.0),
                    3.61,
                    1.92,
                    crimson,
                    Z,
                    6,
                );
            }
        }
        self.coronet(studio);
    }
    fn eyes(&self, studio: &mut Studio, side: f64) {
        let soft = self.pilot
            || self.baby
            || self.role == Bounder
            || self.frame == 59
            || self.frame == 60
            || self.frame == 65
            || self.frame == 62
            || self.frame == 53;
        let mut ink = if self.role == Veteran {
            self.white
        } else if soft {
            mix(self.shade, self.plum, 0.24)
        } else {
            mix(self.shade, rgb(0x150f29), 0.69)
        };
        if self.baby {
            ink = mix(self.shade, rgb(0x381640), 0.37);
        }
        if (self.frame == 3 || self.frame == 43 || self.frame == 65) && soft {
            return;
        }
        // Thick feather brows for the captains. Soft arcs on the little birds.
        for j in 0..=21 {
            let t = f64::from(j) / 21.0;
            let a = if soft {
                0.71 - 0.393 * t
            } else {
                0.83 - 0.63 * t
            };
            let mut y = if soft {
                -0.457 - 0.061 * f64::sin(PI * t) + 0.058 * side * t
            } else {
                -0.449 + 0.208 * t - 0.043 * f64::sin(PI * t)
            };
            if self.role == Bounder {
                y += 0.074 * t;
            }
            if self.frame == 60 {
                y += 0.069 * side;
            }
            if self.frame == 62 || self.frame == 53 {
                y += 0.131 - 0.212 * t;
            }
            if self.frame == 58 {
                y += 0.088;
            }
            let b = f64::sqrt(1.0 - y * y);
            let normal = v3(f64::cos(a) * b, y, side * f64::sin(a) * b);
            let mut size = if soft {
                0.25 + 0.51 * f64::sin(PI * t)
            } else {
                0.58 + 0.78 * t + 0.66 * f64::sin(PI * t)
            };
            if !soft && (self.role == Veteran || self.role == CartKing) {
                size *= 1.31;
            }
            self.ball(studio, normal * (self.skull + 0.09), size, ink, Down);
        }
        if self.role == Doorkeeper && !self.pose.blink {
            for i in 0..3 {
                self.span(
                    studio,
                    v3(14.3, -5.46, side * 13.07),
                    v3(
                        12.45,
                        -7.45 - 1.39 * f64::from(i),
                        side * (17.31 + f64::from(i) * 0.61),
                    ),
                    0.74,
                    0.67,
                    ink,
                    Down,
                    Z,
                );
            }
        }
    }
    fn beak(&self, studio: &mut Studio) {
        let g = self.pose.gape;
        let a = if self.baby {
            0.91
        } else if self.pilot {
            0.965
        } else if self.role == Bounder {
            0.89
        } else if self.role == Doorkeeper {
            0.92
        } else {
            1.02
        };
        let len = if self.pilot {
            8.25
        } else if self.baby {
            7.31
        } else {
            8.57
        };
        let curl = if self.frame == 53 || self.frame == 62 {
            0.28
        } else {
            2.31
        };
        let gap = 0.44 + g * 6.49;
        let base = v3(self.skull - 1.28, 6.54, 0.0);
        let bill = |studio: &mut Studio,
                    x: f64,
                    y: f64,
                    length: f64,
                    h: f64,
                    width: f64,
                    flex: f64,
                    angle: f64,
                    tone: V| {
            let m = 0.50 * flex;
            self.egg(
                studio,
                base + v3(x, y - m, 0.0),
                1.48 * length,
                1.48 * (h + m),
                1.48 * width * a,
                tone,
                Bill(f64::round(100.0 * m / (h + m)) as u8),
                angle,
                0.0,
            );
        };
        bill(
            studio,
            1.39,
            gap * 0.465 + 0.09,
            6.49,
            gap * 0.61 + 0.49,
            6.93,
            curl + gap * 0.49,
            0.062,
            rgb(0x520f27),
        );
        bill(
            studio,
            1.36,
            gap + 0.48,
            len * 0.793,
            1.54,
            7.01,
            curl + gap * 0.91,
            0.088 + 0.149 * g,
            rgb(0xff8116),
        );
        if g > 0.265 {
            bill(
                studio,
                5.27,
                gap * 0.664 + 0.12,
                2.96,
                1.42,
                4.34,
                0.46 + gap * 0.24,
                0.062,
                rgb(0xff7663),
            );
        }
        bill(
            studio,
            1.42,
            -2.68,
            len * 1.02,
            3.34,
            7.45,
            0.91,
            0.206,
            rgb(0xffb325),
        );
        for s in [-1.0, 1.0] {
            self.egg(
                studio,
                base + v3(4.22, -5.08, s * 2.47),
                0.86,
                0.45,
                0.47,
                rgb(0x9b4719),
                Down,
                0.26,
                0.0,
            );
        }
    }
    pub(super) fn face(&mut self, studio: &mut Studio) {
        self.head = true;
        // A single round cheek line. Eyelids, blush and plumage all turn
        // with this surface and never detach at a sharp change of direction.
        let mood = match self.frame {
            58 => Expression::Rest,
            _ if self.pose.blink => Expression::Blink,
            57 => Expression::LowerLid,
            59 | 63 | 64 => Expression::Smile,
            60 => Expression::Curious,
            61 | 50 => Expression::Brace,
            66 | 22..=24 => Expression::Dive,
            53 | 62 => Expression::Startled,
            2 if self.role == Watcher => Expression::Wink,
            4..=21 => Expression::InFlight,
            _ => Expression::Neutral,
        };
        self.egg(
            studio,
            V::default(),
            self.skull,
            self.skull,
            self.skull,
            self.plum,
            Face(self.role, mood),
            0.0,
            0.0,
        );
        if self.pilot || self.baby {
            // Swept crest and three small tapered cheek feathers.
            for i in 0..3 {
                let index = f64::from(i) - 1.0;
                let h = if self.baby { 7.22 } else { 5.18 };
                let tip = v3(
                    -16.21 - 5.24 * index,
                    -self.skull - h + f64::abs(index) * 2.11 + self.tufts * 0.85,
                    8.88 * index,
                );
                let start = v3(6.0 - index * 2.0, -self.skull * 0.61, 2.0 * index);
                let middle = mix(start, tip, 0.59) - Y * 1.7;
                self.span(
                    studio,
                    start,
                    middle,
                    4.72,
                    5.64,
                    mix(self.plum, self.light, 0.31),
                    Down,
                    Z,
                );
                self.span(
                    studio,
                    mix(start, middle, 0.33),
                    tip,
                    3.03,
                    4.5,
                    mix(self.plum, self.light, 0.17),
                    Down,
                    Z,
                );
            }
            for side in [-1.0, 1.0] {
                for i in 0..3 {
                    let root = v3(12.6, 4.45 + f64::from(i) * 2.04, side * (self.skull * 0.69));
                    let tip = v3(
                        -5.42 + f64::from(i) * 1.66,
                        2.18 + 4.51 * f64::from(i) + self.tufts * 0.68,
                        side * (self.skull + 1.08 - f64::from(i) * 1.76),
                    );
                    self.span(
                        studio,
                        root,
                        tip,
                        3.11,
                        2.81,
                        mix(self.plum, self.light, 0.24 + 0.16 * f64::from(i)),
                        Down,
                        Y,
                    );
                }
            }
        }
        self.eyes(studio, -1.0);
        self.eyes(studio, 1.0);
        self.beak(studio);
        if !self.pilot && !self.baby {
            self.regalia(studio);
        }
        self.head = false;
    }
}
