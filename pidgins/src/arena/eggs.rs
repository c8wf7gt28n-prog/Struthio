//! An unseated rival's egg, and the bird that hatches from it.
use super::*;

impl View<'_> {
    pub(super) fn egg(&self, rival: &Rival, role: usize, x: f32, feet: f32) {
        let flip = rival.facing == -1;
        let timer = rival.timer as f32;
        let frac = self.tick.fract();
        if rival.lifecycle == Life::Hatching {
            self.hatch(
                role,
                flip,
                x,
                feet,
                if self.still { 28. } else { 60. - timer + frac },
            );
            return;
        }
        let falling = rival.lifecycle == Life::Dismounted;
        // Only the protected six ticks are a daze. From the very first
        // collectible tick onwards the whole egg must be visible.
        if falling && timer > 24. {
            let t = if self.still { 2. } else { 30. - timer + frac };
            let k = (t / 6.).clamp(0., 1.);
            let pose = if t < 2. {
                174
            } else if t < 4.6 {
                193
            } else {
                192
            };
            let squash = (k * PI * 1.6).sin() * 0.14;
            let w = 36. * (1. + squash) - 5. * k;
            let h = 36. * (1. - squash) - 6. * k;
            let base = feet - 2. * (PI * k).sin();
            self.art.bird_rect(
                role,
                pose,
                Rect::new(
                    (x - w / 2.) * K,
                    self.top + (base - h * 0.905) * K,
                    w * K,
                    h * K,
                ),
                flip,
                WHITE,
            );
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

    fn hatch(&self, role: usize, flip: bool, x: f32, feet: f32, t: f32) {
        let d = if flip { -1. } else { 1. };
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
        let pose = if t < 14. {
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
        };
        let shell = 1. - smooth((t - 47.) / 10.);
        let height = shell * (1. - 0.08 * crouch);
        let rim = feet - 11.15 * height;
        self.stamp("egg6", x, rim, 24. * shell, 24. * height, 0., 1.);
        self.art.bird(
            role,
            pose,
            x * K,
            self.top + (top + size / 2.) * K,
            size * K,
            flip,
            WHITE,
        );
        self.stamp("egg4", x, rim, 24. * shell, 24. * height, 0., 1.);
        let toss = (PI * (t / 16.).clamp(0., 1.)).sin();
        let fly = smooth((t - 46.) / 10.);
        let hat = 24. * (1. - 0.38 * rise) * (1. - fly);
        let tilt = smooth((t - 15.) / 4.) - smooth((t - 29.) / 4.);
        let crown = top + 4.4 + if pose == 193 { 1.25 } else { 0. };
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
