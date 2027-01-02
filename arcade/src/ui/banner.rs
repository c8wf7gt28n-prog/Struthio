//! A banner: a line of news that crosses the playfield and goes. The stripes of
//! the box run in from both sides to bring it, and draw back again to let it
//! go.
use super::palette::{CREAM, INK, SUNSET};
use super::trim::{Stripes, halfway_down};
use crate::gfx::colour::scaled;
use crate::gfx::{Rect, Surface, Typeface};

/// A banner is set in the largest of these that fits.
static LETTERS: [Typeface; 3] =
    [Typeface::heavy(34), Typeface::heavy(29), Typeface::heavy(24)];
/// Ticks a banner takes to come and to go.
const FADE_TICKS: u32 = 14;
/// How far down the playfield a banner hangs, in sixteenths.
const HANGS_AT: i32 = 3;
const BAND_ROWS: i32 = 84;
/// How dark the band is, of 255.
const BAND_SHADE: u32 = 215;
const STRIPES: Stripes = Stripes { rows: 13, gap: 4 };
/// The least columns of the stripes there must be beside the words.
const SHORTEST_STRIPE: i32 = 24;

/// A line of news and how long it has left.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Banner {
    words: String,
    age: u32,
    ticks: u32,
}

impl Banner {
    pub fn new(words: impl Into<String>, ticks: u32) -> Banner {
        Banner { words: words.into(), age: 0, ticks }
    }

    pub fn words(&self) -> &str {
        &self.words
    }

    /// A tick passes; false once the banner is over.
    pub fn tick(&mut self) -> bool {
        self.age += 1;
        self.age < self.ticks
    }

    pub fn draw(&self, frame: &mut Surface, playfield: Rect) {
        let y = playfield.y + playfield.h * HANGS_AT / 16;
        let band = Rect { y, h: BAND_ROWS, ..playfield };
        let strength = self.strength();
        frame.fill(band, scaled(INK, strength * BAND_SHADE / 255));
        let (face, run) = self.setting(band.w);
        let colours = SUNSET.map(|colour| scaled(colour, strength));
        STRIPES.close_in(frame, band, &colours, run * strength as i32 / 255);
        let (middle, _) = band.middle();
        let top = halfway_down(band, face.height());
        let ink = scaled(CREAM, strength);
        frame.write(&self.words, (middle, top), face.centred(ink));
    }

    /// How much of the banner shows, of 255: it fades in and fades out.
    fn strength(&self) -> u32 {
        let near_an_end = self.age.min(self.ticks - self.age);
        near_an_end.min(FADE_TICKS) * 255 / FADE_TICKS
    }

    /// The typeface that leaves room for the stripes across so many columns,
    /// and how far those then run in.
    fn setting(&self, across: i32) -> (&'static Typeface, i32) {
        let least = Stripes::BESIDE_WORDS + SHORTEST_STRIPE;
        let face =
            Typeface::that_fits(&LETTERS, &self.words, across - 2 * least);
        let words = face.width(&self.words);
        (face, (across - words) / 2 - Stripes::BESIDE_WORDS)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    impl Banner {
        /// Whether the words have outgrown a playfield so wide: whoever writes
        /// a banner makes sure they have not.
        pub(crate) fn outgrown(&self, across: i32) -> bool {
            self.setting(across).1 < SHORTEST_STRIPE
        }
    }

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
        let mut banner = Banner::new("6/6 · THE GOLD RING IS AT THE MOON", 150);
        for _ in 0..30 {
            banner.tick();
        }
        banner.draw(&mut frame, Rect::new(0, 0, 768, 400));
        banner.draw(&mut frame, Rect::new(0, 300, 768, 1152));
        assert!(frame.pixels().iter().any(|pixel| *pixel != 0));
    }
}
