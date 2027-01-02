//! The grade: how a painted plate becomes the colours the game shows. All of
//! it happens once, when the plates load, in linear light.
//!
//! Every point is graded twice. The old game hung its plates far back, dimmed
//! and greyed and hazed over, and chose by the colours that left which stars
//! twinkle and which vines glint: those colours are still worked out, and
//! nobody sees them. What is seen is the painting nearly as bright as it was
//! painted, taken on a colour journey: it is dark beneath the tower, deep blue
//! at its foot, teal over the city, blue above it and violet under the moon.
use crate::art::look;
use crate::gfx::colour::{CLEAR, straight};
use crate::gfx::{Surface, ease};

/// Red, green and blue light, each 0 to 1.
pub(super) type Light = [f32; 3];

/// How far back a plate hangs.
pub(super) struct Depth {
    /// What is left of the plate's light as the game shows it.
    light: f32,
    old: OldDepth,
}

/// How far back the old game hung a plate, in its own numbers.
struct OldDepth {
    /// What is left of the plate's light.
    gain: f32,
    /// How far its colours fall towards grey, 0 to 1.
    grey: f32,
    /// The colour of the air in front of it, in linear light.
    haze: Light,
    /// How much of that air is mixed in, 0 to 1.
    haze_share: f32,
}

/// The rear plate: the sky, the moon, the city and the grid floor.
pub(super) const REAR: Depth = Depth {
    light: 0.6,
    old: OldDepth {
        gain: 0.52,
        grey: 0.36,
        haze: [0.010, 0.016, 0.034],
        haze_share: 0.10,
    },
};

/// The near plate: the pillars either side of the tower.
pub(super) const NEAR: Depth = Depth {
    light: 0.7,
    old: OldDepth {
        gain: 0.80,
        grey: 0.18,
        haze: [0.006, 0.010, 0.022],
        haze_share: 0.05,
    },
};

/// The weight of red, green and blue in how bright a colour looks.
const LUMA: Light = [0.2126, 0.7152, 0.0722];

/// One point of a plate, graded. Where nothing is painted there is no colour
/// either.
#[derive(Clone, Copy, Default)]
pub(super) struct Graded {
    /// The colour the old game showed, by which what moves is chosen.
    pub old: [u8; 3],
    /// The colour that is drawn.
    pub colour: [u8; 3],
    /// How much of the point is there, as the picture file holds it.
    pub alpha: u8,
}

impl Graded {
    /// The brightest channel of the old colour, 0 to 1.
    pub fn peak(&self) -> f32 {
        f32::from(self.old.into_iter().max().unwrap_or(0)) / 255.0
    }

    /// The old colour, each channel 0 to 1.
    pub fn old_unit(&self) -> Light {
        self.old.map(|channel| f32::from(channel) / 255.0)
    }
}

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

/// The colour journey: out of the dark beneath the tower, past the city and up
/// to the moon.
const JOURNEY: [Mood; 6] = [
    Mood {
        height: -0.012,
        tint: [0.00, 0.00, 0.00],
        air: [0.001, 0.002, 0.006],
        cloud: [0.01, 0.04, 0.10],
    },
    Mood {
        height: 0.045,
        tint: [0.94, 0.99, 1.08],
        air: [0.001, 0.004, 0.012],
        cloud: [0.02, 0.08, 0.17],
    },
    Mood {
        height: 0.24,
        tint: [1.04, 1.00, 0.98],
        air: [0.003, 0.008, 0.015],
        cloud: [0.02, 0.14, 0.20],
    },
    Mood {
        height: 0.52,
        tint: [0.90, 0.99, 1.14],
        air: [0.001, 0.006, 0.018],
        cloud: [0.06, 0.14, 0.30],
    },
    Mood {
        height: 0.80,
        tint: [1.06, 0.92, 1.18],
        air: [0.007, 0.002, 0.019],
        cloud: [0.26, 0.08, 0.34],
    },
    Mood {
        height: 1.00,
        tint: [1.04, 1.01, 1.06],
        air: [0.004, 0.004, 0.014],
        cloud: [0.14, 0.16, 0.32],
    },
];

/// The mood at a height, eased between the two it lies between.
pub(super) fn mood_at(height: f32) -> Mood {
    let above = JOURNEY
        .iter()
        .position(|mood| mood.height >= height)
        .unwrap_or(JOURNEY.len() - 1)
        .max(1);
    let (low, high) = (&JOURNEY[above - 1], &JOURNEY[above]);
    let along = ease(low.height, high.height, height);
    Mood {
        height,
        tint: mix(low.tint, high.tint, along),
        air: mix(low.air, high.air, along),
        cloud: mix(low.cloud, high.cloud, along),
    }
}

/// A light a `share`, 0 to 1, of the way from one to another.
pub(super) fn mix(from: Light, to: Light, share: f32) -> Light {
    std::array::from_fn(|channel| {
        from[channel] + (to[channel] - from[channel]) * share
    })
}

/// Grades a whole plate, row after row. Its rows are heights of the tower: the
/// first is the summit, and the last of the `painted` ones the grid floor.
pub(super) fn grade(
    plate: &Surface,
    painted: usize,
    depth: &Depth,
) -> Vec<Graded> {
    let rows = painted.max(2) as f32 - 1.0;
    let curve = Curve::new();
    let mut graded = Vec::with_capacity(plate.width() * plate.height());
    for (y, row) in plate.rows().enumerate() {
        let mood = mood_at(1.0 - y as f32 / rows);
        let grade = |[red, green, blue, alpha]: [u8; 4]| {
            let painted = [red, green, blue]
                .map(|channel| curve.to_linear[channel as usize]);
            let old =
                depth.old.recede(painted).map(|light| curve.to_srgb(light));
            // Air shows where the plate does, so a pillar's edge keeps its own
            // colour.
            let shown = mood.colour(painted.map(|light| light * depth.light));
            Graded {
                old,
                colour: look::shown_bytes(
                    shown.map(|light| curve.to_srgb(light)),
                ),
                alpha,
            }
        };
        // Most points are painted like the one beside them, or not at all.
        let mut last = (CLEAR, Graded::default());
        graded.extend(row.iter().map(|&pixel| {
            if pixel != last.0 {
                last = (
                    pixel,
                    if pixel == CLEAR {
                        Graded::default()
                    } else {
                        grade(straight(pixel))
                    },
                );
            }
            last.1
        }));
    }
    graded
}

impl OldDepth {
    /// Linear light as it looks from this far away.
    fn recede(&self, light: Light) -> Light {
        let dimmed = light.map(|channel| channel * self.gain);
        let grey = [luma(dimmed); 3];
        mix(mix(dimmed, grey, self.grey), self.haze, self.haze_share)
    }
}

impl Mood {
    /// Linear light as this height of the tower colours it.
    fn colour(&self, light: Light) -> Light {
        std::array::from_fn(|channel| {
            light[channel] * self.tint[channel] + self.air[channel]
        })
    }
}

fn luma(light: Light) -> f32 {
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
            (if srgb <= 0.04045 {
                srgb / 12.92
            } else {
                ((srgb + 0.055) / 1.055).powf(2.4)
            }) as f32
        });
        let from_linear = (0..=LINEAR_STEPS)
            .map(|step| {
                let light = step as f64 / LINEAR_STEPS as f64;
                let srgb = if light <= 0.0031308 {
                    light * 12.92
                } else {
                    1.055 * light.powf(1.0 / 2.4) - 0.055
                };
                (srgb * 255.0).round().clamp(0.0, 255.0) as u8
            })
            .collect();
        Curve { to_linear, from_linear }
    }

    fn to_srgb(&self, light: f32) -> u8 {
        // A float that is not a number becomes step 0, as the cast promises.
        self.from_linear
            [((light * LINEAR_STEPS as f32 + 0.5) as usize).min(LINEAR_STEPS)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::opaque;

    #[test]
    fn the_curve_round_trips_every_byte() {
        let curve = Curve::new();
        for byte in 0..=255u8 {
            assert_eq!(curve.to_srgb(curve.to_linear[byte as usize]), byte);
        }
    }

    fn graded(colour: [u8; 3], depth: &Depth) -> Graded {
        let [red, green, blue] = colour;
        grade(&Surface::filled(1, 2, opaque(red, green, blue)), 2, depth)[0]
    }

    #[test]
    fn what_moves_is_chosen_by_the_colours_the_old_game_showed() {
        let old = |colour: [u8; 3], depth: &Depth| graded(colour, depth).old;
        assert_eq!(old([255, 128, 0], &REAR), [162, 100, 72]);
        assert_eq!(old([0, 0, 0], &REAR), [3, 5, 11]);
        assert_eq!(old([12, 200, 255], &REAR), [82, 139, 167]);
        assert_eq!(old([255, 128, 0], &NEAR), [214, 119, 64]);
        assert_eq!(old([0, 0, 0], &NEAR), [1, 2, 4]);
        assert_eq!(old([12, 200, 255], &NEAR), [74, 175, 217]);
    }

    #[test]
    fn a_plate_is_shown_brighter_and_more_vivid_than_the_old_game_showed_it() {
        for depth in [&REAR, &NEAR] {
            let Graded { old, colour, .. } = graded([12, 200, 255], depth);
            let vivid = |[red, _, blue]: [u8; 3]| blue - red;
            assert!(
                colour[2] > old[2] && vivid(colour) > vivid(old),
                "{old:?} was {colour:?}"
            );
        }
    }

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
