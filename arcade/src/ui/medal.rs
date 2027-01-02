//! Medals: small pictures that are measured from their middle, and the pieces
//! of metal that the signs and the controls of the game are made of. Each piece
//! has a dark line round it and the light on one of its two sides.
use super::palette::INK;
use crate::gfx::colour::mix;
use crate::gfx::plane::{cross, direction, dot, from_to, length_of, moved};
use crate::gfx::{Pixel, Point, Rect, Surface};

/// The dark line round things of metal.
pub(super) const EDGE: f32 = 1.3;
/// Where the light comes from: above, and a little from the left.
const TO_THE_LIGHT: Point = [-0.5, -0.87];

/// A picture that is measured from its middle.
pub(super) struct Medal {
    pub picture: Surface,
}

/// The head of a lance: how far its barbs and the notch between them are behind
/// its tip, and how far apart the barbs are, by halves.
pub(super) struct Head {
    pub barbs: f32,
    pub notch: f32,
    pub half: f32,
}

impl Medal {
    /// A clear one that reaches so far to either side, and so far up and down.
    pub fn new(across: i32, down: i32) -> Medal {
        Medal { picture: Surface::new(2 * across as usize, 2 * down as usize) }
    }

    /// A clear one for something round, or as wide as it is high, that reaches
    /// so far.
    pub fn round(reach: f32) -> Medal {
        let side = reach.ceil() as i32 + 1;
        Medal::new(side, side)
    }

    /// All of it.
    pub fn whole(&self) -> Rect {
        let (x, y) = self.picture.bounds().middle();
        self.picture.bounds().moved(-x, -y)
    }

    /// Paints a shape, as [`Surface::brush`] does.
    pub fn paint(
        &mut self,
        within: Rect,
        outside: impl Fn(Point) -> f32,
        ink: impl Fn(Point) -> Pixel,
    ) {
        let (x, y) = self.picture.bounds().middle();
        let from_the_middle = |at: Point| from_to([x as f32, y as f32], at);
        self.picture.brush(
            within.moved(x, y),
            |at| outside(from_the_middle(at)),
            |at| ink(from_the_middle(at)),
        );
    }

    /// Paints a shape with a dark line round it: a little larger in ink, and
    /// then as it is.
    pub fn paint_edged(
        &mut self,
        within: Rect,
        outside: impl Fn(Point) -> f32,
        ink: impl Fn(Point) -> Pixel,
    ) {
        let wider = within.grown(EDGE.ceil() as i32);
        self.paint(wider, |at| outside(at) - EDGE, |_| INK);
        self.paint(within, outside, ink);
    }

    /// Lays another medal of the same size over this one, but only as far as a
    /// shape reaches.
    pub fn lay(&mut self, other: &Medal, outside: impl Fn(Point) -> f32) {
        let (across, down) = self.picture.bounds().middle();
        self.paint(self.whole(), outside, |[x, y]| {
            let (column, row) = (x + across as f32, y + down as f32);
            other.picture.at(column as usize, row as usize)
        });
    }

    /// Paints a slender point of metal, sharp at both ends, with half its
    /// length and half its breadth.
    pub fn paint_point(
        &mut self,
        centre: Point,
        way: Point,
        [long, broad]: [f32; 2],
        [pale, plain, shaded]: [Pixel; 3],
    ) {
        let off = |at: Point| from_to(centre, at);
        let outside = |at: Point| {
            let along = dot(off(at), way).abs() / long;
            let aside = cross(way, off(at)).abs() / broad;
            (along + aside - 1.0) * long * broad / length_of([long, broad])
        };
        let ends = [-long, long].map(|by| moved(centre, way, by));
        self.paint_edged(Rect::around(&ends, broad), outside, |at| {
            // Its upper side is lit, or its left one if it is upright.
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
        // aside.
        let seen = |at: Point| {
            let off = from_to(tip, at);
            [-dot(off, way), cross(way, off)]
        };
        // The one face is a triangle, and the other its mirror image.
        let face = [[0.0, 0.0], [head.notch, 0.0], [head.barbs, head.half]];
        let outside = |side: f32| {
            move |at: Point| {
                let [behind, aside] = seen(at);
                outside_triangle([behind, aside * side], face)
            }
        };
        for side in [-1.0, 1.0] {
            self.paint(self.whole(), |at| outside(side)(at) - EDGE, |_| INK);
        }
        for (side, lit) in [(-1.0, bright), (1.0, shaded)] {
            self.paint(self.whole(), outside(side), |at| {
                let down_the_face = (seen(at)[0] / head.barbs).clamp(0.0, 1.0);
                mix(lit, plain, (down_the_face * 200.0) as u32)
            });
        }
    }
}

/// How far a point is outside a triangle whose corners go round clockwise.
fn outside_triangle(at: Point, corners: [Point; 3]) -> f32 {
    let [a, b, c] = corners;
    [[a, b], [b, c], [c, a]]
        .map(|[from, to]| -cross(direction(from, to), from_to(from, at)))
        .into_iter()
        .fold(f32::MIN, f32::max)
}

/// How far a point is outside a band that goes round the middle, `radius` away
/// from it and twice `half` as broad.
pub(super) fn band(radius: f32, half: f32) -> impl Fn(Point) -> f32 {
    move |at| (length_of(at) - radius).abs() - half
}

/// How squarely something round is lit at a point of it: 1 where it faces the
/// light, and -1 where it turns its back.
pub(super) fn facing_the_light(at: Point) -> f32 {
    dot(at, TO_THE_LIGHT) / length_of(at)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::unpack;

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
        let mut medal = Medal::new(30, 10);
        medal.paint_point([0.0, 0.0], [1.0, 0.0], [15.0, 5.0], METAL);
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
            let mut medal = Medal::new(20, 20);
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
