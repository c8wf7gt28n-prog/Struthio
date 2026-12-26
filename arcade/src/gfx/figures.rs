//! Large figures: heavy, rounded and flat, like the lettering on the box.
use super::colour::WHITE;
use super::pixel_art::painted;
use super::{Pixel, Rect, Stamp, Surface};

/// The figures from nought to nine, and the mark between the thousands, which hangs below the line.
const FIGURES: [&[&str]; 11] = [
    &[
        " ###### ", "########", "##    ##", "##    ##", "##    ##", "##    ##", "##    ##", "##    ##", "########",
        " ###### ",
    ],
    &[
        "   ##   ", "  ###   ", " ####   ", "   ##   ", "   ##   ", "   ##   ", "   ##   ", "   ##   ", " ###### ",
        " ###### ",
    ],
    &[
        " ###### ", "########", "##    ##", "      ##", "    ####", "  ####  ", "####    ", "##      ", "########",
        "########",
    ],
    &[
        " ###### ", "########", "##    ##", "      ##", "  ##### ", "  ##### ", "      ##", "##    ##", "########",
        " ###### ",
    ],
    &[
        "    ### ", "   #### ", "  ## ## ", " ##  ## ", "##   ## ", "########", "########", "     ## ", "     ## ",
        "     ## ",
    ],
    &[
        "########", "########", "##      ", "####### ", "########", "      ##", "      ##", "##    ##", "########",
        " ###### ",
    ],
    &[
        " ###### ", "####### ", "##      ", "##      ", "####### ", "########", "##    ##", "##    ##", "########",
        " ###### ",
    ],
    &[
        "########", "########", "      ##", "     ## ", "    ##  ", "    ##  ", "   ##   ", "   ##   ", "   ##   ",
        "   ##   ",
    ],
    &[
        " ###### ", "########", "##    ##", "##    ##", " ###### ", "########", "##    ##", "##    ##", "########",
        " ###### ",
    ],
    &[
        " ###### ", "########", "##    ##", "##    ##", "########", " #######", "      ##", "      ##", " #######",
        " ###### ",
    ],
    &["  ", "  ", "  ", "  ", "  ", "  ", "  ", "  ", "##", "##", " #"],
];
const COMMA: usize = 10;

/// Clear pixels of the art around a figure, for the edge around it, and between two figures.
const MARGIN: i32 = 1;
const APART: i32 = 1;
/// The rows of a figure in pixels of the art.
const ROWS: i32 = 10;
/// The art is doubled so often to round its corners, and then brought to size.
const DOUBLINGS: u32 = 3;
/// Frame pixels of the edge around a figure.
const EDGE: i32 = 3;

/// Every figure at one size.
pub struct Figures {
    /// Frame pixels to a pixel of the art.
    dot: i32,
    /// White, each on its edge.
    pictures: [Surface; 11],
}

impl Figures {
    /// Figures of `dot` pixels to each of the art's, on an edge of this colour.
    pub fn new(dot: i32, edge: Pixel) -> Figures {
        Figures { dot, pictures: FIGURES.map(|art| picture(art, dot, edge)) }
    }

    pub const fn height(&self) -> i32 {
        ROWS * self.dot
    }

    /// The columns `text` takes. It may hold figures and commas.
    pub fn width(&self, text: &str) -> i32 {
        glyphs(text).map(|glyph| self.step(glyph)).sum::<i32>() - APART * self.dot
    }

    /// Writes `text` in one colour with the top-left corner of its first figure at (`x`, `y`).
    pub fn write(&self, frame: &mut Surface, text: &str, mut x: i32, y: i32, ink: Pixel) {
        for glyph in glyphs(text) {
            let margin = MARGIN * self.dot;
            frame.stamp(&self.pictures[glyph], x - margin, y - margin, Stamp::OVER.inked(ink));
            x += self.step(glyph);
        }
    }

    /// From the left edge of a figure to that of the next.
    fn step(&self, glyph: usize) -> i32 {
        (FIGURES[glyph][0].len() as i32 + APART) * self.dot
    }
}

/// Which picture each character of `text` is.
fn glyphs(text: &str) -> impl Iterator<Item = usize> + '_ {
    text.chars().map(|character| character.to_digit(10).map_or(COMMA, |figure| figure as usize))
}

/// A figure with its corners rounded, white on its edge, `dot` pixels to each of the art's.
fn picture(art: &[&str], dot: i32, edge: Pixel) -> Surface {
    let (across, down) = (art[0].len() as i32 + 2 * MARGIN, art.len() as i32 + 2 * MARGIN);
    let mut figure = Surface::new(across as usize, down as usize);
    figure.stamp(&painted(art, 1, |_| WHITE), MARGIN, MARGIN, Stamp::OVER);
    let figure = (0..DOUBLINGS).fold(figure, |figure, _| figure.doubled());
    let figure = figure.resized((across * dot) as usize, (down * dot) as usize);
    let mut edged = Surface::new(figure.width(), figure.height());
    for (x, y) in (-EDGE..=EDGE).flat_map(|y| (-EDGE..=EDGE).map(move |x| (x, y))) {
        if x * x + y * y <= EDGE * EDGE {
            edged.stamp(&figure, x, y, Stamp::OVER.inked(edge));
        }
    }
    edged.stamp_part(&figure, Rect::of(&figure), 0, 0, Stamp::OVER);
    edged
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{BLACK, rgb};

    fn written(figures: &Figures, text: &str) -> Surface {
        let mut frame = Surface::new(400, 80);
        figures.write(&mut frame, text, 20, 12, rgb(0xFFC83C));
        frame
    }

    /// The columns and rows where anything of the figures' own colour is.
    fn inked(frame: &Surface) -> [i32; 4] {
        let spots = (0..frame.height()).flat_map(|y| (0..frame.width()).map(move |x| (x, y)));
        let gold: Vec<_> = spots.filter(|(x, y)| frame.at(*x, *y) == rgb(0xFFC83C)).collect();
        let (columns, rows) = (gold.iter().map(|spot| spot.0 as i32), gold.iter().map(|spot| spot.1 as i32));
        [columns.clone().min(), columns.max(), rows.clone().min(), rows.max()]
            .map(|end| end.expect("something is written"))
    }

    #[test]
    fn a_line_of_figures_is_as_large_as_it_says() {
        for dot in [3, 4] {
            let figures = Figures::new(dot, BLACK);
            let [left, right, top, foot] = inked(&written(&figures, "808"));
            assert_eq!((left, right + 1 - left), (20, figures.width("808")), "at {dot} pixels to a dot");
            assert_eq!((top, foot + 1 - top), (12, figures.height()));
        }
    }

    #[test]
    fn the_thousands_are_marked_below_the_line() {
        let figures = Figures::new(4, BLACK);
        let [.., foot] = inked(&written(&figures, "8,808"));
        assert!(foot > 12 + figures.height());
        assert!(figures.width("8,808") - figures.width("8808") < figures.width("8"), "and take little room");
    }

    #[test]
    fn no_two_figures_look_alike() {
        let pictures = Figures::new(4, BLACK).pictures;
        assert!((1..pictures.len()).all(|n| !pictures[..n].contains(&pictures[n])));
    }
}
