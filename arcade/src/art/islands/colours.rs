//! What becomes of an island's paint in the game: the colours it wears there,
//! and the light of those that burn.
use crate::art::hue::Hue;
use crate::art::look::shown;
use crate::gfx::colour::{CLEAR, pack, rgb};
use crate::gfx::{Pixel, ease};

/// The thin bright line along the lip of every island.
pub const LIP_GOLD: Pixel = rgb(0xF5E5C1);

/// A pixel fainter than this is left out: it would be a ghost at the edge.
const FAINTEST: u8 = 2;
/// A pixel at least this solid is made wholly solid. The sheet is squeezed
/// hard and its solid paint comes back a few steps short of solid; the old
/// game let a hundredth of the sky show through its islands. Rock is rock,
/// and a solid pixel is the quickest kind to draw.
const SOLID: u8 = 240;

/// The colour of lava at its hottest, for each part of red in its paint: the
/// red burns to orange and yellow.
const HEAT: [f32; 3] = [1.0, 0.66, 0.2];

/// A pixel of an island: its paint, and the light it gives off if it is a core,
/// or if it is lava at its hottest.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Rock {
    pub paint: Pixel,
    pub core: Pixel,
    pub lava: Pixel,
}

impl Rock {
    /// What an average of the paint comes to: of red, green and blue, each
    /// weighed by its alpha, and of alpha.
    pub fn of([red, green, blue, alpha]: [f32; 4]) -> Rock {
        let cover = (alpha + 0.5) as u8;
        if cover < FAINTEST {
            return Rock::default();
        }
        let cover = if cover < SOLID { cover } else { 255 };
        // The old game kept its bakes in whole bytes before it coloured them,
        // and the colours are steep enough for the rounding to show.
        let paint = [red, green, blue]
            .map(|channel| (channel / alpha + 0.5).floor() / 255.0);
        let seen = shown(worn(paint));
        let pixel = |colour: [f32; 3], alpha: u8| {
            let [red, green, blue] =
                colour.map(|channel| (channel * f32::from(cover) + 0.5) as u8);
            pack(red, green, blue, alpha)
        };
        Rock {
            paint: pixel(seen, cover),
            core: pixel(seen.map(|channel| channel * core(paint)), 0),
            lava: if is_lava(paint) {
                pixel(HEAT.map(|part| part * seen[0]), 0)
            } else {
                CLEAR
            },
        }
    }
}

/// The hue, in degrees, the crimson tips are turned to: the red on the box.
const TIP_RED: f32 = 4.0;
/// How much of their saturation they give up.
const RED_SOFTENING: f32 = 0.14;
/// How far, in degrees, the lemon caps are turned toward gold.
const GOLD_TURN: f32 = 8.0;

/// The colour an island wears where it is painted in another: the sheet's
/// crimson tips become the game's own red and its lemon-yellow caps lean toward
/// gold. Blues are untouched.
fn worn(paint: [f32; 3]) -> [f32; 3] {
    let Hue { degrees, saturation, brightest } = Hue::of(paint);
    let lit = ease(0.10, 0.20, brightest);
    let crimson = ease(-48.0, -32.0, degrees)
        * (1.0 - ease(20.0, 32.0, degrees))
        * ease(0.28, 0.45, saturation)
        * lit;
    let lemon = ease(34.0, 42.0, degrees)
        * (1.0 - ease(66.0, 76.0, degrees))
        * ease(0.25, 0.40, saturation)
        * lit;
    if crimson + lemon == 0.0 {
        return paint;
    }
    Hue {
        degrees: degrees + (TIP_RED - degrees) * crimson - GOLD_TURN * lemon,
        saturation: saturation * (1.0 - RED_SOFTENING * crimson),
        brightest,
    }
    .colour()
}

/// Whether paint is the red of lava.
fn is_lava([red, green, blue]: [f32; 3]) -> bool {
    red > 0.55 && green < 0.40 && red > blue * 1.4
}

/// How much of a paint burns as a core does, 0 to 1: by how cyan it is.
fn core([red, green, blue]: [f32; 3]) -> f32 {
    if blue >= 0.6 {
        ((green.min(blue) - red - 0.15) / 0.35).clamp(0.0, 1.0)
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::unpack;

    /// A grey pixel as solid as `alpha`, as the baking hands it over.
    fn grey(grey: f32, alpha: f32) -> Rock {
        Rock::of([grey * alpha, grey * alpha, grey * alpha, alpha])
    }

    #[test]
    fn a_clear_pixel_stays_clear_and_a_soft_edge_keeps_its_cover() {
        assert_eq!(grey(0.0, 0.0), Rock::default());
        let edge = grey(128.0, 128.0).paint;
        assert_eq!(edge >> 24, 128);
        assert!(
            unpack(edge)[..3].iter().all(|channel| *channel <= 128),
            "still no brighter than its cover allows"
        );
        assert_eq!(grey(0.0, 255.0).paint, rgb(0x000000));
    }
}
