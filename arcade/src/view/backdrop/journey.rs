//! The colour journey: what the night is like at every height of the tower. It
//! is dark beneath the tower, deep blue at its foot, teal over the city, blue
//! above it and violet under the moon.
use super::grade::{Light, between};
use crate::gfx::ease;
use std::array::from_fn;

/// The mood of one height of the tower.
pub(super) struct Mood {
    /// 0 at the grid floor, 1 at the summit.
    height: f32,
    /// What each channel of the painted light is multiplied by.
    tint: Light,
    /// Light the air itself gives off, in linear light: what colours the black
    /// of the sky.
    air: Light,
    /// The light of a cloud at its thickest, as it is seen.
    pub cloud: Light,
}

const fn mood(height: f32, tint: Light, air: Light, cloud: Light) -> Mood {
    Mood { height, tint, air, cloud }
}

/// The journey, from beneath the tower to the moon.
#[rustfmt::skip]
const JOURNEY: [Mood; 6] = [
    //   height  tint                air                    cloud
    mood(-0.012, [0.00, 0.00, 0.00], [0.001, 0.002, 0.006], [0.01, 0.04, 0.10]),
    mood( 0.045, [0.94, 0.99, 1.08], [0.001, 0.004, 0.012], [0.02, 0.08, 0.17]),
    mood( 0.24,  [1.04, 1.00, 0.98], [0.003, 0.008, 0.015], [0.02, 0.14, 0.20]),
    mood( 0.52,  [0.90, 0.99, 1.14], [0.001, 0.006, 0.018], [0.06, 0.14, 0.30]),
    mood( 0.80,  [1.06, 0.92, 1.18], [0.007, 0.002, 0.019], [0.26, 0.08, 0.34]),
    mood( 1.00,  [1.04, 1.01, 1.06], [0.004, 0.004, 0.014], [0.14, 0.16, 0.32]),
];

/// The mood at a height, eased between the two it lies between.
pub(super) fn mood_at(height: f32) -> Mood {
    let pair = JOURNEY
        .windows(2)
        .find(|pair| height <= pair[1].height)
        .expect("nothing is higher than the summit");
    let (low, high) = (&pair[0], &pair[1]);
    let along = ease(low.height, high.height, height);
    Mood {
        height,
        tint: between(low.tint, high.tint, along),
        air: between(low.air, high.air, along),
        cloud: between(low.cloud, high.cloud, along),
    }
}

impl Mood {
    /// Linear light as this height of the tower colours it.
    pub fn colour(&self, light: Light) -> Light {
        from_fn(|channel| {
            light[channel] * self.tint[channel] + self.air[channel]
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_journey_runs_out_of_the_dark_through_blue_to_violet() {
        let air = |height: f32| mood_at(height).air;
        for height in [-0.17, 0.0, 0.05, 0.12, 0.24, 0.5] {
            let [red, green, blue] = air(height);
            assert!(
                blue > green && green > red,
                "it is a blue night at {height}"
            );
        }
        let [red, green, blue] = air(0.8);
        assert!(
            blue > red && red > 2.0 * green,
            "and the sky under the moon is violet"
        );
        assert_eq!(
            mood_at(-0.02).tint,
            [0.0; 3],
            "no paint is seen beneath the tower"
        );
        assert!(
            mood_at(0.05).tint.iter().all(|light| *light > 0.9),
            "and at its foot all of it"
        );
    }

    #[test]
    fn a_mood_between_two_heights_lies_between_them() {
        let (mood, [low, high]) = (mood_at(0.4), [&JOURNEY[2], &JOURNEY[3]]);
        assert!(mood.tint[0] < low.tint[0] && mood.tint[0] > high.tint[0]);
    }
}
