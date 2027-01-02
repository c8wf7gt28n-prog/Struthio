//! The stars that twinkle. About half of the painted ones swell and fade, rays
//! and all, each in its own time, and a few flash.
use super::grade::Graded;
use super::night::HORIZON;
use super::shine::{FULL_GAIN, swollen};
use super::waves::{chance_at, fraction, phase, wave};
use super::{Now, WIDTH};
use crate::gfx::colour::pack;
use crate::gfx::{Pixel, Surface};
use crate::sim::rules::TICKS_PER_SECOND;
use std::array::from_fn;
use std::mem::take;

/// The sky is the plate rows above this one.
pub(super) const SKY_ROWS: usize = HORIZON - 330;
/// A point this bright in the old game's colours is the heart of a star.
const HEART: f32 = 0.42;
/// A point has to be brighter than the night by more than this, in steps of
/// 255, to be seen as part of a star.
const BARELY_SEEN: u8 = 5;
/// Chance has given each square of the sky, this many pixels wide, a character,
/// and a star has that of its square.
const SQUARE: usize = 10;
/// This share of the stars twinkle.
const TWINKLERS: f32 = 0.55;
/// A star fades by this share of what it swells by, or its white heart would go
/// grey.
const FADE: f32 = 0.5;
/// The stars that also flash are the first of the twinklers, up to this share,
/// and a flash adds so many times the star's own light.
const FLASHERS: f32 = 0.3;
const FLASH: f32 = 1.2;
/// How much brighter a star is as the music's beat lands.
const BEAT_LIGHT: f32 = 0.35;

/// The stars that twinkle, found once.
pub(super) struct Stars(Vec<Star>);

/// One painted star, and how it twinkles.
struct Star {
    /// All of its points, row after row: where on the plate each is, and the
    /// light that the star adds to the night there.
    points: Vec<(usize, Pixel)>,
    /// How far it swells and fades, as a share of its light.
    depth: f32,
    twinkle: Twinkle,
    flash: Option<Twinkle>,
}

/// A star's own time: how long one cycle lasts, and where in it the star began.
struct Twinkle {
    seconds: f32,
    start: f32,
}

impl Stars {
    /// Finds the stars on a plate that has no haze before it yet: where there
    /// is no star it is bare night.
    pub fn new(plate: &[Graded]) -> Stars {
        let sky = plate.chunks(WIDTH).take(SKY_ROWS);
        let mut light: Vec<Pixel> = sky.flat_map(starlight).collect();
        let mut stars = Vec::new();
        for heart in 0..light.len() {
            if light[heart] != 0 && plate[heart].peak() >= HEART {
                stars.extend(Star::new(heart, whole_star(&mut light, heart)));
            }
        }
        Stars(stars)
    }

    /// Twinkles them, over a frame that holds the rear plate from row `top`
    /// down.
    pub fn draw(&self, frame: &mut Surface, top: usize, now: Now) {
        let shown = top * WIDTH..(top + frame.height()) * WIDTH;
        for star in &self.0 {
            let swell = star.swell(now.ticks) + BEAT_LIGHT * now.beat;
            let gain = (swell * FULL_GAIN as f32).round() as i32;
            let points = star.points.iter();
            for &(at, light) in points.filter(|(at, _)| shown.contains(at)) {
                let pixel = &mut frame.pixels_mut()[at - shown.start];
                // No more than the whole of a light is added at once.
                *pixel = swollen(*pixel, light, gain.min(FULL_GAIN));
                if gain > FULL_GAIN {
                    *pixel = swollen(*pixel, light, gain - FULL_GAIN);
                }
            }
        }
    }
}

/// The light that the stars on a row add to the night, which is as dark as the
/// row is anywhere. It begins at nothing where a star can just be told from the
/// night, so that however bright the star swells it has no edge.
fn starlight(row: &[Graded]) -> Vec<Pixel> {
    let night: [u8; 3] = from_fn(|channel| {
        row.iter().map(|point| point.colour[channel]).min().unwrap_or(0)
    });
    let light = |point: &Graded| {
        let [red, green, blue] = from_fn(|channel| {
            (point.colour[channel] - night[channel]).saturating_sub(BARELY_SEEN)
        });
        pack(red, green, blue, 0)
    };
    row.iter().map(light).collect()
}

/// Takes the star with its heart here out of the light of the sky: the light
/// next to it, the light next to that, and so on. Its points are in the order
/// of the plate.
fn whole_star(light: &mut [Pixel], heart: usize) -> Vec<(usize, Pixel)> {
    let mut star = vec![(heart, take(&mut light[heart]))];
    let mut looked_around = 0;
    while let Some(&(at, _)) = star.get(looked_around) {
        looked_around += 1;
        for near in around(at) {
            let light = take(&mut light[near]);
            if light != 0 {
                star.push((near, light));
            }
        }
    }
    star.sort_unstable();
    star
}

/// A point of the sky and the eight about it, or as many as there are.
fn around(at: usize) -> impl Iterator<Item = usize> {
    let (x, y) = (at % WIDTH, at / WIDTH);
    let columns = x.saturating_sub(1)..(x + 2).min(WIDTH);
    let rows = y.saturating_sub(1)..(y + 2).min(SKY_ROWS);
    rows.flat_map(move |row| columns.clone().map(move |x| row * WIDTH + x))
}

impl Star {
    /// The star with its heart here, if it is one of those that twinkle.
    fn new(heart: usize, points: Vec<(usize, Pixel)>) -> Option<Star> {
        let square = |place: usize| (place / SQUARE) as f32;
        // Runs from 0 to 1 among those that do, and sets the star's whole
        // character.
        let rank =
            chance_at(square(heart % WIDTH), square(heart / WIDTH)) / TWINKLERS;
        // What stands up into the sky from below is a spire.
        let lowest = points.last().map(|(at, _)| at / WIDTH);
        if rank > 1.0 || lowest == Some(SKY_ROWS - 1) {
            return None;
        }
        Some(Star {
            points,
            depth: 0.25 + 0.35 * rank,
            twinkle: Twinkle {
                seconds: 1.2 + 2.2 * fraction(rank * 7.13),
                start: fraction(rank * 13.7),
            },
            flash: (rank <= FLASHERS).then(|| Twinkle {
                seconds: 7.0 + 9.0 * fraction(rank * 3.7),
                start: fraction(rank * 5.1),
            }),
        })
    }

    /// How much brighter the star is than it is painted, as a share of its
    /// light: less than nothing as it fades.
    fn swell(&self, ticks: f64) -> f32 {
        let height = self.twinkle.height(ticks);
        let twinkle = if height < 0.0 { FADE * height } else { height };
        let flash = self
            .flash
            .as_ref()
            .map_or(0.0, |flash| flash.height(ticks).max(0.0).powi(14));
        self.depth * twinkle + FLASH * flash
    }
}

impl Twinkle {
    /// How high its wave is, from 1 to -1.
    fn height(&self, ticks: f64) -> f32 {
        let cycle_ticks = self.seconds * TICKS_PER_SECOND as f32;
        wave(phase(ticks, cycle_ticks, self.start))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::opaque;
    use crate::view::backdrop::night::PLATE_ROWS;
    use crate::view::backdrop::shine::light_of;
    use std::ops::Range;

    /// A cycle of a hundred ticks.
    const HUNDRED: Twinkle = Twinkle { seconds: 100.0 / 60.0, start: 0.0 };

    fn star(flash: Option<Twinkle>) -> Star {
        Star { points: Vec::new(), depth: 0.6, twinkle: HUNDRED, flash }
    }

    #[test]
    fn a_star_swells_and_fades_round_its_painted_light() {
        let star = star(None);
        assert_eq!(star.swell(0.0), 0.0);
        assert!(
            (star.swell(25.0) - 0.6).abs() < 1e-5,
            "a quarter in, at its brightest"
        );
        assert!(
            (star.swell(75.0) + 0.3).abs() < 1e-5,
            "three quarters in, at its faintest"
        );
    }

    #[test]
    fn a_flash_more_than_doubles_a_star_for_an_instant() {
        let star = star(Some(HUNDRED));
        assert!(star.swell(25.0) > 1.7);
        assert!(
            (star.swell(75.0) + 0.3).abs() < 1e-5,
            "and leaves the rest of its cycle alone"
        );
    }

    #[test]
    fn a_star_gains_its_own_light_and_none_of_the_night_round_it() {
        let (night, light) = (opaque(20, 10, 40), light_of([100, 80, 60], 1.0));
        assert_eq!(swollen(night, light, 0), night);
        assert_eq!(swollen(night, light, 128), opaque(70, 50, 70));
        assert_eq!(
            swollen(night, light, 384),
            opaque(170, 130, 130),
            "half as much again as there was"
        );
        assert_eq!(
            swollen(opaque(120, 90, 100), light, -128),
            opaque(70, 50, 70)
        );
    }

    #[test]
    fn every_star_is_brighter_as_a_beat_lands() {
        let light = light_of([100, 100, 100], 1.0);
        let points = vec![(3 * WIDTH + 5, light)];
        let stars = Stars(vec![Star { points, ..star(None) }]);
        let [quiet, landing] = [0.0, 1.0].map(|beat| {
            let mut frame =
                Surface::filled(WIDTH, SQUARE, opaque(100, 100, 100));
            stars.draw(&mut frame, 0, Now { ticks: 0.0, beat });
            frame.at(5, 3)
        });
        assert_eq!(quiet, opaque(100, 100, 100));
        assert_eq!(landing, opaque(135, 135, 135));
    }

    /// A sky with one star at a column and a row of it, whose rays reach so
    /// far, and a second heart in each of them.
    fn sky_of_one(x: usize, y: usize, rays: usize) -> Vec<Star> {
        let night =
            Graded { old: [10, 10, 14], colour: [16, 8, 30], alpha: 255 };
        let mut graded = vec![night; WIDTH * PLATE_ROWS];
        for away in 0..=rays {
            let light: u8 = if away == 0 || away == 5 { 100 } else { 30 };
            let point = Graded {
                old: [2 * light; 3],
                colour: night.colour.map(|dark| dark + light),
                alpha: 255,
            };
            for (x, y) in
                [(x + away, y), (x - away, y), (x, y + away), (x, y - away)]
            {
                graded[y * WIDTH + x] = point;
            }
        }
        Stars::new(&graded).0
    }

    /// A column, and row 400, in a square to which chance has given a character
    /// between these two.
    fn place(character: Range<f32>) -> (usize, usize) {
        let mut columns = (10..67).map(|square| square * SQUARE);
        (
            columns
                .find(|x| {
                    character.contains(&chance_at((x / SQUARE) as f32, 39.0))
                })
                .expect("chance is fair"),
            400,
        )
    }

    #[test]
    fn a_star_twinkles_whole_with_all_of_its_rays() {
        let (x, y) = place(0.0..TWINKLERS);
        let stars = sky_of_one(x, y, 20);
        assert_eq!(
            stars.len(),
            1,
            "and it is one star, however many hearts it has"
        );
        let points = &stars[0].points;
        assert_eq!(
            (points[0].0 / WIDTH, points[80].0 / WIDTH, points.len()),
            (380, 420, 81)
        );
        let count = |light: u8| {
            points
                .iter()
                .filter(|point| point.1 == pack(light, light, light, 0))
                .count()
        };
        assert_eq!(
            (count(100 - BARELY_SEEN), count(30 - BARELY_SEEN)),
            (5, 76),
            "its light is what the night has not"
        );
        assert!(points.is_sorted());
    }

    #[test]
    fn a_spire_that_stands_up_into_the_sky_is_no_star() {
        let (x, _) = place(0.0..TWINKLERS);
        let characters = (SKY_ROWS - 60..SKY_ROWS - 21).filter(|y| {
            chance_at((x / SQUARE) as f32, (y / SQUARE) as f32) < 0.5
        });
        for y in characters {
            assert_eq!(
                sky_of_one(x, y, SKY_ROWS - 1 - y).len(),
                0,
                "it reaches down to the last row of the sky"
            );
        }
    }

    #[test]
    fn some_stars_are_still() {
        let (x, y) = place(TWINKLERS + 0.01..1.0);
        assert!(sky_of_one(x, y, 20).is_empty());
    }
}
