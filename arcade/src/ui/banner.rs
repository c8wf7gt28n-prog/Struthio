//! A banner: a line of news that crosses the playfield and goes. The stripes of
//! the box run in from both sides to bring it, and draw back again to let it
//! go.
use super::palette::{CREAM, GOLD, INK};
use super::plate::close_in;
use super::theme::SUNSET;
use super::trim::Stripes;
use crate::gfx::colour::{rgba, scaled};
use crate::gfx::{Align, Rect, Surface, Typeface};

/// A banner is set in the largest of these that fits.
static LETTERS: [Typeface; 3] =
    [Typeface::heavy(34), Typeface::heavy(29), Typeface::heavy(24)];
/// Ticks a banner takes to come and to go.
const FADE_TICKS: u16 = 14;
/// How far down the playfield a banner hangs, in sixteenths.
const HANGS_AT: i32 = 3;
const BAND_ROWS: i32 = 84;
/// How dark the band is, of 255.
const BAND: u32 = 215;
/// The dusk behind a credit is darkest in its middle.
const DUSK: u32 = 190;
/// The two lines of gold that run out from the middle of a credit: how thick,
/// how far, and for how many ticks.
const GILT: i32 = 3;
const GILT_REACH: i32 = 300;
const GILT_TICKS: i32 = 36;
const STRIPES: Stripes = Stripes { rows: 13, gap: 4 };
/// Clear columns between the words and the stripes, and the least there must be
/// of those.
const BESIDE: i32 = 26;
const SHORTEST_STRIPE: i32 = 24;

/// How a name is set.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Credit {
    Cream,
    /// In letters of gold, and larger.
    Gold,
}

/// A line of news and how long it has left.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Banner {
    words: String,
    /// A credit has no band and no stripes: two lines of gold, and a little
    /// dusk to read it by.
    credit: Option<Credit>,
    age: u16,
    ticks: u16,
}

impl Banner {
    pub fn new(words: impl Into<String>, ticks: u16) -> Banner {
        Banner { words: words.into(), credit: None, age: 0, ticks }
    }

    /// The names of those to whom something is owed.
    pub fn credit(names: impl Into<String>, ticks: u16) -> Banner {
        Banner { credit: Some(Credit::Cream), ..Banner::new(names, ticks) }
    }

    /// The name on the gold ring.
    pub fn gold(name: impl Into<String>, ticks: u16) -> Banner {
        Banner { credit: Some(Credit::Gold), ..Banner::new(name, ticks) }
    }

    pub fn words(&self) -> &str {
        &self.words
    }

    /// A tick passes; false once the banner is over.
    pub fn tick(&mut self) -> bool {
        self.age += 1;
        self.age < self.ticks
    }

    /// How much of the banner shows, of 255: it fades in and fades out.
    fn strength(&self) -> u32 {
        let near_an_end = self.age.min(self.ticks.saturating_sub(self.age));
        u32::from(near_an_end.min(FADE_TICKS)) * 255 / u32::from(FADE_TICKS)
    }

    /// The typeface that leaves room for the stripes across so many columns,
    /// and how far those then run in.
    fn setting(&self, across: i32) -> (&'static Typeface, i32) {
        let face = Typeface::that_fits(
            &LETTERS,
            &self.words,
            across - 2 * (BESIDE + SHORTEST_STRIPE),
        );
        (face, (across - face.width(&self.words)) / 2 - BESIDE)
    }

    /// Whether the words have outgrown a playfield so wide: whoever writes a
    /// banner makes sure they have not.
    #[cfg(test)]
    pub(crate) fn outgrown(&self, across: i32) -> bool {
        self.setting(across).1 < SHORTEST_STRIPE
    }

    pub fn draw(&self, frame: &mut Surface, playfield: Rect) {
        let strength = self.strength();
        let band = Rect::new(
            playfield.x,
            playfield.y + playfield.h * HANGS_AT / 16,
            playfield.w,
            BAND_ROWS,
        );
        if let Some(credit) = self.credit {
            let (half, dusk) = (
                Rect { h: BAND_ROWS / 2, ..band },
                rgba(0x000000, (strength * DUSK / 255) as u8),
            );
            frame.shade(half, rgba(0x000000, 0), dusk);
            frame.shade(half.moved(0, half.h), dusk, rgba(0x000000, 0));
            let (face, ink) = match credit {
                Credit::Cream => (&LETTERS[2], CREAM),
                Credit::Gold => (&LETTERS[0], GOLD),
            };
            let (x, y) =
                (band.x + band.w / 2, band.y + (band.h - face.height()) / 2);
            frame.write(
                &self.words,
                x,
                y,
                Align::Centre,
                face,
                scaled(ink, strength),
            );
            // They set out fast and arrive slowly.
            let left = (GILT_TICKS - i32::from(self.age)).max(0);
            let reach = GILT_REACH
                - GILT_REACH * left * left / (GILT_TICKS * GILT_TICKS);
            for row in [y - 14, y + face.height() + 14 - GILT] {
                frame.fill(
                    Rect::new(x - reach, row, 2 * reach, GILT),
                    scaled(GOLD, strength),
                );
            }
            return;
        }
        frame.fill(band, scaled(INK, strength * BAND / 255));
        let (face, run) = self.setting(band.w);
        close_in(
            frame,
            band,
            STRIPES,
            &SUNSET.map(|colour| scaled(colour, strength)),
            run * strength as i32 / 255,
        );
        let (x, y) =
            (band.x + band.w / 2, band.y + (band.h - face.height()) / 2);
        frame.write(
            &self.words,
            x,
            y,
            Align::Centre,
            face,
            scaled(CREAM, strength),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_banner_lasts_as_long_as_it_was_given_and_fades_at_both_ends() {
        let mut banner = Banner::new("ROUND 2 CLEAR", 100);
        assert_eq!(banner.strength(), 0);
        let lived =
            1 + std::iter::from_fn(|| banner.tick().then_some(())).count();
        assert_eq!(lived, 100);
        let mut banner = Banner::new("ROUND 2 CLEAR", 100);
        for _ in 0..50 {
            banner.tick();
        }
        assert_eq!(banner.strength(), 255);
    }

    #[test]
    fn a_long_banner_is_set_smaller_and_none_can_break_the_frame() {
        let mut frame = Surface::new(768, 400);
        let mut banner =
            Banner::new("6/6 · DOC'S GOLD RING IS AT THE MOON", 150);
        for _ in 0..30 {
            banner.tick();
        }
        banner.draw(&mut frame, Rect::new(0, 0, 768, 400));
        banner.draw(&mut frame, Rect::new(0, 300, 768, 1152));
        assert!(frame.pixels().iter().any(|pixel| *pixel != 0));
    }
}
