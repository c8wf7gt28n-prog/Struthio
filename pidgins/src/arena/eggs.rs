//! An unseated rival's egg, and the bird that hatches from it.
use super::*;

/// The ticks a rival falls for once it is unseated, the first of them in
/// which it is a dazed bird still, and the ticks its egg takes to hatch.
const FALL: i64 = 30;
const DAZE: i64 = 6;
const HATCH: i64 = 60;

/// The drawing an unseated rival holds itself as while it shows as a bird:
/// dazed as it is knocked out of the air, and on its way out of its egg.
pub(super) fn staged(rival: &Rival, still: bool) -> Option<usize> {
    let timer = rival.timer;
    match rival.lifecycle {
        Life::Dismounted if timer > FALL - DAZE => Some(if still {
            dazed(2.)
        } else {
            dazed((FALL - timer) as f32)
        }),
        Life::Hatching => Some(hatching(if still { 28. } else { (HATCH - timer) as f32 })),
        _ => None,
    }
}

/// The drawing of a dazed bird `t` ticks after it was unseated: knocked
/// back, then its head in, then coming to.
fn dazed(t: f32) -> usize {
    if t < 2. {
        174
    } else if t < 4.6 {
        193
    } else {
        192
    }
}

/// The drawing of a bird `t` ticks into its way out of its egg. It comes
/// up with its head in, looks about, cheeps, gathers itself and is off.
fn hatching(t: f32) -> usize {
    if t < 14. {
        193
    } else if t < 16. {
        192
    } else if t < 32. {
        195
    } else if t < 42. {
        194
    } else if t < 48. {
        193
    } else if t < 54. {
        200
    } else {
        198
    }
}

impl View<'_> {
    /// The egg of an unseated rival, or the bird while it shows as one,
    /// holding itself as `pose`.
    pub(super) fn egg(&self, rival: &Rival, role: usize, pose: Pose, x: f32, feet: f32) {
        let timer = rival.timer as f32;
        let frac = self.tick.fract();
        if rival.lifecycle == Life::Hatching {
            let t = if self.still {
                28.
            } else {
                HATCH as f32 - timer + frac
            };
            self.hatch(role, pose, x, feet, t);
            return;
        }
        let falling = rival.lifecycle == Life::Dismounted;
        // Only the protected six ticks are a daze. From the very first
        // collectible tick onwards the whole egg must be visible.
        if falling && rival.timer > FALL - DAZE {
            let t = if self.still {
                2.
            } else {
                FALL as f32 - timer + frac
            };
            let k = (t / DAZE as f32).clamp(0., 1.);
            // The knock flattens it, and it comes back as it shrinks away.
            let squash = (k * PI * 1.6).sin() * 0.14;
            let size = 36. - 5.5 * k;
            let base = feet - 2. * (PI * k).sin();
            let dazed = Pose {
                stretch: pose.stretch * vec2(1. + squash, 1. - squash),
                ..pose
            };
            let (px, py) = (x * K, self.top + center_y(base, size) * K);
            self.art.flying_bird(role, dazed, px, py, size * K);
            for j in 0..3 {
                let a = t * 0.24 + j as f32 * TAU / 3.;
                let w = 8. + 1.3 * a.sin();
                self.stamp(
                    "egg7",
                    x + 14. * a.cos(),
                    feet - 32. + 3. * a.sin(),
                    w,
                    w,
                    0.46 * (2. * a).sin(),
                    1.,
                );
            }
            return;
        }
        let phase = self.t + rival.id as f32 * 19.;
        let age = 360. - timer + frac;
        let urgent = smooth((age - 292.) / 62.) * smooth((360. - age) / 5.);
        let pulse = ((age % 120.) * 0.38).sin() * (-(age % 120.) * 0.065).exp();
        let angle = if self.still {
            0.
        } else if falling {
            0.36 * (phase * 0.21).sin()
        } else {
            0.041 * (phase * 0.084).sin()
                + 0.22 * pulse
                + 0.265 * urgent * ((age - 292.) * 0.43).sin()
        };
        let squash = if self.still || falling {
            0.
        } else {
            0.21 * (age * 0.47).sin() * (-age * 0.154).exp()
        };
        let key = if falling || timer > 240. {
            "egg0"
        } else if timer > 120. {
            "egg1"
        } else if timer > 60. {
            "egg2"
        } else {
            "egg3"
        };
        let size = 39. + 4. * (phase * 0.083).sin();
        self.stamp("light0", x, feet - 11., size, size, 0., 0.49);
        let cx = x + 6. * angle.sin();
        self.stamp(
            key,
            cx,
            feet - 11.15 * (1. - squash),
            24. * (1. + 0.6 * squash),
            24. * (1. - squash),
            angle,
            1.,
        );
        let wink = (phase % 97.) / 18.;
        if !self.still && !falling && wink < 1. {
            let w = 8.88 * (PI * wink).sin();
            self.stamp(
                "egg7",
                cx - 5. + 3. * wink,
                feet - 15. - 5. * wink,
                w,
                w,
                0.17,
                1.,
            );
        }
    }

    fn hatch(&self, role: usize, pose: Pose, x: f32, feet: f32, t: f32) {
        let d = if pose.flip { -1. } else { 1. };
        let rise = smooth(t / 10.);
        let dip = smooth((t - 10.) / 6.) - smooth((t - 16.) / 7.);
        let chirp = smooth((t - 30.) / 5.) - smooth((t - 35.) / 7.);
        let crouch = smooth((t - 40.) / 6.) - smooth((t - 46.) / 5.);
        let jump = smooth((t - 46.) / 9.);
        let glide = smooth((t - 55.) / 5.);
        let size = 18. + 8. * rise + 4. * jump;
        let top = feet - 17. - 9. * rise - 2.6 * (rise - smooth((t - 10.) / 7.)) + dip
            - 1.5 * chirp
            + 1.15 * crouch
            - 6. * jump
            + 2.85 * glide;
        let shell = 1. - smooth((t - 47.) / 10.);
        let height = shell * (1. - 0.08 * crouch);
        let rim = feet - 11.15 * height;
        self.stamp("egg6", x, rim, 24. * shell, 24. * height, 0., 1.);
        let (px, py) = (x * K, self.top + (top + size / 2.) * K);
        self.art.flying_bird(role, pose, px, py, size * K);
        self.stamp("egg4", x, rim, 24. * shell, 24. * height, 0., 1.);
        let toss = (PI * (t / 16.).clamp(0., 1.)).sin();
        let fly = smooth((t - 46.) / 10.);
        let hat = 24. * (1. - 0.38 * rise) * (1. - fly);
        let tilt = smooth((t - 15.) / 4.) - smooth((t - 29.) / 4.);
        // The cap of the shell sits lower on a head that is tucked in.
        let crown = top + 4.4 + if hatching(t) == 193 { 1.25 } else { 0. };
        self.stamp(
            "egg5",
            x + d * (rise * 1.3 - 2. * toss - 10. * fly),
            interp(feet - 11.15, crown, rise) - 7. * toss - 4. * fly,
            hat,
            hat,
            d * ((-0.18 + 0.325 * tilt) * rise - 0.28 * toss - 1.25 * fly),
            1.,
        );
        if !self.still && t < 17. {
            let k = t / 17.;
            let w = 7.92 * (PI * k).sin();
            for side in [-1., 1.] {
                self.stamp(
                    "egg7",
                    x + side * (7. + 9. * k),
                    feet - 15. - 14. * k,
                    w,
                    w,
                    side * k,
                    1.,
                );
            }
        }
    }
}
