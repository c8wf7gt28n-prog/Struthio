//! Points on a surface, and the ways between them.

/// A place on a surface, across and down in pixels. The middle of its first
/// pixel is at a half and a half.
pub type Point = [f32; 2];

/// The way from one point to another: so far to the right, and so far down.
pub fn from_to(from: Point, to: Point) -> Point {
    [to[0] - from[0], to[1] - from[1]]
}

pub fn length_of(way: Point) -> f32 {
    dot(way, way).sqrt()
}

/// The way from one point to another, made one pixel long. From a point to
/// itself it is to the right.
pub fn direction(from: Point, to: Point) -> Point {
    let way = from_to(from, to);
    let length = length_of(way);
    if length > 0.0 { way.map(|part| part / length) } else { [1.0, 0.0] }
}

/// Where somebody is who has gone so many times a way from a point.
pub fn moved(from: Point, way: Point, times: f32) -> Point {
    [from[0] + way[0] * times, from[1] + way[1] * times]
}

/// How far `b` goes in the direction of `a`, if `a` is one pixel long.
pub fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

/// How far `b` goes aside of `a`, if `a` is one pixel long: to the right of
/// somebody who looks along it, or less than nothing if it is to the left.
pub fn cross(a: Point, b: Point) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}

/// How far a point is from the nearest one of the line between two others.
pub fn distance_to_line(at: Point, [from, to]: [Point; 2]) -> f32 {
    let (off, way) = (from_to(from, at), direction(from, to));
    let nearest = dot(off, way).clamp(0.0, length_of(from_to(from, to)));
    length_of(moved(off, way, -nearest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_lies_beyond_the_end_of_a_line_is_as_far_as_that_end() {
        let line = [[2.0, 1.0], [8.0, 1.0]];
        assert_eq!(distance_to_line([5.0, 4.0], line), 3.0);
        assert_eq!(distance_to_line([5.0, 1.0], line), 0.0);
        assert_eq!(distance_to_line([12.0, 4.0], line), 5.0);
        assert_eq!(distance_to_line([-1.0, 5.0], line), 5.0);
    }

    #[test]
    fn a_way_is_split_in_what_goes_along_another_and_what_goes_aside() {
        let way = direction([1.0, 1.0], [4.0, 5.0]);
        assert_eq!(way, [0.6, 0.8]);
        assert_eq!(dot(way, [6.0, 8.0]), 10.0);
        assert_eq!(cross(way, [6.0, 8.0]), 0.0);
        // Rows run downwards: below is to the right of whoever looks right.
        assert_eq!(cross([1.0, 0.0], [5.0, 2.0]), 2.0);
    }
}
