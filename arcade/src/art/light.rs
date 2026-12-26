//! The light on whatever flies or falls between the islands: the moon's from above, and the lava's from far below.
use crate::gfx::Pixel;
use crate::gfx::colour::{mix, rgb, scaled};
use crate::gfx::surface::{pack, unpack};

pub const MOONLIGHT: Pixel = rgb(0xD6F0FF);
pub const LAVALIGHT: Pixel = rgb(0xD84818);

/// A pixel as bright as `light`, 1 being as bright as it is. It covers as much as it did.
pub fn lit(pixel: Pixel, light: f32) -> Pixel {
    let [red, green, blue, alpha] = unpack(pixel);
    let [red, green, blue] = [red, green, blue].map(|channel| (f32::from(channel) * light).min(f32::from(alpha)) as u8);
    pack(red, green, blue, alpha)
}

/// A pixel with this much, of 255, of a coloured light lying on it. It covers as much as it did.
pub const fn touched(pixel: Pixel, light: Pixel, strength: u32) -> Pixel {
    mix(pixel, scaled(light, pixel >> 24), strength)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::rgba;

    #[test]
    fn no_light_makes_a_pixel_cover_more_than_it_did_or_shine_past_its_cover() {
        for pixel in [0, rgb(0x406080), rgba(0xFFF0C0, 77), rgba(0x102030, 200)] {
            for light in [0.0, 0.5, 1.0, 1.7, 9.0] {
                for shown in [lit(pixel, light), touched(pixel, MOONLIGHT, 140), touched(pixel, LAVALIGHT, 255)] {
                    let [red, green, blue, alpha] = unpack(shown);
                    assert_eq!(u32::from(alpha), pixel >> 24);
                    assert!(red.max(green).max(blue) <= alpha, "{shown:08X}");
                }
            }
        }
    }

    #[test]
    fn a_pixel_in_its_own_light_is_as_it_was() {
        assert_eq!(lit(rgba(0x8040C0, 128), 1.0), rgba(0x8040C0, 128));
        assert_eq!(touched(rgb(0x8040C0), MOONLIGHT, 0), rgb(0x8040C0));
    }
}
