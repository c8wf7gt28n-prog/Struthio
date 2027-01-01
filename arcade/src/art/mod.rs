//! The pictures: the islands, the riders, and the small things (eggs, rings,
//! the shimmer of an arrival), decoded or painted once and made ready to draw.
use crate::gfx::Surface;
use image_webp::WebPDecoder;
use std::io::Cursor;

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
    let mut bytes =
        vec![
            0;
            decoder.output_buffer_size().expect("the picture fits in memory")
        ];
    decoder.read_image(&mut bytes).expect("the picture decodes");
    if decoder.has_alpha() {
        Surface::from_rgba(width, height, &bytes)
    } else {
        Surface::from_rgb(width, height, &bytes)
    }
}
