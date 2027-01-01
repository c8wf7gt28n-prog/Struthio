//! Holds the loud moments back, so that many sounds at once do not tear, and
//! then raises everything, so that the quiet ones come forward.
//!
//! Every browser has this box built in: it is the DynamicsCompressorNode of Web
//! Audio, and the game's sounds were balanced through it. This one bends
//! loudness by the same knee and as fast, so that the app sounds as the page
//! does; `tests/as_in_a_browser.rs` holds the two against each other.
use super::{decibels, from_decibels, samples};
use std::f32::consts::FRAC_PI_2;

pub struct Compressor {
    knee: Knee,
    /// The gain that raises everything.
    raise: f32,
    /// What came in and has not gone out yet, and where the oldest of it is.
    waiting: [[f32; 2]; HEAD_START],
    oldest: usize,
    /// The gain that the loudness of late asks for.
    asked: f32,
    /// The gain there is, before it is rounded off (see `next`).
    gain: f32,
    grip: Grip,
    /// The most decibels it was too high since it began to clamp down.
    highest: f32,
}

/// The grip is set anew once in so many samples.
const STRETCH: usize = 32;
/// The sound comes out this many samples late, so that the gain is down before
/// a peak arrives: 6 thousandths of a second.
const HEAD_START: usize = 9 * STRETCH;
/// How much of what is taken away at full scale is given back to everything,
/// as a power.
const RAISE: f32 = 0.6;

/// How the gain moves over a stretch.
enum Grip {
    /// Towards a gain, by this share of the way each sample.
    ClampDown { to: f32, share: f32 },
    /// Up, by this factor each sample.
    LetGo { factor: f32 },
}

/// The measured loudness falls again after a peak in this time; the more was
/// taken away the faster, as if it had been `LEAST_TAKEN_DECIBELS` at least.
const FORGET_SECONDS: f32 = 0.0025;
const LEAST_TAKEN_DECIBELS: f32 = 2.0;
/// In this time it clamps down until so little is left to go.
const ATTACK_SECONDS: f32 = 0.003;
const NEAR_DECIBELS: f32 = 0.25;
/// It lets go of `LET_GO_DECIBELS` in a share of this time, the smaller the
/// further there is to go: when it is 12 decibels or more below where it should
/// be, 8, 4 and none.
const RELEASE_SECONDS: f32 = 0.25;
const LET_GO_DECIBELS: f32 = 5.0;
const RELEASE_SHARES: [f32; 4] = [0.09, 0.16, 0.42, 0.98];
const SHARE_STEP_DECIBELS: f32 = 4.0;

impl Compressor {
    pub fn new() -> Compressor {
        let knee = Knee::new();
        Compressor {
            raise: knee.bent(1.0).recip().powf(RAISE),
            knee,
            waiting: [[0.0; 2]; HEAD_START],
            oldest: 0,
            asked: 1.0,
            gain: 1.0,
            grip: Grip::LetGo { factor: 1.0 },
            highest: 0.0,
        }
    }

    /// Takes in the next sample of both sides, and gives the one that came in
    /// `HEAD_START` samples ago.
    pub fn next(&mut self, sample: [f32; 2]) -> [f32; 2] {
        // What waits is a whole number of stretches long.
        if self.oldest.is_multiple_of(STRETCH) {
            self.grip = self.next_grip();
        }
        self.listen(sample[0].abs().max(sample[1].abs()));
        self.gain = match self.grip {
            Grip::ClampDown { to, share } => {
                self.gain + (to - self.gain) * share
            }
            Grip::LetGo { factor } => (self.gain * factor).min(1.0),
        };
        let out = std::mem::replace(&mut self.waiting[self.oldest], sample);
        self.oldest = (self.oldest + 1) % HEAD_START;
        // A quarter of a sine rounds off the corners where the gain turns.
        let gain = self.raise * (FRAC_PI_2 * self.gain).sin();
        out.map(|side| side * gain)
    }

    /// Follows the loudness: down at once, up again slowly.
    fn listen(&mut self, loudness: f32) {
        // Silence is left alone: it cannot be divided by.
        let wanted = if loudness == 0.0 {
            1.0
        } else {
            self.knee.bent(loudness) / loudness
        };
        if wanted <= self.asked {
            self.asked = wanted;
        } else {
            let taken = (-decibels(wanted)).max(LEAST_TAKEN_DECIBELS);
            let share = from_decibels(taken / samples(FORGET_SECONDS)) - 1.0;
            self.asked += (wanted - self.asked) * share;
        }
    }

    /// How the gain is to move over the next stretch.
    fn next_grip(&mut self) -> Grip {
        let to = self.asked.asin() / FRAC_PI_2;
        let too_high = decibels(self.gain / to);
        if to > self.gain {
            self.highest = 0.0;
            // The last of the shares, 3, is for no way to go. Here `too_high`
            // is below 0.
            let step = (3.0 + too_high / SHARE_STEP_DECIBELS).max(0.0);
            let share = through(RELEASE_SHARES, step);
            let time = samples(share * RELEASE_SECONDS);
            Grip::LetGo { factor: from_decibels(LET_GO_DECIBELS / time) }
        } else {
            self.highest = self.highest.max(too_high);
            // Half the way is always done.
            let left = (NEAR_DECIBELS / self.highest).min(0.5);
            let share = 1.0 - left.powf(1.0 / samples(ATTACK_SECONDS));
            Grip::ClampDown { to, share }
        }
    }
}

/// The smoothest curve through four points that stand at 0, 1, 2 and 3, at `x`.
fn through([a, b, c, d]: [f32; 4], x: f32) -> f32 {
    let once = b - a;
    let twice = c - 2.0 * b + a;
    let thrice = d - 3.0 * c + 3.0 * b - a;
    a + x * (once + (x - 1.0) / 2.0 * (twice + (x - 2.0) / 3.0 * thrice))
}

/// How loudness is bent. What comes out is what went in up to the threshold,
/// closes in on a ceiling from there on, and beyond the knee's end rises only
/// one decibel for `RATIO` that go in.
struct Knee {
    from: f32,
    to: f32,
    /// How hard it is bent.
    bend: f32,
}

const THRESHOLD_DECIBELS: f32 = -24.0;
const KNEE_DECIBELS: f32 = 30.0;
const RATIO: f32 = 12.0;

impl Knee {
    /// Bent so hard that it ends as steep as the straight line after it.
    fn new() -> Knee {
        let from = from_decibels(THRESHOLD_DECIBELS);
        let to = from_decibels(THRESHOLD_DECIBELS + KNEE_DECIBELS);
        let between = |soft: f32, hard: f32| (soft * hard).sqrt();
        // Between two bends, one too soft and one too hard, look in the middle.
        let (mut soft, mut hard) = (0.1, 10_000.0);
        for _ in 0..40 {
            let bend = between(soft, hard);
            if (Knee { from, to, bend }).end_steepness() > 1.0 / RATIO {
                soft = bend;
            } else {
                hard = bend;
            }
        }
        Knee { from, to, bend: between(soft, hard) }
    }

    /// How many decibels more come out at its end for one more that goes in.
    fn end_steepness(&self) -> f32 {
        let still = (-self.bend * (self.to - self.from)).exp();
        self.to * still / self.bent(self.to)
    }

    /// What comes out for a loudness that goes in.
    fn bent(&self, loudness: f32) -> f32 {
        if loudness < self.from {
            loudness
        } else if loudness <= self.to {
            let still = (-self.bend * (loudness - self.from)).exp();
            self.from + (1.0 - still) / self.bend
        } else {
            self.bent(self.to) * (loudness / self.to).powf(1.0 / RATIO)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use struthio::audio::SAMPLE_RATE;

    /// The loudest that comes out once a steady tone of this loudness has been
    /// heard for a second.
    fn settled(loudness: f32) -> f32 {
        let mut box_ = Compressor::new();
        let tone = |n: usize| loudness * (n as f32 * 0.06).sin();
        (0..SAMPLE_RATE as usize)
            .map(|n| box_.next([tone(n), 0.0])[0].abs())
            .skip(SAMPLE_RATE as usize / 2)
            .fold(0.0, f32::max)
    }

    #[test]
    fn the_curve_is_whole_and_ever_flatter() {
        let knee = Knee::new();
        let bent: Vec<f32> =
            (0..400).map(|n| knee.bent(n as f32 / 100.0)).collect();
        assert_eq!(bent[5], 0.05, "a quiet sound is left as it is");
        let steps: Vec<f32> =
            bent.windows(2).map(|pair| pair[1] - pair[0]).collect();
        assert!(steps.iter().all(|step| *step > 0.0), "louder stays louder");
        assert!(
            steps.windows(2).all(|pair| pair[1] <= pair[0] + 1e-5),
            "each step up is smaller than the last"
        );
    }

    #[test]
    fn the_curve_through_four_points_goes_through_them() {
        for (x, y) in RELEASE_SHARES.into_iter().enumerate() {
            assert!((through(RELEASE_SHARES, x as f32) - y).abs() < 1e-6);
        }
    }

    #[test]
    fn quiet_sounds_come_forward_and_loud_ones_are_held_back() {
        assert!(settled(0.03) > 0.045, "{}", settled(0.03));
        assert!(settled(1.0) < 1.0, "{}", settled(1.0));
        assert!(settled(4.0) < 1.1, "{}", settled(4.0));
    }

    #[test]
    fn silence_stays_silent_and_comes_out_late() {
        let mut box_ = Compressor::new();
        assert!((0..HEAD_START).all(|_| box_.next([0.0; 2]) == [0.0; 2]));
        box_.next([0.05, -0.05]);
        assert!((1..HEAD_START).all(|_| box_.next([0.0; 2]) == [0.0; 2]));
        let [left, right] = box_.next([0.0; 2]);
        assert!(left > 0.05 && right == -left);
    }
}
