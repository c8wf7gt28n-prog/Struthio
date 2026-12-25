//! The look: what the old game did to every frame on the graphics card once
//! it was drawn (lift the exposure, roll off the whites, pull the cyans back
//! to a slate blue), done here to each colour of the art once, as it loads.
//! A frame then needs no finishing pass at all.
use crate::gfx::Pixel;
use crate::gfx::surface::{pack, unpack};

/// Which colours loaded art has.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Look {
    /// As the old game drew them before its finishing pass: what its code,
    /// and so every comparison with it, knows.
    #[default]
    Painted,
    /// As the game shows them.
    Shown,
}

/// How far the old finishing pass lifted every colour.
const EXPOSURE: f32 = 1.8;
/// The brightness that rolls off to pure white.
const WHITE: f32 = 1.6;
/// The hue, in degrees, cyans and azures are pulled towards.
const SLATE_HUE: f32 = 218.0;
/// How far towards it they go.
const SLATE_PULL: f32 = 0.85;
/// What the blues lose of their saturation and of their light.
const BLUE_SOFTENING: f32 = 0.30;
const BLUE_DIMMING: f32 = 0.12;
/// What every colour keeps of its saturation.
const VIBRANCE: f32 = 0.94;

impl Look {
    /// A colour in this look; each channel is 0 to 1.
    pub fn of(self, colour: [f32; 3]) -> [f32; 3] {
        match self {
            Look::Painted => colour,
            Look::Shown => graded(colour.map(toned)),
        }
    }

    /// The same for a colour in bytes.
    pub fn of_bytes(self, colour: [u8; 3]) -> [u8; 3] {
        self.of(colour.map(|channel| f32::from(channel) / 255.0)).map(|channel| (channel * 255.0).round() as u8)
    }

    /// The same for a pixel, solid or not.
    pub fn of_pixel(self, pixel: Pixel) -> Pixel {
        let [red, green, blue, alpha] = unpack(pixel);
        if self == Look::Painted || alpha == 0 {
            return pixel;
        }
        let cover = f32::from(alpha);
        let [red, green, blue] = self.of([red, green, blue].map(|channel| (f32::from(channel) / cover).min(1.0)));
        let byte = |channel: f32| (channel * cover).round() as u8;
        pack(byte(red), byte(green), byte(blue), alpha)
    }
}

/// The exposure lifted, and the whites rolled off rather than clipped.
fn toned(channel: f32) -> f32 {
    let lifted = channel * EXPOSURE;
    (lifted * (1.0 + lifted / (WHITE * WHITE)) / (1.0 + lifted)).clamp(0.0, 1.0)
}

/// The arcade grade: cyan and azure soften to slate blue; gold, red and white
/// keep their look and lose only a touch of vibrance.
fn graded([red, green, blue]: [f32; 3]) -> [f32; 3] {
    let brightest = red.max(green).max(blue);
    let spread = brightest - red.min(green).min(blue);
    let hue = if spread <= 0.00001 {
        0.0
    } else if brightest == red {
        ((green - blue) / spread).rem_euclid(6.0) * 60.0
    } else if brightest == green {
        ((blue - red) / spread + 2.0) * 60.0
    } else {
        ((red - green) / spread + 4.0) * 60.0
    };
    let saturation = if brightest > 0.00001 { spread / brightest } else { 0.0 };
    let blueness =
        smoothstep(160.0, 178.0, hue) * (1.0 - smoothstep(228.0, 245.0, hue)) * smoothstep(0.10, 0.25, saturation);
    let hue = hue + (SLATE_HUE - hue) * blueness * SLATE_PULL;
    let saturation = saturation * (1.0 - BLUE_SOFTENING * blueness) * VIBRANCE;
    let light = brightest * (1.0 - BLUE_DIMMING * blueness);
    [5.0, 3.0, 1.0].map(|offset| {
        let sector = (offset + hue / 60.0) % 6.0;
        light - light * saturation * sector.min(4.0 - sector).clamp(0.0, 1.0)
    })
}

fn smoothstep(from: f32, to: f32, value: f32) -> f32 {
    let along = ((value - from) / (to - from)).clamp(0.0, 1.0);
    along * along * (3.0 - 2.0 * along)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{rgb, rgba};

    #[test]
    fn painted_colours_are_left_exactly_as_they_are() {
        assert_eq!(Look::Painted.of_bytes([12, 200, 255]), [12, 200, 255]);
        assert_eq!(Look::Painted.of_pixel(rgba(0x40D6E8, 99)), rgba(0x40D6E8, 99));
    }

    #[test]
    fn the_shown_look_lifts_the_darks_and_keeps_black_and_white() {
        assert_eq!(Look::Shown.of_bytes([0, 0, 0]), [0, 0, 0]);
        assert_eq!(Look::Shown.of_bytes([255, 255, 255]), [255, 255, 255]);
        let [grey, ..] = Look::Shown.of_bytes([51, 51, 51]);
        assert!((72..=80).contains(&grey), "a fifth of full light is shown at about three tenths: {grey}");
    }

    #[test]
    fn cyan_is_pulled_to_slate_blue_and_gold_keeps_its_hue() {
        let [red, green, blue] = Look::Shown.of_bytes([40, 200, 220]);
        assert!(
            blue > green && green > red && i32::from(blue) - i32::from(green) > 20,
            "bluer than it was: {red} {green} {blue}"
        );
        let [red, green, blue] = Look::Shown.of_bytes([230, 170, 40]);
        assert!(red > green && green > blue, "still gold: {red} {green} {blue}");
    }

    #[test]
    fn a_clear_pixel_stays_clear_and_a_soft_edge_keeps_its_cover() {
        assert_eq!(Look::Shown.of_pixel(0), 0);
        let edge = Look::Shown.of_pixel(rgba(0x808080, 128));
        assert_eq!(edge >> 24, 128);
        assert!(unpack(edge)[..3].iter().all(|channel| *channel <= 128), "still no brighter than its cover allows");
        assert_eq!(Look::Shown.of_pixel(rgb(0x000000)), rgb(0x000000));
    }
}
