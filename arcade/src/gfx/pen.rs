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
use super::colour::{WHITE, rgb, scaled};
use super::plane::{cross, direction, dot, from_to, length_of, moved};
use super::{Pixel, Point, Rect, Stamp, Surface};

/// The colour of the thin dark line around every letter, which sets it off from
/// whatever is behind it.
pub const EDGE_INK: Pixel = rgb(0x01020A);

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

impl Pen {
    /// The columns a letter takes.
    pub fn width(&self, letter: &Letter) -> i32 {
        self.thick + self.pixels(letter.width)
    }

    /// So many units of the skeleton, in whole pixels.
    pub fn pixels(&self, units: f32) -> i32 {
        (units * self.unit()).round() as i32
    }

    /// Pixels to a unit of the skeleton.
    fn unit(&self) -> f32 {
        (self.height - self.thick) as f32 / FOOT
    }

    /// Clear pixels around a letter's picture on every side, for the dark line.
    pub fn margin(&self) -> i32 {
        self.edge + 1
    }

    /// Draws a letter, white in its dark line. Its top-left corner is a margin
    /// in from that of the picture.
    pub fn draw(&self, letter: &Letter) -> Surface {
        let mut picture = self.strokes(letter, EDGE_INK, self.edge);
        let white = self.strokes(letter, WHITE, 0);
        picture.stamp(&white, (0, 0), Stamp::OVER);
        picture
    }

    /// The strokes of a letter in one ink, so many pixels `broader` on every
    /// side than the pen makes them.
    fn strokes(&self, letter: &Letter, ink: Pixel, broader: i32) -> Surface {
        let (width, margin) = (self.width(letter), self.margin());
        let below = if letter.hangs { self.height / 3 } else { 0 };
        let mut picture = Surface::new(
            (width + 2 * margin) as usize,
            (self.height + below + 2 * margin) as usize,
        );
        let mut room = picture.bounds();
        if !letter.hangs {
            // What goes on past the letter's own room is cut off flat.
            room = room.grown(broader - margin);
        }
        let half = self.thick as f32 / 2.0;
        // Half a pixel further out nothing is covered any more.
        let reach = half + broader as f32 + 0.5;
        for segment in
            letter.strokes.iter().flat_map(|stroke| self.segments(stroke))
        {
            let near = segment.room(reach).moved(margin, margin);
            picture.for_each_within(near.intersection(room), |at, pixel| {
                let at = at.map(|at| at - margin as f32);
                let outside = segment.outside(at, half) - broader as f32;
                // Where two segments meet, the one counts that covers more of
                // the pixel. It is the greater number: how much a pixel covers
                // is the highest part of it.
                *pixel = scaled(ink, covered(outside)).max(*pixel);
            });
        }
        picture
    }

    /// A stroke as the pen goes: straight on from turn to turn, and round all
    /// but the first and the last. A stroke that goes nowhere is a square dot.
    fn segments(&self, stroke: &[Turn]) -> Vec<Segment> {
        let half = self.thick as f32 / 2.0;
        let place =
            |turn: &Turn| turn.at.map(|at| half + self.pixels(at) as f32);
        let mut places: Vec<Point> = stroke.iter().map(place).collect();
        if let [[x, y]] = places[..] {
            places = vec![[x, y - half], [x, y + half]];
        }
        let last = places.len() - 1;
        let bends = (1..last).map(|n| {
            let turns = [places[n - 1], places[n], places[n + 1]];
            Bend::round(turns, stroke[n].radius * self.unit())
        });

        // Its ends are cut, unless it comes back to where it began.
        let cut = places[0] != places[last];
        let mut segments = Vec::new();
        let mut from = End { at: places[0], cut };
        for bend in bends {
            let [to, next] = bend.ends.map(|at| End { at, cut: false });
            segments.push(Segment::Line(Line::new(from, to)));
            segments.push(Segment::Bend(bend));
            from = next;
        }
        let to = End { at: places[last], cut };
        segments.push(Segment::Line(Line::new(from, to)));
        segments
    }
}

/// A piece of a stroke, by the middle of the pen.
enum Segment {
    Line(Line),
    Bend(Bend),
}

/// Straight on from one end to another.
struct Line {
    ends: [End; 2],
    way: Point,
    length: f32,
}

/// An end that is cut is square. Any other is round, and the next segment goes
/// on from there.
#[derive(Clone, Copy)]
struct End {
    at: Point,
    cut: bool,
}

/// Round a corner, along a part of a circle.
struct Bend {
    ends: [Point; 2],
    corner: Point,
    centre: Point,
    radius: f32,
}

impl Segment {
    /// The pixels within reach of it.
    fn room(&self, reach: f32) -> Rect {
        match self {
            Segment::Line(Line { ends, .. }) => {
                Rect::around(&ends.map(|end| end.at), reach)
            }
            Segment::Bend(Bend { ends: [from, to], corner, .. }) => {
                Rect::around(&[*from, *corner, *to], reach)
            }
        }
    }

    /// How far a point is outside a stroke that goes along here, `half` a pen
    /// to each side; within it, less than nothing.
    fn outside(&self, point: Point, half: f32) -> f32 {
        match self {
            Segment::Line(line) => line.outside(point, half),
            Segment::Bend(bend) => bend.outside(point, half),
        }
    }
}

impl Line {
    fn new(from: End, to: End) -> Line {
        Line {
            ends: [from, to],
            way: direction(from.at, to.at),
            length: length_of(from_to(from.at, to.at)),
        }
    }

    fn outside(&self, point: Point, half: f32) -> f32 {
        let off = from_to(self.ends[0].at, point);
        let along = dot(off, self.way);
        let (before, after) = (-along, along - self.length);
        // How far it is beyond the ends that are round, and beyond those that
        // are cut.
        let (round, square) = match self.ends.map(|end| end.cut) {
            [false, false] => (before.max(after), f32::MIN),
            [true, false] => (after, before),
            [false, true] => (before, after),
            [true, true] => (f32::MIN, before.max(after)),
        };
        let aside = length_of([round.max(0.0), cross(off, self.way)]) - half;
        if aside > 0.0 && square > 0.0 {
            length_of([aside, square])
        } else {
            aside.max(square)
        }
    }
}

impl Bend {
    /// The bend of this radius that somebody makes who goes from the first of
    /// three points towards the second and on to the third.
    fn round([before, corner, after]: [Point; 3], radius: f32) -> Bend {
        let ways = [before, after].map(|end| direction(corner, end));
        let [back, on] = ways;
        let inwards = direction([0.0; 2], [back[0] + on[0], back[1] + on[1]]);
        // The angle between the two ways tells how far from the corner the
        // circle touches them, and how far away its centre is.
        let cosine = dot(back, on);
        let touches = radius * ((1.0 + cosine) / (1.0 - cosine)).sqrt();
        let away = radius / ((1.0 - cosine) / 2.0).sqrt();
        Bend {
            ends: ways.map(|way| moved(corner, way, touches)),
            corner,
            centre: moved(corner, inwards, away),
            radius,
        }
    }

    fn outside(&self, point: Point, half: f32) -> f32 {
        let [from, to] = self.ends.map(|end| from_to(self.centre, end));
        let off = from_to(self.centre, point);
        let turning = cross(from, to).signum();
        let between = cross(from, off) * turning >= 0.0
            && cross(off, to) * turning >= 0.0;
        if between {
            (length_of(off) - self.radius).abs() - half
        } else {
            // Beyond its ends the lines that it joins are nearer.
            f32::MAX
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::alphabet::{LETTERS, place_of};
    use crate::gfx::colour::{CLEAR, unpack};

    const HEAVY: Pen = Pen { height: 40, thick: 9, edge: 3 };
    const LIGHT: Pen = Pen { height: 21, thick: 3, edge: 2 };

    impl Pen {
        /// A letter as the strokes of an SVG path, so many columns in: for
        /// words that a page writes without the game. Slanted strokes go on
        /// past its top and its foot, where the edge of the page's picture cuts
        /// them.
        pub(crate) fn path(&self, letter: &Letter, column: i32) -> String {
            let short = |number: f32| (number * 10.0).round() / 10.0;
            let place = |[x, y]: Point| {
                format!("{} {}", short(x + column as f32), short(y))
            };
            let mut path = String::new();
            for segments in
                letter.strokes.iter().map(|stroke| self.segments(stroke))
            {
                for (segment, order) in segments.iter().zip(0..) {
                    path += &match segment {
                        Segment::Line(line) => {
                            let room = if line.way[1] == 0.0 {
                                0.0..=self.width(letter) as f32
                            } else {
                                f32::MIN..=f32::MAX
                            };
                            let [from, to] =
                                line.ends.map(|End { at: [x, y], .. }| {
                                    place([
                                        x.clamp(*room.start(), *room.end()),
                                        y,
                                    ])
                                });
                            if order == 0 {
                                format!("M{from}L{to}")
                            } else {
                                format!("L{to}")
                            }
                        }
                        Segment::Bend(bend) => {
                            let [from, to] =
                                bend.ends.map(|end| from_to(bend.centre, end));
                            let clockwise = u8::from(cross(from, to) > 0.0);
                            format!(
                                "A{0} {0} 0 0 {clockwise} {1}",
                                short(bend.radius),
                                place(bend.ends[1])
                            )
                        }
                    };
                }
            }
            path
        }
    }

    fn drawn(pen: Pen, character: char) -> Surface {
        pen.draw(&LETTERS[place_of(character).expect("it is a letter")])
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
            for letter in &LETTERS {
                let (character, picture) = (letter.character, pen.draw(letter));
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
