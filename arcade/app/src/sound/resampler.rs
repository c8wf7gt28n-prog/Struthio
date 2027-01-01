//! From one sample rate to another: where a new sample falls between two old
//! ones, it gets the value that a perfect low-pass filter would have drawn
//! there, or as good as.

pub struct Resampler {
    /// How much each of the old samples counts, for every place between two of
    /// them that a new one can fall on.
    weights: Vec<[f32; HEARD]>,
    /// The last old samples of both sides, the oldest first.
    heard: [[f32; 2]; HEARD],
    /// Where the next new sample falls, in places from the middle of `heard`.
    place: usize,
    /// How many places apart new samples are.
    apart: usize,
}

/// Old samples on either side of a new one that have a say in it.
const REACH: usize = 16;
/// And all of them together.
const HEARD: usize = 2 * REACH;
/// The highest pitch kept, as a share of the highest a rate can hold: the
/// filter needs a little room to close.
const KEPT: f64 = 0.94;

impl Resampler {
    pub fn new(from: u32, to: u32) -> Resampler {
        let common = greatest_common_divisor(from, to);
        let places = to / common;
        // The lower of the two rates says how high a pitch can be.
        let kept = KEPT * (f64::from(to.min(from)) / f64::from(from));
        let weights = (0..places)
            .map(|place| weigh(f64::from(place) / f64::from(places), kept));
        let mut resampler = Resampler {
            weights: weights.collect(),
            heard: [[0.0; 2]; HEARD],
            place: 0,
            apart: (from / common) as usize,
        };
        resampler.rewind();
        resampler
    }

    /// Forgets what it has heard, for a new beginning.
    pub fn rewind(&mut self) {
        self.heard = [[0.0; 2]; HEARD];
        // So far that the first new sample falls on the first old one.
        self.place = self.weights.len() * (REACH + 1);
    }

    /// The next new sample. It takes as many old ones as it needs from
    /// `next_old`.
    pub fn next(&mut self, mut next_old: impl FnMut() -> [f32; 2]) -> [f32; 2] {
        while self.place >= self.weights.len() {
            self.place -= self.weights.len();
            self.heard.copy_within(1.., 0);
            self.heard[HEARD - 1] = next_old();
        }
        let mut sample = [0.0; 2];
        for (old, weight) in self.heard.iter().zip(&self.weights[self.place]) {
            sample[0] += old[0] * weight;
            sample[1] += old[1] * weight;
        }
        self.place += self.apart;
        sample
    }
}

/// How much each of the old samples counts for a new one that falls `after` the
/// one in the middle, 0 to 1 of the way to the next. Pitches are `kept` up to
/// this share of the highest that the old rate can hold.
fn weigh(after: f64, kept: f64) -> [f32; HEARD] {
    let raw: [f64; HEARD] = std::array::from_fn(|n| {
        let away = n as f64 - (REACH as f64 - 1.0) - after;
        sinc(kept * away) * window(away / REACH as f64)
    });
    // So that a steady level stays exactly as it is.
    let sum: f64 = raw.iter().sum();
    raw.map(|weight| (weight / sum) as f32)
}

/// The ripple that a steep filter leaves around one sample: 1 in the middle, 0
/// at every other whole number.
fn sinc(x: f64) -> f64 {
    let turned = std::f64::consts::PI * x;
    if turned.abs() < 1e-9 { 1.0 } else { turned.sin() / turned }
}

/// Kaiser's window, which fades the weights out towards both ends, -1 and 1.
fn window(x: f64) -> f64 {
    const STEEPNESS: f64 = 8.0;
    bessel(STEEPNESS * (1.0 - x * x).max(0.0).sqrt()) / bessel(STEEPNESS)
}

/// The modified Bessel function of the first kind, of order zero.
fn bessel(x: f64) -> f64 {
    let (mut term, mut sum) = (1.0, 1.0);
    for n in 1..40 {
        term *= (x / 2.0 / f64::from(n)).powi(2);
        sum += term;
    }
    sum
}

fn greatest_common_divisor(a: u32, b: u32) -> u32 {
    if b == 0 { a } else { greatest_common_divisor(b, a % b) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::f64::consts::TAU;

    /// A second of a tone, taken from one rate to the other, and how far it is
    /// from the same tone made at the other.
    fn farthest_off(hertz: f64, from: u32, to: u32) -> f64 {
        let tone =
            |n: f64, rate: u32| (TAU * hertz * n / f64::from(rate)).sin();
        let (mut resampler, mut taken) = (Resampler::new(from, to), 0.0);
        let mut old = || {
            taken += 1.0;
            [tone(taken - 1.0, from) as f32, 0.0]
        };
        (0..to)
            .map(|n| (f64::from(n), f64::from(resampler.next(&mut old)[0])))
            .skip(50)
            .map(|(n, sample)| (sample - tone(n, to)).abs())
            .fold(0.0, f64::max)
    }

    #[test]
    fn a_tone_stays_the_same_tone() {
        for hertz in [55.0, 440.0, 5_000.0, 15_000.0, 17_000.0] {
            let off = farthest_off(hertz, 44_100, 48_000);
            assert!(off < 0.002, "{hertz} Hz is off by {off}");
        }
        assert!(
            farthest_off(3_000.0, 48_000, 44_100) < 0.002,
            "and on the way back"
        );
    }

    #[test]
    fn at_the_same_rate_there_is_little_to_do() {
        assert!(farthest_off(1_000.0, 48_000, 48_000) < 0.001);
    }

    #[test]
    fn a_steady_level_stays_exactly_as_it_is() {
        let mut resampler = Resampler::new(44_100, 48_000);
        let settled =
            (0..500).map(|_| resampler.next(|| [0.25, -0.5])).skip(100);
        for [left, right] in settled {
            assert!(
                (left - 0.25).abs() < 1e-6 && (right + 0.5).abs() < 1e-6,
                "{left} {right}"
            );
        }
    }
}
