//! The pictures on the HUD, in the pixel art of the game: three frame pixels to each of theirs.
use crate::gfx::colour::{WHITE, rgb, scaled};
use crate::gfx::pixel_art::painted;
use crate::gfx::{Pixel, Rect, Surface};
use crate::ui::palette::INK;

/// Frame pixels to a pixel of the art.
pub const SCALE: i32 = 3;

/// Gold from its brightest light to its deepest shade, and the cyan of the rings.
pub const GOLDS: [Pixel; 5] = [rgb(0xFFF6C4), rgb(0xFFDC64), rgb(0xF2A92C), rgb(0xB86F14), rgb(0x6A3A08)];
pub const CYANS: [Pixel; 5] = [rgb(0xF2FFFF), rgb(0x9CF6FF), rgb(0x40D6E8), rgb(0x168CB4), rgb(0x0B4A70)];

/// The rider's helmet with its plume, for the lives that are left.
const HELMET: [&str; 13] = [
    "    RRRR      ",
    "  RRRRRRR     ",
    " RRRrrRYYYY   ",
    "RRrr rYYGGGG  ",
    "Rr   rYGGGGGG ",
    "r    YYGGGGGGg",
    "     YGGGGGGGg",
    "     Ykkkkkkkk",
    "     GGGGGGGg ",
    "     GGgGkGkg ",
    "     gGgGGGg  ",
    "     gGGGkg   ",
    "    ggggggg   ",
];

/// The button to pause with: how large it is, the line around it, and its two bars.
const BUTTON: usize = 46;
const BUTTON_LINE: f32 = 3.0;
const BARS: [Rect; 2] = [Rect::new(15, 14, 6, 18), Rect::new(25, 14, 6, 18)];

/// Two bars in a ring, in white.
pub fn pause() -> Surface {
    let mut button = Surface::new(BUTTON, BUTTON);
    let half = BUTTON as f32 / 2.0;
    for (y, row) in button.rows_mut().enumerate() {
        for (x, pixel) in row.iter_mut().enumerate() {
            let away = (x as f32 + 0.5 - half).hypot(y as f32 + 0.5 - half);
            let from_the_line = (away - (half - (BUTTON_LINE + 1.0) / 2.0)).abs();
            let share = ((BUTTON_LINE + 1.0) / 2.0 - from_the_line).clamp(0.0, 1.0);
            *pixel = scaled(WHITE, (share * 150.0) as u32);
        }
    }
    BARS.iter().for_each(|bar| button.fill(*bar, WHITE));
    button
}

pub fn helmet() -> Surface {
    painted(&HELMET, SCALE, |ink| match ink {
        b'Y' => GOLDS[0],
        b'G' => GOLDS[2],
        b'g' => GOLDS[3],
        b'R' => rgb(0xF0382C),
        b'r' => rgb(0x9A1420),
        _ => INK,
    })
}
