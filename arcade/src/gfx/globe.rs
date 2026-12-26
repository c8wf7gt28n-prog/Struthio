//! A globe: a map wrapped right round a ball and seen from in front, as it turns.
use super::{Pixel, Surface};
use std::f32::consts::{PI, TAU};
use std::ops::Range;

/// A longitude is kept in parts of a map column this fine.
const PARTS: u32 = 32;

pub struct Globe {
    map: Surface,
    chords: Vec<Chord>,
    points: Vec<Point>,
}

/// One row of the disc that a ball shows. It has no gaps.
struct Chord {
    row: usize,
    left: usize,
    points: Range<usize>,
}

/// Where on the map a point of the disc looks before the globe turns: a longitude, in parts of a column, and a row.
struct Point {
    longitude: u16,
    row: u16,
}

impl Globe {
    /// Wraps a map round a ball of this radius. The map's middle column faces the viewer until the globe turns, and its
    /// rows run from pole to pole.
    pub fn new(map: Surface, radius: f32) -> Globe {
        assert!(map.width() as u32 * PARTS <= 1 << 16, "a map of {} columns is too fine", map.width());
        let (mut chords, mut points) = (Vec::new(), Vec::new());
        let across = 2 * radius.ceil() as usize;
        for row in 0..across {
            let from = points.len();
            let seen = |x: usize| Point::on_the_disc([x, row].map(|at| (at as f32 + 0.5) / radius - 1.0), &map);
            let left = (0..across).find(|x| seen(*x).is_some());
            points.extend((0..across).filter_map(seen));
            chords.extend(left.map(|left| Chord { row, left, points: from..points.len() }));
        }
        Globe { map, chords, points }
    }

    /// Draws the globe `turn` turns round into rows that are `width` pixels long: its box begins at column `left` of
    /// row `top` of them. Rows of it that are not there are left out.
    pub fn draw(&self, rows: &mut [Pixel], width: usize, (left, top): (usize, i32), turn: f32) {
        let around = self.map.width() as u32 * PARTS;
        let turn = if turn.is_finite() { turn.rem_euclid(1.0) } else { 0.0 };
        let turned = (around - (turn * around as f32) as u32) % around;
        for chord in &self.chords {
            let Ok(row) = usize::try_from(top + chord.row as i32) else { continue };
            let Some(row) = rows.chunks_exact_mut(width).nth(row) else { break };
            for (pixel, point) in row[left + chord.left..].iter_mut().zip(&self.points[chord.points.clone()]) {
                let longitude = (u32::from(point.longitude) + turned) % around;
                *pixel = self.map.at((longitude / PARTS) as usize, usize::from(point.row));
            }
        }
    }
}

impl Point {
    /// What shows at a place on the disc, which reaches from -1 to 1 both ways; nothing off it.
    fn on_the_disc([across, down]: [f32; 2], map: &Surface) -> Option<Point> {
        if across * across + down * down >= 1.0 {
            return None;
        }
        let latitude = down.asin();
        let longitude = (across / latitude.cos().max(0.0001)).clamp(-1.0, 1.0).asin();
        let around = map.width() as u32 * PARTS;
        Some(Point {
            longitude: ((longitude / TAU + 0.5) * around as f32) as u16,
            row: (((latitude / PI + 0.5) * map.height() as f32) as usize).min(map.height() - 1) as u16,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::rgb;

    /// A map that says in each pixel which column and row it is.
    fn numbered(width: usize, height: usize) -> Surface {
        let mut map = Surface::new(width, height);
        for (y, row) in map.rows_mut().enumerate() {
            row.iter_mut().enumerate().for_each(|(x, pixel)| *pixel = rgb((x << 12 | y) as u32));
        }
        map
    }

    fn drawn(turn: f32) -> Surface {
        let mut frame = Surface::new(24, 24);
        Globe::new(numbered(64, 32), 10.0).draw(frame.pixels_mut(), 24, (2, 2), turn);
        frame
    }

    #[test]
    fn the_middle_of_the_disc_shows_the_middle_of_the_map_until_it_turns() {
        assert_eq!([drawn(0.0).at(12, 12), drawn(0.25).at(12, 12)], [rgb(32 << 12 | 16), rgb(16 << 12 | 16)]);
        assert_eq!(drawn(1.0), drawn(0.0), "and once round it is back");
        assert_eq!(drawn(f32::NAN), drawn(0.0));
    }

    #[test]
    fn a_globe_is_round_and_touches_nothing_beside_it() {
        let frame = drawn(0.3);
        for (x, y) in (0..24).flat_map(|y| (0..24).map(move |x| (x, y))) {
            let [across, down] = [x, y].map(|at| at as f32 + 0.5 - 12.0);
            assert_eq!(frame.at(x, y) != 0, across.hypot(down) < 10.0, "column {x}, row {y}");
        }
    }

    #[test]
    fn a_globe_half_out_of_sight_shows_the_half_that_is_not() {
        let globe = Globe::new(numbered(64, 32), 10.0);
        let [mut above, mut below] = [Surface::new(24, 24), Surface::new(24, 24)];
        globe.draw(above.pixels_mut(), 24, (2, -10), 0.0);
        globe.draw(below.pixels_mut(), 24, (2, 14), 0.0);
        let whole = drawn(0.0);
        assert!((0..10).all(|y| above.row(y) == whole.row(y + 12) && below.row(y + 14) == whole.row(y + 2)));
        assert!((10..24).all(|y| above.row(y).iter().all(|pixel| *pixel == 0)));
    }
}
