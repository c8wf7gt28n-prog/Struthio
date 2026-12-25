//! Light: the few sums the backdrop does to a pixel, done to all its channels
//! at once. A pixel's red and blue sit in one word with a spare byte above
//! each, and its green and alpha in another, so one multiplication serves two
//! channels and nothing spills from one into the next.
use crate::gfx::Pixel;
use crate::gfx::surface::{pack, unpack};

/// Every other byte of a pixel: room for two channels and their overflow.
const PAIR: u32 = 0x00ff_00ff;
/// Half a step in each channel of a pair, to round a division by 255.
const HALF: u32 = 0x0080_0080;

/// The whole of a glow, in the 256ths that `lift` and `dim` count in.
pub(super) const FULL_GAIN: u32 = 256;

/// A glow fainter than this in every channel, in steps of 255, cannot be
/// seen even at its brightest, and is not worth a sum every frame.
const FAINTEST_GLOW: u8 = 4;

/// The light a point adds at its brightest: `share` of a colour, as a pixel
/// of colour and no cover for `lift` and `dim`. A glow too faint to see is 0,
/// no glow at all.
pub(super) fn glow_of(colour: [u8; 3], share: f32) -> Pixel {
    let [red, green, blue] = colour.map(|channel| (channel as f32 * share).round().min(255.0) as u8);
    if red.max(green).max(blue) < FAINTEST_GLOW { 0 } else { pack(red, green, blue, 0) }
}

/// A painted, see-through pixel over a solid one.
pub(super) fn over(top: Pixel, under: Pixel) -> Pixel {
    let keep = 255 - (top >> 24);
    let red_blue = (under & PAIR) * keep + HALF;
    let red_blue = ((red_blue + ((red_blue >> 8) & PAIR)) >> 8) & PAIR;
    let green_alpha = ((under >> 8) & PAIR) * keep + HALF;
    let green_alpha = (green_alpha + ((green_alpha >> 8) & PAIR)) & !PAIR;
    top.wrapping_add(red_blue | green_alpha)
}

/// A solid pixel with `gain` 256ths of a glow added, each channel stopping at white.
pub(super) fn lift(pixel: Pixel, glow: Pixel, gain: u32) -> Pixel {
    let red_blue = (pixel & PAIR) + ((((glow & PAIR) * gain) >> 8) & PAIR);
    let green_alpha = ((pixel >> 8) & PAIR) + (((((glow >> 8) & PAIR) * gain) >> 8) & PAIR);
    whitened(red_blue) | whitened(green_alpha) << 8
}

/// A solid pixel with `gain` 256ths of a glow taken away. The glow must be
/// no brighter than the pixel in any channel.
pub(super) fn dim(pixel: Pixel, glow: Pixel, gain: u32) -> Pixel {
    let red_blue = (pixel & PAIR) - ((((glow & PAIR) * gain) >> 8) & PAIR);
    let green_alpha = ((pixel >> 8) & PAIR) - (((((glow >> 8) & PAIR) * gain) >> 8) & PAIR);
    red_blue | green_alpha << 8
}

/// A solid pixel with its light multiplied by `gain` 256ths, stopping at white.
pub(super) fn scaled(pixel: Pixel, gain: u32) -> Pixel {
    let [red, green, blue, _] = unpack(pixel).map(|channel| ((channel as u32 * gain) >> 8).min(255) as u8);
    pack(red, green, blue, 255)
}

/// A solid pixel with light added, each channel stopping at white.
pub(super) fn lit(pixel: Pixel, light: [u8; 3]) -> Pixel {
    let [red, green, blue, _] = unpack(pixel);
    pack(red.saturating_add(light[0]), green.saturating_add(light[1]), blue.saturating_add(light[2]), 255)
}

/// Each channel of a pair that ran past 255 pulled back to it.
fn whitened(pair: u32) -> u32 {
    (pair | (((pair >> 8) & 0x0001_0001) * 0xff)) & PAIR
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::surface::{opaque, premultiply};

    #[test]
    fn over_agrees_with_the_sum_done_a_channel_at_a_time() {
        for (top, under) in
            [([200, 100, 50, 128], [10, 250, 90]), ([0, 0, 0, 0], [1, 2, 3]), ([9, 8, 7, 255], [255, 255, 255])]
        {
            let painted = premultiply(top[0], top[1], top[2], top[3]);
            let keep = 255 - top[3] as u32;
            let expected: Vec<u8> = (0..3)
                .map(|channel| unpack(painted)[channel] + ((under[channel] as u32 * keep + 127) / 255) as u8)
                .collect();
            let mixed = unpack(over(painted, opaque(under[0], under[1], under[2])));
            assert_eq!(&mixed[..3], &expected[..]);
            assert_eq!(mixed[3], 255, "the result is solid");
        }
    }

    #[test]
    fn lift_adds_a_share_of_the_glow_and_stops_at_white() {
        let glow = glow_of([100, 200, 40], 1.0);
        assert_eq!(lift(opaque(10, 20, 30), glow, 0), opaque(10, 20, 30));
        assert_eq!(lift(opaque(10, 20, 30), glow, 128), opaque(60, 120, 50));
        assert_eq!(lift(opaque(200, 100, 250), glow, FULL_GAIN), opaque(255, 255, 255));
    }

    #[test]
    fn dim_takes_a_share_of_the_glow_away() {
        let glow = glow_of([100, 200, 40], 1.0);
        assert_eq!(dim(opaque(100, 200, 40), glow, 64), opaque(75, 150, 30));
        assert_eq!(dim(opaque(100, 200, 40), glow, FULL_GAIN), opaque(0, 0, 0));
    }

    #[test]
    fn scaled_light_stops_at_white() {
        assert_eq!(scaled(opaque(100, 200, 40), 128), opaque(50, 100, 20));
        assert_eq!(scaled(opaque(100, 200, 40), 512), opaque(200, 255, 80));
    }
}
