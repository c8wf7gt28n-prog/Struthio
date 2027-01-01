//! The game's colours, taken from its box and its rings.
use crate::gfx::Pixel;
use crate::gfx::colour::{mix, rgb};

/// The lettering on the box, and the same for words that are there to be looked
/// up, and not to be noticed.
pub const CREAM: Pixel = rgb(0xFBEBD3);
pub const QUIET: Pixel = mix(NIGHT, CREAM, 150);
pub const GOLD_PALE: Pixel = rgb(0xFFF2B0);
pub const GOLD: Pixel = rgb(0xFFC83C);
pub const GOLD_DEEP: Pixel = rgb(0xE2702A);
pub const CYAN: Pixel = rgb(0x40D6E8);
pub const WHITE: Pixel = rgb(0xF4F7FF);
pub const LAVA_PALE: Pixel = rgb(0xFFB199);
pub const LAVA: Pixel = rgb(0xFF5A36);
pub const NIGHT: Pixel = rgb(0x05070F);
pub const INK: Pixel = rgb(0x01020A);
