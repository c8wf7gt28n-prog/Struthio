//! A glint: a point of white light with four rays, as every star, spark and
//! flash of the game is drawn.
use super::colour::{WHITE, over, scaled};
use super::plane::length_of;
use super::{Pixel, Surface};

/// A glint whose rays reach so far from its middle, in the colour of its light.
pub fn glint(reach: f32, light: Pixel) -> Surface {
    let side = 2 * (reach.ceil() as usize + 1);
    let mut glint = Surface::new(side, side);
    let half = side as f32 / 2.0;
    for (y, row) in glint.rows_mut().enumerate() {
        for (x, pixel) in row.iter_mut().enumerate() {
            let [x, y] = [x, y].map(|at| (at as f32 + 0.5 - half).abs());
            // A ray grows fainter and thinner towards its end.
            let ray = |along: f32, aside: f32| {
                let left = (1.0 - along / reach).max(0.0);
                left * left * (1.0 - aside / (0.6 + 1.4 * left)).max(0.0)
            };
            let heart =
                (1.3 - length_of([x, y]) / (0.28 * reach)).clamp(0.0, 1.0);
            let shine =
                scaled(light, (ray(x, y).max(ray(y, x)) * 255.0) as u32);
            *pixel = over(shine, scaled(WHITE, (heart * 255.0) as u32));
        }
    }
    glint
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::rgb;
    use crate::gfx::surface::{CLEAR, unpack};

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
