//! What is to be seen above the picture, where the camera is: its uppermost row
//! goes on, and fades into the night.
use struthio::gfx::colour::mix;
use struthio::gfx::{Pixel, Surface};
/// The colour of everything around the picture.
pub use struthio::ui::palette::NIGHT;

/// One of the rows `above` a picture. Row 0 is the first of the screen.
pub fn row(
    picture: &Surface,
    row: usize,
    above: usize,
) -> impl Iterator<Item = Pixel> {
    let light = (255 * row * row / (above * above)) as u32;
    picture.row(0).iter().map(move |pixel| mix(NIGHT, *pixel, light))
}

#[cfg(test)]
mod tests {
    use super::*;
    use struthio::gfx::colour::WHITE;

    #[test]
    fn it_is_night_at_the_edge_and_as_bright_as_the_picture_where_that_begins()
    {
        let picture = Surface::filled(3, 2, WHITE);
        assert!(row(&picture, 0, 118).eq([NIGHT; 3]));
        let nearest: Vec<Pixel> = row(&picture, 117, 118).collect();
        assert_eq!(nearest.len(), 3);
        assert!(nearest[0].to_le_bytes()[0] > 245, "{:08X}", nearest[0]);
    }
}
