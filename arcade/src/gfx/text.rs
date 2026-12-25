//! Lettering: text set in the game's own glyphs, as large as wanted.
use super::colour::mix;
use super::font::{ADVANCE, GLYPH_HEIGHT, GLYPH_WIDTH, Glyph, glyph};
use super::{Pixel, Rect, Surface};

/// How a line of text looks. Start from `Lettering::plain` and add to it:
/// `Lettering::plain(9, GOLD).shaded(GOLD, AMBER).edged(BLACK).chiselled()`.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lettering {
    /// Frame pixels to each pixel of a glyph: 3 is the smallest that reads on a phone.
    pub scale: i32,
    pub ink: Ink,
    /// A line drawn around every letter, so it reads over anything.
    pub edge: Option<Pixel>,
    /// A shadow cast down and to the right.
    pub shadow: Option<Pixel>,
    /// Corners cut and diagonals joined, as letters carved in crystal: for titles.
    pub chiselled: bool,
}

/// What letters are filled with.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Ink {
    Flat(Pixel),
    /// Shaded from the first colour at the top of a letter to the second at its foot.
    Shaded(Pixel, Pixel),
}

/// Which point of a line of text its `x` names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Align {
    Left,
    Centre,
    Right,
}

impl Lettering {
    /// Letters of one colour, with nothing around them.
    pub const fn plain(scale: i32, colour: Pixel) -> Lettering {
        Lettering { scale, ink: Ink::Flat(colour), edge: None, shadow: None, chiselled: false }
    }

    /// The same, shaded from `top` to `foot`.
    pub const fn shaded(self, top: Pixel, foot: Pixel) -> Lettering {
        Lettering { ink: Ink::Shaded(top, foot), ..self }
    }

    /// The same, with a line of `colour` around every letter.
    pub const fn edged(self, colour: Pixel) -> Lettering {
        Lettering { edge: Some(colour), ..self }
    }

    /// The same, casting a shadow of `colour`.
    pub const fn shadowed(self, colour: Pixel) -> Lettering {
        Lettering { shadow: Some(colour), ..self }
    }

    /// The same, with its corners cut: for titles, at a scale of 6 or more.
    pub const fn chiselled(self) -> Lettering {
        Lettering { chiselled: true, ..self }
    }

    /// The same, at an opacity of 0 to 255: ink, edge and shadow fade together.
    pub fn faded(self, opacity: u8) -> Lettering {
        let fade = |colour| super::colour::scaled(colour, opacity as u32);
        let ink = match self.ink {
            Ink::Flat(colour) => Ink::Flat(fade(colour)),
            Ink::Shaded(top, foot) => Ink::Shaded(fade(top), fade(foot)),
        };
        Lettering { ink, edge: self.edge.map(fade), shadow: self.shadow.map(fade), ..self }
    }

    /// The width of `text` in pixels, edge and shadow aside.
    pub fn width(&self, text: &str) -> i32 {
        match text.chars().count() as i32 {
            0 => 0,
            letters => (letters * ADVANCE - (ADVANCE - GLYPH_WIDTH)) * self.scale,
        }
    }

    /// The height of a line in pixels, edge and shadow aside.
    pub fn height(&self) -> i32 {
        GLYPH_HEIGHT * self.scale
    }

    /// The edge is a third of a glyph's pixel wide, and never less than one frame pixel.
    fn edge_width(&self) -> i32 {
        (self.scale + 2) / 3
    }

    /// How deep a chiselled corner is cut: nothing on plain letters, and
    /// never so much that the end of a stroke comes to nothing.
    fn cut(&self) -> i32 {
        if self.chiselled { (self.scale - 1) / 2 } else { 0 }
    }
}

impl Surface {
    /// Writes one line of text with its top at `y`; `x` is its left edge,
    /// its centre or its right edge, as `align` says.
    pub fn write(&mut self, text: &str, x: i32, y: i32, align: Align, lettering: &Lettering) {
        let left = match align {
            Align::Left => x,
            Align::Centre => x - lettering.width(text) / 2,
            Align::Right => x - lettering.width(text),
        };
        let strokes = || strokes(text, left, y, lettering);
        let scale = lettering.scale;
        if let Some(shadow) = lettering.shadow {
            strokes().for_each(|stroke| self.fill(stroke.moved(scale, scale), shadow));
        }
        if let Some(edge) = lettering.edge {
            strokes().for_each(|stroke| self.fill(stroke.grown(lettering.edge_width()), edge));
        }
        let foot = (lettering.height() - 1).max(1);
        for stroke in strokes() {
            match lettering.ink {
                Ink::Flat(colour) => self.fill(stroke, colour),
                Ink::Shaded(top, bottom) => {
                    // A plain letter is shaded a glyph row at a time; a chiselled one, line by line.
                    let depth = stroke.y - y + if lettering.chiselled { 0 } else { stroke.h / 2 };
                    self.fill(stroke, mix(top, bottom, (depth * 255 / foot).clamp(0, 255) as u32));
                }
            }
        }
    }
}

/// The rectangles that make up a line of text: a square for each lit pixel of
/// a plain glyph; for a chiselled one, a row of frame pixels at a time.
fn strokes(text: &str, left: i32, top: i32, lettering: &Lettering) -> impl Iterator<Item = Rect> {
    let (scale, cut) = (lettering.scale, lettering.cut());
    text.chars().zip(0..).flat_map(move |(character, place)| {
        let lit = Lit(glyph(character));
        let cells = (0..GLYPH_HEIGHT).flat_map(|row| (0..GLYPH_WIDTH).map(move |column| (column, row)));
        cells.flat_map(move |(column, row)| {
            let (x, y) = (left + (place * ADVANCE + column) * scale, top + row * scale);
            let lines = if cut == 0 { 0..1 } else { 0..scale };
            lines.flat_map(move |line| {
                let height = if cut == 0 { scale } else { 1 };
                lit.runs(column, row, line, scale, cut)
                    .into_iter()
                    .flatten()
                    .map(move |(from, to)| Rect::new(x + from, y + line, to - from, height))
            })
        })
    })
}

/// A glyph, asked which of its pixels are lit.
#[derive(Clone, Copy)]
struct Lit(Glyph);

impl Lit {
    fn at(&self, column: i32, row: i32) -> bool {
        (0..GLYPH_WIDTH).contains(&column)
            && (0..GLYPH_HEIGHT).contains(&row)
            && self.0[row as usize] >> (GLYPH_WIDTH - 1 - column) & 1 == 1
    }

    /// The lit stretches of one line of one cell, as columns from and to within the cell.
    ///
    /// A lit cell loses a corner where nothing is lit on either side of it; a
    /// dark cell gains one where both sides are lit, which is what joins a
    /// diagonal into one stroke.
    fn runs(&self, column: i32, row: i32, line: i32, scale: i32, cut: i32) -> [Option<(i32, i32)>; 2] {
        let lit = |across: i32, down: i32| self.at(column + across, row + down);
        // How far into this line the corner above (or below) reaches, if it is cut or filled.
        let reach = |above: bool| if above { cut - line } else { cut - (scale - 1 - line) }.max(0);
        let corner = |across: i32, down: i32, wanted: bool| {
            if lit(across, 0) == wanted && lit(0, down) == wanted && (wanted || !lit(across, down)) {
                reach(down < 0)
            } else {
                0
            }
        };
        if lit(0, 0) {
            if cut == 0 {
                return [Some((0, scale)), None];
            }
            let from = corner(-1, -1, false).max(corner(-1, 1, false));
            let to = scale - corner(1, -1, false).max(corner(1, 1, false));
            [(from < to).then_some((from, to)), None]
        } else if cut == 0 {
            [None, None]
        } else {
            let from_left = corner(-1, -1, true).max(corner(-1, 1, true));
            let from_right = corner(1, -1, true).max(corner(1, 1, true));
            [(from_left > 0).then_some((0, from_left)), (from_right > 0).then_some((scale - from_right, scale))]
        }
    }
}

/// A whole number with its thousands marked off, as scores are shown: 1,234,567.
pub fn grouped(number: i64) -> String {
    let digits = number.unsigned_abs().to_string();
    let mut text = String::from(if number < 0 { "-" } else { "" });
    for (place, digit) in digits.chars().enumerate() {
        if place > 0 && (digits.len() - place).is_multiple_of(3) {
            text.push(',');
        }
        text.push(digit);
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{BLACK, WHITE, rgb};

    fn inked(frame: &Surface, colour: Pixel) -> Option<Rect> {
        let marks: Vec<(i32, i32)> = (0..frame.height())
            .flat_map(|y| (0..frame.width()).map(move |x| (x, y)))
            .filter(|&(x, y)| frame.at(x, y) == colour)
            .map(|(x, y)| (x as i32, y as i32))
            .collect();
        let (left, top) = (marks.iter().map(|m| m.0).min()?, marks.iter().map(|m| m.1).min()?);
        let (right, bottom) = (marks.iter().map(|m| m.0).max()?, marks.iter().map(|m| m.1).max()?);
        Some(Rect::new(left, top, right - left + 1, bottom - top + 1))
    }

    #[test]
    fn text_measures_what_it_draws() {
        let lettering = Lettering::plain(3, WHITE);
        let mut frame = Surface::filled(200, 40, BLACK);
        frame.write("H0ME", 10, 5, Align::Left, &lettering);
        assert_eq!(inked(&frame, WHITE), Some(Rect::new(10, 5, lettering.width("H0ME"), lettering.height())));
        assert_eq!((lettering.width("H0ME"), lettering.height(), lettering.width("")), (69, 21, 0));
    }

    #[test]
    fn alignment_names_the_left_the_centre_or_the_right() {
        let lettering = Lettering::plain(2, WHITE);
        let width = lettering.width("HH");
        for (align, left) in [(Align::Left, 50), (Align::Centre, 50 - width / 2), (Align::Right, 50 - width)] {
            let mut frame = Surface::filled(100, 20, BLACK);
            frame.write("HH", 50, 2, align, &lettering);
            assert_eq!(inked(&frame, WHITE).map(|r| r.x), Some(left), "{align:?}");
        }
    }

    #[test]
    fn an_edge_surrounds_the_letters_and_shading_runs_top_to_foot() {
        let (top, foot) = (rgb(0xFFE080), rgb(0xC04000));
        let lettering = Lettering::plain(3, WHITE).shaded(top, foot).edged(rgb(0x101010));
        let mut frame = Surface::filled(60, 40, BLACK);
        frame.write("I", 20, 10, Align::Left, &lettering);
        assert_eq!(
            inked(&frame, rgb(0x101010)),
            Some(Rect::new(22, 9, 11, 23)),
            "one pixel beyond the letter all round"
        );
        assert_ne!(frame.at(24, 10), frame.at(24, 30), "the top of the letter and its foot differ");
        assert_eq!(
            frame.at(24, 30),
            mix(top, foot, (19 * 255 / 20) as u32),
            "the last glyph row is shaded as one band"
        );
    }

    #[test]
    fn a_chiselled_letter_keeps_its_size_and_loses_its_corners() {
        let plain = Lettering::plain(8, WHITE);
        let mut frame = Surface::filled(80, 80, BLACK);
        frame.write("L", 10, 10, Align::Left, &plain.chiselled());
        assert_eq!(inked(&frame, WHITE), Some(Rect::new(10, 10, plain.width("L"), plain.height())));
        assert_eq!(frame.at(10, 10), BLACK, "the outer corner is cut");
        assert_eq!(frame.at(14, 10), WHITE);
        assert_eq!(frame.at(18, 57), WHITE, "the inside of the L's elbow is filled in");
    }

    #[test]
    fn a_diagonal_is_joined_into_one_stroke() {
        let mut frame = Surface::filled(80, 80, BLACK);
        frame.write("/", 0, 0, Align::Left, &Lettering::plain(8, WHITE).chiselled());
        let lit_in_row = |y: usize| (0..80).filter(|&x| frame.at(x, y) == WHITE).count();
        assert!((0..56).all(|y| lit_in_row(y) >= 2), "the stroke runs from its top to its foot");
        assert!(
            (4..52).all(|y| lit_in_row(y) >= 6),
            "between its tips it is never pinched where two pixels meet at a corner"
        );
    }

    #[test]
    fn text_off_the_surface_is_clipped_not_fatal() {
        let mut frame = Surface::filled(10, 10, BLACK);
        frame.write("STRUTHIO", -30, -5, Align::Left, &Lettering::plain(4, WHITE).edged(BLACK).chiselled());
        frame.write("STRUTHIO", 500, 500, Align::Right, &Lettering::plain(4, WHITE).edged(BLACK));
    }

    #[test]
    fn faded_lettering_fades_everything_together() {
        let faded = Lettering::plain(3, WHITE).edged(BLACK).faded(128);
        assert_eq!(faded.ink, Ink::Flat(0x8080_8080));
        assert_eq!(faded.edge, Some(0x8000_0000));
    }

    #[test]
    fn scores_have_their_thousands_marked() {
        assert_eq!(
            [grouped(0), grouped(999), grouped(1000), grouped(1234567), grouped(-12345)],
            ["0", "999", "1,000", "1,234,567", "-12,345"]
        );
    }
}
