//! What a feather, a bit of down and a piece of eggshell look like. Each is
//! drawn once, at every turn and tilt, in numbers for shades; the colours are
//! those of whoever lost it.
use crate::gfx::colour::over;
use crate::gfx::{Pixel, Point, Rect, Surface};
use std::array::from_fn;
use std::f32::consts::{PI, TAU};

/// What a scrap is a piece of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ScrapKind {
    Feather,
    /// A small soft feather from under the others.
    Down,
    Shell,
}

impl ScrapKind {
    const ALL: [ScrapKind; 3] =
        [ScrapKind::Feather, ScrapKind::Down, ScrapKind::Shell];

    /// The shade of a scrap at a point so many frame pixels along it and aside:
    /// none where it is not. Down is a feather too, but a smaller one.
    fn shade(self, along: f32, aside: f32) -> Option<u8> {
        match self {
            ScrapKind::Feather => feather(along * 1.35, aside * 1.3),
            ScrapKind::Down => feather(along * 2.0, aside * 1.85),
            ScrapKind::Shell => shell(along, aside),
        }
    }
}

/// The shades of a shape: its outline, and from here on the four of its
/// colours, from light to dark.
const OUTLINE: u8 = 0;
const LIGHTEST: u8 = 1;
pub const SHADES: usize = 5;

/// A feather lies along its quill, which bends a little; its root is ahead and
/// its tip behind.
fn feather(along: f32, aside: f32) -> Option<u8> {
    const VANE: f32 = 13.0;
    const BROADEST: f32 = 5.6;
    let aside = aside - 0.012 * along * along;
    let quill = (-VANE..15.5).contains(&along) && aside.abs() < 0.75;
    if quill {
        return Some(LIGHTEST);
    }
    let from_tip = (along + VANE) / (2.0 * VANE - 3.0);
    if !(0.0..1.0).contains(&from_tip) || aside.abs() > BROADEST {
        return None;
    }
    // Broadest near the tip, and narrower on the side that met the wind.
    let breadth =
        BROADEST * (PI * from_tip.powf(0.62)).sin().max(0.0).powf(0.7);
    let breadth = if aside < 0.0 { breadth * 0.72 } else { breadth };
    let split = (along + 5.0 + aside * 0.6).abs() < 0.7 && aside > 2.0;
    if aside.abs() > breadth || split {
        return None;
    }
    let barb = (along - aside.abs() * 0.9).rem_euclid(4.0) < 1.3;
    let darker = u8::from(aside > 0.0)
        + u8::from(aside.abs() > breadth * 0.62)
        + u8::from(barb);
    Some(LIGHTEST + 1 + darker.min(2))
}

/// A piece of an egg: a bit of its curve with a broken edge.
fn shell(along: f32, aside: f32) -> Option<u8> {
    let (across, down) = (along, aside + 5.0);
    let from_centre = (across * across + down * down).sqrt();
    let broken = 4.2 + 1.8 * (across * 1.4).sin().abs();
    let within = from_centre < 9.0 && down > broken - across.abs() * 0.25;
    within.then_some(
        LIGHTEST + u8::from(from_centre < 7.6) + u8::from(down < broken + 1.2),
    )
}

/// A shape is a square of this many frame pixels.
const SIDE: usize = 28;
/// A shape is drawn at this many turns, and as broad as it looks at each of
/// these tilts.
const TURNS: usize = 24;
const TILTS: [f32; 3] = [1.0, 0.62, 0.28];

/// Every kind of scrap at every turn and tilt.
pub struct Shapes {
    shapes: Vec<Vec<[Shape; TILTS.len()]>>,
}

impl Shapes {
    pub fn draw() -> Shapes {
        let turns = |kind| {
            (0..TURNS)
                .map(|turn| TILTS.map(|tilt| Shape::drawn(kind, turn, tilt)))
                .collect()
        };
        Shapes { shapes: ScrapKind::ALL.into_iter().map(turns).collect() }
    }

    /// A scrap turned so far, in radians, and seen so nearly from its edge: 1
    /// is flat on, 0 is edge on.
    pub fn shape(&self, kind: ScrapKind, turn: f32, flat: f32) -> &Shape {
        let turn = turn.rem_euclid(TAU) / TAU * TURNS as f32;
        let tilt = if flat > 0.8 {
            0
        } else if flat < 0.45 {
            2
        } else {
            1
        };
        &self.shapes[kind as usize][turn.round() as usize % TURNS][tilt]
    }
}

/// A scrap as it looks at one turn and tilt: the shade of each of its pixels,
/// or none where it is clear.
pub struct Shape([[Option<u8>; SIDE]; SIDE]);

impl Shape {
    /// No part of a shape is further than this from its middle, in frame
    /// pixels.
    pub const REACH: f32 = SIDE as f32 / 2.0;

    fn drawn(kind: ScrapKind, turn: usize, tilt: f32) -> Shape {
        let (sin, cos) = (turn as f32 / TURNS as f32 * TAU).sin_cos();
        let shade = |x: f32, y: f32| {
            kind.shade(x * cos + y * sin, (y * cos - x * sin) / tilt)
        };
        let from_middle = |at: usize| at as f32 + 0.5 - Shape::REACH;
        Shape(from_fn(|y| {
            from_fn(|x| {
                let (x, y) = (from_middle(x), from_middle(y));
                // A clear pixel beside the scrap has a line of ink in it.
                let beside =
                    [(x - 1.0, y), (x + 1.0, y), (x, y - 1.0), (x, y + 1.0)];
                let inked =
                    || beside.iter().any(|(x, y)| shade(*x, *y).is_some());
                shade(x, y).or_else(|| inked().then_some(OUTLINE))
            })
        }))
    }

    /// Paints it with its middle at a place on the frame, each shade in its
    /// ink.
    pub fn paint(
        &self,
        frame: &mut Surface,
        middle: Point,
        inks: &[Pixel; SHADES],
    ) {
        let [left, top] = middle.map(|at| (at - Shape::REACH).round() as i32);
        let square = Rect::new(left, top, SIDE as i32, SIDE as i32);
        for ((x, y), run) in frame.runs_within(square) {
            let shades = &self.0[(y - top) as usize][(x - left) as usize..];
            for (under, shade) in run.iter_mut().zip(shades.iter().copied()) {
                if let Some(shade) = shade {
                    *under = over(*under, inks[usize::from(shade)]);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_shape_is_whole_and_has_a_line_of_ink_around_it() {
        for Shape(shape) in Shapes::draw().shapes.iter().flatten().flatten() {
            let at = |x: usize, y: usize| shape[y][x];
            let last = SIDE - 1;
            assert!(
                (0..SIDE).all(|n| [
                    at(n, 0),
                    at(n, last),
                    at(0, n),
                    at(last, n)
                ] == [None; 4]),
                "it is cut off"
            );
            let painted = (1..last)
                .flat_map(|y| (1..last).map(move |x| (x, y)))
                .filter(|&(x, y)| at(x, y) >= Some(LIGHTEST));
            for (x, y) in painted.clone() {
                assert!(
                    [at(x - 1, y), at(x + 1, y), at(x, y - 1), at(x, y + 1)]
                        .iter()
                        .all(|beside| beside.is_some())
                );
            }
            let count = painted.count();
            assert!(
                count > 8,
                "there is something of it at every turn and tilt, not only {count} pixels"
            );
        }
    }

    #[test]
    fn a_feather_is_long_and_narrow_and_narrower_on_its_edge() {
        let shapes = Shapes::draw();
        let painted =
            |shape: &Shape| shape.0.iter().flatten().flatten().count();
        let level = shapes.shape(ScrapKind::Feather, 0.0, 1.0);
        let [across, down] = [
            (0..SIDE)
                .filter(|x| level.0.iter().any(|row| row[*x].is_some()))
                .count(),
            level
                .0
                .iter()
                .filter(|row| row.iter().any(Option::is_some))
                .count(),
        ];
        assert!(across > 2 * down, "{across} by {down}");
        let edge = shapes.shape(ScrapKind::Feather, 0.0, 0.2);
        assert!(
            painted(edge) < painted(level)
                && painted(shapes.shape(ScrapKind::Down, 0.0, 1.0))
                    < painted(level)
        );
    }
}
