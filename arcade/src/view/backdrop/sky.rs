//! The sky: the stars that twinkle and the stars that fall. About half the
//! painted stars swell and fade, each in its own time, and a few flash. Now
//! and then a shooting star crosses the sky, and once in a long while a
//! comet, slow and gold, takes its time over it.
use super::WIDTH;
use super::grade::Graded;
use super::light::{lit, scaled};
use super::moon;
use super::night::HORIZON;
use super::waves::{chance, ease, fraction, phase, wave};
use crate::gfx::Pixel;
use crate::gfx::surface::opaque;
use std::ops::Range;

/// The sky is the plate rows above this one: it clears the tallest spire.
const SKY_ROWS: usize = HORIZON - 330;
/// Stars come in squares of this many pixels: every point of a painted star
/// falls in one square, and twinkles as one.
const SQUARE: usize = 10;
/// A point this bright in the old game's colours is a star.
const STAR_PEAK: f32 = 0.42;
/// This share of the squares twinkle.
const TWINKLERS: f32 = 0.55;
/// The stars that also flash are the first of the twinklers, up to this share.
const FLASHERS: f32 = 0.3;
/// How much brighter a star is as the music's beat lands.
const BEAT_LIGHT: f32 = 0.35;
/// Stars this close to the moon's middle keep still, and nothing falls
/// across the moon's face: distances squared, in pixels.
const STILL_ROUND_THE_MOON: f32 = 20000.0;
const CLEAR_OF_THE_MOON: f32 = (moon::RADIUS + 3.0) * (moon::RADIUS + 3.0);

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

/// A star's own time: how many ticks one cycle lasts and where in it the star began.
struct Beat {
    ticks: f32,
    start: f32,
}

struct StarPoint {
    index: usize,
    colour: Pixel,
}

impl Sky {
    pub fn new(graded: &[Graded]) -> Sky {
        let mut sky = Sky { stars: Vec::new(), points: Vec::new() };
        for down in 0..SKY_ROWS.div_ceil(SQUARE) {
            for across in 0..WIDTH.div_ceil(SQUARE) {
                let draw = chance(across as f32, down as f32);
                if draw <= TWINKLERS {
                    sky.find_star(graded, across * SQUARE, down * SQUARE, draw / TWINKLERS);
                }
            }
        }
        sky
    }

    /// Notes the star in one square of the sky, if one is painted there.
    /// `rank` runs from 0 to 1 and sets the star's whole character.
    fn find_star(&mut self, graded: &[Graded], left: usize, top: usize, rank: f32) {
        let first = self.points.len();
        let rows = top..(top + SQUARE).min(SKY_ROWS);
        for y in rows.clone() {
            for x in left..(left + SQUARE).min(WIDTH) {
                let point = &graded[y * WIDTH + x];
                if point.peak() >= STAR_PEAK && from_the_moon(x as f32 + 0.5, y as f32 + 0.5) >= STILL_ROUND_THE_MOON {
                    let [red, green, blue] = point.colour;
                    self.points.push(StarPoint { index: y * WIDTH + x, colour: opaque(red, green, blue) });
                }
            }
        }
        if self.points.len() > first {
            self.stars.push(Star {
                rows,
                points: first..self.points.len(),
                depth: 0.25 + 0.35 * rank,
                twinkle: Beat { ticks: (1.2 + 2.2 * fraction(rank * 7.13)) * 60.0, start: fraction(rank * 13.7) },
                flash: (rank <= FLASHERS)
                    .then(|| Beat { ticks: (7.0 + 9.0 * fraction(rank * 3.7)) * 60.0, start: fraction(rank * 5.1) }),
            });
        }
    }

    /// Twinkles the stars and draws whatever is falling, over `rows`, which
    /// hold the rear plate from row `top` down.
    pub fn draw(&self, rows: &mut [Pixel], top: usize, ticks: f64, beat: f32) {
        let on_the_beat = BEAT_LIGHT * beat.clamp(0.0, 1.0);
        let shown = top..top + rows.len() / WIDTH;
        for star in self.stars.iter().filter(|star| star.rows.start < shown.end && shown.start < star.rows.end) {
            let gain = ((star.brightness(ticks) + on_the_beat) * 256.0).round().max(0.0) as u32;
            for point in &self.points[star.points.clone()] {
                if let Some(out) = point.index.checked_sub(top * WIDTH).and_then(|index| rows.get_mut(index)) {
                    *out = scaled(point.colour, gain);
                }
            }
        }
        for flight in FALLING.iter().filter_map(|kind| kind.flight(ticks)) {
            flight.draw(rows, top);
        }
    }
}

impl Star {
    /// How bright the star is, as a multiple of its painted light.
    fn brightness(&self, ticks: f64) -> f32 {
        let twinkle = self.depth * wave(phase(ticks, self.twinkle.ticks, self.twinkle.start));
        let flash = self
            .flash
            .as_ref()
            .map_or(0.0, |flash| 1.2 * wave(phase(ticks, flash.ticks, flash.start)).max(0.0).powi(14));
        1.0 + twinkle + flash
    }
}

/// How far a point of the plate is from the middle of the moon, squared.
fn from_the_moon(x: f32, y: f32) -> f32 {
    let (across, down) = (x - moon::CENTRE[0], y - moon::CENTRE[1]);
    across * across + down * down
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
    /// Full brightness within the first distance of its line, none by the second.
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
        let draw = |which: f32| chance(window.rem_euclid(65536.0) as f32, which + self.salt);
        let glow = ease(0.0, self.kindles, age) * (1.0 - ease(self.dies.start, self.dies.end, age));
        if draw(1.0) > self.odds || glow <= 0.0 {
            return None;
        }
        let (start, steepness, side) = (draw(3.0), draw(7.0), draw(11.0));
        let slope = self.slope.start + (self.slope.end - self.slope.start) * steepness;
        let length = (1.0 + slope * slope).sqrt();
        let heading = [if side > 0.5 { 1.0 } else { -1.0 } / length, slope / length];
        let travelled = self.speed * age;
        let head = [80.0 + 608.0 * start + heading[0] * travelled, 120.0 + 900.0 * steepness + heading[1] * travelled];
        Some(Flight { kind: self, head, heading, glow })
    }
}

impl Flight<'_> {
    /// Adds its light to `rows`, which hold the rear plate from row `top` down.
    fn draw(&self, rows: &mut [Pixel], top: usize) {
        let Falling { tail, width, light, .. } = self.kind;
        // It falls, so its tail is above its head: only those rows can be lit.
        let lowest = (self.head[1] + width.end).clamp(0.0, SKY_ROWS as f32) as usize;
        let highest = (self.head[1] - tail * self.heading[1] - width.end).max(top as f32) as usize;
        let reach = width.end / self.heading[1] + 1.0;
        for row in highest..lowest {
            let Some(out) = rows.get_mut((row - top) * WIDTH..(row - top + 1) * WIDTH) else { break };
            let y = row as f32 + 0.5;
            let on_the_line = self.head[0] + (y - self.head[1]) * self.heading[0] / self.heading[1];
            let right = ((on_the_line + reach).max(0.0) as usize).min(WIDTH);
            let columns = ((on_the_line - reach).max(0.0) as usize).min(right)..right;
            for (x, out) in columns.clone().zip(&mut out[columns]) {
                let share = self.light_at(x as f32 + 0.5, y);
                *out = lit(*out, light.map(|channel| (channel * share * 255.0) as u8));
            }
        }
    }

    /// The share of its light that falls on a point of the plate: brightest
    /// at the head, fading down the tail and out to either side.
    fn light_at(&self, x: f32, y: f32) -> f32 {
        let (across, down) = (x - self.head[0], y - self.head[1]);
        let behind = -(across * self.heading[0] + down * self.heading[1]);
        let aside = (across * self.heading[1] - down * self.heading[0]).abs();
        if behind < 0.0 || from_the_moon(x, y) < CLEAR_OF_THE_MOON {
            return 0.0;
        }
        let fade = 1.0 - (behind / self.kind.tail).min(1.0);
        self.glow * fade * fade * (1.0 - ease(self.kind.width.start, self.kind.width.end, aside))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::view::backdrop::PLATE_ROWS;

    fn star(flash: Option<Beat>) -> Star {
        Star { rows: 0..SQUARE, points: 0..1, depth: 0.6, twinkle: Beat { ticks: 100.0, start: 0.0 }, flash }
    }

    #[test]
    fn a_star_swells_and_fades_round_its_painted_light() {
        let star = star(None);
        assert_eq!(star.brightness(0.0), 1.0);
        assert!((star.brightness(25.0) - 1.6).abs() < 1e-5, "a quarter in, at its brightest");
        assert!((star.brightness(75.0) - 0.4).abs() < 1e-5, "three quarters in, at its faintest");
    }

    #[test]
    fn a_flash_more_than_doubles_a_star_for_an_instant() {
        let star = star(Some(Beat { ticks: 100.0, start: 0.0 }));
        assert!(star.brightness(25.0) > 2.7);
        assert!((star.brightness(75.0) - 0.4).abs() < 1e-5, "and leaves the rest of its cycle alone");
    }

    #[test]
    fn every_star_is_brighter_as_a_beat_lands() {
        let sky = Sky {
            stars: vec![star(None)],
            points: vec![StarPoint { index: 3 * WIDTH + 5, colour: opaque(100, 100, 100) }],
        };
        let [quiet, landing] = [0.0, 1.0].map(|beat| {
            let mut rows = vec![opaque(0, 0, 0); WIDTH * SQUARE];
            sky.draw(&mut rows, 0, 0.0, beat);
            rows[3 * WIDTH + 5]
        });
        assert_eq!(quiet, opaque(100, 100, 100));
        assert_eq!(landing, opaque(135, 135, 135));
    }

    #[test]
    fn nothing_falls_outside_the_sky() {
        let mut rows = vec![opaque(0, 0, 0); WIDTH * 200];
        for tick in 0..3000 {
            for flight in FALLING.iter().filter_map(|kind| kind.flight(f64::from(tick))) {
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
                if let Some(flight) = FALLING[0].flight(f64::from(window) * 450.0 + 20.0) {
                    flight.draw(&mut rows, 0);
                }
                rows.iter().any(|&pixel| pixel != opaque(0, 0, 0))
            })
            .count();
        assert!((20..=36).contains(&lit_windows), "{lit_windows} of 40 windows had a shooting star");
    }

    #[test]
    fn whatever_falls_goes_down_and_burns_out_before_its_window_ends() {
        for kind in &FALLING {
            let window =
                (0..100).find(|&window| kind.flight(f64::from(window as f32 * kind.window_ticks + 1.0)).is_some());
            let opens = f64::from(window.expect("one falls in a hundred windows") as f32 * kind.window_ticks);
            let early = kind.flight(opens + f64::from(kind.kindles)).expect("it is alight once kindled");
            let late = kind.flight(opens + f64::from(kind.dies.start)).expect("it is alight until it starts to die");
            assert!(late.head[1] > early.head[1], "it falls");
            assert!(kind.flight(opens + f64::from(kind.dies.end)).is_none(), "it is gone once it has died");
            assert!(kind.dies.end < kind.window_ticks);
        }
    }

    #[test]
    fn a_faller_is_brightest_at_its_head_and_dark_ahead_of_it() {
        let flight = Flight { kind: &FALLING[0], head: [300.0, 700.0], heading: [0.8, 0.6], glow: 1.0 };
        assert_eq!(flight.light_at(300.0, 700.0), 1.0);
        assert_eq!(flight.light_at(308.0, 706.0), 0.0, "nothing ahead of the head");
        let along_the_tail = flight.light_at(300.0 - 48.0, 700.0 - 36.0);
        assert!(along_the_tail > 0.0 && along_the_tail < 1.0);
        assert_eq!(flight.light_at(300.0 - 3.0, 700.0 + 4.0), 0.0, "nothing far to the side");
    }
}
