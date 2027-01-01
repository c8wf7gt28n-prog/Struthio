//! Text, in the two hands of the box.
//!
//! What matters is written in heavy capitals, as HOME VIDEO GAME is on the
//! cover, and the small print in light ones set wide apart, as ARCADE ADVENTURE
//! is.
//!
//! ```
//! use struthio::gfx::colour::{BLACK, rgb};
//! use struthio::gfx::{Surface, Typeface};
//!
//! static LABEL: Typeface = Typeface::heavy(30);
//!
//! let mut frame = Surface::filled(200, 60, BLACK);
//! frame.write("RESUME", (100, 15), LABEL.centred(rgb(0xFBEBD3)));
//! assert!(frame.pixels().contains(&rgb(0xFBEBD3)));
//! assert!(LABEL.width("RESUME") < 200);
//! ```
use super::alphabet::{LETTERS, apart, place_of};
use super::pen::Pen;
use super::{Pixel, Stamp, Surface};
use std::sync::OnceLock;

/// One of the hands at one size. Make each a `static`: a letter is drawn when
/// it is first wanted, and kept.
pub struct Typeface {
    pen: Pen,
    /// Clear columns between two letters, and the columns of a space.
    gap: i32,
    space: i32,
    pictures: [OnceLock<Surface>; LETTERS.len()],
}

/// How the letters of a hand are written, in hundredths of their height: how
/// thick a stroke is, and how wide the gap between two letters and a space.
struct Hand {
    thick: i32,
    gap: i32,
    space: i32,
}

const HEAVY: Hand = Hand { thick: 22, gap: 10, space: 30 };
const LIGHT: Hand = Hand { thick: 15, gap: 30, space: 40 };

impl Typeface {
    /// The heavy hand, its letters `height` pixels high.
    pub const fn heavy(height: i32) -> Typeface {
        Typeface::new(&HEAVY, height)
    }

    /// The light hand, its letters `height` pixels high.
    pub const fn light(height: i32) -> Typeface {
        Typeface::new(&LIGHT, height)
    }

    const fn new(hand: &Hand, height: i32) -> Typeface {
        // The dark line is a pixel more for every twenty of height, up to four.
        let edge = if height < 60 { 1 + height / 20 } else { 4 };
        Typeface {
            pen: Pen { height, thick: hundredths_of(height, hand.thick), edge },
            gap: hundredths_of(height, hand.gap),
            space: hundredths_of(height, hand.space),
            pictures: [const { OnceLock::new() }; LETTERS.len()],
        }
    }

    /// Lettering that begins at its `x`.
    pub const fn left(&self, ink: Pixel) -> Lettering<'_> {
        Lettering { face: self, align: Align::Left, ink }
    }

    /// Lettering with its middle at its `x`.
    pub const fn centred(&self, ink: Pixel) -> Lettering<'_> {
        Lettering { face: self, align: Align::Centre, ink }
    }

    /// Lettering that ends at its `x`.
    pub const fn right(&self, ink: Pixel) -> Lettering<'_> {
        Lettering { face: self, align: Align::Right, ink }
    }

    /// The rows from the top of a letter to its foot.
    pub const fn height(&self) -> i32 {
        self.pen.height
    }

    /// The columns that words take.
    pub fn width(&self, words: &str) -> i32 {
        self.set(words, |_, _| ())
    }

    /// The first of some typefaces, largest first, in which words are no wider
    /// than `width`; or else the last. Panics if there is none to choose from.
    pub fn that_fits<'a>(
        faces: &'a [Typeface],
        words: &str,
        width: i32,
    ) -> &'a Typeface {
        let fits = |face: &&Typeface| face.width(words) <= width;
        faces
            .iter()
            .find(fits)
            .or(faces.last())
            .expect("there is a typeface to choose from")
    }

    /// Sets words letter by letter: tells `put` which letter goes at which
    /// column, and answers where the last one ends.
    fn set(&self, words: &str, mut put: impl FnMut(usize, i32)) -> i32 {
        let mut column = 0;
        let mut before = None;
        for character in words.chars() {
            if let Some(before) = before {
                column += self.gap + self.pen.pixels(apart(before, character));
            }
            column += match place_of(character) {
                Some(letter) => {
                    put(letter, column);
                    self.pen.width(&LETTERS[letter])
                }
                None => self.space,
            };
            before = Some(character);
        }
        column
    }

    fn picture(&self, letter: usize) -> &Surface {
        self.pictures[letter].get_or_init(|| self.pen.draw(&LETTERS[letter]))
    }
}

/// So many hundredths of a height, to the nearest pixel.
const fn hundredths_of(height: i32, hundredths: i32) -> i32 {
    (height * hundredths + 50) / 100
}

/// How a line of text is written: in which typeface and ink, and which point of
/// the line stands at the `x` it is given. A typeface makes one.
#[derive(Clone, Copy)]
pub struct Lettering<'a> {
    face: &'a Typeface,
    align: Align,
    ink: Pixel,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Align {
    Left,
    Centre,
    Right,
}

impl Surface {
    /// Writes one line of text with its top at `y`, and its left edge, its
    /// middle or its right edge at `x`. A character there is no letter for is
    /// left blank.
    pub fn write(&mut self, words: &str, (x, y): (i32, i32), how: Lettering) {
        let Lettering { face, align, ink } = how;
        let known = |letter| letter == ' ' || place_of(letter).is_some();
        debug_assert!(
            words.chars().all(known),
            "no letter for all of {words:?}"
        );
        let left = match align {
            Align::Left => x,
            Align::Centre => x - face.width(words) / 2,
            Align::Right => x - face.width(words),
        };
        let margin = face.pen.margin();
        let ink = Stamp::OVER.inked(ink);
        face.set(words, |letter, column| {
            let picture = face.picture(letter);
            self.stamp(picture, (left + column - margin, y - margin), ink);
        });
    }
}

/// A whole number with commas between its thousands.
pub fn grouped(number: i64) -> String {
    let digits = number.unsigned_abs().to_string();
    let mut grouped = String::from(if number < 0 { "-" } else { "" });
    for (place, digit) in digits.chars().enumerate() {
        let to_come = digits.len() - place;
        if place > 0 && to_come.is_multiple_of(3) {
            grouped.push(',');
        }
        grouped.push(digit);
    }
    grouped
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::Rect;
    use crate::gfx::colour::{BLACK, WHITE, rgb, scaled};

    static FACES: [Typeface; 3] =
        [Typeface::heavy(40), Typeface::light(21), Typeface::light(14)];
    const GOLD: Pixel = rgb(0xFFC83C);

    impl Typeface {
        /// Words as the strokes of an SVG path, and how wide those are: for a page
        /// that writes them without the game.
        pub(crate) fn path(&self, words: &str) -> (String, i32) {
            let mut path = String::new();
            self.set(words, |letter, column| {
                path += &self.pen.path(&LETTERS[letter], column)
            });
            (path, self.pen.thick)
        }
    }

    fn written(words: &str, x: i32, how: Lettering) -> Surface {
        let mut frame = Surface::filled(600, 80, BLACK);
        frame.write(words, (x, 12), how);
        frame
    }

    /// The least rectangle that holds every pixel of a colour.
    fn inked(frame: &Surface, colour: Pixel) -> Rect {
        let spots = (0..frame.height())
            .flat_map(|y| (0..frame.width()).map(move |x| (x, y)));
        let marks: Vec<[i32; 2]> = spots
            .filter(|(x, y)| frame.at(*x, *y) == colour)
            .map(|(x, y)| [x as i32, y as i32])
            .collect();
        let [[left, right], [top, foot]] = [0, 1].map(|axis| {
            let along = marks.iter().map(|mark| mark[axis]);
            [along.clone().min(), along.max()]
                .map(|end| end.expect("something is written"))
        });
        Rect::new(left, top, right - left + 1, foot - top + 1)
    }

    #[test]
    fn a_line_is_as_large_as_it_says() {
        for face in &FACES {
            // Upright strokes at both ends, so that the ink reaches the very
            // edge.
            for words in ["HI", "HOME VIDEO GAMI", "I"] {
                let ink = inked(&written(words, 20, face.left(GOLD)), GOLD);
                assert_eq!(
                    ink,
                    Rect::new(20, 12, face.width(words), face.height()),
                    "{words} at {}",
                    face.height()
                );
            }
            assert_eq!(face.width(""), 0);
        }
    }

    #[test]
    fn alignment_names_the_left_the_centre_or_the_right() {
        for face in &FACES {
            let width = face.width("HI");
            for (how, left) in [
                (face.left(GOLD), 300),
                (face.centred(GOLD), 300 - width / 2),
                (face.right(GOLD), 300 - width),
            ] {
                let align = how.align;
                let ink = inked(&written("HI", 300, how), GOLD);
                assert_eq!(ink.x, left, "{align:?}");
            }
        }
    }

    #[test]
    fn a_letter_never_covers_the_ink_of_the_one_before_it() {
        for face in &FACES {
            let ink = |words: &str| {
                let frame = written(words, 20, face.left(WHITE));
                frame.pixels().iter().filter(|pixel| **pixel == WHITE).count()
            };
            for (left, right) in ('A'..='Z')
                .flat_map(|left| ('A'..='Z').map(move |right| (left, right)))
            {
                let [pair, apart] = [
                    ink(&format!("{left}{right}")),
                    ink(&format!("{left} {right}")),
                ];
                assert_eq!(
                    pair,
                    apart,
                    "{left}{right} at {} pixels",
                    face.height()
                );
            }
        }
    }

    #[test]
    fn a_line_can_be_seen_through() {
        let half = scaled(GOLD, 128);
        let frame = written("H", 20, FACES[0].left(half));
        assert_eq!(inked(&frame, crate::gfx::colour::over(BLACK, half)).h, 40);
    }

    #[test]
    fn text_off_the_surface_is_clipped_not_fatal() {
        let mut frame = Surface::filled(10, 10, BLACK);
        frame.write("STRUTHIO", (-30, -5), FACES[1].left(WHITE));
        frame.write("STRUTHIO", (500, 500), FACES[1].right(WHITE));
    }

    #[test]
    fn no_two_characters_look_alike() {
        for face in &FACES {
            let pictures: Vec<Surface> =
                LETTERS.iter().map(|letter| face.pen.draw(letter)).collect();
            for (n, letter) in LETTERS.iter().enumerate() {
                let twin = pictures[..n]
                    .iter()
                    .position(|other| *other == pictures[n]);
                assert_eq!(
                    twin.map(|n| LETTERS[n].character),
                    None,
                    "{} at {} pixels",
                    letter.character,
                    face.height()
                );
            }
        }
    }

    #[test]
    fn the_largest_typeface_that_fits_is_taken_and_the_smallest_if_none_does() {
        let taken =
            |width| Typeface::that_fits(&FACES, "GAME OVER", width).height();
        assert_eq!(
            [600, FACES[0].width("GAME OVER") - 1, 10].map(taken),
            [40, 21, 14]
        );
    }

    #[test]
    fn thousands_are_set_apart() {
        let written = [0, 7, 999, 1000, 12_450, 8_888_888, -1500].map(grouped);
        assert_eq!(
            written,
            ["0", "7", "999", "1,000", "12,450", "8,888,888", "-1,500"]
        );
    }
}
