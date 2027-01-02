//! The look: the light the art is shown in, which is that of the painting on
//! the box. The dark is deep, the crystal azure and the gold on fire.
//!
//! The old game gave its light to every frame, on the graphics card, once the
//! frame was drawn. Here each colour of the art is given it once, as the art
//! loads, and a frame needs no finishing pass at all.
use super::hue::Hue;
use crate::gfx::ease;
use std::sync::LazyLock;

/// The dark deepens by this power...
const CONTRAST: f32 = 1.15;
/// ...all the rest is lifted by this...
const EXPOSURE: f32 = 1.7;
/// ...and rolls off into white, which it reaches at this brightness.
const WHITE_AT: f32 = 1.35;
/// The paintings' blues run from sea green to violet. Shown, they gather round
/// the azure of the box, a hue in degrees, by this share of the way.
const AZURE: f32 = 204.0;
const GATHERING: f32 = 0.55;

/// A colour as the game shows it; each channel is 0 to 1.
pub fn shown(colour: [f32; 3]) -> [f32; 3] {
    gathered(colour.map(lifted))
}

/// The same for a colour in bytes, of which each has its place in the table.
pub fn shown_bytes(colour: [u8; 3]) -> [u8; 3] {
    gathered(colour.map(|channel| LIFTED[usize::from(channel)]))
        .map(|channel| (channel * 255.0 + 0.5) as u8)
}

/// What the light makes of a channel from 0 to 1: a line from one byte of the
/// table to the next.
fn lifted(channel: f32) -> f32 {
    let place = channel * 255.0;
    let byte = place as usize;
    LIFTED[byte] + (LIFTED[byte + 1] - LIFTED[byte]) * (place - byte as f32)
}

/// What the light makes of a channel at every byte, and at one more for the
/// last to lean on. The art is millions of pixels, and a power takes its time.
static LIFTED: LazyLock<[f32; 257]> =
    LazyLock::new(|| std::array::from_fn(|byte| lift(byte as f32 / 255.0)));

/// The dark deepened, the exposure lifted, and the whites rolled off rather
/// than clipped.
fn lift(channel: f32) -> f32 {
    let light = channel.powf(CONTRAST) * EXPOSURE;
    (light * (1.0 + light / (WHITE_AT * WHITE_AT)) / (1.0 + light)).min(1.0)
}

/// Cyan and azure gather round one azure; gold, red, violet and grey are left
/// alone.
fn gathered(colour: [f32; 3]) -> [f32; 3] {
    let hue = Hue::of(colour);
    let blueness = ease(160.0, 178.0, hue.degrees)
        * (1.0 - ease(228.0, 245.0, hue.degrees))
        * ease(0.10, 0.25, hue.saturation);
    if blueness == 0.0 {
        return colour;
    }
    let turn = (AZURE - hue.degrees) * blueness * GATHERING;
    Hue { degrees: hue.degrees + turn, ..hue }.colour()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(colour: [u8; 3]) -> [i32; 3] {
        shown_bytes(colour).map(i32::from)
    }

    #[test]
    fn the_light_lifts_every_grey_and_keeps_black_and_white() {
        assert_eq!((seen([0; 3]), seen([255; 3])), ([0; 3], [255; 3]));
        let greys: Vec<i32> =
            (0..=255).map(|grey| seen([grey; 3])[0]).collect();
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
        let [red, green, blue] = seen([40, 200, 220]);
        assert!(blue > green && green > red, "azure: {red} {green} {blue}");
        assert!(blue - red > 200, "and vivid: {red} {green} {blue}");
        let sea = |hue_of: [i32; 3]| hue_of[2] - hue_of[1];
        assert!(
            sea(seen([0, 200, 200])) > 0 && sea(seen([0, 60, 200])) < 200,
            "from either side of it"
        );
    }

    #[test]
    fn gold_red_and_violet_keep_their_hue() {
        let [red, green, blue] = seen([230, 170, 40]);
        assert!(
            red > green && green > blue + 100,
            "still gold: {red} {green} {blue}"
        );
        let [red, green, blue] = seen([200, 20, 30]);
        assert!(
            red > 200 && green < 40 && blue < 50,
            "still crimson: {red} {green} {blue}"
        );
        let [red, green, blue] = seen([120, 40, 200]);
        assert!(
            blue > red && red > green + 60,
            "still violet: {red} {green} {blue}"
        );
    }
}
