//! The small signs: a hoop for a ring, a cross for a fall, and the button to
//! pause with.
use super::medal::{EDGE, Medal};
use super::palette::INK;
use crate::gfx::colour::{WHITE, mix, scaled};
use crate::gfx::plane::{dot, length_of};
use crate::gfx::{Pixel, Point, Rect, Surface};

/// Where the light comes from: above, and a little from the left.
const TO_THE_LIGHT: Point = [-0.5, -0.87];

/// The button to pause with: its radius, half the line around it, and its two
/// bars.
const BUTTON: f32 = 23.0;
const BUTTON_LINE_HALF: f32 = 1.5;
const BARS: [Rect; 2] = [Rect::new(15, 14, 6, 18), Rect::new(25, 14, 6, 18)];

/// A hoop, so far from its middle to the middle of its band and with a band
/// twice `half` as wide. `inks` run from the light on it to its shade.
pub(super) fn hoop(
    radius: f32,
    half: f32,
    [bright, plain, shaded]: [Pixel; 3],
) -> Surface {
    let reach = radius + half + EDGE;
    let mut hoop = square(reach);
    hoop.paint_round(
        reach,
        |away| (away - radius).abs() - half - EDGE,
        |_| INK,
    );
    hoop.paint_round(
        reach,
        |away| (away - radius).abs() - half,
        |at| {
            let lit =
                (dot(at, TO_THE_LIGHT) / length_of(at).max(1.0) * 255.0) as i32;
            mix(
                plain,
                if lit > 0 { bright } else { shaded },
                lit.unsigned_abs().min(255),
            )
        },
    );
    hoop.picture
}

/// A cross whose arms reach so far from its middle.
pub(super) fn cross(reach: f32, ink: Pixel) -> Surface {
    const ARM_HALF: f32 = 1.9;
    let mut cross = square(reach + EDGE);
    let outside = |[x, y]: Point| {
        // Both arms at once: the distances along and aside, with the arms where
        // the axes were.
        let [along, aside] = [(x + y).abs(), (x - y).abs()]
            .map(|sum| sum * std::f32::consts::FRAC_1_SQRT_2);
        (along.min(aside) - ARM_HALF).max(along.max(aside) - reach)
    };
    let room = [[-reach, -reach], [reach, reach]];
    cross.paint(room, EDGE + 1.0, |at| outside(at) - EDGE, |_| INK);
    cross.paint(room, 1.0, outside, |_| ink);
    cross.picture
}

/// The button to pause with: two bars in a ring, in white.
pub(super) fn pause() -> Surface {
    let mut button = square(BUTTON - 1.0);
    let (radius, line) = (BUTTON - BUTTON_LINE_HALF - 0.5, scaled(WHITE, 150));
    button.paint_round(
        BUTTON,
        |away| (away - radius).abs() - BUTTON_LINE_HALF,
        |_| line,
    );
    BARS.iter().for_each(|bar| button.picture.fill(*bar, WHITE));
    button.picture
}

/// A medal with room for something round that reaches so far.
fn square(reach: f32) -> Medal {
    let side = 2 * (reach.ceil() as i32 + 1);
    Medal::new(side, side)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::rgb;
    use crate::gfx::surface::{CLEAR, unpack};

    const INKS: [Pixel; 3] = [rgb(0xFFFFFF), rgb(0x808080), rgb(0x202020)];

    fn middle(sign: &Surface) -> usize {
        sign.width() / 2
    }

    #[test]
    fn a_hoop_is_open_in_its_middle_and_lit_from_above() {
        let hoop = hoop(8.0, 2.0, INKS);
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
        for sign in [hoop(8.0, 2.0, INKS), cross(7.0, INKS[0]), pause()] {
            let possible = |pixel: &Pixel| {
                unpack(*pixel)
                    .iter()
                    .all(|channel| *channel <= unpack(*pixel)[3])
            };
            assert!(sign.pixels().iter().all(possible));
        }
    }
}
