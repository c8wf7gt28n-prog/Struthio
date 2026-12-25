//! The grade: how a painted plate becomes the colours the game shows. First
//! the depth grade of the old game (far things dimmer, greyer and hazier),
//! then the colour journey, which warms the night near the lava, cools it to
//! cobalt in the middle of the tower and silvers it under the moon. All of it
//! happens once, when the plates load, in linear light.
use crate::art::look::Look;
use crate::gfx::Surface;

/// How far back a plate hangs, in the old game's own numbers.
pub(super) struct Depth {
    /// What is left of the plate's light.
    gain: f32,
    /// How far its colours fall towards grey, 0 to 1.
    grey: f32,
    /// The colour of the air in front of it, in linear light.
    haze: [f32; 3],
    /// How much of that air is mixed in, 0 to 1.
    haze_share: f32,
}

/// The rear plate: the sky, the moon, the city and the grid floor.
pub(super) const REAR: Depth = Depth { gain: 0.52, grey: 0.36, haze: [0.010, 0.016, 0.034], haze_share: 0.10 };
/// The near plate: the pillars either side of the tower.
pub(super) const NEAR: Depth = Depth { gain: 0.80, grey: 0.18, haze: [0.006, 0.010, 0.022], haze_share: 0.05 };

/// The weight of red, green and blue in how bright a colour looks.
const LUMA: [f32; 3] = [0.2126, 0.7152, 0.0722];

/// One point of a plate, graded.
#[derive(Clone, Copy)]
pub(super) struct Graded {
    /// The colour the old game showed. What moves is chosen by this colour,
    /// so the journey cannot change which stars twinkle or which vines glint.
    pub old: [u8; 3],
    /// The colour after the journey: the one that is drawn.
    pub colour: [u8; 3],
    /// How much of the point is there, as the picture file holds it.
    pub alpha: u8,
}

impl Graded {
    /// The brightest channel of the old colour, 0 to 1.
    pub fn peak(&self) -> f32 {
        self.old.into_iter().max().unwrap_or(0) as f32 / 255.0
    }

    /// The old colour, each channel 0 to 1.
    pub fn old_unit(&self) -> [f32; 3] {
        self.old.map(|channel| channel as f32 / 255.0)
    }
}

/// The mood of one height of the tower.
struct Mood {
    /// 0 at the foot of the plate, 1 at its top.
    height: f32,
    /// What each channel of the painted light is multiplied by.
    tint: [f32; 3],
    /// How far colours fall towards grey, 0 to 1.
    grey: f32,
    /// Light the air itself gives off, in linear light. It is what colours
    /// the black of the sky.
    air: [f32; 3],
}

/// The colour journey, from the lava to the moon.
const JOURNEY: [Mood; 5] = [
    Mood { height: 0.00, tint: [1.28, 0.97, 0.76], grey: 0.00, air: [0.0070, 0.0016, 0.0005] },
    Mood { height: 0.24, tint: [1.10, 0.99, 0.92], grey: 0.00, air: [0.0022, 0.0012, 0.0018] },
    Mood { height: 0.52, tint: [0.82, 0.97, 1.24], grey: 0.00, air: [0.0003, 0.0014, 0.0052] },
    Mood { height: 0.80, tint: [1.08, 0.90, 1.22], grey: 0.04, air: [0.0026, 0.0008, 0.0056] },
    Mood { height: 1.00, tint: [1.05, 1.01, 1.10], grey: 0.16, air: [0.0020, 0.0018, 0.0034] },
];

/// The mood at a height, eased between the two it lies between.
fn mood_at(height: f32) -> Mood {
    let above = JOURNEY.iter().position(|mood| mood.height >= height).unwrap_or(JOURNEY.len() - 1).max(1);
    let (low, high) = (&JOURNEY[above - 1], &JOURNEY[above]);
    let along = ((height - low.height) / (high.height - low.height)).clamp(0.0, 1.0);
    let ease = along * along * (3.0 - 2.0 * along);
    let between = |from: f32, to: f32| from + (to - from) * ease;
    Mood {
        height,
        tint: std::array::from_fn(|channel| between(low.tint[channel], high.tint[channel])),
        grey: between(low.grey, high.grey),
        air: std::array::from_fn(|channel| between(low.air[channel], high.air[channel])),
    }
}

/// Grades a whole plate, row after row. Its rows are heights of the tower:
/// the last is the floor, the first the summit.
pub(super) fn grade(plate: &Surface, depth: &Depth, look: Look) -> Vec<Graded> {
    let curve = Curve::new();
    let rows = plate.height().max(2) as f32 - 1.0;
    let mut graded = Vec::with_capacity(plate.width() * plate.height());
    for (y, row) in plate.to_rgba().chunks_exact(plate.width().max(1) * 4).enumerate() {
        let mood = mood_at(1.0 - y as f32 / rows);
        graded.extend(row.as_chunks::<4>().0.iter().map(|&[red, green, blue, alpha]| {
            let far = depth.recede([red, green, blue].map(|channel| curve.to_linear[channel as usize]));
            let old = far.map(|light| curve.to_srgb(light));
            // Air shows where the plate does, so a pillar's edge keeps its own colour.
            let colour = look.of_bytes(mood.colour(far).map(|light| curve.to_srgb(light)));
            Graded { old, colour, alpha }
        }));
    }
    graded
}

impl Depth {
    /// Linear light as it looks from this far away.
    fn recede(&self, light: [f32; 3]) -> [f32; 3] {
        let dimmed = light.map(|channel| channel * self.gain);
        let luma = luma(dimmed);
        std::array::from_fn(|channel| {
            let greyed = dimmed[channel] + (luma - dimmed[channel]) * self.grey;
            greyed + (self.haze[channel] - greyed) * self.haze_share
        })
    }
}

impl Mood {
    /// Linear light as this height of the tower colours it.
    fn colour(&self, light: [f32; 3]) -> [f32; 3] {
        let tinted: [f32; 3] = std::array::from_fn(|channel| light[channel] * self.tint[channel]);
        let luma = luma(tinted);
        std::array::from_fn(|channel| tinted[channel] + (luma - tinted[channel]) * self.grey + self.air[channel])
    }
}

fn luma(light: [f32; 3]) -> f32 {
    LUMA[0] * light[0] + LUMA[1] * light[1] + LUMA[2] * light[2]
}

/// The sRGB curve both ways, as tables: the old game's own, step for step.
struct Curve {
    to_linear: [f32; 256],
    from_linear: Vec<u8>,
}

/// How finely linear light is cut on its way back to a byte.
const LINEAR_STEPS: usize = 16384;

impl Curve {
    fn new() -> Curve {
        let to_linear = std::array::from_fn(|byte| {
            let srgb = byte as f64 / 255.0;
            (if srgb <= 0.04045 { srgb / 12.92 } else { ((srgb + 0.055) / 1.055).powf(2.4) }) as f32
        });
        let from_linear = (0..=LINEAR_STEPS)
            .map(|step| {
                let light = step as f64 / LINEAR_STEPS as f64;
                let srgb = if light <= 0.0031308 { light * 12.92 } else { 1.055 * light.powf(1.0 / 2.4) - 0.055 };
                (srgb * 255.0).round().clamp(0.0, 255.0) as u8
            })
            .collect();
        Curve { to_linear, from_linear }
    }

    fn to_srgb(&self, light: f32) -> u8 {
        // A float that is not a number becomes step 0, as the cast promises.
        self.from_linear[((light * LINEAR_STEPS as f32 + 0.5) as usize).min(LINEAR_STEPS)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::surface::opaque;

    #[test]
    fn the_curve_round_trips_every_byte() {
        let curve = Curve::new();
        for byte in 0..=255u8 {
            assert_eq!(curve.to_srgb(curve.to_linear[byte as usize]), byte);
        }
    }

    #[test]
    fn plates_are_dimmed_greyed_and_hazed_as_the_old_game_did() {
        // Values from depthGrade in the old render/grade.mjs.
        let old = |colour: [u8; 3], depth: &Depth| {
            let [red, green, blue] = colour;
            grade(&Surface::filled(1, 2, opaque(red, green, blue)), depth, Look::Painted)[0].old
        };
        assert_eq!(old([255, 128, 0], &REAR), [162, 100, 72]);
        assert_eq!(old([0, 0, 0], &REAR), [3, 5, 11]);
        assert_eq!(old([12, 200, 255], &REAR), [82, 139, 167]);
        assert_eq!(old([255, 128, 0], &NEAR), [214, 119, 64]);
        assert_eq!(old([0, 0, 0], &NEAR), [1, 2, 4]);
        assert_eq!(old([12, 200, 255], &NEAR), [74, 175, 217]);
    }

    #[test]
    fn the_journey_runs_from_ember_through_cobalt_to_silver() {
        let warmth = |height: f32| {
            let [red, _, blue] = mood_at(height).tint;
            red / blue
        };
        assert!(warmth(0.0) > 1.5, "the foot of the tower is warm");
        assert!(warmth(0.5) < 0.7, "the middle is cold");
        assert!(mood_at(1.0).grey > mood_at(0.5).grey, "the summit is silvered");
    }

    #[test]
    fn a_mood_between_two_heights_lies_between_them() {
        let mood = mood_at(0.12);
        assert!(mood.tint[0] < JOURNEY[0].tint[0] && mood.tint[0] > JOURNEY[1].tint[0]);
    }
}
