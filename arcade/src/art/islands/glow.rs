//! The islands' moving light: the cyan cores that burn a little brighter and
//! dimmer in time with the music, and the heat that flows through their lava.
use crate::gfx::surface::CLEAR;
use crate::gfx::{Pixel, Surface};
use std::ops::Range;

/// The parts of one island's picture that burn, as light to add on top of it.
///
/// Most of an island is dark rock, so the light is kept as short runs of
/// pixels and not as a second picture.
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct Glow {
    runs: Vec<Run>,
    light: Vec<Pixel>,
}

#[derive(Clone, PartialEq, Eq, Debug)]
struct Run {
    x: u32,
    y: u32,
    light: Range<u32>,
}

/// A row of burning pixels, placed on its island's picture: `light[0]` lies
/// over the picture's pixel (`x`, `y`) and the rest follow to its right.
///
/// Each pixel of light is the full colour of the pixel under it, multiplied
/// by how much of that pixel burns, with no alpha: light is added to what is
/// already drawn and hides nothing.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct GlowRun<'a> {
    pub x: usize,
    pub y: usize,
    pub light: &'a [Pixel],
}

impl Glow {
    /// The runs of light in a picture of light, where clear means dark.
    pub(super) fn of(light: &Surface) -> Glow {
        let mut glow = Glow::default();
        for (y, row) in light.rows().enumerate() {
            let mut x = 0;
            for run in row
                .chunk_by(|&left, &right| (left == CLEAR) == (right == CLEAR))
            {
                if run[0] != CLEAR {
                    let start = glow.light.len() as u32;
                    glow.light.extend_from_slice(run);
                    glow.runs.push(Run {
                        x,
                        y: y as u32,
                        light: start..glow.light.len() as u32,
                    });
                }
                x += run.len() as u32;
            }
        }
        glow
    }

    /// Every run of light, from the top of the picture down.
    pub fn runs(&self) -> impl ExactSizeIterator<Item = GlowRun<'_>> {
        self.runs.iter().map(|run| GlowRun {
            x: run.x as usize,
            y: run.y as usize,
            light: &self.light
                [run.light.start as usize..run.light.end as usize],
        })
    }

    /// The bytes the light takes in memory.
    pub(super) fn bytes(&self) -> usize {
        size_of_val(self.runs.as_slice()) + size_of_val(self.light.as_slice())
    }
}

/// The glow with the music silent, and what a full beat adds to it.
const RESTING_GAIN: f32 = 0.04;
const BEAT_GAIN: f32 = 0.08;
/// The glow breathes between this share of its strength and all of it.
const BREATH_FLOOR: f32 = 0.5;
/// One breath, in ticks: a little over two seconds.
const BREATH_TICKS: f64 = 40.0 * std::f64::consts::PI;

/// How bright the islands glow at a tick: the share of every [`GlowRun`]'s
/// light to add to the frame, between 0.02 and 0.12.
///
/// `beat` is the music's drive: 1 as a beat lands, falling to 0 before the
/// next, and 0 when no music plays. The glow breathes slowly on its own and
/// every beat lifts it. Players who ask for less motion get no glow at all:
/// do not draw it for them.
pub fn glow_gain(tick: i64, beat: f32) -> f32 {
    // A drive that is not a number at all is no drive.
    let drive = if beat.is_nan() { 0.0 } else { beat.clamp(0.0, 1.0) };
    let breath = (1.0 + BREATH_FLOOR) / 2.0
        + (1.0 - BREATH_FLOOR) / 2.0
            * wave((tick as f64 / BREATH_TICKS).rem_euclid(1.0) as f32);
    (RESTING_GAIN + BEAT_GAIN * drive) * breath
}

/// A wave the shape of a sine from parabolas, `along` its one cycle from 0 to
/// 1: the old game's own, so the glow keeps its exact rhythm.
fn wave(along: f32) -> f32 {
    let hump = |along: f32| 4.0 * along * (1.0 - along);
    if along < 0.5 { hump(along * 2.0) } else { -hump(along * 2.0 - 1.0) }
}

/// Lava is never cold: it gives this much of its light at the least, of 1...
const EMBERS: f32 = 0.1;
/// ...and this much where it is hottest.
const HOTTEST: f32 = 0.95;
/// The heat comes along an island in waves, each so many frame pixels long and
/// passing a place in so many ticks; the second runs against the first, more
/// slowly, so that no two swells of heat are alike. Both go evenly into the
/// width of the world, and so the ground, which goes all the way round it, has
/// no seam.
const SWELLS: [(f32, f32); 2] = [(128.0, 200.0), (192.0, -340.0)];
/// How much of the heat is the first wave's.
const FIRST_SWELL: f32 = 0.6;
/// From one island to the next the waves are this much of a cycle further on.
const ISLANDS_APART: f32 = 0.38;

/// The heat in an island's lava at a tick: how much of every pixel of its
/// [`Glow`] to add in each column.
///
/// Every island has waves of its own, and they run the other way on every
/// second one. Players who ask for less motion get none of it: do not draw it
/// for them.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Flow {
    /// How far along its cycle each wave is at the island's first column.
    phases: [f32; 2],
    /// The way the waves run: 1 to the right and -1 to the left.
    way: f32,
}

impl Flow {
    /// The flow in the island with a `number`, at a `tick`.
    pub fn of(number: usize, tick: i64) -> Flow {
        let way = if number.is_multiple_of(2) { 1.0 } else { -1.0 };
        let start = number as f32 * ISLANDS_APART;
        let phases = SWELLS.map(|(_, ticks)| {
            (start - (tick as f64 / f64::from(ticks)).rem_euclid(1.0) as f32)
                .rem_euclid(1.0)
        });
        Flow { phases, way }
    }

    /// The share of the lava's light to add in a `column` of the island's
    /// picture, of 255.
    pub fn heat(&self, column: usize) -> u32 {
        let along = column as f32 * self.way;
        let [first, second] = [0, 1].map(|swell| {
            let cycle =
                (along / SWELLS[swell].0 + self.phases[swell]).rem_euclid(1.0);
            0.5 + 0.5 * wave(cycle)
        });
        let heat = FIRST_SWELL * first + (1.0 - FIRST_SWELL) * second;
        // Squared: the swells are short and hot, and the stretches between them
        // long and dark.
        ((EMBERS + (HOTTEST - EMBERS) * heat * heat) * 255.0) as u32
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::surface::pack;

    #[test]
    fn light_is_kept_as_runs_of_neighbouring_pixels() {
        let ember = pack(200, 40, 10, 0);
        let mut light = Surface::new(5, 2);
        light.row_mut(0)[1..3].fill(ember);
        light.row_mut(1)[4] = ember;
        let glow = Glow::of(&light);
        let runs: Vec<GlowRun> = glow.runs().collect();
        assert_eq!(
            runs,
            [
                GlowRun { x: 1, y: 0, light: &[ember, ember] },
                GlowRun { x: 4, y: 1, light: &[ember] }
            ]
        );
    }

    #[test]
    fn the_glow_breathes_and_every_beat_lifts_it() {
        let gains: Vec<f32> =
            (0..252).map(|tick| glow_gain(tick, 0.0)).collect();
        let (dimmest, brightest) =
            gains.iter().fold((f32::MAX, f32::MIN), |(low, high), &gain| {
                (low.min(gain), high.max(gain))
            });
        assert!(
            (dimmest - 0.02).abs() < 0.001 && (brightest - 0.04).abs() < 0.001,
            "{dimmest} to {brightest}"
        );
        for tick in [0, 31, 100] {
            assert!(
                (glow_gain(tick, 1.0) / glow_gain(tick, 0.0) - 3.0).abs()
                    < 0.001,
                "a full beat triples the glow"
            );
            assert_eq!(
                glow_gain(tick, 7.0),
                glow_gain(tick, 1.0),
                "a drive past its range is held to it"
            );
        }
    }

    /// The heat in every column of an island as wide as the world.
    fn heats(number: usize, tick: i64) -> Vec<u32> {
        let flow = Flow::of(number, tick);
        (0..768).map(|column| flow.heat(column)).collect()
    }

    /// The column in which an island is hottest.
    fn hottest(heats: &[u32]) -> usize {
        (0..heats.len()).max_by_key(|column| heats[*column]).unwrap()
    }

    #[test]
    fn lava_is_never_cold_and_its_heat_comes_in_swells() {
        for (number, tick) in [(0, 0), (7, 31), (42, 86_400 * 60)] {
            let heats = heats(number, tick);
            let (coldest, hottest) =
                (*heats.iter().min().unwrap(), *heats.iter().max().unwrap());
            assert!(
                coldest >= (EMBERS * 255.0) as u32
                    && hottest <= (HOTTEST * 255.0) as u32,
                "{coldest} to {hottest}"
            );
            assert!(
                hottest > 4 * coldest,
                "island {number} at {tick}: {coldest} to {hottest}"
            );
            let hot = heats
                .iter()
                .filter(|heat| **heat > (coldest + hottest) / 2)
                .count();
            assert!(
                hot * 3 < heats.len(),
                "the swells are short and the dark between them long: {hot} columns hot"
            );
        }
    }

    #[test]
    fn the_heat_flows_and_on_every_second_island_the_other_way() {
        // Watched for the first wave alone, a tenth of its length at a time.
        let step = SWELLS[0].1 as i64 / 10;
        let moved = |number: usize| {
            let (before, after) = (
                hottest(&heats(number, 0)[..128]),
                hottest(&heats(number, step)[..128]),
            );
            (after as i32 - before as i32 + 64).rem_euclid(128) - 64
        };
        assert_ne!(heats(4, 0), heats(4, 1), "from one tick to the next");
        assert!(moved(4) > 0 && moved(5) < 0, "{} and {}", moved(4), moved(5));
    }

    #[test]
    fn the_ground_goes_round_the_world_and_its_heat_has_no_seam() {
        for tick in [0, 77, 12_345] {
            let flow = Flow::of(0, tick);
            assert!(
                (0..96).all(|column| flow
                    .heat(column)
                    .abs_diff(flow.heat(column + 768))
                    <= 1),
                "at {tick}"
            );
        }
    }

    #[test]
    fn every_island_has_heat_of_its_own() {
        assert!(
            (1..42).all(|number| heats(number, 500) != heats(number + 2, 500))
        );
    }
}
