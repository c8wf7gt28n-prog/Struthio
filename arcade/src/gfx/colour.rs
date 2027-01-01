//! Colours, and the arithmetic of mixing them. Every pixel is premultiplied:
//! its colour is already scaled by its alpha, which is what makes laying one
//! over another a multiply and an add.
use super::surface::{Pixel, pack, premultiply};

pub const WHITE: Pixel = 0xFFFF_FFFF;
pub const BLACK: Pixel = 0xFF00_0000;

/// The red and blue channels, or green and alpha once shifted down a byte:
/// two channels with a spare byte above each, so one multiply scales both.
pub(crate) const PAIR: u32 = 0x00FF_00FF;
const HALF: u32 = 0x0080_0080;

/// A solid colour, written `0xRRGGBB` as colours are everywhere else.
pub const fn rgb(hex: u32) -> Pixel {
    pack((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, 255)
}

/// The colour `0xRRGGBB` at an opacity of 0 to 255.
pub const fn rgba(hex: u32, alpha: u8) -> Pixel {
    premultiply((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, alpha)
}

/// Every channel of a pixel multiplied by `by / 255` and rounded: `by` is 0 to
/// 255.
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
pub const fn lit(under: Pixel, light: Pixel) -> Pixel {
    let low = (under & PAIR) + (light & PAIR);
    let high = ((under >> 8) & PAIR) + ((light >> 8) & PAIR);
    stopped(low) | stopped(high) << 8
}

/// A pair of channels, each brought back to full if a sum took it past.
#[inline]
pub(crate) const fn stopped(pair: u32) -> u32 {
    let past = (pair >> 8) & 0x0001_0001;
    (pair | (past * 0xFF)) & PAIR
}

/// Each channel of `pixel` multiplied by the same channel of `by`: white
/// changes nothing, a colour tints, and a low alpha fades.
#[inline]
pub const fn tinted(pixel: Pixel, by: Pixel) -> Pixel {
    const fn channel(pixel: Pixel, by: Pixel, at: u32) -> Pixel {
        let product = (pixel >> at & 0xFF) * (by >> at & 0xFF) + 128;
        // Divided by 255 and rounded, as `scaled` does it: the compiler can do
        // this four pixels at a time.
        ((product + (product >> 8)) >> 8) << at
    }
    channel(pixel, by, 0)
        | channel(pixel, by, 8)
        | channel(pixel, by, 16)
        | channel(pixel, by, 24)
}

/// A colour between two: `from` at 0, `to` at 255.
pub const fn mix(from: Pixel, to: Pixel, along: u32) -> Pixel {
    scaled(from, 255 - along) + scaled(to, along)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::surface::unpack;

    /// A spread of channel values that includes both ends.
    const STEPS: [u8; 9] = [0, 1, 2, 63, 127, 128, 200, 254, 255];

    fn nearly(a: Pixel, b: [f64; 4], what: &str) {
        for (got, want) in unpack(a).into_iter().zip(b) {
            assert!(
                (f64::from(got) - want).abs() <= 1.0,
                "{what}: {:?} is not {b:?}",
                unpack(a)
            );
        }
    }

    #[test]
    fn scaling_is_exact_division_by_255() {
        for channel in 0..=255u32 {
            for by in 0..=255u32 {
                let want = (channel * by + 127) / 255;
                let pixel =
                    pack(channel as u8, 0, channel as u8, channel as u8);
                assert_eq!(
                    unpack(scaled(pixel, by)),
                    [want as u8, 0, want as u8, want as u8],
                    "{channel} by {by}"
                );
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
                    let through = 1.0 - f64::from(alpha) / 255.0;
                    let [r, g, b, a] = unpack(pixel).map(f64::from);
                    let [ur, ug, ub, ua] = unpack(under).map(f64::from);
                    nearly(
                        over(under, pixel),
                        [
                            r + ur * through,
                            g + ug * through,
                            b + ub * through,
                            a + ua * through,
                        ],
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
        for (under, light) in every_two_bytes() {
            let sum = under.saturating_add(light);
            assert_eq!(
                unpack(lit(
                    pack(under, light, 0, under),
                    pack(light, under, 7, light)
                )),
                [sum, sum, 7, sum]
            );
        }
    }

    #[test]
    fn tinting_is_exact_division_by_255() {
        for (channel, by) in every_two_bytes() {
            let want = ((u32::from(channel) * u32::from(by) + 127) / 255) as u8;
            let tint = pack(by, 255, by, by);
            assert_eq!(
                unpack(tinted(pack(channel, channel, 0, channel), tint)),
                [want, channel, 0, want]
            );
        }
    }

    fn every_two_bytes() -> impl Iterator<Item = (u8, u8)> {
        (0..=255).flat_map(|one| (0..=255).map(move |other| (one, other)))
    }

    #[test]
    fn white_tints_nothing_and_grey_fades() {
        let pixel = rgba(0xC08040, 200);
        assert_eq!(tinted(pixel, WHITE), pixel);
        assert_eq!(tinted(pixel, scaled(WHITE, 128)), scaled(pixel, 128));
        assert_eq!(
            unpack(tinted(rgb(0xFFFFFF), rgb(0x40D6E8))),
            [0x40, 0xD6, 0xE8, 255]
        );
    }

    #[test]
    fn a_mix_runs_from_one_colour_to_the_other() {
        let (a, b) = (rgb(0x000000), rgb(0xFFFFFF));
        assert_eq!(mix(a, b, 0), a);
        assert_eq!(mix(a, b, 255), b);
        assert_eq!(mix(a, b, 128), rgb(0x808080));
        for along in 0..=255 {
            assert_eq!(
                mix(b, b, along),
                b,
                "a colour mixed with itself is itself"
            );
        }
    }
}
