//! Lettering: text set in the game's own glyphs, as large as wanted.
use super::colour::{BLACK, mix};
use super::font::{ADVANCE, GLYPH_HEIGHT, GLYPH_WIDTH, glyph};
use super::{Pixel, Rect, Surface};

/// How a line of text looks.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Lettering {
    /// Frame pixels to each pixel of a glyph: 3 is the smallest that reads on a phone.
    pub scale: i32,
    pub ink: Ink,
    /// A dark line drawn around every letter, so it reads over anything.
    pub edge: Option<Pixel>,
    /// A shadow cast down and to the right.
    pub shadow: Option<Pixel>,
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
        Lettering { scale, ink: Ink::Flat(colour), edge: None, shadow: None }
    }

    /// Letters of one colour with a black edge: readable over any picture.
    pub const fn edged(scale: i32, colour: Pixel) -> Lettering {
        Lettering { scale, ink: Ink::Flat(colour), edge: Some(BLACK), shadow: None }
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
        let scale = lettering.scale;
        if let Some(shadow) = lettering.shadow {
            dots(text, left, y, scale).for_each(|(dot, _)| self.fill(dot.moved(scale, scale), shadow));
        }
        if let Some(edge) = lettering.edge {
            dots(text, left, y, scale).for_each(|(dot, _)| self.fill(dot.grown(lettering.edge_width()), edge));
        }
        for (dot, row) in dots(text, left, y, scale) {
            match lettering.ink {
                Ink::Flat(colour) => self.fill(dot, colour),
                Ink::Shaded(top, foot) => self.fill(dot, mix(top, foot, (row * 255 / (GLYPH_HEIGHT - 1)) as u32)),
            }
        }
    }
}

/// Every lit pixel of a line of text as a square of frame pixels, with the row of its glyph it is on.
fn dots(text: &str, left: i32, top: i32, scale: i32) -> impl Iterator<Item = (Rect, i32)> {
    text.chars().zip(0..).flat_map(move |(character, place)| {
        let rows = glyph(character);
        (0..GLYPH_HEIGHT).flat_map(move |row| {
            (0..GLYPH_WIDTH).filter(move |column| rows[row as usize] >> (GLYPH_WIDTH - 1 - column) & 1 == 1).map(
                move |column| {
                    (Rect::new(left + (place * ADVANCE + column) * scale, top + row * scale, scale, scale), row)
                },
            )
        })
    })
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
    use crate::gfx::colour::{WHITE, rgb};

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
        let lettering = Lettering { scale: 3, ink: Ink::Shaded(top, foot), edge: Some(rgb(0x101010)), shadow: None };
        let mut frame = Surface::filled(60, 40, BLACK);
        frame.write("I", 20, 10, Align::Left, &lettering);
        assert_eq!(
            inked(&frame, rgb(0x101010)),
            Some(Rect::new(22, 9, 11, 23)),
            "one pixel beyond the letter all round"
        );
        assert_eq!([frame.at(24, 10), frame.at(24, 30)], [top, foot]);
    }

    #[test]
    fn text_off_the_surface_is_clipped_not_fatal() {
        let mut frame = Surface::filled(10, 10, BLACK);
        frame.write("STRUTHIO", -30, -5, Align::Left, &Lettering::edged(4, WHITE));
        frame.write("STRUTHIO", 500, 500, Align::Right, &Lettering::edged(4, WHITE));
    }

    #[test]
    fn scores_have_their_thousands_marked() {
        assert_eq!(
            [grouped(0), grouped(999), grouped(1000), grouped(1234567), grouped(-12345)],
            ["0", "999", "1,000", "1,234,567", "-12,345"]
        );
    }
}
