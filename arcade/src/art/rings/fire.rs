//! A ring as the game shows it, which is the ring of the painting on the box: a
//! band of light with two lines of white fire running round it opposite ways,
//! stars where the fire is hottest, and nothing in the middle but the dark.
//!
//! Its pictures are as large as the old game's, whose painters are in
//! `pictures`: a band 72 pixels across, a halo 96.
use super::paint::*;
use super::pictures::{BAND_ACROSS, HALO_ACROSS, Tone};
use super::{BAND_STEPS, RingKind};
use crate::gfx::Surface;
use std::f64::consts::{FRAC_PI_4, TAU};
use std::ops::Range;

/// The colours of a ring's light, from the dark that it stands in to its fire.
pub struct Light {
    void: Colour,
    shadow: Colour,
    aura: Colour,
    outer: Colour,
    inner: Colour,
    fire: Colour,
    /// How brightly the fire burns, of 1.
    heat: f64,
}

impl Light {
    /// A ring that is there to be taken.
    pub const fn live(kind: RingKind) -> Light {
        match kind {
            RingKind::Cyan => Light {
                void: colour(0x020814),
                shadow: colour(0x043A78),
                aura: colour(0x0A8CF8),
                outer: colour(0x08AEF4),
                inner: colour(0x30E4FC),
                fire: colour(0xE8FFFF),
                heat: 1.0,
            },
            RingKind::Gold => Light {
                void: colour(0x100602),
                shadow: colour(0x6C2404),
                aura: colour(0xF06A08),
                outer: colour(0xFF8410),
                inner: colour(0xFFD83C),
                fire: colour(0xFFFBE0),
                heat: 1.0,
            },
        }
    }

    /// A ring that cannot be taken yet: the same metal, all but cold.
    pub const fn locked(kind: RingKind) -> Light {
        let (shadow, outer, inner, fire) = match kind {
            RingKind::Cyan => (0x04102C, 0x103C74, 0x1C5C8C, 0x3C88B4),
            RingKind::Gold => (0x2A1206, 0x6A3A10, 0x8A5A20, 0xB88438),
        };
        Light {
            shadow: colour(shadow),
            outer: colour(outer),
            inner: colour(inner),
            fire: colour(fire),
            heat: 0.35,
            ..Light::live(kind)
        }
    }

    /// What the ring's sparks and shockwaves are painted in.
    pub const fn tone(&self) -> Tone {
        Tone {
            deep: self.shadow,
            main: self.outer,
            light: self.inner,
            core: self.fire,
        }
    }
}

/// The fire brightens this many times round the band, so an eighth of a turn
/// brings it back to itself.
const SEGMENTS: f64 = 8.0;
/// The band and all that burns on it lie this far from the middle.
const BAND: Range<f64> = 21.0..36.5;
/// How far from the middle the two lines of fire run.
const FIRE: f64 = 27.6;
const OUTER_FIRE: f64 = 31.4;
/// Stars flare as they pass the upper left and the lower right, where the light
/// of the moon would catch them.
const FLARING: f64 = FRAC_PI_4;

/// 1 at `middle`, falling away to either side of it.
fn bell(x: f64, middle: f64, width: f64) -> f64 {
    (-((x - middle) / width).powi(2)).exp()
}

/// The band of a ring at one step of its turn.
pub fn paint_band(light: &Light, step: usize) -> Surface {
    let (mut canvas, middle) = Canvas::square(BAND_ACROSS);
    let turn = (step as f64 / BAND_STEPS as f64) * (TAU / SEGMENTS);
    let stars = stars(turn);
    for (x, y, right, down) in canvas.pixel_centres() {
        let (dx, dy) = (right - middle, down - middle);
        let (d, angle) = (dx.hypot(dy), dy.atan2(dx));
        if !BAND.contains(&d) {
            continue;
        }
        canvas.lay(
            x,
            y,
            light.shadow,
            smooth(35.6, 34.6, d) * smooth(21.8, 22.8, d) * 0.9,
        );
        let band = smooth(34.4, 33.4, d) * smooth(23.2, 24.2, d);
        canvas.lay(
            x,
            y,
            mix(light.inner, light.outer, smooth(24.0, 34.0, d)),
            band,
        );

        let mut burn =
            |strength: f64| canvas.lay(x, y, light.fire, strength * light.heat);
        burn(band * bell(d, FIRE, 2.0) * 0.45);
        let brighter = (0.5 + 0.5 * (SEGMENTS * (angle - turn)).cos()).powi(2);
        burn(bell(d, FIRE, 0.75) * (0.55 + 0.45 * brighter));
        let dash = smooth(-0.2, 0.7, (SEGMENTS * (angle + turn)).cos());
        burn(bell(d, OUTER_FIRE, 0.6) * dash * 0.8);
        burn(
            stars
                .iter()
                .map(|star| star.brightness(dx, dy))
                .fold(0.0, f64::max),
        );
    }
    canvas.into_surface()
}

/// A star on the fire: where it is from the middle of the ring, and how long
/// its arms are.
struct Star {
    at: [f64; 2],
    arm: f64,
}

/// The stars where the main line of fire is brightest, at a turn of the band.
fn stars(turn: f64) -> [Star; SEGMENTS as usize] {
    std::array::from_fn(|star| {
        let angle = turn + star as f64 * (TAU / SEGMENTS);
        Star {
            at: [angle.cos() * FIRE, angle.sin() * FIRE],
            arm: 3.0 + 3.0 * (angle - FLARING).cos().powi(2),
        }
    })
}

impl Star {
    /// How bright it is at a point given from the middle of the ring, 0 to 1.
    fn brightness(&self, dx: f64, dy: f64) -> f64 {
        let (across, down) = ((dx - self.at[0]).abs(), (dy - self.at[1]).abs());
        if across.max(down) >= self.arm {
            return 0.0;
        }
        let ray = |along: f64, aside: f64| {
            smooth(self.arm, 0.0, along) * smooth(1.2, 0.3, aside)
        };
        ray(across, down).max(ray(down, across)).max(smooth(
            2.0,
            0.3,
            across.hypot(down),
        ))
    }
}

/// The halo behind a ring: the dark that its middle opens on, and the light the
/// band sheds, farther outwards than inwards. `strength` is 0 to 1.
pub fn paint_halo(light: &Light, strength: f64) -> Surface {
    let (mut canvas, middle) = Canvas::square(HALO_ACROSS);
    for (x, y, right, down) in canvas.pixel_centres() {
        let d = (right - middle).hypot(down - middle);
        let edge = smooth(48.0, 40.0, d);
        canvas.lay(x, y, light.void, (-(d / 25.0).powi(4)).exp() * 0.55 * edge);
        let reach = if d < 29.0 { 5.5 } else { 9.5 };
        canvas.lay(
            x,
            y,
            light.aura,
            bell(d, 29.0, reach) * strength.sqrt() * edge,
        );
    }
    canvas.into_surface()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::surface::unpack;

    const KINDS: [RingKind; 2] = RingKind::ALL;

    /// How bright and how covered the band is at a distance from its middle,
    /// straight to the right of it.
    fn along_the_band(picture: &Surface, from_middle: usize) -> [u8; 4] {
        unpack(picture.at(BAND_ACROSS / 2 + from_middle, BAND_ACROSS / 2))
    }

    #[test]
    fn the_middle_is_open_and_the_fire_is_nearly_white() {
        for band in KINDS.map(|kind| paint_band(&Light::live(kind), 0)) {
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
        let [azure, gold] = KINDS.map(|kind| paint_band(&Light::live(kind), 5));
        let ([red, _, blue, _], [warm, _, cold, _]) =
            (along_the_band(&azure, 33), along_the_band(&gold, 33));
        assert!(
            blue > red + 100 && warm > cold + 100,
            "{red} {blue}, {warm} {cold}"
        );
    }

    #[test]
    fn an_eighth_of_a_turn_brings_the_band_back_to_itself() {
        for light in KINDS.map(Light::live) {
            let (first, last) =
                (paint_band(&light, 0), paint_band(&light, BAND_STEPS));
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
            assert!(first != paint_band(&light, 1), "and until then it turns");
        }
    }

    #[test]
    fn a_locked_ring_is_far_darker_than_a_live_one() {
        let light_of = |light: Light| -> u64 {
            let band = paint_band(&light, 0);
            band.pixels()
                .iter()
                .flat_map(|pixel| unpack(*pixel)[..3].to_vec())
                .map(u64::from)
                .sum()
        };
        for kind in KINDS {
            assert!(
                light_of(Light::locked(kind)) * 3
                    < light_of(Light::live(kind)) * 2,
                "{kind:?}"
            );
        }
    }

    #[test]
    fn a_stronger_halo_sheds_more_light_and_none_reaches_past_its_picture() {
        let light = Light::live(RingKind::Cyan);
        let [faint, strong] =
            [0.34, 0.78].map(|strength| paint_halo(&light, strength));
        let blue = |halo: &Surface| {
            unpack(halo.at(HALO_ACROSS / 2 + 38, HALO_ACROSS / 2))[2]
        };
        assert!(blue(&strong) > blue(&faint) + 20);
        assert!((0..HALO_ACROSS).all(
            |x| strong.at(x, 0) == 0 && strong.at(x, HALO_ACROSS - 1) == 0
        ));
    }
}
