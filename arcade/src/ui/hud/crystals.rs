//! The strength of the player's wings, as the crystal that hangs from the HUD: it is lit from the wings of the
//! medallion outwards as far as their strength goes, and dark beyond.
use super::front::LIP;
use crate::gfx::colour::rgb;
use crate::gfx::{Cutout, Rect, Stamp, Surface};
use crate::host::FRAME_WIDTH;
use crate::ui::Masonry;
use crate::ui::masonry::EAVES_ROWS;
use crate::ui::theme::Theme;

const MIDDLE: i32 = FRAME_WIDTH as i32 / 2;
/// From the middle of the strip to where the light begins to go out: the wings of the medallion reach so far.
const ROOT: i32 = 136;
/// The light ends softly, in so many steps each so many pixels wide.
const STEPS: i32 = 6;
const STEP: i32 = 5;
/// How much brighter the crystal is as a beat lands, and how bright the strength just spent still glows, of 255.
const BEAT_LIGHT: f32 = 46.0;
const SPENT_LIGHT: u8 = 210;
/// Crystal with no light in it, and crystal that burns out.
const DARK: [u32; 4] = [0x03050C, 0x101830, 0x22305A, 0x3E5284];
const BURNING: [u32; 4] = [0x180206, 0x8E1016, 0xFF3A22, 0xFFC4AC];

pub struct Crystals {
    lit: Cutout,
    dark: Cutout,
    /// How the lit crystal looks when the wings are tired.
    burning: Cutout,
}

/// How the player's wings are.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Strength {
    /// What is left of their strength, 0 to 1, and what was spent a moment ago.
    pub left: f32,
    pub spent: f32,
    pub tired: bool,
}

impl Crystals {
    pub fn new(masonry: &Masonry, theme: &Theme) -> Crystals {
        let [lit, dark, burning] =
            [theme.crystal(), DARK.map(rgb), BURNING.map(rgb)].map(|crystal| Cutout::of(masonry.eaves(&crystal)));
        Crystals { lit, dark, burning }
    }

    /// Draws the lip and its crystal below a strip whose top-left corner is at (`left`, `top`).
    pub fn draw(&self, frame: &mut Surface, (left, top): (i32, i32), strength: &Strength, beat: f32) {
        let lit = if strength.tired { &self.burning } else { &self.lit };
        let (reach, glowing) = (reach(strength.left), reach(strength.left + strength.spent));
        // Lays the crystal that hangs between two distances from the middle, on both sides of it.
        let mut hang = |crystal: &Cutout, from: i32, to: i32, how: Stamp| {
            for start in [-to, from] {
                let within = Rect::new(left + MIDDLE + start, top + LIP, to - from, EAVES_ROWS);
                frame.lay(crystal, left, top + LIP, how, within);
            }
        };
        hang(&self.dark, reach, MIDDLE, Stamp::OVER);
        hang(lit, 0, reach, Stamp::OVER);
        for step in 0..STEPS {
            let from = reach + step * STEP;
            hang(lit, from, from + STEP, Stamp::OVER.faded((255 * (STEPS - step) / (STEPS + 1)) as u8));
        }
        if glowing > reach {
            hang(lit, reach, glowing, Stamp::LIGHT.faded(SPENT_LIGHT));
        }
        hang(lit, 0, reach, Stamp::LIGHT.faded((beat.clamp(0.0, 1.0) * BEAT_LIGHT) as u8));
    }
}

/// How far from the middle crystal is lit for so much strength.
fn reach(strength: f32) -> i32 {
    if strength <= 0.0 { 0 } else { ROOT + ((MIDDLE - ROOT) as f32 * strength.min(1.0)) as i32 }
}
