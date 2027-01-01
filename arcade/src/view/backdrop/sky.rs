//! The sky: the stars that twinkle and the stars that fall. About half the
//! painted stars swell and fade, rays and all, each in its own time, and a few
//! flash. Now and then a shooting star crosses the sky, and once in a long
//! while a comet, slow and gold, takes its time over it.
use super::WIDTH;
use super::grade::Graded;
use super::light::{FULL_GAIN, dim, lift, lit};
use super::night::HORIZON;
use super::waves::{chance, fraction, phase, wave};
use crate::gfx::surface::pack;
use crate::gfx::{Pixel, ease};
use std::mem::take;
use std::ops::Range;

/// The sky is the plate rows above this one.
const SKY_ROWS: usize = HORIZON - 330;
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
/// The stars that also flash are the first of the twinklers, up to this share.
const FLASHERS: f32 = 0.3;
/// How much brighter a star is as the music's beat lands.
const BEAT_LIGHT: f32 = 0.35;

/// The stars that move, found once.
pub(super) struct Sky {
    stars: Vec<Star>,
    points: Vec<StarPoint>,
}

/// One painted star and how it twinkles.
struct Star {
    rows: Range<usize>,
    points: Range<usize>,
    /// How far it swells and fades, as a share of its light.
    depth: f32,
    twinkle: Beat,
    flash: Option<Beat>,
}

/// A star's own time: how many ticks one cycle lasts and where in it the star
/// began.
struct Beat {
    ticks: f32,
    start: f32,
}

struct StarPoint {
    index: usize,
    /// What the star adds to the night here.
    light: Pixel,
}

impl Sky {
    /// Finds the stars on a plate that has not been given its air yet: where
    /// there is no star it is bare night.
    pub fn new(graded: &[Graded]) -> Sky {
        let sky_rows = &graded.as_chunks::<WIDTH>().0[..SKY_ROWS];
        let mut light: Vec<Pixel> =
            sky_rows.iter().flat_map(starlight).collect();
        let mut sky = Sky { stars: Vec::new(), points: Vec::new() };
        for heart in 0..light.len() {
            if light[heart] != 0 && graded[heart].peak() >= HEART {
                sky.note(heart, whole_star(&mut light, heart));
            }
        }
        sky
    }

    /// Notes the star with its heart here, if it is one of those that twinkle.
    fn note(&mut self, heart: usize, star: Vec<StarPoint>) {
        // Runs from 0 to 1 among those that do, and sets the star's whole
        // character.
        let rank = chance(
            (heart % WIDTH / SQUARE) as f32,
            (heart / WIDTH / SQUARE) as f32,
        ) / TWINKLERS;
        let row = |point: Option<&StarPoint>| {
            point.map_or(0, |point| point.index / WIDTH)
        };
        let rows = row(star.first())..row(star.last()) + 1;
        // What stands up into the sky from below is a spire.
        if rank > 1.0 || rows.end == SKY_ROWS {
            return;
        }
        let first = self.points.len();
        self.points.extend(star);
        self.stars.push(Star {
            rows,
            points: first..self.points.len(),
            depth: 0.25 + 0.35 * rank,
            twinkle: Beat {
                ticks: (1.2 + 2.2 * fraction(rank * 7.13)) * 60.0,
                start: fraction(rank * 13.7),
            },
            flash: (rank <= FLASHERS).then(|| Beat {
                ticks: (7.0 + 9.0 * fraction(rank * 3.7)) * 60.0,
                start: fraction(rank * 5.1),
            }),
        });
    }

    /// Twinkles the stars and draws whatever is falling, over `rows`, which
    /// hold the rear plate from row `top` down.
    pub fn draw(&self, rows: &mut [Pixel], top: usize, ticks: f64, beat: f32) {
        let on_the_beat = BEAT_LIGHT * beat.clamp(0.0, 1.0);
        let shown = top..top + rows.len() / WIDTH;
        for star in self.stars.iter().filter(|star| {
            star.rows.start < shown.end && shown.start < star.rows.end
        }) {
            let gain = ((star.swell(ticks) + on_the_beat) * FULL_GAIN as f32)
                .round() as i32;
            for point in &self.points[star.points.clone()] {
                if let Some(out) = point
                    .index
                    .checked_sub(top * WIDTH)
                    .and_then(|index| rows.get_mut(index))
                {
                    *out = swollen(*out, point.light, gain);
                }
            }
        }
        for flight in FALLING.iter().filter_map(|kind| kind.flight(ticks)) {
            flight.draw(rows, top);
        }
    }
}

/// The light that the stars on a row add to the night, which is as dark as the
/// row is anywhere. It begins at nothing where a star can just be told from the
/// night, so that however bright the star swells it has no edge.
fn starlight(row: &[Graded; WIDTH]) -> [Pixel; WIDTH] {
    let darker = |one: [u8; 3], other: [u8; 3]| {
        std::array::from_fn(|channel| one[channel].min(other[channel]))
    };
    let night = row.iter().map(|point| point.colour).fold([u8::MAX; 3], darker);
    std::array::from_fn(|x| {
        let [red, green, blue] = std::array::from_fn(|channel| {
            (row[x].colour[channel] - night[channel])
                .saturating_sub(BARELY_SEEN)
        });
        pack(red, green, blue, 0)
    })
}

/// Takes the star with its heart here out of the light of the sky: the light
/// next to it, the light next to that, and so on. Its points are in the order
/// of the plate.
fn whole_star(light: &mut [Pixel], heart: usize) -> Vec<StarPoint> {
    let mut star =
        vec![StarPoint { index: heart, light: take(&mut light[heart]) }];
    let mut looked_at = 0;
    while let Some(&StarPoint { index, .. }) = star.get(looked_at) {
        looked_at += 1;
        let (x, y) = (index % WIDTH, index / WIDTH);
        for row in y.saturating_sub(1)..(y + 2).min(SKY_ROWS) {
            for near in row * WIDTH + x.saturating_sub(1)
                ..row * WIDTH + (x + 2).min(WIDTH)
            {
                let light = take(&mut light[near]);
                if light != 0 {
                    star.push(StarPoint { index: near, light });
                }
            }
        }
    }
    star.sort_unstable_by_key(|point| point.index);
    star
}

/// A pixel of a star with so many 256ths of the star's light added, or taken
/// away where there are fewer than none.
fn swollen(pixel: Pixel, light: Pixel, gain: i32) -> Pixel {
    let share = gain.unsigned_abs();
    if gain < 0 {
        return dim(pixel, light, share);
    }
    // No more than the whole of a light is added at once.
    let first = share.min(FULL_GAIN);
    lift(lift(pixel, light, first), light, (share - first).min(FULL_GAIN))
}

impl Star {
    /// How much brighter the star is than it is painted, as a share of its
    /// light: less than nothing as it fades.
    fn swell(&self, ticks: f64) -> f32 {
        let twinkle =
            wave(phase(ticks, self.twinkle.ticks, self.twinkle.start));
        let twinkle = self.depth * twinkle.max(FADE * twinkle);
        let flash = self.flash.as_ref().map_or(0.0, |flash| {
            1.2 * wave(phase(ticks, flash.ticks, flash.start)).max(0.0).powi(14)
        });
        twinkle + flash
    }
}

/// A kind of thing that falls across the sky.
struct Falling {
    /// Time is cut into windows this long, and at most one falls in each.
    window_ticks: f32,
    /// The share of windows in which one does.
    odds: f32,
    /// Tells this kind's chances from another's.
    salt: f32,
    /// Pixels a tick.
    speed: f32,
    /// How steeply it falls: down for each pixel across, from the first to
    /// the last by chance.
    slope: Range<f32>,
    /// The ticks over which it brightens, and over which it burns out.
    kindles: f32,
    dies: Range<f32>,
    /// How long the tail is, in pixels.
    tail: f32,
    /// Full brightness within the first distance of its line, none by the
    /// second.
    width: Range<f32>,
    /// The light at its head, a channel at a time, where 1 is white.
    light: [f32; 3],
}

/// The shooting star of the old game, and a comet.
const FALLING: [Falling; 2] = [
    Falling {
        window_ticks: 450.0,
        odds: 0.7,
        salt: 0.0,
        speed: 14.0,
        slope: 0.42..0.72,
        kindles: 6.0,
        dies: 38.0..50.0,
        tail: 120.0,
        width: 0.6..2.4,
        light: [1.19, 1.288, 1.4],
    },
    Falling {
        window_ticks: 2700.0,
        odds: 0.75,
        salt: 40.0,
        speed: 1.6,
        slope: 0.16..0.34,
        kindles: 50.0,
        dies: 250.0..380.0,
        tail: 230.0,
        width: 0.7..3.2,
        light: [1.2, 0.86, 0.42],
    },
];

/// One of them at one tick: where its head is, which way it is going and
/// how brightly it burns, 0 to 1.
struct Flight<'kind> {
    kind: &'kind Falling,
    head: [f32; 2],
    heading: [f32; 2],
    glow: f32,
}

impl Falling {
    /// This kind's faller at a tick, if one is in the sky.
    fn flight(&self, ticks: f64) -> Option<Flight<'_>> {
        let window = (ticks / f64::from(self.window_ticks)).floor();
        let age = (ticks - window * f64::from(self.window_ticks)) as f32;
        // Windows are told apart by chance, which only needs them to differ.
        let draw = |which: f32| {
            chance(window.rem_euclid(65536.0) as f32, which + self.salt)
        };
        let glow = ease(0.0, self.kindles, age)
            * (1.0 - ease(self.dies.start, self.dies.end, age));
        if draw(1.0) > self.odds || glow <= 0.0 {
            return None;
        }
        let (start, steepness, side) = (draw(3.0), draw(7.0), draw(11.0));
        let slope =
            self.slope.start + (self.slope.end - self.slope.start) * steepness;
        let length = (1.0 + slope * slope).sqrt();
        let heading =
            [if side > 0.5 { 1.0 } else { -1.0 } / length, slope / length];
        let travelled = self.speed * age;
        let head = [
            80.0 + 608.0 * start + heading[0] * travelled,
            120.0 + 900.0 * steepness + heading[1] * travelled,
        ];
        Some(Flight { kind: self, head, heading, glow })
    }
}

impl Flight<'_> {
    /// Adds its light to `rows`, which hold the rear plate from row `top` down.
    fn draw(&self, rows: &mut [Pixel], top: usize) {
        let Falling { tail, width, light, .. } = self.kind;
        // It falls, so its tail is above its head: only those rows can be lit.
        let lowest =
            (self.head[1] + width.end).clamp(0.0, SKY_ROWS as f32) as usize;
        let highest = (self.head[1] - tail * self.heading[1] - width.end)
            .max(top as f32) as usize;
        let reach = width.end / self.heading[1] + 1.0;
        for row in highest..lowest {
            let Some(out) =
                rows.get_mut((row - top) * WIDTH..(row - top + 1) * WIDTH)
            else {
                break;
            };
            let y = row as f32 + 0.5;
            let on_the_line = self.head[0]
                + (y - self.head[1]) * self.heading[0] / self.heading[1];
            let right = ((on_the_line + reach).max(0.0) as usize).min(WIDTH);
            let columns =
                ((on_the_line - reach).max(0.0) as usize).min(right)..right;
            for (x, out) in columns.clone().zip(&mut out[columns]) {
                let share = self.light_at(x as f32 + 0.5, y);
                *out = lit(
                    *out,
                    light.map(|channel| (channel * share * 255.0) as u8),
                );
            }
        }
    }

    /// The share of its light that falls on a point of the plate: brightest
    /// at the head, fading down the tail and out to either side.
    fn light_at(&self, x: f32, y: f32) -> f32 {
        let (across, down) = (x - self.head[0], y - self.head[1]);
        let behind = -(across * self.heading[0] + down * self.heading[1]);
        let aside = (across * self.heading[1] - down * self.heading[0]).abs();
        if behind < 0.0 {
            return 0.0;
        }
        let fade = 1.0 - (behind / self.kind.tail).min(1.0);
        self.glow
            * fade
            * fade
            * (1.0 - ease(self.kind.width.start, self.kind.width.end, aside))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::surface::opaque;
    use crate::view::backdrop::PLATE_ROWS;
    use crate::view::backdrop::light::glow_of;

    fn star(flash: Option<Beat>) -> Star {
        Star {
            rows: 0..SQUARE,
            points: 0..1,
            depth: 0.6,
            twinkle: Beat { ticks: 100.0, start: 0.0 },
            flash,
        }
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
        let star = star(Some(Beat { ticks: 100.0, start: 0.0 }));
        assert!(star.swell(25.0) > 1.7);
        assert!(
            (star.swell(75.0) + 0.3).abs() < 1e-5,
            "and leaves the rest of its cycle alone"
        );
    }

    #[test]
    fn a_star_gains_its_own_light_and_none_of_the_night_round_it() {
        let (night, light) = (opaque(20, 10, 40), glow_of([100, 80, 60], 1.0));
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
        let sky = Sky {
            stars: vec![star(None)],
            points: vec![StarPoint {
                index: 3 * WIDTH + 5,
                light: glow_of([100, 100, 100], 1.0),
            }],
        };
        let [quiet, landing] = [0.0, 1.0].map(|beat| {
            let mut rows = vec![opaque(100, 100, 100); WIDTH * SQUARE];
            sky.draw(&mut rows, 0, 0.0, beat);
            rows[3 * WIDTH + 5]
        });
        assert_eq!(quiet, opaque(100, 100, 100));
        assert_eq!(landing, opaque(135, 135, 135));
    }

    /// A sky with one star at a column and a row of it, whose rays reach so
    /// far, and a second heart in each of them.
    fn sky_of_one(x: usize, y: usize, rays: usize) -> Sky {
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
        Sky::new(&graded)
    }

    /// A column, and row 400, in a square to which chance has given a character
    /// between these two.
    fn place(character: Range<f32>) -> (usize, usize) {
        let mut columns = (10..67).map(|square| square * SQUARE);
        (
            columns
                .find(|x| {
                    character.contains(&chance((x / SQUARE) as f32, 39.0))
                })
                .expect("chance is fair"),
            400,
        )
    }

    #[test]
    fn a_star_twinkles_whole_with_all_of_its_rays() {
        let (x, y) = place(0.0..TWINKLERS);
        let sky = sky_of_one(x, y, 20);
        assert_eq!(
            sky.stars.len(),
            1,
            "and it is one star, however many hearts it has"
        );
        assert_eq!(
            (sky.stars[0].rows.clone(), sky.stars[0].points.clone()),
            (380..421, 0..81)
        );
        let count = |light: u8| {
            sky.points
                .iter()
                .filter(|point| point.light == pack(light, light, light, 0))
                .count()
        };
        assert_eq!(
            (count(100 - BARELY_SEEN), count(30 - BARELY_SEEN)),
            (5, 76),
            "its light is what the night has not"
        );
        assert!(sky.points.is_sorted_by_key(|point| point.index));
    }

    #[test]
    fn a_spire_that_stands_up_into_the_sky_is_no_star() {
        let (x, _) = place(0.0..TWINKLERS);
        let characters = (SKY_ROWS - 60..SKY_ROWS - 21)
            .filter(|y| chance((x / SQUARE) as f32, (y / SQUARE) as f32) < 0.5);
        for y in characters {
            assert_eq!(
                sky_of_one(x, y, SKY_ROWS - 1 - y).stars.len(),
                0,
                "it reaches down to the last row of the sky"
            );
        }
    }

    #[test]
    fn some_stars_are_still() {
        let (x, y) = place(TWINKLERS + 0.01..1.0);
        assert!(sky_of_one(x, y, 20).stars.is_empty());
    }

    #[test]
    fn nothing_falls_outside_the_sky() {
        let mut rows = vec![opaque(0, 0, 0); WIDTH * 200];
        for tick in 0..3000 {
            for flight in
                FALLING.iter().filter_map(|kind| kind.flight(f64::from(tick)))
            {
                flight.draw(&mut rows, SKY_ROWS);
                flight.draw(&mut rows, PLATE_ROWS - 200);
            }
        }
        assert!(rows.iter().all(|&pixel| pixel == opaque(0, 0, 0)));
    }

    #[test]
    fn a_shooting_star_crosses_the_sky_in_most_windows() {
        let lit_windows = (0..40)
            .filter(|&window| {
                let mut rows = vec![opaque(0, 0, 0); WIDTH * SKY_ROWS];
                if let Some(flight) =
                    FALLING[0].flight(f64::from(window) * 450.0 + 20.0)
                {
                    flight.draw(&mut rows, 0);
                }
                rows.iter().any(|&pixel| pixel != opaque(0, 0, 0))
            })
            .count();
        assert!(
            (20..=36).contains(&lit_windows),
            "{lit_windows} of 40 windows had a shooting star"
        );
    }

    #[test]
    fn whatever_falls_goes_down_and_burns_out_before_its_window_ends() {
        for kind in &FALLING {
            let window = (0..100).find(|&window| {
                kind.flight(f64::from(window as f32 * kind.window_ticks + 1.0))
                    .is_some()
            });
            let opens = f64::from(
                window.expect("one falls in a hundred windows") as f32
                    * kind.window_ticks,
            );
            let early = kind
                .flight(opens + f64::from(kind.kindles))
                .expect("it is alight once kindled");
            let late = kind
                .flight(opens + f64::from(kind.dies.start))
                .expect("it is alight until it starts to die");
            assert!(late.head[1] > early.head[1], "it falls");
            assert!(
                kind.flight(opens + f64::from(kind.dies.end)).is_none(),
                "it is gone once it has died"
            );
            assert!(kind.dies.end < kind.window_ticks);
        }
    }

    #[test]
    fn a_faller_is_brightest_at_its_head_and_dark_ahead_of_it() {
        let flight = Flight {
            kind: &FALLING[0],
            head: [300.0, 700.0],
            heading: [0.8, 0.6],
            glow: 1.0,
        };
        assert_eq!(flight.light_at(300.0, 700.0), 1.0);
        assert_eq!(
            flight.light_at(308.0, 706.0),
            0.0,
            "nothing ahead of the head"
        );
        let along_the_tail = flight.light_at(300.0 - 48.0, 700.0 - 36.0);
        assert!(along_the_tail > 0.0 && along_the_tail < 1.0);
        assert_eq!(
            flight.light_at(300.0 - 3.0, 700.0 + 4.0),
            0.0,
            "nothing far to the side"
        );
    }
}
