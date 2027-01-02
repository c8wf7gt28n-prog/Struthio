//! The small signs: a hoop for a ring, a cross for a fall, and the button to
//! pause with.
use super::medal::{EDGE, Medal, band, facing_the_light};
use crate::gfx::colour::{WHITE, mix, of_255, scaled};
use crate::gfx::{Pixel, Point, Rect, Surface};
use std::f32::consts::FRAC_1_SQRT_2;

/// The hoop that stands for a ring of the tower: from its middle to the middle
/// of its band, and half the breadth of that.
pub(super) const SMALL_RING: [f32; 2] = [6.6, 1.9];
/// Half the breadth of an arm of a cross.
const ARM_HALF: f32 = 1.9;
/// How far the button to pause with reaches, the line around it, and its two
/// bars.
const BUTTON: i32 = 23;
const BUTTON_LINE: [f32; 2] = [21.0, 1.5];
const BARS: [Rect; 2] = [Rect::new(15, 14, 6, 18), Rect::new(25, 14, 6, 18)];

/// A hoop, whose inks run from the light on it to its shade.
pub(super) fn hoop(
    [radius, half]: [f32; 2],
    [bright, plain, shaded]: [Pixel; 3],
) -> Surface {
    let mut hoop = Medal::round(radius + half + EDGE);
    hoop.paint_edged(hoop.whole(), band(radius, half), |at| {
        let lit = facing_the_light(at);
        let most = if lit > 0.0 { bright } else { shaded };
        mix(plain, most, of_255(lit.abs()))
    });
    hoop.picture
}

/// A cross whose arms reach so far from its middle.
pub(super) fn cross(reach: f32, ink: Pixel) -> Surface {
    let mut cross = Medal::round(reach + EDGE);
    let outside = |[x, y]: Point| {
        // How far from each of the two lines that the arms lie along. The
        // nearer one says how far aside of an arm the point is, and the other
        // how far along it.
        let [this, that] = [x + y, x - y].map(|sum| sum.abs() * FRAC_1_SQRT_2);
        (this.min(that) - ARM_HALF).max(this.max(that) - reach)
    };
    cross.paint_edged(cross.whole(), outside, |_| ink);
    cross.picture
}

/// The button to pause with: two bars in a ring, in white.
pub(super) fn pause() -> Surface {
    let mut button = Medal::new(BUTTON, BUTTON);
    let [radius, half] = BUTTON_LINE;
    button.paint(button.whole(), band(radius, half), |_| scaled(WHITE, 150));
    for bar in BARS {
        button.picture.fill(bar, WHITE);
    }
    button.picture
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{CLEAR, rgb, unpack};

    const INKS: [Pixel; 3] = [rgb(0xFFFFFF), rgb(0x808080), rgb(0x202020)];

    fn middle(sign: &Surface) -> usize {
        sign.width() / 2
    }

    #[test]
    fn a_hoop_is_open_in_its_middle_and_lit_from_above() {
        let hoop = hoop([8.0, 2.0], INKS);
        let middle = middle(&hoop);
        assert_eq!((hoop.at(middle, middle), hoop.at(0, 0)), (CLEAR, CLEAR));
        let [above, below] =
            [middle - 8, middle + 7].map(|y| unpack(hoop.at(middle, y)));
        assert!(
            above[0] > below[0] + 60 && above[3] == 255 && below[3] == 255,
            "{above:?} {below:?}"
        );
    }

    #[test]
    fn a_cross_reaches_into_its_corners_and_not_to_its_sides() {
        let cross = cross(8.0, INKS[0]);
        let middle = middle(&cross);
        assert_eq!(cross.at(middle, middle), INKS[0]);
        assert_eq!(
            (cross.at(middle + 4, middle + 4), cross.at(middle + 7, middle)),
            (INKS[0], CLEAR)
        );
    }

    #[test]
    fn no_colour_of_a_sign_is_brighter_than_it_is_there() {
        for sign in [hoop([8.0, 2.0], INKS), cross(7.0, INKS[0]), pause()] {
            let possible = |pixel: &Pixel| {
                unpack(*pixel)
                    .iter()
                    .all(|channel| *channel <= unpack(*pixel)[3])
            };
            assert!(sign.pixels().iter().all(possible));
        }
    }
}
