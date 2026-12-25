//! The night: the rear plate. A black sky of stars over a city of spires,
//! and under the city the grid floor, running out to the horizon. The sky is
//! still paint; the city breathes and light climbs its spires; pulses of
//! light slide along the grid towards the player.
use super::grade::Graded;
use super::light::{FULL_GAIN, dim, glow_of, lift};
use super::spans::Spans;
use super::waves::{ease, fraction, hump, phase};
use super::{PLATE_ROWS, WIDTH};
use crate::gfx::Pixel;
use crate::gfx::surface::opaque;
use std::f32::consts::TAU;

/// The plate row where the grid floor meets the city.
pub(super) const HORIZON: usize = 1682;
/// The row of the highest spire tip: the city is the rows from here to the floor.
const CITY_TOP: usize = HORIZON - 540;
/// The first row of the grid floor that a pulse can light.
const FLOOR_TOP: usize = HORIZON + 6;

/// The city glow swells and sinks once in this many ticks, by `CITY_BREATH`.
const CITY_BREATH_TICKS: f32 = 300.0;
const CITY_BREATH: f32 = 0.10;
/// A band of light climbs the spires once in this many ticks, over this many rows.
const SPIRE_CLIMB_TICKS: f32 = 200.0;
const SPIRE_CLIMB_ROWS: f32 = 520.0;
const SPIRE_LIGHT: f32 = 0.85;
/// A grid pulse takes this many ticks to reach where the one before it was.
const GRID_PULSE_TICKS: f32 = 90.0;
/// How much harder the grid pulses on the music's beat.
const GRID_BEAT_SWELL: f32 = 0.35;
/// The floor rows below the horizon over which the pulses fade in.
const GRID_FADE_ROWS: std::ops::Range<f32> = 4.0..70.0;
/// A painted line glows by nearly all of a pulse, and bare floor by a tenth of it.
const GRID_LINE_GLOW: f32 = 0.95;
const GRID_FLOOR_GLOW: f32 = 0.10;

/// The rear plate, and what its city and floor glow with.
pub(super) struct Night {
    plate: Vec<Pixel>,
    /// For every point from the city down, the light a full swell adds to it.
    glow: Vec<Pixel>,
    /// Where on each of those rows there is any glow at all.
    glowing: Spans,
    floor: Vec<FloorRow>,
}

/// What a row of the grid floor knows about the pulses that cross it.
struct FloorRow {
    /// How many pulses lie between the horizon and this row.
    pulses_away: f32,
    /// How much of a pulse shows this close to the horizon, 0 to 1.
    reach: f32,
}

/// Where everything that moves in the night is, at one moment.
struct Tide {
    breath: f32,
    spire: f32,
    grid: f32,
    grid_strength: f32,
}

impl Night {
    pub fn new(graded: &[Graded]) -> Night {
        let plate = graded.iter().map(|point| opaque(point.colour[0], point.colour[1], point.colour[2])).collect();
        let below = &graded[CITY_TOP * WIDTH..];
        let glow: Vec<Pixel> = below
            .iter()
            .enumerate()
            .map(|(index, point)| {
                let painted_light = ((point.peak() - 0.16) * 3.0).clamp(0.0, 1.0);
                let on_the_floor = CITY_TOP + index / WIDTH >= FLOOR_TOP;
                let share = if on_the_floor { GRID_LINE_GLOW * painted_light + GRID_FLOOR_GLOW } else { painted_light };
                glow_of(point.colour, share)
            })
            .collect();
        let glowing = Spans::find(&glow, |&glow| glow != 0);
        let floor = (FLOOR_TOP..PLATE_ROWS)
            .map(|row| {
                let below_horizon = row as f32 + 0.5 - HORIZON as f32;
                FloorRow {
                    pulses_away: below_horizon.powf(0.62) / 12.0,
                    reach: ease(GRID_FADE_ROWS.start, GRID_FADE_ROWS.end, below_horizon),
                }
            })
            .collect();
        Night { plate, glow, glowing, floor }
    }

    /// Fills `rows` with the plate from row `top` down, lit for this moment.
    /// With `alive` false it is the still paint.
    pub fn draw(&self, rows: &mut [Pixel], top: usize, ticks: f64, beat: f32, alive: bool) {
        let tide = Tide::at(ticks, beat);
        for (out, row) in rows.as_chunks_mut::<WIDTH>().0.iter_mut().zip(top..) {
            let painted = &self.plate[row * WIDTH..][..WIDTH];
            let gain = if alive && row >= CITY_TOP { self.gain(row, &tide) } else { 0 };
            if gain == 0 {
                out.copy_from_slice(painted);
                continue;
            }
            let glow = &self.glow[(row - CITY_TOP) * WIDTH..][..WIDTH];
            let mut done = 0;
            for span in self.glowing.of(row - CITY_TOP) {
                out[done..span.start].copy_from_slice(&painted[done..span.start]);
                swell(&mut out[span.clone()], &painted[span.clone()], &glow[span.clone()], gain);
                done = span.end;
            }
            out[done..].copy_from_slice(&painted[done..]);
        }
    }

    /// How much of its glow a row from the city down shows, in 256ths: less
    /// than nothing while the city breathes out.
    fn gain(&self, row: usize, tide: &Tide) -> i32 {
        let share = if row < FLOOR_TOP {
            let up_the_spires = (HORIZON as f32 - (row as f32 + 0.5)) / SPIRE_CLIMB_ROWS;
            tide.breath + SPIRE_LIGHT * hump(fraction(up_the_spires - tide.spire)).powi(16)
        } else {
            let floor = &self.floor[row - FLOOR_TOP];
            (floor.reach * tide.grid_strength * hump(fraction(floor.pulses_away - tide.grid)).powi(10)).min(1.0)
        };
        (share * FULL_GAIN as f32).round() as i32
    }
}

impl Tide {
    fn at(ticks: f64, beat: f32) -> Tide {
        Tide {
            breath: CITY_BREATH * (phase(ticks, CITY_BREATH_TICKS, 0.0) * TAU).sin(),
            spire: phase(ticks, SPIRE_CLIMB_TICKS, 0.0),
            grid: phase(ticks, GRID_PULSE_TICKS, 0.0),
            grid_strength: 1.0 + GRID_BEAT_SWELL * beat.clamp(0.0, 1.0),
        }
    }
}

/// Writes a stretch of a row: the paint with `gain` 256ths of its glow added,
/// or taken away when the gain is below nothing.
fn swell(out: &mut [Pixel], painted: &[Pixel], glow: &[Pixel], gain: i32) {
    let share = gain.unsigned_abs().min(FULL_GAIN);
    let points = out.iter_mut().zip(painted).zip(glow);
    if gain > 0 {
        points.for_each(|((out, &painted), &glow)| *out = lift(painted, glow, share));
    } else {
        points.for_each(|((out, &painted), &glow)| *out = dim(painted, glow, share));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plate that is one painted line colour throughout.
    fn night() -> Night {
        let line = Graded { old: [150, 150, 150], colour: [100, 120, 140], alpha: 255 };
        Night::new(&vec![line; WIDTH * PLATE_ROWS])
    }

    fn drawn(night: &Night, top: usize, ticks: f64, beat: f32) -> Vec<Pixel> {
        let mut rows = vec![0; WIDTH * 200];
        night.draw(&mut rows, top, ticks, beat, true);
        rows
    }

    fn light(rows: &[Pixel]) -> u64 {
        rows.iter().map(|&pixel| (pixel & 0xff) as u64).sum()
    }

    #[test]
    fn above_the_city_the_night_is_still_paint() {
        let night = night();
        assert_eq!(drawn(&night, CITY_TOP - 200, 0.0, 0.0), drawn(&night, CITY_TOP - 200, 77.0, 1.0));
        assert!(drawn(&night, 0, 31.0, 0.0).iter().all(|&pixel| pixel == opaque(100, 120, 140)));
    }

    #[test]
    fn a_pulse_on_the_grid_only_ever_adds_light_and_moves_towards_the_player() {
        let night = night();
        let paint = opaque(100, 120, 140);
        let brightest_row = |ticks: f64| {
            let rows = drawn(&night, PLATE_ROWS - 200, ticks, 0.0);
            assert!(rows.iter().all(|&pixel| pixel >= paint), "the floor is never darker than its paint");
            (0..200).max_by_key(|row| rows[row * WIDTH] & 0xff).expect("there are rows")
        };
        let (before, after) = (brightest_row(40.0), brightest_row(46.0));
        assert!(after > before, "the pulse was on row {before} and six ticks later on row {after}");
    }

    #[test]
    fn the_grid_pulses_harder_on_the_beat() {
        let night = night();
        let top = FLOOR_TOP + 80;
        assert!(light(&drawn(&night, top, 12.0, 1.0)) > light(&drawn(&night, top, 12.0, 0.0)));
    }

    #[test]
    fn the_city_breathes_out_as_well_as_in() {
        let night = night();
        let paint = light(&vec![opaque(100, 120, 140); WIDTH * 200]);
        let glows: Vec<u64> = (0..CITY_BREATH_TICKS as u32)
            .step_by(15)
            .map(|tick| light(&drawn(&night, CITY_TOP, tick as f64, 0.0)))
            .collect();
        assert!(glows.iter().any(|&glow| glow > paint) && glows.iter().any(|&glow| glow < paint));
    }

    #[test]
    fn with_nothing_alive_the_night_is_its_paint_from_top_to_bottom() {
        let night = night();
        let mut rows = vec![0; WIDTH * PLATE_ROWS];
        night.draw(&mut rows, 0, 55.0, 1.0, false);
        assert_eq!(rows, night.plate);
    }
}
