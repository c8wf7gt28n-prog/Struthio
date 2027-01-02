//! The grade: how a painted plate becomes the colours the game shows. All of
//! it happens once, when the plates load, in linear light.
//!
//! Every point is graded twice. The old game hung its plates far back, dimmed
//! and greyed and hazed over, and chose by the colours that left which stars
//! twinkle and which vines glint: those colours are still worked out, and
//! nobody sees them. What is seen is the painting nearly as bright as it was
//! painted, in the mood of its height on the tower.
use super::journey::mood_at;
use super::{MOST_ROWS_BELOW, WIDTH};
use crate::art::look;
use crate::gfx::colour::{opaque, premultiply, straight};
use crate::gfx::{Cutout, Pixel, Surface};
use std::array::from_fn;
use std::iter::repeat_n;

/// Red, green and blue light, each 0 to 1.
pub(super) type Light = [f32; 3];

/// A light a `share`, 0 to 1, of the way from one to another.
pub(super) fn between(from: Light, to: Light, share: f32) -> Light {
    from_fn(|channel| from[channel] + (to[channel] - from[channel]) * share)
}

/// How far back a plate hangs.
pub(super) struct Depth {
    /// What is left of the plate's light.
    light: f32,
    /// What was left of it in the old game, how far its colours fell towards
    /// grey there, and how much was mixed in of the air in front of it.
    old_light: f32,
    old_grey: f32,
    old_haze: f32,
    /// The colour of that air, in linear light.
    haze: Light,
}

/// The rear plate: the sky, the moon, the city and the grid floor.
pub(super) const REAR: Depth = Depth {
    light: 0.6,
    old_light: 0.52,
    old_grey: 0.36,
    old_haze: 0.10,
    haze: [0.010, 0.016, 0.034],
};

/// The near plate: the pillars either side of the tower.
pub(super) const NEAR: Depth = Depth {
    light: 0.7,
    old_light: 0.80,
    old_grey: 0.18,
    old_haze: 0.05,
    haze: [0.006, 0.010, 0.022],
};

/// Paint this solid, of 255, is stone: the night does not show through it.
const STONE: u8 = 240;

/// One point of a plate, graded.
#[derive(Clone, Copy)]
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
        let [red, green, blue] = self.old;
        f32::from(red.max(green).max(blue)) / 255.0
    }

    /// The old colour, each channel 0 to 1.
    pub fn old_unit(&self) -> Light {
        self.old.map(|channel| f32::from(channel) / 255.0)
    }

    /// What is drawn here.
    pub fn paint(&self) -> Pixel {
        let [red, green, blue] = self.colour;
        if self.alpha >= STONE {
            opaque(red, green, blue)
        } else {
            premultiply(red, green, blue, self.alpha)
        }
    }
}

/// A picture of what `paint` says of every row and point of a plate, cut out
/// along its outline.
pub(super) fn cut_out(
    plate: &[Graded],
    paint: impl Fn(usize, &Graded) -> Pixel,
) -> Cutout {
    let mut picture = Surface::new(WIDTH, plate.len() / WIDTH);
    for (row, (pixels, points)) in
        picture.rows_mut().zip(plate.chunks(WIDTH)).enumerate()
    {
        let painted = pixels.iter_mut().zip(points);
        for (pixel, point) in painted.filter(|(_, point)| point.alpha > 0) {
            *pixel = paint(row, point);
        }
    }
    Cutout::of(&picture)
}

/// Grades a whole plate, row after row. The rows of the painting are heights of
/// the tower: the first is the summit, and the last the grid floor. Beneath
/// that the plate goes on with the same row over and over, for as far as a
/// frame may show, and sinks into the dark.
pub(super) fn grade(painting: &Surface, depth: &Depth) -> Vec<Graded> {
    let curve = Curve::new();
    let last = painting.height() - 1;
    let beneath = repeat_n(painting.row(last), MOST_ROWS_BELOW);
    let points = (painting.height() + MOST_ROWS_BELOW) * painting.width();
    let mut plate = Vec::with_capacity(points);
    for (y, row) in painting.rows().chain(beneath).enumerate() {
        let mood = mood_at(1.0 - y as f32 / last as f32);
        // Most points are painted like the one beside them, or not at all.
        for alike in row.chunk_by(|a, b| a == b) {
            let [red, green, blue, alpha] = straight(alike[0]);
            let painted = [red, green, blue].map(|byte| curve.light_of(byte));
            let old = depth.of_old(painted);
            // Air shows where the plate does, so a pillar's edge keeps its own
            // colour.
            let shown = mood.colour(painted.map(|light| light * depth.light));
            let point = Graded {
                old: old.map(|light| curve.byte_of(light)),
                colour: look::shown_bytes(
                    shown.map(|light| curve.byte_of(light)),
                ),
                alpha,
            };
            plate.extend(repeat_n(point, alike.len()));
        }
    }
    plate
}

impl Depth {
    /// Painted light as the old game showed it.
    fn of_old(&self, light: Light) -> Light {
        let dimmed = light.map(|channel| channel * self.old_light);
        let [red, green, blue] = dimmed;
        // How bright a colour looks, which is mostly how green it is.
        let grey = 0.2126 * red + 0.7152 * green + 0.0722 * blue;
        let greyed = between(dimmed, [grey; 3], self.old_grey);
        between(greyed, self.haze, self.old_haze)
    }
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
        let to_linear = from_fn(|byte| {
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
                (srgb * 255.0).round() as u8
            })
            .collect();
        Curve { to_linear, from_linear }
    }

    /// How much light a channel of a picture file stands for.
    fn light_of(&self, byte: u8) -> f32 {
        self.to_linear[usize::from(byte)]
    }

    /// The channel that stands for the nearest light to this.
    fn byte_of(&self, light: f32) -> u8 {
        let step = (light * LINEAR_STEPS as f32 + 0.5) as usize;
        self.from_linear[step.min(LINEAR_STEPS)]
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
            assert_eq!(curve.byte_of(curve.light_of(byte)), byte);
        }
    }

    fn graded(colour: [u8; 3], depth: &Depth) -> Graded {
        let [red, green, blue] = colour;
        grade(&Surface::filled(1, 2, opaque(red, green, blue)), depth)[0]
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
}
