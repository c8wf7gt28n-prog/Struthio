//! What stands behind everything on the HUD and never changes: the night over the tower, the stripes of the box as a
//! sunset low on either side of it, and before them, dark, the towers and mountains of an island seen from below.
use crate::gfx::colour::{rgb, scaled};
use crate::gfx::{Pixel, Rect, Stamp, Surface};
use crate::host::FRAME_WIDTH;
use crate::ui::layout::HUD_ROWS;
use crate::ui::masonry::Masonry;
use crate::ui::theme::Theme;

/// The row of the strip where the island's lip begins. The towers stand on it, and the crystal hangs from it.
pub const LIP: i32 = 106;

/// The night, from the top of the strip to its foot.
const NIGHT: [Pixel; 2] = [rgb(0x030409), rgb(0x0C0B1A)];

/// The first of the stripes, the rows of each, and from one to the next.
const SUNSET: i32 = 78;
const STRIPE_ROWS: i32 = 5;
const STRIPE_STEP: i32 = 7;
/// It begins so many columns to either side of the middle, takes so many more to come up, and is so bright, of 255.
const SUNSET_FROM: i32 = 104;
const SUNSET_RISES: i32 = 200;
const SUNLIGHT: i32 = 225;

/// The skyline against it, and how much of the towers' own colours can be seen, of 255.
const SKYLINE: Pixel = rgb(0x06070F);
const TOWERS_SEEN: u8 = 34;

/// Paints the strip in the colours of a plumage.
pub fn horizon(masonry: &Masonry, theme: &Theme) -> Surface {
    let mut strip = Surface::new(FRAME_WIDTH, HUD_ROWS as usize);
    strip.shade(Rect::of(&strip), NIGHT[0], NIGHT[1]);
    let middle = FRAME_WIDTH as i32 / 2;
    for (stripe, level) in theme.stripes.into_iter().zip((SUNSET..).step_by(STRIPE_STEP as usize)) {
        for x in 0..FRAME_WIDTH as i32 {
            let light = ((x - middle).abs() - SUNSET_FROM) * SUNLIGHT / SUNSET_RISES;
            strip.light(Rect::new(x, level, 1, STRIPE_ROWS), scaled(stripe, light.clamp(0, SUNLIGHT) as u32));
        }
    }
    let towers = masonry.towers();
    let mut skyline = towers.clone();
    skyline.pixels_mut().iter_mut().for_each(|pixel| *pixel = scaled(SKYLINE, *pixel >> 24));
    let top = LIP - towers.height() as i32;
    strip.stamp(&skyline, 0, top, Stamp::OVER);
    strip.stamp(towers, 0, top, Stamp::OVER.faded(TOWERS_SEEN));
    strip
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::surface::unpack;
    use crate::save::Plumage;

    /// How bright a stretch of a row is on average, of 255.
    fn light(strip: &Surface, row: usize, columns: std::ops::Range<usize>) -> f32 {
        let lights = columns.clone().map(|x| unpack(strip.at(x, row))[..3].iter().map(|c| f32::from(*c)).sum::<f32>());
        lights.sum::<f32>() / 3.0 / columns.len() as f32
    }

    #[test]
    fn the_sun_sets_on_both_sides_and_leaves_the_middle_to_the_moon() {
        let strip = horizon(&Masonry::plain(), &Theme::of(Plumage::Blue));
        let row = (SUNSET + 1) as usize;
        let [left, middle, right] = [0..28, 330..438, 740..768].map(|columns| light(&strip, row, columns));
        assert!(left > 80.0 && right > 80.0 && middle < 16.0, "{left}, {middle}, {right}");
    }

    #[test]
    fn the_night_is_dark_enough_to_read_figures_on() {
        for plumage in Plumage::ALL {
            let strip = horizon(&Masonry::plain(), &Theme::of(plumage));
            assert!((0..SUNSET as usize).all(|row| light(&strip, row, 0..FRAME_WIDTH) < 24.0));
        }
    }
}
