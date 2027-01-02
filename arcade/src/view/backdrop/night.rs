//! The night: the rear plate. A black sky of stars over a city of spires,
//! and under the city the grid floor, running out to the horizon. The sky is
//! still paint; the city breathes and light climbs its spires; pulses of
//! light slide along the grid towards the player.
use super::grade::{Graded, cut_out};
use super::shine::{FULL_GAIN, Shine};
use super::tide::Lit;
use super::waves::{fraction, hump, phase};
use super::{MOST_ROWS_BELOW, NIGHT_ROWS, Now};
use crate::gfx::{Surface, ease};
use std::f32::consts::TAU;
use std::ops::Range;

/// How many rows the plate has: those that were painted, and the dark beneath.
pub(super) const PLATE_ROWS: usize = NIGHT_ROWS + MOST_ROWS_BELOW;
/// The plate row where the grid floor meets the city.
pub(super) const HORIZON: usize = 1682;
/// The row of the highest spire tip: the city is the rows from here to the
/// floor.
const CITY_TOP: usize = HORIZON - 540;
/// The first row of the grid floor that a pulse can light.
const GRID_TOP: usize = HORIZON + 6;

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
/// The pulses fade in over these rows below the horizon.
const GRID_FADE: Range<f32> = 4.0..70.0;

/// The rear plate, and what its city and its floor shine with.
pub(super) struct Night {
    plate: Lit,
    shine: Shine,
}

impl Night {
    pub fn new(plate: &[Graded]) -> Night {
        Night {
            plate: Lit::new(cut_out(plate, |_, point| point.paint())),
            shine: Shine::of(plate, light_share),
        }
    }

    /// Fills a frame with the plate from row `top` down, alive at a moment, or
    /// for a calm player as it is painted.
    pub fn draw(&mut self, frame: &mut Surface, top: usize, now: Option<Now>) {
        let gain_of = now.map(gains_at);
        for (row, out) in (top..PLATE_ROWS).zip(frame.rows_mut()) {
            self.plate.lay_row(row, now.map(|now| now.ticks), out);
            if let Some(gain_of) = &gain_of {
                let gain = gain_of(row);
                self.shine.add(row, out, |_| gain);
            }
        }
    }
}

/// How much of its own colour a point of the plate adds at its brightest: what
/// is brightly painted from the city down, and the haze about the horizon.
fn light_share(row: usize, point: &Graded) -> f32 {
    if row < CITY_TOP {
        return 0.0;
    }
    let bright = ((point.peak() - 0.26) * 2.1).clamp(0.0, 1.0);
    let from_the_horizon = (row as f32 - HORIZON as f32).abs();
    let near = (1.0 - from_the_horizon / HAZE_ROWS).max(0.0);
    bright.max(HAZE_GLOW * near * near)
}

/// The gain of every row at a moment: less than nothing while the city breathes
/// out. The sky has nothing to shine with.
fn gains_at(Now { ticks, beat }: Now) -> impl Fn(usize) -> i32 {
    let breath =
        CITY_BREATH * (phase(ticks, CITY_BREATH_TICKS, 0.0) * TAU).sin();
    let spires = phase(ticks, SPIRE_CLIMB_TICKS, 0.0);
    let grid = phase(ticks, GRID_PULSE_TICKS, 0.0);
    move |row| {
        let below = row as f32 + 0.5 - HORIZON as f32;
        let share = if row < GRID_TOP {
            let band = hump(fraction(-below / SPIRE_CLIMB_ROWS - spires));
            breath + BEAT_GLOW * beat + SPIRE_LIGHT * band.powi(16)
        } else {
            // The grid runs away from the player, so its pulses lie closer
            // together the further up the picture they are.
            let pulse = hump(fraction(below.powf(0.62) / 12.0 - grid));
            let strength = ease(GRID_FADE.start, GRID_FADE.end, below)
                * (1.0 + GRID_BEAT_SWELL * beat);
            BEAT_GLOW * beat + strength * pulse.powi(10)
        };
        (share.min(1.0) * FULL_GAIN as f32).round() as i32
    }
}

#[cfg(test)]
mod tests {
    use super::super::WIDTH;
    use super::*;
    use crate::gfx::Pixel;
    use crate::gfx::colour::opaque;

    /// A plate that is one painted line colour throughout.
    fn night() -> Night {
        let line = Graded {
            painted: [150, 150, 150],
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
        let mut frame = Surface::new(WIDTH, 200);
        night.draw(&mut frame, top, Some(Now { ticks, beat }));
        frame.pixels().to_vec()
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
        for top in [CITY_TOP, GRID_TOP + 80] {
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
        let mut frame = Surface::new(WIDTH, PLATE_ROWS);
        night.draw(&mut frame, 0, None);
        assert!(
            frame.pixels().iter().all(|&pixel| pixel == opaque(100, 120, 140))
        );
    }
}
