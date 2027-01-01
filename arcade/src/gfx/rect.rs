//! A rectangle of whole pixels. It may lie partly or wholly off a surface:
//! drawing keeps only the part that is on it.
use super::Point;

/// `w` pixels across and `h` down from its top-left corner at (`x`, `y`).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

impl Rect {
    pub const fn new(x: i32, y: i32, w: i32, h: i32) -> Rect {
        Rect { x, y, w, h }
    }

    /// The least rectangle of whole pixels that holds some points, and whatever
    /// is up to `spare` pixels away from them.
    pub fn around(points: &[Point], spare: f32) -> Rect {
        let [[left, right], [top, bottom]] = [0, 1].map(|axis| {
            let along = points.iter().map(|point| point[axis]);
            let first = along.clone().fold(f32::INFINITY, f32::min) - spare;
            let last = along.fold(f32::NEG_INFINITY, f32::max) + spare;
            [first.floor() as i32, last.ceil() as i32]
        });
        Rect::new(left, top, right - left, bottom - top)
    }

    /// The first column to its right.
    pub const fn right(&self) -> i32 {
        self.x + self.w
    }

    /// The first row beneath it.
    pub const fn bottom(&self) -> i32 {
        self.y + self.h
    }

    /// Its middle. Of an even number of pixels that is the first after it.
    pub const fn middle(&self) -> (i32, i32) {
        (self.x + self.w / 2, self.y + self.h / 2)
    }

    pub const fn is_empty(&self) -> bool {
        self.w <= 0 || self.h <= 0
    }

    pub const fn contains(&self, x: i32, y: i32) -> bool {
        x >= self.x && x < self.right() && y >= self.y && y < self.bottom()
    }

    /// What two rectangles share; empty if they do not meet.
    pub fn intersection(&self, other: Rect) -> Rect {
        let (x, y) = (self.x.max(other.x), self.y.max(other.y));
        let (right, bottom) = (
            self.right().min(other.right()),
            self.bottom().min(other.bottom()),
        );
        Rect::new(x, y, (right - x).max(0), (bottom - y).max(0))
    }

    /// The smallest rectangle that holds them both.
    pub fn joined(&self, other: Rect) -> Rect {
        let (x, y) = (self.x.min(other.x), self.y.min(other.y));
        Rect::new(
            x,
            y,
            self.right().max(other.right()) - x,
            self.bottom().max(other.bottom()) - y,
        )
    }

    /// The same rectangle somewhere else.
    pub const fn moved(&self, dx: i32, dy: i32) -> Rect {
        Rect::new(self.x + dx, self.y + dy, self.w, self.h)
    }

    /// Grown by `by` pixels on every side, or shrunk if `by` is negative.
    pub const fn grown(&self, by: i32) -> Rect {
        Rect::new(self.x - by, self.y - by, self.w + 2 * by, self.h + 2 * by)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_rectangle_around_points_holds_whole_pixels_and_what_is_to_spare() {
        let points = [[3.5, 10.0], [1.2, 12.5], [2.0, 11.0]];
        assert_eq!(Rect::around(&points, 0.0), Rect::new(1, 10, 3, 3));
        assert_eq!(Rect::around(&points, 1.0), Rect::new(0, 9, 5, 5));
        assert_eq!(Rect::around(&points[..1], 0.5), Rect::new(3, 9, 1, 2));
    }

    #[test]
    fn rectangles_share_what_overlaps_and_nothing_otherwise() {
        let a = Rect::new(0, 0, 10, 10);
        assert_eq!(
            a.intersection(Rect::new(5, -5, 10, 10)),
            Rect::new(5, 0, 5, 5)
        );
        assert!(
            a.intersection(Rect::new(10, 0, 4, 4)).is_empty(),
            "touching edges share no pixel"
        );
        assert!(a.intersection(Rect::new(-9, -9, 3, 3)).is_empty());
    }

    #[test]
    fn two_rectangles_are_held_by_one() {
        let held = Rect::new(2, 3, 4, 5).joined(Rect::new(-1, 4, 3, 9));
        assert_eq!(held, Rect::new(-1, 3, 7, 10));
    }

    #[test]
    fn a_rectangle_holds_its_top_left_but_not_its_far_edges() {
        let a = Rect::new(2, 3, 4, 5);
        assert!(a.contains(2, 3) && a.contains(5, 7));
        assert!(!a.contains(6, 3) && !a.contains(2, 8));
        assert_eq!(a.grown(1), Rect::new(1, 2, 6, 7));
    }
}
