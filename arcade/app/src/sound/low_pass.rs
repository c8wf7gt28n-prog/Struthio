//! The filter that muffles the music: it keeps what is below a pitch and takes
//! away what is above it. It is the one that Web Audio calls "lowpass".
use super::from_decibels;
use std::f32::consts::TAU;
use struthio::audio::SAMPLE_RATE;

/// Of second order: a sample comes out of the last three that went in and the
/// last two that came out.
pub struct LowPass {
    /// How much each of the three counts, and each of the two.
    input: [f32; 3],
    output: [f32; 2],
    /// What each side still has to come from the samples before.
    left_over: [[f32; 2]; 2],
}

/// The filter's bump just before it closes: the usual one in a browser.
const BUMP_DECIBELS: f32 = 1.0;

impl LowPass {
    pub fn new(hertz: f32) -> LowPass {
        let mut filter = LowPass {
            input: [0.0; 3],
            output: [0.0; 2],
            left_over: [[0.0; 2]; 2],
        };
        filter.close_at(hertz);
        filter
    }

    /// Lets through what is below this pitch from now on.
    pub fn close_at(&mut self, hertz: f32) {
        let (sine, cosine) = (TAU * hertz / SAMPLE_RATE as f32).sin_cos();
        let width = sine / (2.0 * from_decibels(BUMP_DECIBELS));
        let whole = 1.0 + width;
        let middle = (1.0 - cosine) / whole;
        self.input = [middle / 2.0, middle, middle / 2.0];
        self.output = [-2.0 * cosine / whole, (1.0 - width) / whole];
    }

    /// What comes out for the next sample of both sides.
    pub fn next(&mut self, sample: [f32; 2]) -> [f32; 2] {
        std::array::from_fn(|side| {
            let (x, later) = (sample[side], &mut self.left_over[side]);
            let y = self.input[0] * x + later[0];
            later[0] = self.input[1] * x - self.output[0] * y + later[1];
            later[1] = self.input[2] * x - self.output[1] * y;
            y
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_filter_lets_low_tones_through_and_stops_high_ones() {
        let loudest = |hertz: f32| {
            let mut filter = LowPass::new(1000.0);
            let tone =
                |n: u32| (TAU * hertz * n as f32 / SAMPLE_RATE as f32).sin();
            (0..SAMPLE_RATE / 4)
                .map(|n| filter.next([tone(n); 2])[1].abs())
                .skip(4000)
                .fold(0.0, f32::max)
        };
        assert!((loudest(100.0) - 1.0).abs() < 0.01, "{}", loudest(100.0));
        assert!(
            (loudest(1000.0) - from_decibels(BUMP_DECIBELS)).abs() < 0.01,
            "{}",
            loudest(1000.0)
        );
        assert!(loudest(8000.0) < 0.02, "{}", loudest(8000.0));
    }
}
