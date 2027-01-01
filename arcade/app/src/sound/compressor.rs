//! Holds the loud moments back, so that many sounds at once do not tear, and
//! then raises everything, so that the quiet ones come forward.
//!
//! Every browser has this box built in: it is the DynamicsCompressorNode of Web
//! Audio, and the game's sounds were balanced through it. This one bends
//! loudness by the same curve and as fast, so that the app sounds as the page
//! does; a test beside `Mixer` holds the two against each other.
use super::{RATE, decibels, from_decibels};
use std::f32::consts::FRAC_PI_2;

/// Sounds are left as they are up to this many decibels, are bent more and more
/// over the next `KNEE`, and beyond that only one decibel in `RATIO` comes
/// through.
const THRESHOLD: f32 = -24.0;
const KNEE: f32 = 30.0;
const RATIO: f32 = 12.0;
/// Seconds it takes to clamp down, and to let go of `LET_GO` decibels at the
/// slowest.
const ATTACK: f32 = 0.003;
const RELEASE: f32 = 0.25;
const LET_GO: f32 = 5.0;
/// It lets go the faster the further there is to go: shares of `RELEASE` for
/// 12, 8, 4 and 0 decibels.
const RELEASE_SHARES: [f32; 4] = [0.09, 0.16, 0.42, 0.98];
/// Seconds the measured loudness takes to fall again after a peak.
const FORGET: f32 = 0.0025;
/// The sound comes out this many samples late, so that the gain is down before
/// a peak arrives.
const AHEAD: usize = RATE as usize * 6 / 1000;
/// How much of what was taken away at full scale is given back to everything,
/// as a power.
const RAISE: f32 = 0.6;
/// The pace is set anew once in so many samples.
const STRETCH: usize = 32;

/// How loudness is bent: `y` stays `x` up to the threshold and then closes in
/// on a ceiling.
#[derive(Clone, Copy)]
struct Curve {
    threshold: f32,
    /// Where the knee ends, and what comes out there.
    end: f32,
    end_bent: f32,
    /// How hard it is bent.
    bend: f32,
}

impl Curve {
    fn new() -> Curve {
        let (threshold, end) =
            (from_decibels(THRESHOLD), from_decibels(THRESHOLD + KNEE));
        // Bent just so hard that the knee ends as steep as the straight line
        // after it. Between two bends, one too soft and one too hard, look in
        // the middle.
        let (mut soft, mut hard) = (0.1_f32, 10_000.0_f32);
        for _ in 0..40 {
            let bend = (soft * hard).sqrt();
            let still = (-bend * (end - threshold)).exp();
            let steepness = end * still / (threshold + (1.0 - still) / bend);
            if steepness > 1.0 / RATIO { soft = bend } else { hard = bend }
        }
        let mut curve =
            Curve { threshold, end, end_bent: 1.0, bend: (soft * hard).sqrt() };
        curve.end_bent = curve.bent(end);
        curve
    }

    fn bent(&self, x: f32) -> f32 {
        if x < self.threshold {
            x
        } else if x <= self.end {
            self.threshold
                + (1.0 - (-self.bend * (x - self.threshold)).exp()) / self.bend
        } else {
            self.end_bent * (x / self.end).powf(1.0 / RATIO)
        }
    }
}

/// How the gain moves over a stretch.
#[derive(Clone, Copy)]
enum Pace {
    /// Towards a gain, by this share of the way each sample.
    Down { to: f32, share: f32 },
    /// Up, by this factor each sample.
    Up { factor: f32 },
}

pub struct Compressor {
    curve: Curve,
    raise: f32,
    /// What came in and has not gone out yet, and where the oldest of it is.
    waiting: [[f32; 2]; AHEAD],
    oldest: usize,
    /// The gain that the loudness of late asks for.
    asked: f32,
    /// The gain there is, before it is rounded off (see `next`).
    gain: f32,
    /// The most decibels there were to go since it began to clamp down.
    furthest: f32,
    pace: Pace,
    left_of_stretch: usize,
}

impl Compressor {
    pub fn new() -> Compressor {
        let curve = Curve::new();
        Compressor {
            curve,
            raise: curve.bent(1.0).recip().powf(RAISE),
            waiting: [[0.0; 2]; AHEAD],
            oldest: 0,
            asked: 1.0,
            gain: 1.0,
            furthest: 0.0,
            pace: Pace::Up { factor: 1.0 },
            left_of_stretch: 0,
        }
    }

    /// Takes in the next sample of both sides, and gives one that came in
    /// `AHEAD` samples ago.
    pub fn next(&mut self, sample: [f32; 2]) -> [f32; 2] {
        if self.left_of_stretch == 0 {
            self.left_of_stretch = STRETCH;
            self.pace = self.next_pace();
        }
        self.left_of_stretch -= 1;
        self.listen(sample[0].abs().max(sample[1].abs()));
        self.gain = match self.pace {
            Pace::Down { to, share } => self.gain + (to - self.gain) * share,
            Pace::Up { factor } => (self.gain * factor).min(1.0),
        };
        let out = std::mem::replace(&mut self.waiting[self.oldest], sample);
        self.oldest = (self.oldest + 1) % AHEAD;
        // A quarter of a sine rounds off the corners where the gain turns.
        let gain = self.raise * (FRAC_PI_2 * self.gain).sin();
        out.map(|side| side * gain)
    }

    /// Follows the loudness: down at once, up again slowly.
    fn listen(&mut self, loudness: f32) {
        let wanted = if loudness <= 0.0001 {
            1.0
        } else {
            self.curve.bent(loudness) / loudness
        };
        if wanted > self.asked {
            let speed = (-decibels(wanted)).max(2.0) / (FORGET * RATE as f32);
            self.asked = (self.asked
                + (wanted - self.asked) * (from_decibels(speed) - 1.0))
                .min(1.0);
        } else {
            self.asked = wanted;
        }
    }

    fn next_pace(&mut self) -> Pace {
        let to = self.asked.asin() / FRAC_PI_2;
        let to_go = decibels(self.gain / to);
        if to > self.gain {
            self.furthest = 0.0;
            let share =
                through(RELEASE_SHARES, (to_go.max(-12.0) + 12.0) / 4.0);
            Pace::Up {
                factor: from_decibels(LET_GO / (share * RELEASE * RATE as f32)),
            }
        } else {
            self.furthest = self.furthest.max(to_go);
            let left = 0.25 / self.furthest.max(0.5);
            Pace::Down {
                to,
                share: 1.0 - left.powf(1.0 / (ATTACK * RATE as f32)),
            }
        }
    }
}

/// The smoothest curve through four points that stand at 0, 1, 2 and 3, at `x`.
fn through([a, b, c, d]: [f32; 4], x: f32) -> f32 {
    let (once, twice, thrice) =
        (b - a, c - 2.0 * b + a, d - 3.0 * c + 3.0 * b - a);
    a + x * (once + (x - 1.0) / 2.0 * (twice + (x - 2.0) / 3.0 * thrice))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The loudest that comes out once a steady tone of this loudness has been
    /// heard for a second.
    fn settled(loudness: f32) -> f32 {
        let mut box_ = Compressor::new();
        let tone = |n: usize| loudness * (n as f32 * 0.06).sin();
        (0..RATE as usize)
            .map(|n| box_.next([tone(n), 0.0])[0].abs())
            .skip(RATE as usize / 2)
            .fold(0.0, f32::max)
    }

    #[test]
    fn the_curve_is_whole_and_ever_flatter() {
        let curve = Curve::new();
        let bent: Vec<f32> =
            (0..400).map(|n| curve.bent(n as f32 / 100.0)).collect();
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
        assert!((0..AHEAD).all(|_| box_.next([0.0; 2]) == [0.0; 2]));
        box_.next([0.05, -0.05]);
        assert!((1..AHEAD).all(|_| box_.next([0.0; 2]) == [0.0; 2]));
        let [left, right] = box_.next([0.0; 2]);
        assert!(left > 0.05 && right == -left);
    }
}
