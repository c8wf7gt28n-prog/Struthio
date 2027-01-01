//! The pen that draws a letter from its skeleton, as large and as heavy as it
//! is wanted.
//!
//! What a pixel holds follows from how far its middle is from the nearest
//! stroke: ink within half the pen's thickness, nothing outside, and right on
//! the edge as much ink as there is stroke in the pixel. Letters are therefore
//! smooth at any size. Every turn is moved to a whole pixel first, which keeps
//! upright and level strokes sharp.
use super::alphabet::{FOOT, Letter, Turn};
use super::brush::covered;
use super::colour::{WHITE, over, rgb, scaled};
use super::plane::{cross, direction, dot, length_of, moved};
use super::{Pixel, Point, Surface};

/// The colour of the thin dark line around every letter, which sets it off from
/// whatever is behind it.
const EDGE_INK: Pixel = rgb(0x01020A);

/// A pen, for letters of one size.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pen {
    /// Pixels from the top of a letter to its foot.
    pub height: i32,
    /// Pixels across a stroke.
    pub thick: i32,
    /// Pixels of the dark line around it.
    pub edge: i32,
}

/// A piece of a stroke, by the middle of the pen.
enum Piece {
    /// From a point so far along a way. An end that is cut is square; any other
    /// is round, and the next piece goes on from there.
    Line { from: Point, way: Point, length: f32, cut: [bool; 2] },
    /// Part of a circle, from one direction from its centre to another, that
    /// rounds a corner.
    Arc { centre: Point, radius: f32, from: Point, to: Point, corner: Point },
}

impl Pen {
    /// Pixels to a unit of the skeleton.
    fn unit(&self) -> f32 {
        (self.height - self.thick) as f32 / FOOT
    }

    /// So many units of the skeleton, in whole pixels.
    pub fn pixels(&self, units: f32) -> i32 {
        (units * self.unit()).round() as i32
    }

    /// The columns a letter takes.
    pub fn width(&self, letter: &Letter) -> i32 {
        self.thick + self.pixels(letter.width)
    }

    /// Clear pixels around a letter's picture on every side, for the dark line.
    pub fn margin(&self) -> i32 {
        self.edge + 1
    }

    /// Draws a letter, white in its dark line. Its top-left corner is a margin
    /// in from that of the picture.
    pub fn draw(&self, letter: &Letter) -> Surface {
        let (width, height, margin) =
            (self.width(letter), self.height, self.margin());
        let hang = if letter.hangs { height / 3 } else { 0 };
        let mut picture = Surface::new(
            (width + 2 * margin) as usize,
            (height + hang + 2 * margin) as usize,
        );
        let place = |pixel: usize| pixel as f32 + 0.5 - margin as f32;
        // How far the middle of each pixel is outside the letter; no further is
        // measured than its line reaches.
        let mut outside = vec![f32::MAX; picture.pixels().len()];
        let half = self.thick as f32 / 2.0;
        for piece in
            letter.strokes.iter().flat_map(|stroke| self.pieces(stroke))
        {
            let [columns, rows] = piece.reach().map(|(from, to)| {
                let [first, last] =
                    [from - half, to + half + 2.0 * margin as f32]
                        .map(|at| at.max(0.0) as usize);
                first..last
            });
            for (row, pixels) in outside
                .chunks_exact_mut(picture.width())
                .enumerate()
                .take(rows.end)
                .skip(rows.start)
            {
                for (column, nearest) in pixels
                    .iter_mut()
                    .enumerate()
                    .take(columns.end)
                    .skip(columns.start)
                {
                    *nearest = nearest
                        .min(piece.outside([place(column), place(row)], half));
                }
            }
        }
        for (row, distances) in
            outside.chunks_exact(picture.width()).enumerate()
        {
            let y = place(row);
            for ((column, pixel), mut away) in picture
                .row_mut(row)
                .iter_mut()
                .enumerate()
                .zip(distances.iter().copied())
            {
                if !letter.hangs {
                    // Whatever goes on past the letter's own room is cut off
                    // flat.
                    let x = place(column);
                    away = away
                        .max(-x)
                        .max(x - width as f32)
                        .max(-y)
                        .max(y - height as f32);
                }
                *pixel = over(
                    scaled(EDGE_INK, covered(away - self.edge as f32)),
                    scaled(WHITE, covered(away)),
                );
            }
        }
        picture
    }

    /// A letter as the strokes of an SVG path, so many columns in: for words
    /// that a page writes without the game. Slanted strokes go on past its top
    /// and its foot, where the edge of the page's picture cuts them.
    #[cfg(test)]
    pub fn path(&self, letter: &Letter, column: i32) -> String {
        let short = |number: f32| (number * 10.0).round() / 10.0;
        let place = |[x, y]: Point| {
            format!("{} {}", short(x + column as f32), short(y))
        };
        let mut path = String::new();
        for pieces in letter.strokes.iter().map(|stroke| self.pieces(stroke)) {
            for (piece, order) in pieces.iter().zip(0..) {
                path += &match *piece {
                    Piece::Line { from, way, length, .. } => {
                        let room = if way[1] == 0.0 {
                            0.0..=self.width(letter) as f32
                        } else {
                            f32::MIN..=f32::MAX
                        };
                        let [from, to] =
                            [from, moved(from, way, length)].map(|[x, y]| {
                                place([x.clamp(*room.start(), *room.end()), y])
                            });
                        if order == 0 {
                            format!("M{from}L{to}")
                        } else {
                            format!("L{to}")
                        }
                    }
                    Piece::Arc { centre, radius, from, to, .. } => {
                        let clockwise = u8::from(cross(from, to) > 0.0);
                        format!(
                            "A{0} {0} 0 0 {clockwise} {1}",
                            short(radius),
                            place(moved(centre, to, 1.0))
                        )
                    }
                };
            }
        }
        path
    }

    /// The pieces of a stroke, its turns made round. A stroke that goes nowhere
    /// is a square dot.
    fn pieces(&self, stroke: &[Turn]) -> Vec<Piece> {
        let thick = self.thick as f32;
        let place = |turn: &Turn| {
            turn.at.map(|at| thick / 2.0 + self.pixels(at) as f32)
        };
        if let [dot] = stroke {
            let from = moved(place(dot), [0.0, -1.0], thick / 2.0);
            return vec![Piece::Line {
                from,
                way: [0.0, 1.0],
                length: thick,
                cut: [true; 2],
            }];
        }
        let turns: Vec<(Point, f32)> = stroke
            .iter()
            .map(|turn| (place(turn), turn.radius * self.unit()))
            .collect();
        let last = turns.len() - 1;
        let closed = turns[0].0 == turns[last].0;
        let mut pieces = Vec::with_capacity(2 * turns.len());
        let mut from = turns[0].0;
        for (place, &(corner, radius)) in turns.iter().enumerate().skip(1) {
            let mut to = corner;
            let mut next = corner;
            let mut arc = None;
            if place < last && radius > 0.0 {
                let [back, on] = [
                    direction(corner, turns[place - 1].0).0,
                    direction(corner, turns[place + 1].0).0,
                ];
                // From the angle between the two ways: how far from the corner
                // the curve begins, and its centre is.
                let cosine = dot(back, on);
                let begins = radius * ((1.0 + cosine) / (1.0 - cosine)).sqrt();
                let middle =
                    direction([0.0; 2], [back[0] + on[0], back[1] + on[1]]).0;
                let centre = moved(
                    corner,
                    middle,
                    radius / ((1.0 - cosine) / 2.0).sqrt(),
                );
                (to, next) =
                    (moved(corner, back, begins), moved(corner, on, begins));
                let [first, last] = [to, next]
                    .map(|end| [end[0] - centre[0], end[1] - centre[1]]);
                arc = Some(Piece::Arc {
                    centre,
                    radius,
                    from: first,
                    to: last,
                    corner,
                });
            }
            let (way, length) = direction(from, to);
            pieces.push(Piece::Line {
                from,
                way,
                length,
                cut: [place == 1 && !closed, place == last && !closed],
            });
            pieces.extend(arc);
            from = next;
        }
        pieces
    }
}

impl Piece {
    /// The columns and the rows it lies within, from and to.
    fn reach(&self) -> [(f32, f32); 2] {
        let points = match *self {
            Piece::Line { from, way, length, .. } => {
                [from, from, moved(from, way, length)]
            }
            Piece::Arc { centre, from, to, corner, .. } => {
                [moved(centre, from, 1.0), moved(centre, to, 1.0), corner]
            }
        };
        [0, 1].map(|axis| {
            let along = points.map(|point| point[axis]);
            (
                along.into_iter().fold(f32::MAX, f32::min),
                along.into_iter().fold(f32::MIN, f32::max),
            )
        })
    }

    /// How far a point is outside this piece of a stroke `half` a pen to each
    /// side; within it, less than nothing.
    fn outside(&self, point: Point, half: f32) -> f32 {
        match *self {
            Piece::Line { from, way, length, cut } => {
                let off = [point[0] - from[0], point[1] - from[1]];
                let along = dot(off, way);
                let beyond = |square: bool| {
                    let ends = [-along, along - length].into_iter().zip(cut);
                    ends.filter(|(_, cut)| *cut == square)
                        .fold(f32::MIN, |most, (end, _)| most.max(end))
                };
                let aside =
                    length_of([beyond(false).max(0.0), cross(off, way)]) - half;
                let ahead = beyond(true);
                if aside > 0.0 && ahead > 0.0 {
                    length_of([aside, ahead])
                } else {
                    aside.max(ahead)
                }
            }
            Piece::Arc { centre, radius, from, to, .. } => {
                let off = [point[0] - centre[0], point[1] - centre[1]];
                let turning = cross(from, to).signum();
                // Beyond its ends the lines it joins are nearer.
                let between = cross(from, off) * turning >= 0.0
                    && cross(off, to) * turning >= 0.0;
                if between {
                    (length_of(off) - radius).abs() - half
                } else {
                    f32::MAX
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::alphabet::{LETTERS, place_of};
    use crate::gfx::surface::{CLEAR, unpack};

    const HEAVY: Pen = Pen { height: 40, thick: 9, edge: 3 };
    const LIGHT: Pen = Pen { height: 21, thick: 3, edge: 2 };

    fn drawn(pen: Pen, character: char) -> Surface {
        pen.draw(&LETTERS[place_of(character).expect("it is a letter")].1)
    }

    /// How much ink there is at each pixel of a row of a letter, its margins
    /// left out.
    fn ink(pen: Pen, letter: &Surface, row: i32) -> Vec<u8> {
        let margin = pen.margin() as usize;
        let row = letter.row(row as usize + margin);
        let line = unpack(EDGE_INK)[1];
        row[margin..row.len() - margin]
            .iter()
            .map(|pixel| unpack(*pixel)[1].saturating_sub(line))
            .collect()
    }

    #[test]
    fn every_letter_keeps_to_its_picture_and_has_ink() {
        for pen in [HEAVY, LIGHT, Pen { height: 80, thick: 18, edge: 4 }] {
            for (character, letter) in &LETTERS {
                let picture = pen.draw(letter);
                let last = picture.width() - 1;
                let sides = picture
                    .rows()
                    .all(|row| row[0] == CLEAR && row[last] == CLEAR);
                let ends = [0, picture.height() - 1]
                    .iter()
                    .all(|row| picture.row(*row).iter().all(|p| *p == CLEAR));
                assert!(
                    sides && ends,
                    "{character} at {} pixels is cut off",
                    pen.height
                );
                assert!(
                    picture.pixels().contains(&WHITE),
                    "{character} at {} pixels",
                    pen.height
                );
            }
        }
    }

    #[test]
    fn a_stroke_is_as_thick_as_the_pen_and_sharp_where_it_is_upright() {
        for pen in [HEAVY, LIGHT] {
            let letter = drawn(pen, 'H');
            let row = ink(pen, &letter, pen.height / 4);
            let stem = vec![255 - unpack(EDGE_INK)[1]; pen.thick as usize];
            assert!(row.starts_with(&stem) && row.ends_with(&stem));
            assert_eq!(
                row.iter().filter(|ink| **ink > 0).count() as i32,
                2 * pen.thick
            );
        }
    }

    #[test]
    fn every_letter_and_every_figure_reaches_from_the_top_to_the_foot() {
        for pen in [HEAVY, LIGHT, Pen { height: 80, thick: 18, edge: 4 }] {
            for character in ('A'..='Z').chain('0'..='9') {
                let letter = drawn(pen, character);
                for row in [0, pen.height - 1] {
                    let most = ink(pen, &letter, row).into_iter().max();
                    assert!(
                        most > Some(200),
                        "{character} at {} pixels: {most:?} in row {row}",
                        pen.height
                    );
                }
            }
        }
    }

    #[test]
    fn a_dot_is_square_and_stands_on_the_foot() {
        for pen in [HEAVY, LIGHT] {
            let full = |row: &i32| {
                ink(pen, &drawn(pen, '.'), *row).iter().all(|ink| *ink > 250)
            };
            assert_eq!(
                (0..pen.height).filter(full).collect::<Vec<i32>>(),
                Vec::from_iter(pen.height - pen.thick..pen.height)
            );
        }
    }

    #[test]
    fn a_round_letter_is_the_same_from_every_side() {
        let letter = drawn(HEAVY, 'O');
        for row in 0..HEAVY.height {
            let ink = ink(HEAVY, &letter, row);
            assert!(
                ink.iter().eq(ink.iter().rev()),
                "row {row} is not the same from right to left"
            );
        }
        assert_eq!(
            ink(HEAVY, &letter, 20).iter().filter(|ink| **ink > 0).count(),
            18,
            "and it is hollow"
        );
    }
}
