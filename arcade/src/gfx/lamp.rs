//! Two lights painted as pictures, to be made once and stamped wherever they are
//! wanted. A light that is never the same size twice is drawn by `light`.
use super::colour::{WHITE, over, scaled};
use super::plane::length_of;
use super::{Pixel, Surface};

/// A soft round light, `2 * radius` pixels across: white at its centre and
/// fading to nothing at its rim. Stamp it with `Stamp::LIGHT`, tinted to
/// colour it.
pub fn soft_light(radius: usize) -> Surface {
    Surface::painted_from_the_middle(2 * radius, |from_the_middle| {
        let near = (1.0 - length_of(from_the_middle) / radius as f32).max(0.0);
        // Squared, so the light gathers at the centre and its rim is faint.
        scaled(WHITE, (near * near * 255.0).round() as u32)
    })
}

/// A glint: a point of white light with four rays, as every star, spark and
/// flash of the game is drawn. Its rays reach so far from its middle, in the
/// colour of its light.
pub fn glint(reach: f32, light: Pixel) -> Surface {
    // A ray grows fainter and thinner towards its end.
    let ray = |along: f32, aside: f32| {
        let left = (1.0 - along / reach).max(0.0);
        left * left * (1.0 - aside / (0.6 + 1.4 * left)).max(0.0)
    };
    let side = 2 * (reach.ceil() as usize + 1);
    Surface::painted_from_the_middle(side, |from_the_middle| {
        let [x, y] = from_the_middle.map(f32::abs);
        let heart = (1.3 - length_of([x, y]) / (0.28 * reach)).clamp(0.0, 1.0);
        let shine = scaled(light, (ray(x, y).max(ray(y, x)) * 255.0) as u32);
        over(shine, scaled(WHITE, (heart * 255.0) as u32))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{CLEAR, rgb, unpack};

    #[test]
    fn a_glow_is_brightest_in_the_middle_and_gone_at_the_rim() {
        let glow = soft_light(16);
        assert!(unpack(glow.at(16, 16))[3] > 220);
        assert!(unpack(glow.at(8, 16))[3] < unpack(glow.at(12, 16))[3]);
        assert_eq!([glow.at(0, 0), glow.at(31, 16) >> 24], [0, 0]);
    }

    #[test]
    fn a_glint_is_white_at_heart_and_fades_along_its_rays() {
        let glint = glint(9.0, rgb(0x48B8FF));
        let middle = glint.width() / 2;
        assert_eq!(glint.at(middle, middle), WHITE);
        let along: Vec<u8> = (middle + 2..middle + 9)
            .map(|x| unpack(glint.at(x, middle))[3])
            .collect();
        assert!(
            along.is_sorted_by(|near, far| near >= far)
                && along[0] > 80
                && along[6] < 12,
            "{along:?}"
        );
        assert_eq!(glint.at(middle + 5, middle + 5), CLEAR);
    }

    #[test]
    fn no_light_of_a_glint_is_brighter_than_it_is_there() {
        for reach in [2.0, 3.5, 7.2, 24.0] {
            let glint = glint(reach, rgb(0xFFE0A0));
            let possible = |pixel: &Pixel| {
                unpack(*pixel)
                    .iter()
                    .all(|channel| *channel <= unpack(*pixel)[3])
            };
            assert!(glint.pixels().iter().all(possible), "{reach}");
        }
    }
}
