//! The grade: how a painted plate becomes the colours the game shows. It loses
//! some of its light, the more the further back it hangs, and takes on the mood
//! of its height on the tower. All of it happens once, when the plates load, in
//! linear light.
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

/// What is left of the light of the rear plate (the sky, the moon, the city and
/// the grid floor), and of the near one (the pillars either side of the tower).
pub(super) const REAR_LIGHT: f32 = 0.6;
pub(super) const NEAR_LIGHT: f32 = 0.7;

/// Paint this solid, of 255, is stone: the night does not show through it.
const STONE: u8 = 240;

/// One point of a plate, graded.
#[derive(Clone, Copy)]
pub(super) struct Graded {
    /// The colour it was painted in, by which what moves is chosen.
    pub painted: [u8; 3],
    /// The colour that is drawn.
    pub colour: [u8; 3],
    /// How much of the point is there, as the picture file holds it.
    pub alpha: u8,
}

impl Graded {
    /// Red, green and blue as they were painted, each 0 to 1.
    pub fn as_painted(&self) -> [f32; 3] {
        self.painted.map(|channel| f32::from(channel) / 255.0)
    }

    /// The brightest of them.
    pub fn peak(&self) -> f32 {
        self.as_painted().into_iter().fold(0.0, f32::max)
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
pub(super) fn grade(painting: &Surface, light: f32) -> Vec<Graded> {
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
            let painted = [red, green, blue];
            let shown =
                mood.colour(painted.map(|byte| light * curve.light_of(byte)));
            let colour =
                look::shown_bytes(shown.map(|light| curve.byte_of(light)));
            let point = Graded { painted, colour, alpha };
            plate.extend(repeat_n(point, alike.len()));
        }
    }
    plate
}

/// The sRGB curve both ways, as tables.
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

    #[test]
    fn the_further_back_a_plate_hangs_the_darker_it_is() {
        let painting = Surface::filled(1, 2, opaque(12, 200, 120));
        let [rear, near] = [REAR_LIGHT, NEAR_LIGHT]
            .map(|light| grade(&painting, light)[0].colour);
        assert!(rear[1] < near[1] && rear[2] < near[2], "{rear:?}, {near:?}");
    }
}
