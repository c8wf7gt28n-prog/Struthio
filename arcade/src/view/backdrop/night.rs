//! The night: the rear plate. A black sky of stars over a city of spires,
//! and under the city the grid floor, running out to the horizon. The sky is
//! still paint; the city breathes and light climbs its spires; pulses of
//! light slide along the grid towards the player.
use super::grade::Graded;
use super::light::{FULL_GAIN, dim, glow_of, lift};
use super::spans::Spans;
use super::tide::Lit;
use super::waves::{fraction, hump, phase};
use super::{PLATE_ROWS, WIDTH};
use crate::gfx::surface::opaque;
use crate::gfx::{Cutout, Pixel, Stamp, Surface, ease};
use std::f32::consts::TAU;

/// The plate row where the grid floor meets the city.
pub(super) const HORIZON: usize = 1682;
/// The row of the highest spire tip: the city is the rows from here to the
/// floor.
const CITY_TOP: usize = HORIZON - 540;
/// The first row of the grid floor that a pulse can light.
const FLOOR_TOP: usize = HORIZON + 6;

/// The city glow swells and sinks once in this many ticks, by `CITY_BREATH`.
const CITY_BREATH_TICKS: f32 = 300.0;
const CITY_BREATH: f32 = 0.10;
/// A band of light climbs the spires once in this many ticks, over this many
/// rows.
const SPIRE_CLIMB_TICKS: f32 = 200.0;
const SPIRE_CLIMB_ROWS: f32 = 520.0;
const SPIRE_LIGHT: f32 = 0.85;
/// How much more the city and the floor glow as the music's beat lands.
const BEAT_GLOW: f32 = 0.45;
/// The haze about the horizon glows with the city: by this share of its light
/// there, and by less with every row away from it, until it is still.
const HAZE_GLOW: f32 = 0.6;
const HAZE_ROWS: f32 = 130.0;
/// A grid pulse takes this many ticks to reach where the one before it was.
const GRID_PULSE_TICKS: f32 = 90.0;
/// How much harder the grid pulses on the music's beat.
const GRID_BEAT_SWELL: f32 = 0.35;
/// The floor rows below the horizon over which the pulses fade in.
const GRID_FADE_ROWS: std::ops::Range<f32> = 4.0..70.0;

/// The rear plate, and what its city and floor glow with.
pub(super) struct Night {
    plate: Lit,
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
struct Hour {
    breath: f32,
    spire: f32,
    grid: f32,
    grid_strength: f32,
    beat: f32,
}

impl Night {
    pub fn new(graded: &[Graded]) -> Night {
        let mut plate = Surface::new(WIDTH, graded.len() / WIDTH);
        for (pixel, &Graded { colour: [red, green, blue], .. }) in
            plate.pixels_mut().iter_mut().zip(graded)
        {
            *pixel = opaque(red, green, blue);
        }
        let glow: Vec<Pixel> = (CITY_TOP..PLATE_ROWS)
            .flat_map(|row| {
                let near_the_horizon = (1.0
                    - (row as f32 - HORIZON as f32).abs() / HAZE_ROWS)
                    .max(0.0);
                let haze = HAZE_GLOW * near_the_horizon * near_the_horizon;
                graded[row * WIDTH..][..WIDTH].iter().map(move |point| {
                    let painted_light =
                        ((point.peak() - 0.16) * 3.0).clamp(0.0, 1.0);
                    glow_of(point.colour, painted_light.max(haze))
                })
            })
            .collect();
        let glowing = Spans::find(&glow, |&glow| glow != 0);
        let floor = (FLOOR_TOP..PLATE_ROWS)
            .map(|row| {
                let below_horizon = row as f32 + 0.5 - HORIZON as f32;
                FloorRow {
                    pulses_away: below_horizon.powf(0.62) / 12.0,
                    reach: ease(
                        GRID_FADE_ROWS.start,
                        GRID_FADE_ROWS.end,
                        below_horizon,
                    ),
                }
            })
            .collect();
        Night { plate: Lit::new(Cutout::of(&plate)), glow, glowing, floor }
    }

    /// Fills `rows` with the plate from row `top` down, lit for this moment.
    /// With `alive` false it is the still paint.
    pub fn draw(
        &mut self,
        rows: &mut [Pixel],
        top: usize,
        ticks: f64,
        beat: f32,
        alive: bool,
    ) {
        let hour = Hour::at(ticks, beat);
        for (out, row) in rows.as_chunks_mut::<WIDTH>().0.iter_mut().zip(top..)
        {
            let plate = if alive {
                self.plate.at(row, ticks)
            } else {
                self.plate.still()
            };
            plate.lay_row(row, 0..WIDTH, Stamp::OVER, out);
            let gain = if alive && row >= CITY_TOP {
                self.gain(row, &hour)
            } else {
                0
            };
            if gain != 0 {
                let glow = &self.glow[(row - CITY_TOP) * WIDTH..][..WIDTH];
                for span in self.glowing.of(row - CITY_TOP) {
                    swell(&mut out[span.clone()], &glow[span], gain);
                }
            }
        }
    }

    /// How much of its glow a row from the city down shows, in 256ths: less
    /// than nothing while the city breathes out.
    fn gain(&self, row: usize, hour: &Hour) -> i32 {
        let share = if row < FLOOR_TOP {
            let up_the_spires =
                (HORIZON as f32 - (row as f32 + 0.5)) / SPIRE_CLIMB_ROWS;
            hour.breath
                + BEAT_GLOW * hour.beat
                + SPIRE_LIGHT
                    * hump(fraction(up_the_spires - hour.spire)).powi(16)
        } else {
            let floor = &self.floor[row - FLOOR_TOP];
            let pulse = floor.reach
                * hour.grid_strength
                * hump(fraction(floor.pulses_away - hour.grid)).powi(10);
            (BEAT_GLOW * hour.beat + pulse).min(1.0)
        };
        (share * FULL_GAIN as f32).round() as i32
    }
}

impl Hour {
    fn at(ticks: f64, beat: f32) -> Hour {
        let beat = beat.clamp(0.0, 1.0);
        Hour {
            breath: CITY_BREATH
                * (phase(ticks, CITY_BREATH_TICKS, 0.0) * TAU).sin(),
            spire: phase(ticks, SPIRE_CLIMB_TICKS, 0.0),
            grid: phase(ticks, GRID_PULSE_TICKS, 0.0),
            grid_strength: 1.0 + GRID_BEAT_SWELL * beat,
            beat,
        }
    }
}

/// Adds `gain` 256ths of its glow to a stretch of a row, or takes it away when
/// the gain is below nothing.
fn swell(row: &mut [Pixel], glow: &[Pixel], gain: i32) {
    let share = gain.unsigned_abs().min(FULL_GAIN);
    let points = row.iter_mut().zip(glow);
    if gain > 0 {
        points.for_each(|(point, &glow)| *point = lift(*point, glow, share));
    } else {
        points.for_each(|(point, &glow)| *point = dim(*point, glow, share));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plate that is one painted line colour throughout.
    fn night() -> Night {
        let line = Graded {
            old: [150, 150, 150],
            colour: [100, 120, 140],
            alpha: 255,
        };
        Night::new(&vec![line; WIDTH * PLATE_ROWS])
    }

    fn drawn(
        night: &mut Night,
        top: usize,
        ticks: f64,
        beat: f32,
    ) -> Vec<Pixel> {
        let mut rows = vec![0; WIDTH * 200];
        night.draw(&mut rows, top, ticks, beat, true);
        rows
    }

    /// What the night adds to its paint in the light of the tide, row by row:
    /// how much redder the first point is.
    fn added(night: &mut Night, top: usize, ticks: f64, beat: f32) -> Vec<i32> {
        let red = |pixel: Pixel| (pixel & 0xff) as i32;
        let rows = drawn(night, top, ticks, beat);
        (0..200)
            .map(|row| {
                red(rows[row * WIDTH])
                    - red(night.plate.row(top + row, ticks)[0])
            })
            .collect()
    }

    #[test]
    fn above_the_city_nothing_but_the_tide_moves() {
        let mut night = night();
        for (top, ticks) in [(0, 31.0), (CITY_TOP - 200, 77.0)] {
            assert!(
                added(&mut night, top, ticks, 1.0)
                    .iter()
                    .all(|&light| light == 0)
            );
        }
        assert_ne!(
            drawn(&mut night, 0, 31.0, 0.0),
            drawn(&mut night, 0, 77.0, 0.0),
            "and the tide does"
        );
    }

    #[test]
    fn a_pulse_on_the_grid_only_ever_adds_light_and_moves_towards_the_player() {
        let mut night = night();
        let mut brightest_row = |ticks: f64| {
            let pulse = added(&mut night, PLATE_ROWS - 200, ticks, 0.0);
            assert!(
                pulse.iter().all(|&light| light >= 0),
                "the floor is never darker than its paint"
            );
            (0..200).max_by_key(|&row| pulse[row]).expect("there are rows")
        };
        let (before, after) = (brightest_row(40.0), brightest_row(46.0));
        assert!(
            after > before,
            "the pulse was on row {before} and six ticks later on row {after}"
        );
    }

    #[test]
    fn the_city_and_the_floor_glow_on_the_beat() {
        let mut night = night();
        for top in [CITY_TOP, FLOOR_TOP + 80] {
            let quiet = added(&mut night, top, 12.0, 0.0);
            let loud = added(&mut night, top, 12.0, 1.0);
            assert!(
                quiet.iter().zip(&loud).all(|(quiet, loud)| loud >= quiet),
                "from row {top}"
            );
            assert!(
                loud.iter().sum::<i32>() > quiet.iter().sum::<i32>() + 200 * 10,
                "from row {top}"
            );
        }
    }

    #[test]
    fn the_city_breathes_out_as_well_as_in() {
        let mut night = night();
        let glows: Vec<i32> = (0..CITY_BREATH_TICKS as u32)
            .step_by(15)
            .map(|tick| {
                added(&mut night, CITY_TOP, tick.into(), 0.0).iter().sum()
            })
            .collect();
        assert!(
            glows.iter().any(|&glow| glow > 0)
                && glows.iter().any(|&glow| glow < 0)
        );
    }

    #[test]
    fn with_nothing_alive_the_night_is_its_paint_from_top_to_bottom() {
        let mut night = night();
        let mut rows = vec![0; WIDTH * PLATE_ROWS];
        night.draw(&mut rows, 0, 55.0, 1.0, false);
        assert!(rows.iter().all(|&pixel| pixel == opaque(100, 120, 140)));
    }
}
