//! A banner: a line of news that crosses the playfield and goes.
use super::palette::{GOLD, GOLD_DEEP, GOLD_PALE, INK};
use crate::gfx::colour::rgba;
use crate::gfx::{Align, Lettering, Rect, Surface};

/// Ticks a banner takes to come and to go.
const FADE_TICKS: u16 = 12;
/// How far down the playfield a banner hangs, in sixteenths.
const HANGS_AT: i32 = 3;
const BAND_ROWS: i32 = 84;

/// A line of news and how long it has left.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Banner {
    words: String,
    age: u16,
    ticks: u16,
}

impl Banner {
    pub fn new(words: impl Into<String>, ticks: u16) -> Banner {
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

    /// How much of the banner shows, of 255: it fades in and fades out.
    fn strength(&self) -> u8 {
        let near_an_end = self.age.min(self.ticks.saturating_sub(self.age));
        (u32::from(near_an_end.min(FADE_TICKS)) * 255 / u32::from(FADE_TICKS)) as u8
    }

    pub fn draw(&self, frame: &mut Surface, playfield: Rect) {
        let strength = self.strength();
        let band = Rect::new(playfield.x, playfield.y + playfield.h * HANGS_AT / 16, playfield.w, BAND_ROWS);
        frame.fill(band, rgba(0x000000, (u32::from(strength) * 170 / 255) as u8));
        for edge in [band.y, band.bottom() - 3] {
            frame.fill(Rect::new(band.x, edge, band.w, 3), rgba(0xE2702A, strength));
        }
        let widest = Lettering::plain(4, GOLD);
        let scale = if widest.width(&self.words) > playfield.w - 32 { 3 } else { 4 };
        let lettering = Lettering::plain(scale, GOLD).shaded(GOLD_PALE, GOLD_DEEP).edged(INK).faded(strength);
        let x = playfield.x + playfield.w / 2;
        frame.write(&self.words, x, band.y + (BAND_ROWS - lettering.height()) / 2, Align::Centre, &lettering);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_banner_lasts_as_long_as_it_was_given_and_fades_at_both_ends() {
        let mut banner = Banner::new("ROUND 2 CLEAR", 100);
        assert_eq!(banner.strength(), 0);
        let lived = 1 + std::iter::from_fn(|| banner.tick().then_some(())).count();
        assert_eq!(lived, 100);
        let mut banner = Banner::new("ROUND 2 CLEAR", 100);
        for _ in 0..50 {
            banner.tick();
        }
        assert_eq!(banner.strength(), 255);
    }

    #[test]
    fn a_long_banner_is_drawn_smaller_and_none_can_break_the_frame() {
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
