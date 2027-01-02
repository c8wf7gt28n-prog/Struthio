//! The game's colours, taken from its box and its rings.
use crate::gfx::colour::{mix, rgb};
use crate::gfx::{EDGE_INK, Pixel};

/// The night behind everything, and the darkest there is: the line round
/// whatever is drawn, letters and metal alike.
pub const NIGHT: Pixel = rgb(0x05070F);
pub const INK: Pixel = EDGE_INK;

/// The lettering on the box, and the same for words that are there to be looked
/// up, and not to be noticed.
pub const CREAM: Pixel = rgb(0xFBEBD3);
pub const QUIET: Pixel = mix(NIGHT, CREAM, 150);

pub const GOLD_PALE: Pixel = rgb(0xFFF2B0);
pub const GOLD: Pixel = rgb(0xFFC83C);
pub const GOLD_DEEP: Pixel = rgb(0xE2702A);
pub const CYAN: Pixel = rgb(0x40D6E8);
pub const LAVA_PALE: Pixel = rgb(0xFFB199);
pub const LAVA: Pixel = rgb(0xFF5A36);

/// The white of a light, which has a little blue in it.
pub const STARLIGHT: Pixel = rgb(0xF4F7FF);

/// The stripes on the box: yellow, orange, vermilion, crimson.
pub const SUNSET: [Pixel; 4] =
    [rgb(0xFAB805), rgb(0xF7770B), rgb(0xF13413), rgb(0xE4141C)];
