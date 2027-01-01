//! A globe: a map wrapped right round a ball and seen from in front, as it
//! turns in a light that does not.
use super::colour::{mix, over, rgb, rgba, scaled};
use super::{Cutout, Pixel, Stamp, Surface};
use std::f32::consts::{FRAC_1_SQRT_2, PI, TAU};
use std::ops::Range;

/// A longitude is kept in parts of a map column this fine.
const PARTS: u32 = 32;

/// The light falls on it from the upper right.
const LIGHT_FROM: [f32; 2] = [FRAC_1_SQRT_2, -FRAC_1_SQRT_2];
/// The dusk on the side away from the light, and the shine on the side towards
/// it, of 1.
const DUSK: f32 = 0.5;
const SHINE: f32 = 0.26;
const SHINE_COLOUR: u32 = 0x3C78D2;
/// The bright line around a ball: away from the light, halfway round, and where
/// the light falls on it.
const EDGE: [Pixel; 3] = [rgb(0x1054B4), rgb(0x35C4FF), rgb(0xFFF4DA)];
const EDGE_LIGHT: [f32; 3] = [0.45, 0.75, 1.0];
/// Pixels around the ball that the line's soft side may reach.
const AROUND: usize = 2;

/// A map on a ball.
pub struct Globe {
    map: Surface,
    chords: Vec<Chord>,
    /// The longitude that each point of the disc shows before the globe turns,
    /// in parts of a map column.
    longitudes: Vec<u16>,
    /// What lies over the ball and stays as it is while that turns.
    light: Cutout,
}

/// One row of the disc that a ball shows: all of it has the same latitude, and
/// it has no gaps.
struct Chord {
    row: usize,
    left: usize,
    longitudes: Range<usize>,
    map_row: usize,
}

impl Globe {
    /// Wraps a map round a ball of this radius. The map's middle column faces
    /// the viewer until the globe turns, and its rows run from pole to pole.
    /// Panics if the map has too many columns to tell the parts of each one
    /// apart.
    pub fn new(map: Surface, radius: f32) -> Globe {
        assert!(
            map.width() as u32 * PARTS <= 1 << 16,
            "a map of {} columns is too fine",
            map.width()
        );
        let (mut chords, mut longitudes) = (Vec::new(), Vec::new());
        let across = 2 * radius.ceil() as usize;
        let place =
            |at: usize| (at as f32 + 0.5 - across as f32 / 2.0) / radius;
        for row in 0..across {
            let (from, down) = (longitudes.len(), place(row));
            let half = (1.0 - down * down).sqrt();
            let on_the_disc = |x: &usize| place(*x).abs() < half;
            let Some(left) = (0..across).find(on_the_disc) else { continue };
            longitudes.extend((left..across).take_while(on_the_disc).map(
                |x| {
                    let longitude = (place(x) / half).asin();
                    ((longitude / TAU + 0.5)
                        * (map.width() as u32 * PARTS) as f32)
                        as u16
                },
            ));
            let map_row =
                ((down.asin() / PI + 0.5) * map.height() as f32) as usize;
            chords.push(Chord {
                row,
                left,
                longitudes: from..longitudes.len(),
                map_row,
            });
        }
        Globe { map, chords, longitudes, light: Cutout::of(&light(radius)) }
    }

    /// How far from its middle the globe can touch a pixel, across and down.
    pub fn reach(&self) -> i32 {
        self.light.width() as i32 / 2
    }

    /// Draws the globe `turn` turns round, its middle at (`x`, `y`), into rows
    /// that are `width` pixels long. Rows of it that are not there are left
    /// out.
    pub fn draw(
        &self,
        rows: &mut [Pixel],
        width: usize,
        (x, y): (i32, i32),
        turn: f32,
    ) {
        let around = self.map.width() as u32 * PARTS;
        let turn = if turn.is_finite() { turn.rem_euclid(1.0) } else { 0.0 };
        let turned = (around - (turn * around as f32) as u32) % around;
        let (left, top) = ((x - self.reach()) as usize, y - self.reach());
        let ball = AROUND as i32;
        for chord in &self.chords {
            let Some(row) = row_of(rows, width, top + ball + chord.row as i32)
            else {
                continue;
            };
            let (map, longitudes) = (
                self.map.row(chord.map_row),
                &self.longitudes[chord.longitudes.clone()],
            );
            for (pixel, longitude) in
                row[left + AROUND + chord.left..].iter_mut().zip(longitudes)
            {
                let longitude = u32::from(*longitude) + turned;
                // Past the last column the map begins again. Short of that, a
                // round less wraps to a huge number.
                *pixel = map[(longitude.min(longitude.wrapping_sub(around))
                    / PARTS) as usize];
            }
        }
        let across = 2 * self.reach() as usize;
        let shown = across.min(width - left);
        for line in 0..across {
            let Some(row) = row_of(rows, width, top + line as i32) else {
                continue;
            };
            self.light.lay_row(
                line,
                0..shown,
                Stamp::OVER,
                &mut row[left..][..shown],
            );
        }
    }
}

/// One of some rows that are `width` pixels long, if it is there.
fn row_of(rows: &mut [Pixel], width: usize, row: i32) -> Option<&mut [Pixel]> {
    rows.chunks_exact_mut(width).nth(usize::try_from(row).ok()?)
}

/// What lies over a ball: dusk on its far side, a shine on its near one, and
/// the line around it.
fn light(radius: f32) -> Surface {
    let across = 2 * (radius.ceil() as usize + AROUND);
    let thick = 1.2 + radius / 70.0;
    let mut light = Surface::new(across, across);
    for (y, row) in light.rows_mut().enumerate() {
        for (x, pixel) in row.iter_mut().enumerate() {
            let [right, down] =
                [x, y].map(|at| at as f32 + 0.5 - across as f32 / 2.0);
            let away = (right * right + down * down).sqrt();
            // From -1 on the far side to 1 on the near one: over the ball, and
            // on the line around it.
            let towards =
                (right * LIGHT_FROM[0] + down * LIGHT_FROM[1]) / radius;
            let facing = (towards * radius / away).clamp(-1.0, 1.0);
            if away < radius {
                let dusk =
                    DUSK * (0.5 - 0.55 * towards).clamp(0.0, 1.0).powf(1.4);
                *pixel = over(
                    rgba(0x000000, share(dusk)),
                    rgba(SHINE_COLOUR, share(SHINE * towards.max(0.0).powi(3))),
                );
            }
            let line =
                ((thick + 1.0) / 2.0 - (away - radius).abs()).clamp(0.0, 1.0);
            let side = if facing < 0.0 { 0 } else { 2 };
            let along = facing.abs();
            let strength =
                EDGE_LIGHT[1] + (EDGE_LIGHT[side] - EDGE_LIGHT[1]) * along;
            let edge = mix(EDGE[1], EDGE[side], u32::from(share(along)));
            *pixel =
                over(*pixel, scaled(edge, u32::from(share(line * strength))));
        }
    }
    light
}

/// A part of 1 as a part of 255.
fn share(part: f32) -> u8 {
    (part * 255.0) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::surface::{CLEAR, unpack};

    /// A map with a white stripe from pole to pole down its middle, on black.
    fn striped() -> Surface {
        let mut map = Surface::new(64, 32);
        for row in map.rows_mut() {
            row.iter_mut().enumerate().for_each(|(x, pixel)| {
                *pixel = rgb(if x.abs_diff(32) < 3 { 0xFFFFFF } else { 0 })
            });
        }
        map
    }

    fn drawn(turn: f32) -> Surface {
        let mut frame = Surface::new(48, 48);
        Globe::new(striped(), 20.0).draw(
            frame.pixels_mut(),
            48,
            (24, 24),
            turn,
        );
        frame
    }

    fn brightness(pixel: Pixel) -> u32 {
        unpack(pixel)[..3].iter().map(|channel| u32::from(*channel)).sum()
    }

    /// The middle of the stripe where it crosses a picture's middle row, the
    /// line around the ball left out.
    fn stripe(frame: &Surface) -> Option<usize> {
        let mut bright = (8..40).filter(|x| brightness(frame.at(*x, 24)) > 300);
        let first = bright.next()?;
        Some((first + bright.next_back().unwrap_or(first)) / 2)
    }

    #[test]
    fn the_middle_of_the_map_faces_the_viewer_until_the_globe_turns_and_goes_off_to_the_right()
     {
        assert!(
            stripe(&drawn(0.0)).is_some_and(|column| column.abs_diff(24) <= 1)
        );
        assert!(
            stripe(&drawn(0.1))
                .is_some_and(|column| (30..39).contains(&column))
        );
        assert_eq!(stripe(&drawn(0.5)), None, "now it is behind");
        assert_eq!(drawn(1.0), drawn(0.0), "and once round it is back");
        assert_eq!(drawn(f32::NAN), drawn(0.0));
    }

    #[test]
    fn a_globe_is_round_and_touches_nothing_beyond_its_reach() {
        let globe = Globe::new(striped(), 20.0);
        assert_eq!(globe.reach(), 22);
        let frame = drawn(0.3);
        for (x, y) in (0..48).flat_map(|y| (0..48).map(move |x| (x, y))) {
            let [across, down] = [x, y].map(|at| at as f32 + 0.5 - 24.0);
            let solid = unpack(frame.at(x, y))[3] == 255;
            match across.hypot(down) {
                away if away < 20.0 => assert!(solid, "column {x}, row {y}"),
                away if away > 22.0 => {
                    assert_eq!(frame.at(x, y), CLEAR, "column {x}, row {y}")
                }
                _ => {}
            }
        }
    }

    #[test]
    fn it_is_lit_from_the_upper_right_however_it_has_turned() {
        for turn in [0.0, 0.2, 0.45, 0.7] {
            let frame = drawn(turn);
            let [near, far] =
                [(37, 10), (10, 37)].map(|(x, y)| brightness(frame.at(x, y)));
            assert!(near > far + 100, "{near} and {far} at {turn}");
        }
    }

    #[test]
    fn a_globe_half_out_of_sight_shows_the_half_that_is_not() {
        let globe = Globe::new(striped(), 20.0);
        let [mut above, mut below] =
            [Surface::new(48, 48), Surface::new(48, 48)];
        globe.draw(above.pixels_mut(), 48, (24, 0), 0.0);
        globe.draw(below.pixels_mut(), 48, (24, 48), 0.0);
        let whole = drawn(0.0);
        assert!((0..24).all(|y| above.row(y) == whole.row(y + 24)
            && below.row(y + 24) == whole.row(y)));
        assert!(
            (24..48).all(|y| above.row(y).iter().all(|pixel| *pixel == CLEAR))
        );
    }
}
