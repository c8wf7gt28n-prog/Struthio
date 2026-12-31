//! Moments of the flight that the playfield marks with light.
use super::*;

/// A moment of the flight that the playfield marks with light.
pub(super) struct Flash {
    pub(super) mark: Mark,
    pub(super) start: f32,
    pub(super) x: f32,
    pub(super) y: f32,
}
#[derive(PartialEq)]
pub(super) enum Mark {
    Spark,
    AllSparks,
    Egg,
    Clash,
    JoustWin,
    BossHit,
    BossBeaten,
    DuelOpens,
    Death,
    Dart,
    Bump,
    /// On a perch, and how hard.
    Landing {
        perch: String,
        impact: f32,
    },
}

impl View<'_> {
    // The first flash stays at the pickup. Its matching afterglow follows
    // the pilot, so collection still reads during a very fast climb.
    pub(super) fn reward(&self, x: f32, y: f32) {
        let Some(hit) = self
            .arena
            .bursts
            .iter()
            .rev()
            .find(|b| matches!(b.mark, Mark::Egg | Mark::Spark))
        else {
            return;
        };
        let q = (self.tick - hit.start).max(0.) / 30.;
        if q >= 1. {
            return;
        }
        let light = if hit.mark == Mark::Egg {
            "light0"
        } else {
            "light1"
        };
        let size = if self.still {
            65.
        } else {
            59. + 28. * (PI * q).sin()
        };
        self.stamp(light, x, y, size, size, 0., 1. - smooth(q));
        if self.still {
            return;
        }
        let r = 34. - 19. * smooth(q);
        for i in 0..3 {
            let a = i as f32 * TAU / 3. + 2.5 * smooth(q);
            let w = 8.5 * (PI * q).sin();
            self.stamp("egg7", x + r * a.cos(), y + r * a.sin(), w, w, q, 0.94);
        }
    }

    pub(super) fn feedback(&self) {
        for b in &self.arena.bursts {
            let age = (self.tick - b.start).max(0.);
            if age > 48. {
                continue;
            }
            let x = b.x.rem_euclid(256.);
            let y = self.y(b.y);
            let q = (age / 22.).min(1.);
            let fade = 1. - q;
            let u = if self.still { 0.15 } else { 1. - fade.powi(3) };
            match &b.mark {
                Mark::Spark
                | Mark::Egg
                | Mark::JoustWin
                | Mark::BossHit
                | Mark::Clash
                | Mark::Death
                | Mark::Bump => {
                    let spark = b.mark == Mark::Spark;
                    let egg = b.mark == Mark::Egg;
                    let death = b.mark == Mark::Death;
                    let wave = &format!("wave{}", ((q * 4.) as usize).min(3));
                    let key = if spark {
                        wave.as_str()
                    } else if egg {
                        "echo"
                    } else {
                        "flare"
                    };
                    let w = if spark { 28. + 42. * u } else { 42. + 9. * u };
                    self.stamp(key, x, y, w, w, 0., fade);
                    if !self.still {
                        for j in 0..6 {
                            let a = TAU * (j as f32 + q * 0.33) / 6.;
                            let r = 8. + u * (if j % 2 == 1 { 19. } else { 27. });
                            let dy = if death {
                                q * q * 23.
                            } else {
                                -8. * q * (2. - q)
                            };
                            let key = if egg {
                                "star".into()
                            } else {
                                format!("{}{}", if spark { "chip" } else { "down" }, j)
                            };
                            let size = if egg { 8. } else { 14. };
                            self.stamp(
                                &key,
                                x + r * a.sin(),
                                y - r * a.cos() + dy,
                                size,
                                size,
                                q * 2.6,
                                fade,
                            );
                        }
                    }
                }
                Mark::Landing { impact, .. } if !self.still && age < 9. => {
                    let t = age / 9.;
                    let weight = ((impact - 384.) / 512.).clamp(0., 1.);
                    let spread = 1. - (1. - t).powi(2);
                    self.stamp("ripple", x, y - 2., 12. + spread * 21., 4., 0., 1. - t);
                    for side in [-1., 1.] {
                        let w = (10. + weight * 9.) * (1. - t * t);
                        let edge = x + side * (9. + (8. + 8. * weight) * spread);
                        self.stamp(
                            "puff",
                            edge,
                            y - 2. - t * (2. + weight * 3.),
                            side * w,
                            w * 0.42,
                            0.,
                            1.,
                        );
                        if weight > 0.45 {
                            self.stamp(
                                "wash",
                                edge + side * 4.,
                                y - 3. - 7. * t,
                                side * w,
                                w * 0.6,
                                0.,
                                1.,
                            );
                        }
                    }
                }
                Mark::Dart => self.stamp("lift", x, y, 10., 26., 0., fade),
                Mark::BossBeaten | Mark::AllSparks | Mark::DuelOpens => {
                    let t = age / 48.;
                    let (label, win) = match b.mark {
                        Mark::BossBeaten => ("Rival beaten!", true),
                        Mark::AllSparks => ("All Sparks!", true),
                        _ => ("Fly!", false),
                    };
                    if win && !self.still {
                        for i in 0..18 {
                            let angle = i as f32 * 2.39996;
                            let x = 128. + angle.cos() * (25. + 120. * t);
                            let y = self.h * 0.28 + angle.sin() * 90. * t + 75. * t * t;
                            self.stamp("star", x, y, 6., 8., angle + t * 4., 1. - t * t);
                        }
                    }
                    let cy = self.top + K * (self.h * 0.28 - u * 8.);
                    let alpha = ((1. - t) * 4.).min(1.);
                    let mut ink = hex(0x082154);
                    ink.a = alpha;
                    let mut sun = hex(0xffda63);
                    sun.a = alpha;
                    for (x, y) in [(-2., 0.), (2., 0.), (0., -2.), (0., 3.)] {
                        self.art.text(label, 195. + x, cy + y, 29., ink);
                    }
                    self.art.text(label, 195., cy, 29., sun);
                }
                Mark::Landing { .. } => {}
            }
        }
    }
}
