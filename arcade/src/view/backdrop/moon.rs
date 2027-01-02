//! The moon: a globe that turns, high over the city.
//!
//! One is painted on the rear plate, but it is taken off and another is hung
//! there by itself, for it is the furthest thing there is: while the city sinks
//! out of sight below a climbing bird the moon hardly sinks at all, and is in
//! sight all the way up.
//!
//! It has a map of its own, a painted one of lands and seas that goes right
//! round it. However far it has turned there is land in sight, and it is seen to
//! turn.
use super::WIDTH;
use crate::art::decode;
use crate::gfx::colour::{CLEAR, of_255, rgba};
use crate::gfx::{Cutout, Globe, Stamp, Surface};
use crate::sim::rules::TICKS_PER_SECOND;
use std::f32::consts::SQRT_2;

/// The middle of the moon on the playfield: its column, and its row with the
/// camera at the floor and at the summit, where the plate shows its first rows
/// and the moon hangs where it is painted.
const COLUMN: usize = 608;
const ROWS: [usize; 2] = [190, 254];
const RADIUS: f32 = 124.0;
/// The map of the whole moon: its longitudes from left to right, and its
/// latitudes from pole to pole.
const MAP: &[u8] = include_bytes!("../../../art/moon.webp");
/// The moon lights the air this far from its middle, by so much of 1 on its
/// dark side and on its bright one.
const HALO: usize = 172;
const HALO_LIGHT: [f32; 2] = [0.18, 0.48];
const HALO_COLOUR: u32 = 0x3C9BE0;

/// The moon that is painted on the plate lights its sky this far from its
/// middle, and there is nothing but sky so many rows further down.
const GLARE: usize = 152;
const SKY_BELOW: usize = 610;

/// How long the moon takes to turn once with no music, in ticks.
const TURN_TICKS: f32 = 50.0 * TICKS_PER_SECOND as f32;
/// How many times faster again it turns as a beat lands.
const BEAT_SURGE: f32 = 5.0;

/// The moon's turn one tick on. It turns once in fifty seconds when the music
/// is quiet and up to six times as fast as a beat lands (`beat` is 0 to 1); for
/// a calm player, pass no beat.
///
/// ```
/// use struthio::view::backdrop::moon_turn_after_tick;
///
/// let mut moon_turn = 0.0;
/// for _tick in 0..3000 {
///     moon_turn = moon_turn_after_tick(moon_turn, 0.0);
/// }
/// assert!(moon_turn < 0.001 || moon_turn > 0.999, "fifty quiet seconds bring it right round");
/// ```
pub fn moon_turn_after_tick(moon_turn: f32, beat: f32) -> f32 {
    (moon_turn + (1.0 + BEAT_SURGE * beat) / TURN_TICKS).rem_euclid(1.0)
}

/// The moon, ready to turn, and the light in the air around it.
pub(super) struct Moon {
    globe: Globe,
    halo: Cutout,
}

impl Moon {
    /// Takes the painted moon off the rear plate, leaves sky where it was, and
    /// has the real one ready to hang there.
    pub fn lift(plate: &mut Surface) -> Moon {
        uncover_the_sky(plate);
        Moon { globe: Globe::new(decode(MAP), RADIUS), halo: halo() }
    }

    /// Draws it over the night of a frame whose playfield begins on row `top`,
    /// with the camera so far up the `climb`, from 0 to 1. `turn` counts turns
    /// of the moon; only the part of a turn matters.
    pub fn draw(&self, frame: &mut Surface, top: usize, climb: f64, turn: f32) {
        let [at_the_floor, at_the_summit] = ROWS.map(|row| row as f64);
        let row = (at_the_floor + (at_the_summit - at_the_floor) * climb)
            .round() as usize;
        let middle = (COLUMN as i32, (top + row) as i32);
        frame.lay_centred(&self.halo, middle, Stamp::OVER);
        self.globe.draw(frame, middle, turn);
    }

    /// The moon by itself, on a clear ground.
    pub fn alone(&self, turn: f32) -> Surface {
        let reach = self.globe.reach();
        let mut picture = Surface::new(2 * reach as usize, 2 * reach as usize);
        self.globe.draw(&mut picture, (reach, reach), turn);
        picture
    }
}

/// The light in the air around the moon, brightest at its edge, and more of it
/// at the upper right, where that is lit.
fn halo() -> Cutout {
    let [least, most] = HALO_LIGHT;
    Cutout::of(&Surface::painted_from_the_middle(2 * HALO, |[right, down]| {
        let away = right.hypot(down);
        if !(RADIUS - 1.0..HALO as f32).contains(&away) {
            return CLEAR;
        }
        let near = (HALO as f32 - away) / (HALO as f32 - RADIUS);
        let bright_side = 0.5 + (right - down) / (away * SQRT_2) / 2.0;
        let light =
            (least + (most - least) * bright_side * bright_side) * near * near;
        rgba(HALO_COLOUR, of_255(light))
    }))
}

/// Puts sky from further down the plate where the moon is painted, and wherever
/// its paint shines.
fn uncover_the_sky(plate: &mut Surface) {
    for row in ROWS[1] - GLARE..ROWS[1] + GLARE {
        let half = (GLARE.pow(2) - row.abs_diff(ROWS[1]).pow(2)).isqrt();
        let (left, right) = (COLUMN - half, (COLUMN + half).min(WIDTH));
        let sky = (row + SKY_BELOW) * WIDTH;
        plate
            .pixels_mut()
            .copy_within(sky + left..sky + right, row * WIDTH + left);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::Pixel;
    use crate::gfx::colour::{BLACK, unpack};

    use crate::view::backdrop::PLAYFIELD_ROWS;

    use std::f32::consts::PI;

    /// A square about the moon on the plate reaches this far from its middle.
    const REACH: usize = 128;

    fn plate() -> Surface {
        decode(include_bytes!("../../../art/background-rear.webp"))
    }

    /// Whether a pixel is gold land, and not sea or wire.
    fn is_land(pixel: &Pixel) -> bool {
        let [red, _, blue, alpha] = unpack(*pixel);
        alpha == 255 && red > 110 && u32::from(red) > u32::from(blue) + 40
    }

    #[test]
    fn however_far_it_has_turned_there_is_land_in_sight_and_sea_and_it_is_seen_to_turn()
     {
        let moon = Moon::lift(&mut plate());
        let disc = PI * RADIUS * RADIUS;
        for step in 0..36 {
            let [now, later] =
                [0.0, 0.02].map(|on| moon.alone(step as f32 / 36.0 + on));
            let land =
                now.pixels().iter().filter(|pixel| is_land(pixel)).count()
                    as f32
                    / disc;
            assert!(
                (0.1..0.7).contains(&land),
                "{land} of the disc is land at step {step}"
            );
            let pairs = now.pixels().iter().zip(later.pixels());
            let changed = pairs
                .filter(|(now, later)| is_land(now) != is_land(later))
                .count() as f32
                / disc;
            assert!(
                changed > 0.01,
                "a second on, {changed} of the disc has changed at step {step}"
            );
        }
    }

    #[test]
    fn it_is_in_sight_all_the_way_up_and_hardly_sinks() {
        let moon = Moon::lift(&mut plate());
        let disc = moon.alone(0.3);
        let half = disc.width() / 2;
        for (climb, down) in [(0.0, 190), (0.5, 222), (1.0, 254)] {
            let mut night = Surface::filled(WIDTH, PLAYFIELD_ROWS, BLACK);
            moon.draw(&mut night, 0, climb, 0.3);
            let around = night
                .rows()
                .skip(down - half)
                .flat_map(|row| &row[COLUMN - half..][..2 * half]);
            let solid = disc
                .pixels()
                .iter()
                .zip(around)
                .filter(|(disc, _)| unpack(**disc)[3] == 255);
            assert!(
                solid.into_iter().all(|(disc, seen)| disc == seen),
                "with the camera at {climb}"
            );
        }
    }

    #[test]
    fn where_it_was_painted_there_is_only_sky_and_the_rest_of_the_plate_is_left_alone()
     {
        let (before, mut after) = (plate(), plate());
        Moon::lift(&mut after);
        let bright = |plate: &Surface| {
            let square = plate
                .rows()
                .skip(ROWS[1] - REACH)
                .take(2 * REACH)
                .flat_map(|row| &row[COLUMN - REACH..][..2 * REACH]);
            square
                .filter(|pixel| {
                    unpack(**pixel)[..3].iter().any(|channel| *channel > 60)
                })
                .count()
        };
        assert!(
            bright(&before) > 15_000 && bright(&after) < 1000,
            "{} and {}",
            bright(&before),
            bright(&after)
        );
        for (index, _) in before
            .pixels()
            .iter()
            .zip(after.pixels())
            .enumerate()
            .filter(|(_, (was, is))| was != is)
        {
            let away = (index % WIDTH).abs_diff(COLUMN).pow(2)
                + (index / WIDTH).abs_diff(ROWS[1]).pow(2);
            assert!(
                away <= GLARE.pow(2),
                "row {}, column {}",
                index / WIDTH,
                index % WIDTH
            );
        }
    }

    #[test]
    fn the_map_goes_round_without_a_seam() {
        let map = decode(MAP);
        let last = map.width() - 1;
        let apart = |a: Pixel, b: Pixel| {
            unpack(a)
                .into_iter()
                .zip(unpack(b))
                .map(|(a, b)| u32::from(a.abs_diff(b)))
                .max()
                .unwrap_or(0)
        };
        let whole = (0..map.height())
            .filter(|row| apart(map.at(0, *row), map.at(last, *row)) < 60)
            .count();
        assert!(
            whole > map.height() * 9 / 10,
            "{whole} of {} rows join up",
            map.height()
        );
    }
}
