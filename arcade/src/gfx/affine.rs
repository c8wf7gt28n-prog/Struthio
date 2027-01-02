//! Flat moves: a picture turned, stretched and carried somewhere else, all in
//! one.
//!
//! ```
//! use struthio::gfx::Affine;
//!
//! // A hand on a clock a hundred pixels across, a quarter of an hour later.
//! let quarter_past = Affine::turned([50.0, 50.0], -90.0);
//! let [x, y] = quarter_past.of([50.0, 10.0]);
//! assert!((x - 90.0).abs() < 1e-4 && (y - 50.0).abs() < 1e-4);
//! ```
use super::Point;

/// A move of the whole plane that leaves straight lines straight.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Affine {
    /// What becomes of a step of one pixel to the right...
    pub right: Point,
    /// ...and of one pixel down.
    pub down: Point,
    /// Where the corner of the plane, (0, 0), is carried.
    pub corner: Point,
}

impl Affine {
    /// Nothing moves.
    pub const STILL: Affine =
        Affine { right: [1.0, 0.0], down: [0.0, 1.0], corner: [0.0, 0.0] };

    /// Everything carried so many pixels across and down.
    pub const fn carried(by: Point) -> Affine {
        Affine { corner: by, ..Affine::STILL }
    }

    /// Everything turned about one point, anticlockwise.
    pub fn turned(about: Point, degrees: f32) -> Affine {
        let (sin, cos) = degrees.to_radians().sin_cos();
        Affine { right: [cos, -sin], down: [sin, cos], ..Affine::STILL }
            .about(about)
    }

    /// This move with `point` for its corner: the point is carried as the
    /// corner was, and everything else goes with it.
    fn about(self, point: Point) -> Affine {
        Affine::carried(point.map(|place| -place))
            .then(self)
            .then(Affine::carried(point))
    }

    /// First this move, and then another.
    pub fn then(self, next: Affine) -> Affine {
        Affine {
            right: next.way(self.right),
            down: next.way(self.down),
            corner: next.of(self.corner),
        }
    }

    /// Where a point goes.
    pub fn of(&self, point: Point) -> Point {
        let [x, y] = self.way(point);
        [x + self.corner[0], y + self.corner[1]]
    }

    /// What becomes of the way from one point to another.
    pub fn way(&self, [x, y]: Point) -> Point {
        [0, 1].map(|axis| x * self.right[axis] + y * self.down[axis])
    }

    /// The move that undoes this one, unless it flattens the plane to a line,
    /// or as good as.
    pub fn undone(&self) -> Option<Affine> {
        let Affine { right: [a, b], down: [c, d], .. } = *self;
        // So many pixels become of one.
        let size = a * d - b * c;
        if size.abs() < FLAT {
            return None;
        }
        let back = Affine {
            right: [d / size, -b / size],
            down: [-c / size, a / size],
            ..Affine::STILL
        };
        let [x, y] = back.way(self.corner);
        Some(Affine { corner: [-x, -y], ..back })
    }
}

/// A move that leaves less than this of a pixel leaves nothing to be seen.
const FLAT: f32 = 1e-4;

#[cfg(test)]
mod tests {
    use super::*;

    fn close(one: Point, other: Point) -> bool {
        one.iter().zip(other).all(|(one, other)| (one - other).abs() < 1e-3)
    }

    #[test]
    fn a_turn_leaves_its_middle_where_it_is_and_goes_anticlockwise_as_it_is_seen()
     {
        let turn = Affine::turned([10.0, 20.0], 90.0);
        assert!(close(turn.of([10.0, 20.0]), [10.0, 20.0]));
        assert!(
            close(turn.of([15.0, 20.0]), [10.0, 15.0]),
            "what was to the right of it is above it: rows run down"
        );
    }

    #[test]
    fn moves_follow_one_another_in_the_order_they_are_named() {
        let (carry, turn) =
            (Affine::carried([5.0, 0.0]), Affine::turned([0.0, 0.0], 90.0));
        assert!(close(carry.then(turn).of([0.0, 0.0]), [0.0, -5.0]));
        assert!(close(turn.then(carry).of([0.0, 0.0]), [5.0, 0.0]));
    }

    #[test]
    fn a_move_undone_brings_everything_back() {
        let stretch = Affine {
            right: [2.0, 0.3],
            down: [-0.4, 0.5],
            corner: [7.0, -3.0],
        };
        let there = stretch.then(Affine::turned([4.0, 4.0], 33.0));
        let back = there.undone().unwrap();
        for point in [[0.0, 0.0], [12.0, -5.0], [-80.0, 41.0]] {
            assert!(close(back.of(there.of(point)), point));
        }
    }

    #[test]
    fn nothing_undoes_a_move_that_leaves_only_a_line() {
        let line = Affine { down: [0.0, 0.0], ..Affine::STILL };
        for degrees in 0..180 {
            let turn = Affine::turned([4.0, 4.0], degrees as f32);
            assert_eq!(line.then(turn).undone(), None);
        }
    }

    #[test]
    fn a_way_is_turned_and_stretched_but_not_carried() {
        assert_eq!(Affine::carried([9.0, 9.0]).way([1.0, 2.0]), [1.0, 2.0]);
    }
}
