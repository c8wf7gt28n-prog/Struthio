//! Pixel art written down as text: a string for each row, a letter for each pixel, a space where nothing is.
use crate::gfx::{Pixel, Rect, Surface};

/// Paints the art with each of its pixels `scale` pixels square; `colour_of` says what colour a letter is.
pub fn painted(art: &[&str], scale: i32, colour_of: impl Fn(u8) -> Pixel) -> Surface {
    let mut picture = Surface::new(art[0].len() * scale as usize, art.len() * scale as usize);
    for (x, y, ink) in inked(art) {
        picture.fill(Rect::new(x * scale, y * scale, scale, scale), colour_of(ink));
    }
    picture
}

/// Every pixel of the art that is not clear: where it is, and its letter.
pub fn inked<'a>(art: &'a [&str]) -> impl Iterator<Item = (i32, i32, u8)> + 'a {
    (0..)
        .zip(art)
        .flat_map(|(y, row)| (0..).zip(row.bytes()).map(move |(x, ink)| (x, y, ink)))
        .filter(|dot| dot.2 != b' ')
}
