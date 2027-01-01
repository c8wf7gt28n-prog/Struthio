//! The look: the light the art is shown in.
//!
//! The old game gave its light to every frame, on the graphics card, once the
//! frame was drawn. Here each colour of the art is given it once, as the art
//! loads, and a frame needs no finishing pass at all.
use crate::gfx::surface::{pack, unpack};
use crate::gfx::{Pixel, ease};
use std::sync::LazyLock;

/// Which colours loaded art has.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Look {
    /// As the old game drew them before it finished the frame: what its code,
    /// and so every comparison with it, knows.
    #[default]
    Painted,
    /// As the game shows them: in the light of the painting on the box, where
    /// the dark is deep, the crystal azure and the gold on fire.
    Shown,
}

/// The dark deepens by this power...
const CONTRAST: f32 = 1.15;
/// ...all the rest is lifted by this...
const EXPOSURE: f32 = 1.7;
/// ...and rolls off into white, which it reaches at this brightness.
const WHITE: f32 = 1.35;
/// The paintings' blues run from sea green to violet. Shown, they gather round
/// the azure of the box, a hue in degrees, by this share of the way.
const AZURE_HUE: f32 = 204.0;
const GATHERING: f32 = 0.55;

/// What the light makes of a channel at every byte, and at one more for the
/// last to lean on. The art is millions of pixels, and a power takes its time.
static LIFTED: LazyLock<[f32; 257]> =
    LazyLock::new(|| std::array::from_fn(|byte| lift(byte as f32 / 255.0)));

impl Look {
    /// A colour in this look; each channel is 0 to 1.
    pub fn of(self, colour: [f32; 3]) -> [f32; 3] {
        match self {
            Look::Painted => colour,
            Look::Shown => gathered(colour.map(lifted)),
        }
    }

    /// The same for a colour in bytes.
    pub fn of_bytes(self, colour: [u8; 3]) -> [u8; 3] {
        match self {
            Look::Painted => colour,
            Look::Shown => {
                gathered(colour.map(|channel| LIFTED[usize::from(channel)]))
                    .map(|channel| byte(channel, 255))
            }
        }
    }

    /// The same for a pixel, solid or not.
    pub fn of_pixel(self, pixel: Pixel) -> Pixel {
        let [red, green, blue, alpha] = unpack(pixel);
        if self == Look::Painted || alpha == 0 {
            return pixel;
        }
        let [red, green, blue] = if alpha == 255 {
            self.of_bytes([red, green, blue])
        } else {
            let uncovered =
                |channel: u8| (f32::from(channel) / f32::from(alpha)).min(1.0);
            self.of([red, green, blue].map(uncovered))
                .map(|channel| byte(channel, alpha))
        };
        pack(red, green, blue, alpha)
    }
}

/// A channel from 0 to 1 as a byte of a pixel that covers this much.
fn byte(channel: f32, alpha: u8) -> u8 {
    (channel * f32::from(alpha) + 0.5) as u8
}

/// What the light makes of a channel from 0 to 1: a line from one byte of the
/// table to the next.
fn lifted(channel: f32) -> f32 {
    let place = channel.clamp(0.0, 1.0) * 255.0;
    let byte = place as usize;
    LIFTED[byte] + (LIFTED[byte + 1] - LIFTED[byte]) * (place - byte as f32)
}

/// The dark deepened, the exposure lifted, and the whites rolled off rather
/// than clipped.
fn lift(channel: f32) -> f32 {
    let light = channel.powf(CONTRAST) * EXPOSURE;
    (light * (1.0 + light / (WHITE * WHITE)) / (1.0 + light)).clamp(0.0, 1.0)
}

/// Cyan and azure gather round one azure; gold, red, violet and grey are left
/// alone.
fn gathered([red, green, blue]: [f32; 3]) -> [f32; 3] {
    let brightest = red.max(green).max(blue);
    let spread = brightest - red.min(green).min(blue);
    if spread <= 0.00001 || brightest == red {
        return [red, green, blue];
    }
    let hue = if brightest == green {
        ((blue - red) / spread + 2.0) * 60.0
    } else {
        ((red - green) / spread + 4.0) * 60.0
    };
    let saturation = spread / brightest;
    let blueness = ease(160.0, 178.0, hue)
        * (1.0 - ease(228.0, 245.0, hue))
        * ease(0.10, 0.25, saturation);
    if blueness == 0.0 {
        return [red, green, blue];
    }
    let hue = hue + (AZURE_HUE - hue) * blueness * GATHERING;
    [5.0, 3.0, 1.0].map(|offset| {
        // Six sectors go round the wheel, and a hue here is never so far round
        // as to pass them twice.
        let sector = offset + hue / 60.0;
        let sector = if sector >= 6.0 { sector - 6.0 } else { sector };
        brightest - spread * sector.min(4.0 - sector).clamp(0.0, 1.0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{rgb, rgba};

    fn shown(colour: [u8; 3]) -> [i32; 3] {
        Look::Shown.of_bytes(colour).map(i32::from)
    }

    #[test]
    fn painted_colours_are_left_exactly_as_they_are() {
        assert_eq!(Look::Painted.of_bytes([12, 200, 255]), [12, 200, 255]);
        assert_eq!(
            Look::Painted.of_pixel(rgba(0x40D6E8, 99)),
            rgba(0x40D6E8, 99)
        );
    }

    #[test]
    fn the_light_lifts_every_grey_and_keeps_black_and_white() {
        assert_eq!((shown([0; 3]), shown([255; 3])), ([0; 3], [255; 3]));
        let greys: Vec<i32> =
            (0..=255).map(|grey| shown([grey; 3])[0]).collect();
        assert!(
            greys.windows(2).all(|pair| pair[0] <= pair[1]),
            "a brighter grey is never shown darker"
        );
        assert!(
            (60..=70).contains(&greys[51]),
            "a fifth of full light is shown at a quarter: {}",
            greys[51]
        );
    }

    #[test]
    fn cyan_gathers_round_the_azure_of_the_box_and_loses_none_of_its_colour() {
        let [red, green, blue] = shown([40, 200, 220]);
        assert!(blue > green && green > red, "azure: {red} {green} {blue}");
        assert!(blue - red > 200, "and vivid: {red} {green} {blue}");
        let sea = |hue_of: [i32; 3]| hue_of[2] - hue_of[1];
        assert!(
            sea(shown([0, 200, 200])) > 0 && sea(shown([0, 60, 200])) < 200,
            "from either side of it"
        );
    }

    #[test]
    fn gold_red_and_violet_keep_their_hue() {
        let [red, green, blue] = shown([230, 170, 40]);
        assert!(
            red > green && green > blue + 100,
            "still gold: {red} {green} {blue}"
        );
        let [red, green, blue] = shown([200, 20, 30]);
        assert!(
            red > 200 && green < 40 && blue < 50,
            "still crimson: {red} {green} {blue}"
        );
        let [red, green, blue] = shown([120, 40, 200]);
        assert!(
            blue > red && red > green + 60,
            "still violet: {red} {green} {blue}"
        );
    }

    #[test]
    fn a_clear_pixel_stays_clear_and_a_soft_edge_keeps_its_cover() {
        assert_eq!(Look::Shown.of_pixel(0), 0);
        let edge = Look::Shown.of_pixel(rgba(0x808080, 128));
        assert_eq!(edge >> 24, 128);
        assert!(
            unpack(edge)[..3].iter().all(|channel| *channel <= 128),
            "still no brighter than its cover allows"
        );
        assert_eq!(Look::Shown.of_pixel(rgb(0x000000)), rgb(0x000000));
    }
}
