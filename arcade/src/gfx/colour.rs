//! Colours, and the arithmetic of mixing them. Every pixel is premultiplied:
//! its colour is already scaled by its alpha, which is what makes laying one
//! over another a multiply and an add.
use super::surface::{Pixel, pack, premultiply, unpack};

pub const WHITE: Pixel = 0xFFFF_FFFF;
pub const BLACK: Pixel = 0xFF00_0000;

/// The red and blue channels, or green and alpha once shifted down a byte:
/// two channels with a spare byte above each, so one multiply scales both.
const PAIR: u32 = 0x00FF_00FF;
const HALF: u32 = 0x0080_0080;

/// A solid colour, written `0xRRGGBB` as colours are everywhere else.
pub const fn rgb(hex: u32) -> Pixel {
    pack((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255)
}

/// The colour `0xRRGGBB` at an opacity of 0 to 255.
pub const fn rgba(hex: u32, alpha: u8) -> Pixel {
    premultiply((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, alpha)
}

/// Every channel of a pixel multiplied by `by / 255` and rounded: `by` is 0 to 255.
#[inline]
pub const fn scaled(pixel: Pixel, by: u32) -> Pixel {
    let low = (pixel & PAIR) * by + HALF;
    let high = ((pixel >> 8) & PAIR) * by + HALF;
    let low = ((low + ((low >> 8) & PAIR)) >> 8) & PAIR;
    let high = (high + ((high >> 8) & PAIR)) & !PAIR;
    low | high
}

/// `pixel` laid over `under`: all of the pixel, and as much of what is
/// beneath as its alpha lets through.
#[inline]
pub const fn over(under: Pixel, pixel: Pixel) -> Pixel {
    pixel + scaled(under, 255 - (pixel >> 24))
}

/// `light` added to `under`, each channel stopping at full.
#[inline]
pub fn lit(under: Pixel, light: Pixel) -> Pixel {
    let (under, light) = (unpack(under), unpack(light));
    Pixel::from_le_bytes(std::array::from_fn(|channel| under[channel].saturating_add(light[channel])))
}

/// Each channel of `pixel` multiplied by the same channel of `by`: white
/// changes nothing, a colour tints, and a low alpha fades.
#[inline]
pub fn tinted(pixel: Pixel, by: Pixel) -> Pixel {
    let (pixel, by) = (unpack(pixel), unpack(by));
    Pixel::from_le_bytes(std::array::from_fn(|channel| {
        ((pixel[channel] as u32 * by[channel] as u32 + 127) / 255) as u8
    }))
}

/// A colour between two: `from` at 0, `to` at 255.
pub const fn mix(from: Pixel, to: Pixel, along: u32) -> Pixel {
    scaled(from, 255 - along) + scaled(to, along)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A spread of channel values that includes both ends.
    const STEPS: [u8; 9] = [0, 1, 2, 63, 127, 128, 200, 254, 255];

    fn nearly(a: Pixel, b: [f64; 4], what: &str) {
        for (got, want) in unpack(a).into_iter().zip(b) {
            assert!((got as f64 - want).abs() <= 1.0, "{what}: {:?} is not {b:?}", unpack(a));
        }
    }

    #[test]
    fn scaling_is_exact_division_by_255() {
        for channel in 0..=255u32 {
            for by in 0..=255u32 {
                let want = (channel * by + 127) / 255;
                let pixel = pack(channel as u8, 0, channel as u8, channel as u8);
                assert_eq!(unpack(scaled(pixel, by)), [want as u8, 0, want as u8, want as u8], "{channel} by {by}");
            }
        }
    }

    #[test]
    fn laying_over_matches_the_arithmetic_of_real_numbers() {
        for alpha in STEPS {
            for colour in STEPS {
                for beneath in STEPS {
                    let pixel = premultiply(colour, 255 - colour, 40, alpha);
                    let under = pack(beneath, 255 - beneath, 9, 255);
                    let through = 1.0 - alpha as f64 / 255.0;
                    let [r, g, b, a] = unpack(pixel).map(f64::from);
                    let [ur, ug, ub, ua] = unpack(under).map(f64::from);
                    nearly(
                        over(under, pixel),
                        [r + ur * through, g + ug * through, b + ub * through, a + ua * through],
                        "over",
                    );
                }
            }
        }
    }

    #[test]
    fn a_clear_pixel_changes_nothing_and_a_solid_one_replaces() {
        let under = rgb(0x123456);
        assert_eq!(over(under, 0), under);
        assert_eq!(over(under, rgb(0xABCDEF)), rgb(0xABCDEF));
    }

    #[test]
    fn light_stops_at_full_and_never_wraps() {
        assert_eq!(lit(rgb(0xF080FF), rgb(0x208001)), rgb(0xFFFFFF));
        assert_eq!(lit(rgb(0x102030), 0), rgb(0x102030));
    }

    #[test]
    fn white_tints_nothing_and_grey_fades() {
        let pixel = rgba(0xC08040, 200);
        assert_eq!(tinted(pixel, WHITE), pixel);
        assert_eq!(tinted(pixel, scaled(WHITE, 128)), scaled(pixel, 128));
        assert_eq!(unpack(tinted(rgb(0xFFFFFF), rgb(0x40D6E8))), [0x40, 0xD6, 0xE8, 255]);
    }

    #[test]
    fn a_mix_runs_from_one_colour_to_the_other() {
        let (a, b) = (rgb(0x000000), rgb(0xFFFFFF));
        assert_eq!(mix(a, b, 0), a);
        assert_eq!(mix(a, b, 255), b);
        assert_eq!(mix(a, b, 128), rgb(0x808080));
        for along in 0..=255 {
            assert_eq!(mix(b, b, along), b, "a colour mixed with itself is itself");
        }
    }
}
