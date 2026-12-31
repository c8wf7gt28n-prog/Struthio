//! The world behind the perches: the painted stage in its layers, and the
//! daylight that moves across it.
use super::*;

impl View<'_> {
    // The painted landmarks are measured on a 256 × 704 plate. Project the
    // light with the same crop as the rear layer so it stays on the glass,
    // concrete and chrome when the camera tracks the pilot.
    fn daylight(&self, origin: Vec2, mag: f32, t: f32) {
        let project = |x, y| (vec2(x, y) - origin) * mag;
        let glint = |x, y, phase: f32, extent: f32| {
            let p = project(x, y);
            let shine = (0.5 + 0.5 * (1.26 * t + phase).cos()).powi(8);
            let w = extent * mag;
            self.stamp("glint", p.x, p.y, w, 0.32 * w, 0., shine * 0.92);
            self.stamp("egg7", p.x, p.y, w * 0.34, w * 0.34, 0.16, shine * 0.85);
        };
        match self.stage {
            0 => {
                let sun = project(29., 248.);
                let w = (132. + 10. * (t * 0.76).cos()) * mag;
                self.stamp("scene_glow", sun.x, sun.y, w, w, 0., 0.65);
                self.stamp("glint", sun.x, sun.y, w * 1.4, 7., 0., 0.92);
                glint(113., 455., 0., 21.);
                glint(159., 451., 1.4, 26.);
                // A distant flock banks over the ridge above the car park.
                let lead = (t * 10. + 125.).rem_euclid(330.) - 24.;
                for i in 0..4 {
                    let k = i as f32;
                    let beat = t * 6.7 + k * 3.6;
                    let p = project(
                        lead - k * 9.,
                        210. + 8. * (t * 0.7 - k * 0.42).sin() + k * 2.,
                    );
                    self.stamp(
                        "birds",
                        p.x,
                        p.y,
                        (11. - k) * mag,
                        (4.2 + 1.8 * beat.sin()) * mag,
                        0.1 * beat.cos(),
                        0.63,
                    );
                }
            }
            1 => {
                for (x, y, phase) in [
                    (43., 384., 0.),
                    (71., 371., 1.4),
                    (182., 371., 4.),
                    (239., 380., 3.3),
                ] {
                    glint(x, y, phase, 23.);
                }
                // Ripples of reflected light on the wet asphalt.
                for (x, y, w) in [
                    (131., 408., 20.),
                    (232., 460., 34.),
                    (96., 546., 46.),
                    (25., 630., 52.),
                ] {
                    let p = project(x, y);
                    for i in 0..4 {
                        let k = i as f32;
                        let a = t * 1.85 + x + k * 2.16;
                        self.stamp(
                            "glint",
                            p.x + a.sin() * 2.6,
                            p.y + (k - 1.5) * 3.2,
                            w * mag,
                            4.3,
                            -0.04,
                            0.35 + 0.3 * a.cos(),
                        );
                    }
                }
            }
            2 => {
                // Stagger the highlights across separate panes of the doors.
                for (x, y, w, h) in [
                    (141., 204., 30., 23.),
                    (194., 178., 37., 24.),
                    (104., 514., 28., 76.),
                    (141., 515., 33., 84.),
                    (185., 497., 34., 73.),
                    (232., 474., 32., 39.),
                ] {
                    let a = (0.19 * t + (x + 0.15 * y) / 340.).fract();
                    let p = project(x + w * (a - 0.5) * 0.35, y);
                    self.stamp(
                        "gloss",
                        p.x,
                        p.y,
                        w * 0.73 * mag,
                        h * mag,
                        -0.05,
                        0.53 * (PI * a).sin(),
                    );
                }
                glint(181., 231., 2., 29.);
                glint(223., 371., 0., 32.);
            }
            3 => {
                // Cool stripes of skylight, foreshortened down the aisle.
                for i in 0..6 {
                    let k = i as f32;
                    let y = 506. + 5.2 * k * k;
                    let p = project(134. + 13. * (0.51 * t - k * 0.25).sin(), y);
                    self.stamp(
                        "glow",
                        p.x,
                        p.y,
                        (36. + k * 29.) * mag,
                        4. + k * 2.,
                        -0.027,
                        0.56,
                    );
                }
                glint(80., 148., 0.9, 39.);
                glint(166., 221., 0., 31.);
                glint(101., 368., 2.6, 21.);
            }
            4 => {
                // High warehouse windows throw warm shafts between the racks.
                for i in 0..3 {
                    let k = i as f32;
                    let drift = 5. * (0.42 * t + k * 0.38).sin();
                    let p = project(198. - k * 20. + drift, 190. - k * 13.);
                    self.stamp(
                        "glow",
                        p.x,
                        p.y,
                        294. * mag,
                        (26. + k * 7.) * mag,
                        -0.95,
                        0.52,
                    );
                    let floor = project(97. + drift, 492. + k * 53.);
                    self.stamp(
                        "glow",
                        floor.x,
                        floor.y,
                        230. * mag,
                        18. + k * 10.,
                        -0.3,
                        0.46,
                    );
                }
                glint(151., 99., 0.4, 55.);
                glint(148., 430., 2., 38.);
            }
            _ => {}
        }
    }

    pub(super) fn world(&self) {
        let plates = self.art.bg(self.stage);
        let (rear, near) = &*plates;
        let (h, p, t) = (self.h, self.climb, self.t / 60.);
        let depth = [0.36, 0.35, 0.33, 0.36, 0.37, 0.16][self.stage];
        let dolly = if self.still { 0. } else { 16. * p };
        let mag = ((h + 5.) / 704.).max(1.045) * (1. + depth * dolly / 365.);
        let w = 768. / mag;
        let height = h * 3. / mag;
        let gutter = (768. - w) / 2.;
        let x = gutter + (self.pan * 3. * depth).clamp(1. - gutter, gutter - 1.);
        let y = 2111. - height - p * (2110. - height).min(2016. * depth / mag).max(0.);
        let screen = Rect::new(0., 0., 256., h);
        self.sprite(rear, Rect::new(x, y, w, height), screen, 0., WHITE);
        self.daylight(vec2(x, y) / 3., mag, t);
        draw_rectangle(
            0.,
            self.top,
            390.,
            h * K,
            Color::new(0.84, 0.93, 1., if self.stage < 3 { 0.06 } else { 0.09 }),
        );
        let project = |x: f32, b: f32, r: f32| {
            let gain = 1. / (1. - dolly * r / 365.);
            (
                128. + (x - 128. - self.pan * r) * gain,
                h / 2. + (h / 2. - b + p * 672. * r) * gain,
                gain,
            )
        };
        if self.stage == 0 {
            for (i, x, b, r, size) in [
                (0, 55., 349., 0.252, 29.),
                (1, 197., 317., 0.208, 17.),
                (2, 211., 599., 0.426, 47.),
            ] {
                let a = t * 0.28 + i as f32 * 3.1;
                let (x, y, g) = project(x + (a * 0.52).sin() * 7.1, b + a.sin() * 3.1, r);
                self.stamp(
                    if i == 1 {
                        "scene_lagoon"
                    } else {
                        "scene_sunrise"
                    },
                    x,
                    y,
                    size * g,
                    size * 1.3 * g,
                    0.045 * a.sin(),
                    1.,
                );
            }
        }
        for side in [-1., 1.] {
            let right = side > 0.;
            let rate = match (self.stage, right) {
                (0, true) => 0.56,
                (0, false) => 0.67,
                (_, true) => 0.503,
                _ => 0.588,
            };
            let gain = 1. / (1. - dolly * rate / 365.);
            let sh = (h * 3. / gain).min(3580.);
            let space = 3583. - sh;
            let y = space
                - p * (space - 1.).min(2016. * rate)
                - if right {
                    194f32.min(space * 0.155) * (1. - p * 0.55)
                } else {
                    0.
                };
            let trim = [0., 17., 17., 19., 21., 28.][self.stage];
            let edge = trim + 11. - side * self.pan * rate * gain;
            let w = 123. * gain;
            self.sprite(
                near,
                Rect::new(if right { 399. } else { 1. }, y.clamp(1., space), 368., sh),
                Rect::new(if right { 256. - w + edge } else { -edge }, 0., w, h),
                0.,
                WHITE,
            );
        }
        self.stamp(&format!("sky{}", self.stage), 128., h / 2., 256., h, 0., 1.);
        if self.stage == 1 || self.stage == 2 {
            let first = self.stage == 1;
            for (right, b, size) in [(!first, 405., 89.), (first, 694., 79.), (!first, 925., 83.)] {
                let d = if right { -1. } else { 1. };
                let (x, y, g) = project(if right { 267. } else { -11. }, b, 0.71);
                for i in 0..4 {
                    let a = [-0.36, -0.05, 0.37, 0.82][i] + (t * 1.18 + b * 0.013).sin() * 0.047;
                    let len = size * [0.94, 1., 0.95, 0.79][i] * g;
                    self.stamp(
                        if i % 2 == 0 {
                            "scene_fern"
                        } else {
                            "scene_frond"
                        },
                        x + d * len * a.cos() / 2.,
                        y + len * a.sin() / 2.,
                        d * len,
                        len * 0.54,
                        d * a,
                        1.,
                    );
                }
            }
            let (x, y, g) = project(
                if first { 238. } else { 17. },
                if first { 521. } else { 458. },
                0.731,
            );
            self.stamp(
                if first { "scene_sign0" } else { "scene_sign2" },
                x,
                y,
                32. * g,
                40. * g,
                0.,
                1.,
            );
        } else if self.stage >= 3 && self.stage <= 4 {
            for (x, b, w) in [(222., 347., 38.), (28., 597., 43.), (225., 823., 42.)] {
                let (anchor, y, g) = project(if self.stage == 4 { 256. - x } else { x }, b, 0.69);
                if y < -w * 2. {
                    continue;
                }
                let w = w * g;
                let sway = 0.037 * (t * if self.stage == 3 { 1.6 } else { 1.18 } + b).sin();
                let x = anchor - sway * 96.;
                if y > 0. && y < h + 48. {
                    let mut cable = hex(0x344c6d);
                    cable.a = smooth((h + 48. - y) / 48.);
                    draw_line(
                        (x + y * sway) * K,
                        self.top,
                        x * K,
                        self.top + y * K,
                        2.,
                        cable,
                    );
                }
                self.stamp(
                    "scene_beam",
                    x - sway * w,
                    y + w,
                    w * 1.55,
                    w * 1.85,
                    sway,
                    0.8,
                );
                self.stamp("scene_lamp", x, y, w, w * 0.76, sway, 1.);
                self.stamp(
                    "scene_glow",
                    x - sway * w * 0.18,
                    y + w * 0.18,
                    w * 1.2,
                    w * 0.84,
                    sway,
                    1.,
                );
            }
            if self.stage == 3 {
                for (x, b, sign) in [(20., 362., "scene_sign1"), (235., 670., "scene_sign2")] {
                    let (x, y, g) = project(x, b, 0.752);
                    self.stamp(sign, x, y, 35. * g, 45. * g, 0., 1.);
                }
            }
        }
        for d in [-1., 1.] {
            let edge = if self.stage < 3 { 39. } else { 29. };
            self.stamp(
                "edge",
                128. + d * (128. - edge / 2.),
                h / 2.,
                -d * edge,
                h,
                0.,
                1.,
            );
        }
        let ray = if self.stage >= 4 { 1. } else { -1. };
        self.stamp(
            "halo",
            128. + ray * 108. - self.pan * 0.31,
            2. + p * 28.,
            216.,
            216.,
            0.,
            0.85,
        );
        self.stamp(
            "beam",
            128. + ray * 36. - self.pan * 0.31,
            h * 0.32 - 38. + p * 16.,
            -ray * 223.,
            h * 0.65,
            0.,
            0.75,
        );
        // Slow airborne dust behind the playfield and a few closer pieces that
        // catch the breeze. Their horizontal drift follows the camera pan.
        let (item, wind, fall, twirl) = [
            ("feather", 4.2, 3., 0.59),
            ("leaf", 8.1, 6.4, 1.41),
            ("leaf", -5.3, 4.6, 1.16),
            ("receipt", 1.9, 5., 0.84),
            ("down3", -1.2, 2.6, 0.49),
            ("feather", 2., 3., 0.5),
        ][self.stage];
        for i in 0..19 {
            let k = i as f32;
            let near = i % 7 == 0;
            let depth = if near {
                0.46 + k * 0.012
            } else {
                0.21 + k * 0.009
            };
            let a = t * twirl * (0.72 + k * 0.034) + k;
            let x = (k * 43.03 + wind * t * depth + a.sin() * 12. * depth - self.pan * depth)
                .rem_euclid(296.)
                - 20.;
            let y = (k * 71.89 + t * fall * depth * 1.7 + p * 672. * depth + 3. * (a * 1.6).cos())
                .rem_euclid(h + 40.)
                - 20.;
            if near {
                self.stamp(
                    item,
                    x,
                    y,
                    16. * depth,
                    (9. + 4. * a.cos()) * depth,
                    0.67 * a.sin(),
                    0.62,
                );
            } else {
                let shine = 0.5 + 0.5 * a.cos();
                let r = 1. + 3.5 * depth * shine;
                self.stamp("mote", x, y, r, r, 0., 0.25 + shine * 0.52);
            }
        }
    }
}
