//! A brush for shapes that know their own edges. Such a shape says of any point
//! how far it is outside, and less than nothing if it is inside. What a pixel
//! holds follows from that, so that every edge is smooth.
use super::colour::{over, scaled};
use super::{Pixel, Point, Rect, Surface};

impl Surface {
    /// Paints a shape over what is there, as far as it lies `within`: `outside`
    /// says how far a point is outside it, and `ink` what colour it has there.
    pub fn brush(
        &mut self,
        within: Rect,
        outside: impl Fn(Point) -> f32,
        ink: impl Fn(Point) -> Pixel,
    ) {
        let area = within.intersection(Rect::of(self));
        for (y, run) in self.runs_within(area) {
            for (x, pixel) in (area.x..).zip(run) {
                let place = [x as f32 + 0.5, y as f32 + 0.5];
                let covered = covered(outside(place));
                if covered > 0 {
                    *pixel = over(*pixel, scaled(ink(place), covered));
                }
            }
        }
    }
}

/// How much of a pixel is covered, of 255, if its middle is so far outside an
/// edge.
pub fn covered(outside: f32) -> u32 {
    ((0.5 - outside).clamp(0.0, 1.0) * 255.0) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{BLACK, WHITE, rgb};
    use crate::gfx::plane::length_of;
    use crate::gfx::surface::unpack;

    /// How far a point is outside a ball of `radius` pixels about the middle of
    /// a surface of twenty by twenty.
    fn ball(radius: f32) -> impl Fn(Point) -> f32 {
        move |[x, y]| length_of([x - 10.0, y - 10.0]) - radius
    }

    #[test]
    fn a_shape_covers_as_much_as_it_is_large_and_its_edge_is_smooth() {
        let mut frame = Surface::filled(20, 20, BLACK);
        let whole = Rect::of(&frame);
        frame.brush(whole, ball(6.0), |_| WHITE);
        let shades: Vec<f32> = frame
            .pixels()
            .iter()
            .map(|pixel| f32::from(unpack(*pixel)[0]) / 255.0)
            .collect();
        let area = shades.iter().sum::<f32>();
        assert!(
            (area - std::f32::consts::PI * 36.0).abs() < 1.5,
            "a ball of 113 pixels covers {area}"
        );
        assert!(shades.iter().any(|shade| (0.2..0.8).contains(shade)));
        assert_eq!([frame.at(10, 10), frame.at(1, 1)], [WHITE, BLACK]);
    }

    #[test]
    fn a_shape_stays_within_its_bounds_and_the_ink_is_told_where_it_falls() {
        let mut frame = Surface::filled(20, 20, BLACK);
        frame.brush(Rect::new(10, -5, 99, 15), ball(8.0), |[x, _]| {
            if x < 12.0 { WHITE } else { rgb(0xF7C83A) }
        });
        assert_eq!(
            [frame.at(9, 8), frame.at(10, 10)],
            [BLACK, BLACK],
            "outside its bounds"
        );
        assert_eq!([frame.at(11, 8), frame.at(12, 8)], [WHITE, rgb(0xF7C83A)]);
    }
}
