//! Points on a surface, and the ways between them.

/// A place on a surface, across and down in pixels. The middle of its first
/// pixel is at a half and a half.
pub type Point = [f32; 2];

pub(crate) fn dot(a: Point, b: Point) -> f32 {
    a[0] * b[0] + a[1] * b[1]
}

/// Positive if `b` is to the right of `a` for somebody who looks along it.
pub(crate) fn cross(a: Point, b: Point) -> f32 {
    a[0] * b[1] - a[1] * b[0]
}

pub(crate) fn length_of(way: Point) -> f32 {
    dot(way, way).sqrt()
}

pub(crate) fn moved(from: Point, way: Point, by: f32) -> Point {
    [from[0] + way[0] * by, from[1] + way[1] * by]
}

/// The way from one point to another, one pixel long, and how far it is.
pub(crate) fn direction(from: Point, to: Point) -> (Point, f32) {
    let way = [to[0] - from[0], to[1] - from[1]];
    let length = length_of(way);
    if length > 0.0 {
        (way.map(|part| part / length), length)
    } else {
        ([1.0, 0.0], 0.0)
    }
}
