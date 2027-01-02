//! The pictures: the islands, the riders, and the small things (eggs, rings,
//! the shimmer of an arrival), decoded or painted once and made ready to draw.
use crate::gfx::{Rect, Stamp, Surface};
use image_webp::WebPDecoder;
use std::io::Cursor;

mod hue;
pub mod islands;
pub mod look;
pub mod props;
pub mod riders;
pub mod rings;

/// Decodes one of the game's own WebP pictures. They are built into the game
/// and the tests decode every one, so a picture that will not decode is a
/// broken build, not something to recover from.
pub fn decode(webp: &[u8]) -> Surface {
    let mut decoder =
        WebPDecoder::new(Cursor::new(webp)).expect("the picture is WebP");
    let (width, height) = decoder.dimensions();
    let (width, height) = (width as usize, height as usize);
    let size =
        decoder.output_buffer_size().expect("the picture fits in memory");
    let mut bytes = vec![0; size];
    decoder.read_image(&mut bytes).expect("the picture decodes");
    if decoder.has_alpha() {
        Surface::from_rgba(width, height, &bytes)
    } else {
        Surface::from_rgb(width, height, &bytes)
    }
}

/// The map of the moon, its lands and its seas: the longitudes from left to
/// right, and the latitudes from pole to pole.
pub fn moon_map() -> Surface {
    decode(include_bytes!("../../art/moon.webp"))
}

/// A picture, and where it goes on the frame.
#[derive(Clone, Copy, Debug)]
pub struct Placed<'a> {
    pub picture: &'a Surface,
    /// The frame pixels it fills. Where this is not the size of the picture,
    /// the picture is stretched to fit.
    pub onto: Rect,
}

impl<'a> Placed<'a> {
    /// A picture at its own size, its top-left corner at (`x`, `y`).
    pub fn at(picture: &'a Surface, (x, y): (i32, i32)) -> Placed<'a> {
        Placed { picture, onto: picture.bounds().moved(x, y) }
    }

    /// Whether the picture must be stretched to fill `onto`.
    pub fn is_stretched(&self) -> bool {
        let own = self.picture.bounds();
        (self.onto.w, self.onto.h) != (own.w, own.h)
    }

    /// Lays the picture over what is there.
    pub fn draw(&self, frame: &mut Surface) {
        if self.is_stretched() {
            frame.stamp_stretched(self.picture, self.onto, Stamp::OVER);
        } else {
            frame.stamp(self.picture, (self.onto.x, self.onto.y), Stamp::OVER);
        }
    }
}

/// Whose turn it is in a row at a tick: each is held for so many ticks, and
/// after the last the first comes again.
fn in_turn<T>(row: &[T], held: i64, tick: i64) -> &T {
    &row[tick.div_euclid(held).rem_euclid(row.len() as i64) as usize]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{CLEAR, WHITE, rgb};

    #[test]
    fn a_placed_picture_is_laid_over_what_is_there_at_its_own_size_or_another()
    {
        let night = rgb(0x07131F);
        let mut picture = Surface::filled(2, 2, WHITE);
        picture.row_mut(0)[1] = CLEAR;
        for (onto, clear) in [
            (picture.bounds().moved(3, 1), (4, 1)),
            (Rect::new(1, 0, 6, 6), (5, 1)),
        ] {
            let mut frame = Surface::filled(8, 8, night);
            Placed { picture: &picture, onto }.draw(&mut frame);
            assert_eq!(frame.at(onto.x as usize, onto.y as usize), WHITE);
            assert_eq!(frame.at(clear.0, clear.1), night, "seen through it");
        }
    }

    #[test]
    fn each_of_a_row_has_its_turn_and_then_the_first_again() {
        let seen = (-2..7).map(|tick| *in_turn(&["a", "b", "c"], 2, tick));
        assert_eq!(seen.collect::<String>(), "ccaabbcca");
    }
}
