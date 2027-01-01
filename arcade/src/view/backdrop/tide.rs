//! The tide: the light that travels over the whole night.
//!
//! Two long waves cross the backdrop without end, one through its cold colours
//! and one through its warm ones. The wires of the city, the clouds, the gold
//! on the pillars: each brightens and sinks as they pass, in its own time.
//!
//! A wave runs along a diagonal, so its height on one row of a plate is its
//! height on the row above, one point further along. It is written down once,
//! and every row reads its own stretch of it.
//!
//! The waves are slow: from one tick to the next they move by about a point. So
//! the rows take turns. Each is lit once in `TURN` ticks and shows that light
//! until its next turn comes, and a frame pays for one row in eight.
use super::WIDTH;
use crate::gfx::surface::pack;
use crate::gfx::{Cutout, Pixel};
#[cfg(test)]
use crate::gfx::{Stamp, surface::CLEAR};
use std::f32::consts::TAU;

/// How many ticks a row keeps the light it was given.
const TURN: i64 = 8;

/// A gain of this leaves a channel's light as it is, and one of twice as much
/// doubles it. Three of them, for red, green and blue, are kept together as a
/// pixel's colour is.
const EVEN: u8 = 128;

/// A wave of light that runs along a diagonal.
struct Wave {
    /// How many points lie between two crests, and how many ticks between one
    /// crest and the next.
    length: i64,
    ticks: i64,
    /// How many points further along the wave each row is than the row above
    /// it.
    slant: i64,
    /// How far red, green and blue swell and sink, as gains.
    swing: [f32; 3],
}

const COLD: Wave =
    Wave { length: 640, ticks: 560, slant: 1, swing: [6.0, 20.0, 26.0] };

const WARM: Wave =
    Wave { length: 416, ticks: 700, slant: -1, swing: [24.0, 12.0, 4.0] };
/// After this many ticks both waves are where they began.
const ROUND: i64 = 2800;

/// A painted plate, in the light of the tide.
pub(super) struct Lit {
    paint: Cutout,
    lit: Cutout,
    /// The tick of the round that each row is lit for.
    lit_for: Vec<Option<i64>>,
    waves: [(Wave, Vec<Pixel>); 2],
}

impl Lit {
    pub fn new(paint: Cutout) -> Lit {
        Lit {
            lit: paint.clone(),
            lit_for: vec![None; paint.height()],
            paint,
            // Each wave swings about half an even gain, so that the two of them
            // together swing about a whole one.
            waves: [COLD, WARM].map(|wave| {
                let gains = wave.written(EVEN / 2);
                (wave, gains)
            }),
        }
    }

    /// The plate as it is painted, with no light travelling over it.
    pub fn still(&self) -> &Cutout {
        &self.paint
    }

    /// The plate with one row of it, `row`, in the light of a moment. It
    /// depends on nothing but the two, however long ago the row was last seen.
    pub fn at(&mut self, row: usize, ticks: f64) -> &Cutout {
        let tick = ticks.rem_euclid(ROUND as f64) as i64;
        let turn = tick - (tick + row as i64) % TURN;
        if self.lit_for[row].replace(turn) != Some(turn) {
            let gains = self.gains(row, turn);
            self.lit.repaint(row, &self.paint, |from, paint, lit| {
                light(lit, paint, &gains[from..])
            });
        }
        &self.lit
    }

    /// One row in the light of a moment, on a clear ground.
    #[cfg(test)]
    pub fn row(&mut self, row: usize, ticks: f64) -> Vec<Pixel> {
        let mut lit = vec![CLEAR; WIDTH];
        self.at(row, ticks).lay_row(row, 0..WIDTH, Stamp::OVER, &mut lit);
        lit
    }

    /// How much every point of a row gains at a tick.
    fn gains(&self, row: usize, tick: i64) -> [Pixel; WIDTH] {
        let mut gains = [0; WIDTH];
        for (wave, written) in &self.waves {
            let along = &written[wave.along(row, tick)..];
            // No channel of the sum outgrows its byte, so one addition serves
            // all four.
            gains.iter_mut().zip(along).for_each(|(gain, more)| *gain += more);
        }
        gains
    }
}

impl Wave {
    /// The gains of the wave about a middle one, point after point: once round,
    /// and as much again as a row is wide.
    fn written(&self, middle: u8) -> Vec<Pixel> {
        (0..self.length as usize + WIDTH)
            .map(|point| {
                let height = (point as f32 / self.length as f32 * TAU).sin();
                let [red, green, blue] = self.swing.map(|swing| {
                    (f32::from(middle) + swing * height).round() as u8
                });
                pack(red, green, blue, 0)
            })
            .collect()
    }

    /// How far along the wave a row begins at a tick.
    fn along(&self, row: usize, tick: i64) -> usize {
        (tick * self.length / self.ticks + self.slant * row as i64)
            .rem_euclid(self.length) as usize
    }
}

/// Fills `lit` with paint, each colour multiplied by its gain but none made
/// brighter than the paint is solid.
fn light(lit: &mut [Pixel], paint: &[Pixel], gains: &[Pixel]) {
    for ((lit, &paint), &gains) in lit.iter_mut().zip(paint).zip(gains) {
        let alpha = paint >> 24;
        let channel = |at: u32| {
            (((paint >> at & 0xff) * (gains >> at & 0xff)) / u32::from(EVEN))
                .min(alpha)
                << at
        };
        *lit = channel(0) | channel(8) | channel(16) | alpha << 24;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::Surface;
    use crate::gfx::surface::{opaque, premultiply, unpack};

    const ROWS: usize = 24;

    fn plate(pixel: Pixel) -> Lit {
        Lit::new(Cutout::of(&Surface::filled(WIDTH, ROWS, pixel)))
    }

    /// One channel of a row of pixels.
    fn channel(row: &[Pixel], channel: usize) -> impl Iterator<Item = u8> + '_ {
        row.iter().map(move |&pixel| unpack(pixel)[channel])
    }

    #[test]
    fn the_light_of_a_moment_is_the_same_whatever_was_drawn_before_it() {
        let mut watched = plate(opaque(90, 130, 170));
        for tick in 0..100 {
            for at in 0..ROWS {
                watched.at(at, f64::from(tick));
            }
        }
        let mut fresh = plate(opaque(90, 130, 170));
        for at in 0..ROWS {
            assert_eq!(
                watched.row(at, 100.0),
                fresh.row(at, 100.0),
                "row {at}"
            );
        }
    }

    #[test]
    fn the_rows_take_turns_to_be_lit() {
        let mut plate = plate(opaque(90, 130, 170));
        let mut lit_at = |tick: i32| -> Vec<Vec<Pixel>> {
            (0..ROWS).map(|at| plate.row(at, tick.into())).collect()
        };
        let mut before = lit_at(200);
        for tick in 201..240 {
            let now = lit_at(tick);
            let changed = (0..ROWS).filter(|&row| now[row] != before[row]);
            assert_eq!(changed.count(), ROWS / TURN as usize, "at tick {tick}");
            before = now;
        }
    }

    #[test]
    fn cold_light_and_warm_light_travel_apart() {
        let mut plate = plate(opaque(100, 100, 100));
        let mut crest = |of: usize, at: usize| {
            let row = plate.row(at, 0.0);
            let peak = channel(&row, of).max();
            channel(&row, of)
                .position(|light| Some(light) == peak)
                .expect("a row has a brightest point")
        };
        let (red, blue) = (0, 2);
        assert!(
            crest(blue, 16) < crest(blue, 0),
            "down the plate the crest of the cold wave leans one way"
        );
        assert!(
            crest(red, 16) > crest(red, 0),
            "and that of the warm wave leans the other"
        );
    }

    #[test]
    fn light_comes_and_goes_about_the_paint() {
        let mut plate = plate(opaque(120, 120, 120));
        for of in 0..3 {
            let seen: Vec<u32> = (0..ROUND)
                .step_by(40)
                .flat_map(|tick| {
                    channel(&plate.row(5, tick as f64), of)
                        .map(u32::from)
                        .collect::<Vec<_>>()
                })
                .collect();
            let mean = seen.iter().sum::<u32>() / seen.len() as u32;
            assert!(
                (118..=121).contains(&mean),
                "channel {of} is {mean} on the whole, for paint of 120"
            );
            let (least, most) =
                (seen.iter().min().copied(), seen.iter().max().copied());
            assert!(
                least < Some(100) && most > Some(140),
                "channel {of} moves from {least:?} to {most:?}"
            );
        }
    }

    #[test]
    fn soft_paint_is_never_brighter_than_it_is_solid() {
        let glass = premultiply(250, 250, 250, 100);
        let mut plate = plate(glass);
        for tick in (0..ROUND).step_by(50) {
            assert!(plate.row(3, tick as f64).iter().all(|&pixel| {
                let [red, green, blue, alpha] = unpack(pixel);
                alpha == 100 && red.max(green).max(blue) <= alpha
            }));
        }
    }

    #[test]
    fn the_tide_comes_round_and_no_clock_is_too_late_for_it() {
        let mut plate = plate(opaque(90, 130, 170));
        assert_eq!(
            plate.row(7, 123.0),
            plate.row(7, 123.0 + 9.0 * ROUND as f64)
        );
        for ticks in [1e300, -1e300, -5.5, f64::from(u32::MAX) * 60.0] {
            assert_eq!(plate.row(7, ticks).len(), WIDTH);
        }
        assert!(
            [COLD, WARM].iter().all(|wave| ROUND % wave.ticks == 0)
                && ROUND % TURN == 0
        );
    }

    #[test]
    fn the_paint_itself_is_left_as_it_was() {
        let mut plate = plate(opaque(90, 130, 170));
        plate.at(2, 77.0);
        assert!(
            plate
                .still()
                .picture()
                .pixels()
                .iter()
                .all(|&pixel| pixel == opaque(90, 130, 170))
        );
    }
}
