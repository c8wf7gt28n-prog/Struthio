//! The islands' moving light: the red fissures and cyan cores that burn a
//! little brighter and dimmer in time with the music.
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
            for run in row.chunk_by(|&left, &right| (left == CLEAR) == (right == CLEAR)) {
                if run[0] != CLEAR {
                    let start = glow.light.len() as u32;
                    glow.light.extend_from_slice(run);
                    glow.runs.push(Run { x, y: y as u32, light: start..glow.light.len() as u32 });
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
            light: &self.light[run.light.start as usize..run.light.end as usize],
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
        + (1.0 - BREATH_FLOOR) / 2.0 * wave((tick as f64 / BREATH_TICKS).rem_euclid(1.0) as f32);
    (RESTING_GAIN + BEAT_GAIN * drive) * breath
}

/// A wave the shape of a sine from parabolas, `along` its one cycle from 0 to
/// 1: the old game's own, so the glow keeps its exact rhythm.
fn wave(along: f32) -> f32 {
    let hump = |along: f32| 4.0 * along * (1.0 - along);
    if along < 0.5 { hump(along * 2.0) } else { -hump(along * 2.0 - 1.0) }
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
        assert_eq!(runs, [GlowRun { x: 1, y: 0, light: &[ember, ember] }, GlowRun { x: 4, y: 1, light: &[ember] }]);
    }

    #[test]
    fn the_glow_breathes_and_every_beat_lifts_it() {
        let gains: Vec<f32> = (0..252).map(|tick| glow_gain(tick, 0.0)).collect();
        let (dimmest, brightest) =
            gains.iter().fold((f32::MAX, f32::MIN), |(low, high), &gain| (low.min(gain), high.max(gain)));
        assert!((dimmest - 0.02).abs() < 0.001 && (brightest - 0.04).abs() < 0.001, "{dimmest} to {brightest}");
        for tick in [0, 31, 100] {
            assert!((glow_gain(tick, 1.0) / glow_gain(tick, 0.0) - 3.0).abs() < 0.001, "a full beat triples the glow");
            assert_eq!(glow_gain(tick, 7.0), glow_gain(tick, 1.0), "a drive past its range is held to it");
        }
    }
}
