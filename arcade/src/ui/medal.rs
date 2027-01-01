//! Medals: small pictures that are measured from their middle, and the pieces
//! of metal that the signs and the controls of the game are made of. Each piece
//! has a dark line round it and the light on one of its two sides.
use super::palette::INK;
use crate::gfx::colour::mix;
use crate::gfx::plane::{cross, direction, dot, length_of, moved};
use crate::gfx::{Pixel, Point, Rect, Surface};

/// The dark line round things of metal.
pub(super) const EDGE: f32 = 1.3;

/// A picture that is measured from its middle.
pub(super) struct Medal {
    pub picture: Surface,
    middle: Point,
}

/// The head of a lance: how far its barbs and the notch between them are behind
/// its tip, and how far apart the barbs are, by halves.
pub(super) struct Head {
    pub barbs: f32,
    pub notch: f32,
    pub half: f32,
}

impl Medal {
    pub fn new(width: i32, height: i32) -> Medal {
        Medal {
            picture: Surface::new(width as usize, height as usize),
            middle: [width, height].map(|side| side as f32 / 2.0),
        }
    }

    /// Paints a shape that lies between two corners, or up to `spare` pixels
    /// outside them.
    pub fn paint(
        &mut self,
        corners: [Point; 2],
        spare: f32,
        outside: impl Fn(Point) -> f32,
        ink: impl Fn(Point) -> Pixel,
    ) {
        let from_middle =
            |at: Point| [at[0] - self.middle[0], at[1] - self.middle[1]];
        let [across, down] = [0, 1].map(|axis| {
            let ends = corners.map(|corner| corner[axis] + self.middle[axis]);
            [
                (ends[0].min(ends[1]) - spare).floor() as i32,
                (ends[0].max(ends[1]) + spare).ceil() as i32,
            ]
        });
        let within = Rect::new(
            across[0],
            down[0],
            across[1] - across[0],
            down[1] - down[0],
        );
        self.picture.brush(
            within,
            |at| outside(from_middle(at)),
            |at| ink(from_middle(at)),
        );
    }

    /// Paints something round, `reach` pixels from the middle at most.
    pub fn paint_round(
        &mut self,
        reach: f32,
        outside: impl Fn(f32) -> f32,
        ink: impl Fn(Point) -> Pixel,
    ) {
        self.paint(
            [[-reach, -reach], [reach, reach]],
            1.0,
            |at| outside(length_of(at)),
            ink,
        );
    }

    /// Lays another medal of the same size over this one, but only as far as a
    /// shape reaches.
    pub fn lay(&mut self, other: &Medal, outside: impl Fn(Point) -> f32) {
        let [x, y] = self.middle;
        let seen = |at: Point| {
            other.picture.at((at[0] + x) as usize, (at[1] + y) as usize)
        };
        self.paint([[-x, -y], [x, y]], 0.0, outside, seen);
    }

    /// Paints a slender point of metal, sharp at both ends.
    pub fn paint_point(
        &mut self,
        centre: Point,
        way: Point,
        [long, broad]: [f32; 2],
        metal: &[Pixel; 3],
    ) {
        let ends = [-long, long].map(|by| moved(centre, way, by));
        let off = |at: Point| [at[0] - centre[0], at[1] - centre[1]];
        let outside = |at: Point| {
            let (along, aside) = (
                dot(off(at), way).abs() / long,
                cross(way, off(at)).abs() / broad,
            );
            (along + aside - 1.0) * long * broad / length_of([long, broad])
        };
        let [pale, plain, shaded] = *metal;
        self.paint(ends, broad + EDGE + 1.0, |at| outside(at) - EDGE, |_| INK);
        self.paint(ends, broad + 1.0, outside, |at| {
            // The light comes from above, and a little from the left.
            let [right, below] = off(at);
            if right * way[1].abs() + below * way[0].abs() < 0.0 {
                pale
            } else {
                mix(plain, shaded, 160)
            }
        });
    }

    /// Paints the head of a lance that points a `way`, from the bright ink at
    /// its tip to the plain one at its barbs on the side of the light, and from
    /// the shaded one on the other.
    pub fn paint_head(
        &mut self,
        tip: Point,
        way: Point,
        head: &Head,
        [bright, plain, shaded]: [Pixel; 3],
    ) {
        // Where a point is, seen from the tip: how far behind it, and how far
        // aside, on a face or beyond it.
        let seen = |at: Point| {
            let off = [at[0] - tip[0], at[1] - tip[1]];
            [-dot(off, way), cross(way, off)]
        };
        let corners: [Point; 3] =
            [[0.0, 0.0], [head.notch, 0.0], [head.barbs, head.half]];
        let face = |side: f32| {
            move |at: Point| {
                let [behind, aside] = seen(at);
                (0..3).fold(f32::MIN, |most, n| {
                    let (way, _) = direction(corners[n], corners[(n + 1) % 3]);
                    most.max(-cross(
                        way,
                        [behind - corners[n][0], aside * side - corners[n][1]],
                    ))
                })
            }
        };
        let end = moved(tip, way, -head.barbs);
        let room = [tip, end];
        for side in [-1.0, 1.0] {
            self.paint(
                room,
                head.half + EDGE + 2.0,
                |at| face(side)(at) - EDGE,
                |_| INK,
            );
        }
        for (side, lit) in [(-1.0, bright), (1.0, shaded)] {
            self.paint(room, head.half + 1.0, face(side), |at| {
                mix(
                    lit,
                    plain,
                    ((seen(at)[0] / head.barbs).clamp(0.0, 1.0) * 200.0) as u32,
                )
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::surface::unpack;

    const METAL: [Pixel; 3] = [0xFFFF_FFFF, 0xFF80_8080, 0xFF40_4040];

    /// How bright a medal is so far from its middle, or nothing where it is
    /// clear.
    fn seen(medal: &Medal, [x, y]: [i32; 2]) -> Option<u8> {
        let [width, height] =
            [medal.picture.width() as i32, medal.picture.height() as i32];
        let [red, _, _, alpha] = unpack(
            medal
                .picture
                .at((width / 2 + x) as usize, (height / 2 + y) as usize),
        );
        (alpha > 127).then_some(red)
    }

    #[test]
    fn a_point_is_long_and_slender_with_the_light_on_its_upper_side() {
        let mut medal = Medal::new(60, 20);
        medal.paint_point([0.0, 0.0], [1.0, 0.0], [15.0, 5.0], &METAL);
        assert_eq!((seen(&medal, [22, 0]), seen(&medal, [0, 8])), (None, None));
        assert!(seen(&medal, [0, -3]) > seen(&medal, [0, 2]));
        assert!(seen(&medal, [12, 0]).is_some());
    }

    #[test]
    fn a_head_points_where_it_is_told_to_and_has_a_notch_behind() {
        let head = Head { barbs: 16.0, notch: 11.0, half: 7.0 };
        for (way, [across, down]) in
            [([1.0, 0.0], [1, 0]), ([0.0, -1.0], [0, -1])]
        {
            let mut medal = Medal::new(40, 40);
            medal.paint_head([way[0] * 8.0, way[1] * 8.0], way, &head, METAL);
            let ahead = |by: i32| seen(&medal, [across * by, down * by]);
            assert!(ahead(5).is_some(), "it is solid behind its tip");
            assert_eq!(
                (ahead(14), ahead(-7)),
                (None, None),
                "and clear ahead of it, and in its notch"
            );
        }
    }
}
