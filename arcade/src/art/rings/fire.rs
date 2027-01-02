//! The pictures of a ring of fire. The ring is the one of the painting on the
//! box: a band of light with two lines of white fire running round it opposite
//! ways, stars where the fire is hottest, and nothing in the middle but the
//! dark. Round it are its halo, the shockwaves it comes and goes in, and its
//! sparks.
//!
//! Every distance is in pixels from the middle of a picture. A shock and a
//! spark are painted at several sizes, and measured as if the one were 96 pixels
//! across and the other 15.
use super::BAND_STEPS;
use crate::gfx::colour::{dimmed, mix, of_255, over, rgb};
use crate::gfx::{Pixel, Surface, ease};
use std::f32::consts::{FRAC_PI_4, TAU};

/// The paints of a ring, from the dark that it stands in to its fire.
pub struct Flame {
    void: Pixel,
    shadow: Pixel,
    aura: Pixel,
    outer: Pixel,
    inner: Pixel,
    fire: Pixel,
    /// How brightly the fire burns, of 1.
    heat: f32,
}

pub const CYAN: Flame = Flame {
    void: rgb(0x020814),
    shadow: rgb(0x043A78),
    aura: rgb(0x0A8CF8),
    outer: rgb(0x08AEF4),
    inner: rgb(0x30E4FC),
    fire: rgb(0xE8FFFF),
    heat: 1.0,
};

pub const GOLD: Flame = Flame {
    void: rgb(0x100602),
    shadow: rgb(0x6C2404),
    aura: rgb(0xF06A08),
    outer: rgb(0xFF8410),
    inner: rgb(0xFFD83C),
    fire: rgb(0xFFFBE0),
    heat: 1.0,
};

/// A ring that cannot be taken yet is the same metal, all but cold.
pub const LOCKED: Flame = Flame {
    shadow: rgb(0x04102C),
    outer: rgb(0x103C74),
    inner: rgb(0x1C5C8C),
    fire: rgb(0x3C88B4),
    heat: 0.35,
    ..CYAN
};

pub const BAND_ACROSS: usize = 72;
/// How far from the middle the two lines of fire run.
const FIRE: f32 = 27.6;
const OUTER_FIRE: f32 = 31.4;
/// The fire brightens this many times round the band, so an eighth of a turn
/// brings it back to itself.
const SEGMENTS: f32 = 8.0;
const SEGMENT: f32 = TAU / SEGMENTS;

/// The band of a ring at one step of its turn.
pub fn paint_band(flame: &Flame, step: usize) -> Surface {
    let turn = (step as f32 / BAND_STEPS as f32) * SEGMENT;
    Surface::painted_from_the_middle(BAND_ACROSS, |[x, y]| {
        let (away, angle) = (x.hypot(y), y.atan2(x));
        let shadow = dimmed(flame.shadow, hoop(21.8, 35.6, away) * 0.9);
        let band = hoop(23.2, 34.4, away);
        let outwards = of_255(ease(24.0, 34.0, away));
        let metal = mix(flame.inner, flame.outer, outwards);
        let mut pixel = over(shadow, dimmed(metal, band));

        let mut burn = |light: f32| {
            pixel = over(pixel, dimmed(flame.fire, light * flame.heat));
        };
        burn(band * bell(away, FIRE, 2.0) * 0.45);
        let brighter = (0.5 + 0.5 * (SEGMENTS * (angle - turn)).cos()).powi(2);
        burn(bell(away, FIRE, 0.75) * (0.55 + 0.45 * brighter));
        let dash = ease(-0.2, 0.7, (SEGMENTS * (angle + turn)).cos());
        burn(bell(away, OUTER_FIRE, 0.6) * dash * 0.8);

        // A star stands on the fire wherever it is brightest. It flares as it
        // passes the upper left and the lower right, where the light of the
        // moon would catch it.
        let star = turn + ((angle - turn) / SEGMENT).round() * SEGMENT;
        let reach = 3.0 + 3.0 * (star - FRAC_PI_4).cos().powi(2);
        let [x, y] = [x - star.cos() * FIRE, y - star.sin() * FIRE];
        burn(rays([x, y], reach, 1.2).max(ease(2.0, 0.3, x.hypot(y))));
        pixel
    })
}

/// 1 at `middle`, falling away to either side of it.
fn bell(x: f32, middle: f32, width: f32) -> f32 {
    (-((x - middle) / width).powi(2)).exp()
}

/// How much there is of a hoop so far away from the middle: all of it between
/// `from` and `to`, but for a soft pixel at either edge.
fn hoop(from: f32, to: f32, away: f32) -> f32 {
    ease(from, from + 1.0, away) * ease(to, to - 1.0, away)
}

/// How bright the four rays of a star are at a point given from its middle:
/// full at the middle, and gone at the end of their reach or at half their
/// thickness to either side.
fn rays([x, y]: [f32; 2], reach: f32, half: f32) -> f32 {
    let ray = |along: f32, beside: f32| {
        ease(reach, 0.0, along) * ease(half, 0.3, beside)
    };
    let (across, down) = (x.abs(), y.abs());
    ray(across, down).max(ray(down, across))
}

pub const HALO_ACROSS: usize = 96;

/// The halo behind a ring: the dark that its middle opens on, and the light the
/// band sheds, farther outwards than inwards. `strength` is 0 to 1, and its
/// root brings the steps of a breath closer together.
pub fn paint_halo(flame: &Flame, strength: f32) -> Surface {
    Surface::painted_from_the_middle(HALO_ACROSS, |[x, y]| {
        let away = x.hypot(y);
        let edge = ease(48.0, 40.0, away);
        let dark = (-(away / 25.0).powi(4)).exp() * 0.55;
        let reach = if away < 29.0 { 5.5 } else { 9.5 };
        let light = bell(away, 29.0, reach) * strength.sqrt();
        over(dimmed(flame.void, dark * edge), dimmed(flame.aura, light * edge))
    })
}

/// The shockwave: one thin bright circle at the very edge of its picture, hot
/// at its middle. It is painted `across` pixels wide and high, and `strength`
/// is 0 to 1.
pub fn paint_shock(flame: &Flame, across: usize, strength: f32) -> Surface {
    let scale = 96.0 / across as f32;
    Surface::painted_from_the_middle(across, |[x, y]| {
        let away = x.hypot(y) * scale;
        let wave = ease(40.5, 43.5, away) * ease(47.5, 45.8, away) * 0.75;
        let heart = hoop(43.4, 46.4, away);
        let [wave, heart] = [(flame.inner, wave), (flame.fire, heart)]
            .map(|(paint, light)| dimmed(paint, light * strength));
        over(wave, heart)
    })
}

/// A spark: a star with four rays, white where it is brightest, painted
/// `across` pixels wide and high. `reach` is how far its rays reach.
pub fn paint_spark(flame: &Flame, across: usize, reach: f32) -> Surface {
    let scale = 15.0 / across as f32;
    Surface::painted_from_the_middle(across, |at| {
        let [x, y] = at.map(|side| side * scale);
        let heart = ease(reach * 0.45, 0.0, x.hypot(y)) * 0.8;
        let light = rays([x, y], reach, 1.3).max(heart);
        let white = of_255(ease(0.5, 1.0, light));
        dimmed(mix(flame.inner, flame.fire, white), light)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::unpack;

    const RINGS: [Flame; 2] = [CYAN, GOLD];

    /// How bright and how covered the band is at a distance from its middle,
    /// straight to the right of it.
    fn along_the_band(picture: &Surface, from_middle: usize) -> [u8; 4] {
        unpack(picture.at(BAND_ACROSS / 2 + from_middle, BAND_ACROSS / 2))
    }

    #[test]
    fn the_middle_is_open_and_the_fire_is_nearly_white() {
        for band in RINGS.map(|flame| paint_band(&flame, 0)) {
            assert_eq!(along_the_band(&band, 0), [0; 4]);
            assert_eq!(along_the_band(&band, 18), [0; 4]);
            assert!(
                along_the_band(&band, 27)[..3]
                    .iter()
                    .all(|channel| *channel > 215),
                "{band:?}"
            );
        }
    }

    #[test]
    fn the_band_runs_from_its_own_bright_to_its_own_deep_colour() {
        let [azure, gold] = RINGS.map(|flame| paint_band(&flame, 5));
        let ([red, _, blue, _], [warm, _, cold, _]) =
            (along_the_band(&azure, 33), along_the_band(&gold, 33));
        assert!(
            blue > red + 100 && warm > cold + 100,
            "{red} {blue}, {warm} {cold}"
        );
    }

    #[test]
    fn an_eighth_of_a_turn_brings_the_band_back_to_itself() {
        for flame in RINGS {
            let (first, last) =
                (paint_band(&flame, 0), paint_band(&flame, BAND_STEPS));
            let apart = |(a, b): (&u32, &u32)| {
                unpack(*a)
                    .iter()
                    .zip(unpack(*b))
                    .map(|(a, b)| a.abs_diff(b))
                    .max()
            };
            assert!(
                first.pixels().iter().zip(last.pixels()).map(apart).max()
                    <= Some(Some(1))
            );
            assert!(first != paint_band(&flame, 1), "and until then it turns");
        }
    }

    #[test]
    fn a_locked_ring_is_far_darker_than_a_live_one() {
        let light_of = |flame: Flame| -> u64 {
            let band = paint_band(&flame, 0);
            band.pixels()
                .iter()
                .flat_map(|pixel| unpack(*pixel)[..3].to_vec())
                .map(u64::from)
                .sum()
        };
        assert!(light_of(LOCKED) * 3 < light_of(CYAN) * 2);
    }

    #[test]
    fn a_stronger_halo_sheds_more_light_and_none_reaches_past_its_picture() {
        let [faint, strong] =
            [0.34, 0.78].map(|strength| paint_halo(&CYAN, strength));
        let blue = |halo: &Surface| {
            unpack(halo.at(HALO_ACROSS / 2 + 38, HALO_ACROSS / 2))[2]
        };
        assert!(blue(&strong) > blue(&faint) + 20);
        assert!((0..HALO_ACROSS).all(
            |x| strong.at(x, 0) == 0 && strong.at(x, HALO_ACROSS - 1) == 0
        ));
    }
}
