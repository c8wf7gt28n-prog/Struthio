//! Feathers and eggshell: what a blow and a hatching leave in the air. A
//! feather flies off, stops, and rocks its way down; a piece of shell tumbles
//! and drops.
//!
//! Their shapes are drawn once, at every turn and tilt, in numbers for shades;
//! the colours are those of whoever lost them.
use super::air::{Drift, Passing, Sight, Throw};
use crate::art::riders::Feathers;
use crate::gfx::colour::{over, rgb, scaled};
use crate::gfx::{Pixel, Point, Rect, Surface};
use std::f32::consts::{PI, TAU};

/// A shape is a square of this many frame pixels.
const SIDE: usize = 28;
/// A shape is drawn at this many turns, and as broad as it looks at each of
/// these tilts.
const TURNS: usize = 24;
const TILTS: [f32; 3] = [1.0, 0.62, 0.28];
/// The shades of a shape: nothing, its outline, and from here on the four of
/// its colours, from light to dark.
const CLEAR: u8 = 0;
const OUTLINE: u8 = 1;
const FIRST_SHADE: u8 = 2;
const OUTLINE_INK: Pixel = rgb(0x04060F);

const SHELL: Feathers =
    [rgb(0xFFFBEE), rgb(0xF6E3BC), rgb(0xD0A86E), rgb(0x8A6238)];

/// A scrap fades over its last ticks.
const FADE_TICKS: f32 = 22.0;
const FEATHER_IN_AIR: Drift = Drift { drag: 0.085, fall: 1.25 };
const SHELL_IN_AIR: Drift = Drift { drag: 0.03, fall: 9.0 };
/// A falling feather rocks this far to each side in frame pixels, tilts so far
/// in radians, and does it so fast.
const ROCK: f32 = 17.0;
const LEAN: f32 = 0.75;
const ROCKING: f32 = 0.075;
/// At first it spins, and in this share of what is left of its spin a tick it
/// comes to rest.
const SPIN_LOST: f32 = 0.05;

/// What a scrap is a piece of.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Feather,
    /// A small soft feather from under the others.
    Down,
    Shell,
}

impl Kind {
    const ALL: [Kind; 3] = [Kind::Feather, Kind::Down, Kind::Shell];

    fn in_air(self) -> Drift {
        match self {
            Kind::Feather | Kind::Down => FEATHER_IN_AIR,
            Kind::Shell => SHELL_IN_AIR,
        }
    }

    /// The shade of a scrap at a point of it, so far along it and so far aside:
    /// none where it is not.
    fn shade(self, along: f32, aside: f32) -> Option<u8> {
        match self {
            Kind::Feather => feather(along * 1.35, aside * 1.3),
            Kind::Down => feather(along * 2.0, aside * 1.85),
            Kind::Shell => shell(along, aside),
        }
    }
}

/// A feather lies along its quill, which bends a little; its root is ahead and
/// its tip behind.
fn feather(along: f32, aside: f32) -> Option<u8> {
    const VANE: f32 = 13.0;
    const BROADEST: f32 = 5.6;
    let aside = aside - 0.012 * along * along;
    let quill = (-VANE..15.5).contains(&along) && aside.abs() < 0.75;
    if quill {
        return Some(FIRST_SHADE);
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
    let shade = u8::from(aside > 0.0)
        + u8::from(aside.abs() > breadth * 0.62)
        + u8::from(barb);
    Some(FIRST_SHADE + 1 + shade.min(2))
}

/// A piece of an egg: a bit of its curve with a broken edge.
fn shell(along: f32, aside: f32) -> Option<u8> {
    let (across, down) = (along, aside + 5.0);
    let from_centre = (across * across + down * down).sqrt();
    let broken = 4.2 + 1.8 * (across * 1.4).sin().abs();
    let within = from_centre < 9.0 && down > broken - across.abs() * 0.25;
    within.then_some(
        FIRST_SHADE
            + u8::from(from_centre < 7.6)
            + u8::from(down < broken + 1.2),
    )
}

/// A scrap as it looks at one turn and tilt.
type Shape = [[u8; SIDE]; SIDE];

/// Every kind of scrap at every turn and tilt.
pub struct Shapes {
    shapes: Vec<Shape>,
}

impl Shapes {
    pub fn draw() -> Shapes {
        let poses = |kind| {
            (0..TURNS)
                .flat_map(move |turn| TILTS.map(|tilt| drawn(kind, turn, tilt)))
        };
        Shapes { shapes: Kind::ALL.into_iter().flat_map(poses).collect() }
    }

    /// A scrap turned so far, in radians, and seen so nearly from its edge: 1
    /// is flat on, 0 is edge on.
    fn shape(&self, kind: Kind, turn: f32, flat: f32) -> &Shape {
        let turn = (turn.rem_euclid(TAU) / TAU * TURNS as f32).round() as usize
            % TURNS;
        let tilt = if flat > 0.8 { 0 } else { 1 + usize::from(flat < 0.45) };
        &self.shapes[(kind as usize * TURNS + turn) * TILTS.len() + tilt]
    }
}

fn drawn(kind: Kind, turn: usize, tilt: f32) -> Shape {
    let (sin, cos) = (turn as f32 / TURNS as f32 * TAU).sin_cos();
    let middle = SIDE as f32 / 2.0;
    let mut shape = [[CLEAR; SIDE]; SIDE];
    for (y, row) in shape.iter_mut().enumerate() {
        for (x, shade) in row.iter_mut().enumerate() {
            let (dx, dy) = (x as f32 + 0.5 - middle, y as f32 + 0.5 - middle);
            let (along, aside) =
                (dx * cos + dy * sin, (dy * cos - dx * sin) / tilt);
            *shade = kind.shade(along, aside).unwrap_or(CLEAR);
        }
    }
    outlined(&shape)
}

/// The same shape with a line of ink around it.
fn outlined(shape: &Shape) -> Shape {
    let painted = |x: usize, y: usize| {
        shape
            .get(y)
            .and_then(|row| row.get(x))
            .is_some_and(|shade| *shade != CLEAR)
    };
    let mut outlined = *shape;
    for (y, row) in outlined.iter_mut().enumerate() {
        for (x, shade) in row.iter_mut().enumerate() {
            let beside = [
                (x.wrapping_sub(1), y),
                (x + 1, y),
                (x, y.wrapping_sub(1)),
                (x, y + 1),
            ]
            .iter()
            .any(|&(x, y)| painted(x, y));
            if *shade == CLEAR && beside {
                *shade = OUTLINE;
            }
        }
    }
    outlined
}

/// A feather or a piece of shell in the air.
pub struct Scrap {
    kind: Kind,
    /// What each shade of its shape is painted in.
    inks: [Pixel; 6],
    throw: Throw,
    /// Which way it is turned when it is thrown, and how far it then spins, in
    /// radians.
    turn: f32,
    spin: f32,
    /// Where in its rocking it begins, in radians.
    phase: f32,
    ticks: f32,
}

impl Scrap {
    /// A scrap of these colours thrown from a place at a speed. `luck` makes it
    /// unlike any other: four numbers from 0 to 1.
    pub fn new(
        kind: Kind,
        colours: &Feathers,
        from: Point,
        speed: Point,
        luck: [f32; 4],
    ) -> Scrap {
        let [light, pale, deep, dark] = *colours;
        let [turn, spin, phase, stay] = luck;
        let ticks = if kind == Kind::Shell {
            50.0 + 20.0 * stay
        } else {
            78.0 + 54.0 * stay
        };
        Scrap {
            kind,
            inks: [0, OUTLINE_INK, light, pale, deep, dark],
            throw: Throw { from, speed, drift: kind.in_air() },
            turn: turn * TAU,
            spin: (spin - 0.5) * 5.0 * TAU,
            phase: phase * TAU,
            ticks,
        }
    }

    /// A scrap of shell.
    pub fn of_shell(from: Point, speed: Point, luck: [f32; 4]) -> Scrap {
        Scrap::new(Kind::Shell, &SHELL, from, speed, luck)
    }

    /// Where it is at an age, how far it is turned, and how flat it lies to the
    /// eye, 0 to 1.
    fn pose(&self, age: f32) -> (Point, f32, f32) {
        let [across, down] = self.throw.at(age);
        // What is left of the throw, 1 to 0: only once that is spent does a
        // feather rock.
        let thrown = (-SPIN_LOST * age).exp();
        let rocking = self.phase + ROCKING * age;
        if self.kind == Kind::Shell {
            return (
                [across, down],
                self.turn + self.spin * age / 60.0,
                (self.phase + 0.2 * age).cos().abs(),
            );
        }
        let rock = 1.0 - thrown;
        let place = [
            across + ROCK * rock * rocking.sin(),
            down - 0.35 * ROCK * rock * (2.0 * rocking).cos(),
        ];
        // At rest it lies level, one way round or the other, and leans the way
        // it rocks.
        let level = if self.spin < 0.0 { 0.0 } else { PI };
        let turn = level
            + (self.turn + self.spin) * thrown
            + LEAN * rock * rocking.cos();
        (place, turn, 0.35 + 0.65 * (self.phase + 0.11 * age).cos().abs())
    }
}

impl Passing for Scrap {
    fn ticks(&self) -> f32 {
        self.ticks
    }

    fn draw(&self, age: f32, sight: &mut Sight) {
        let (at, turn, flat) = self.pose(age);
        let opacity = ((self.ticks - age) / FADE_TICKS).clamp(0.0, 1.0) * 255.0;
        let inks = self.inks.map(|ink| scaled(ink, opacity as u32));
        let shape = sight.shapes.shape(self.kind, turn, flat);
        for spot in sight.spots(at, SIDE as f32 / 2.0) {
            let corner = spot.map(|at| (at - SIDE as f32 / 2.0).round() as i32);
            paint(sight.frame, shape, &inks, corner, sight.field);
        }
    }
}

/// Paints a shape in these inks with its corner on a pixel of the frame.
fn paint(
    frame: &mut Surface,
    shape: &Shape,
    inks: &[Pixel; 6],
    [left, top]: [i32; 2],
    within: Rect,
) {
    let whole = Rect::new(left, top, SIDE as i32, SIDE as i32);
    let seen = whole.intersection(within).intersection(Rect::of(frame));
    for y in seen.y..seen.bottom() {
        let shades = &shape[(y - top) as usize][(seen.x - left) as usize..];
        let row = &mut frame.row_mut(y as usize)
            [seen.x as usize..seen.right() as usize];
        for (under, &shade) in
            row.iter_mut().zip(shades).filter(|(_, shade)| **shade != CLEAR)
        {
            *under = over(*under, inks[usize::from(shade)]);
        }
    }
}

/// What the tests of the effects ask of a scrap.
#[cfg(test)]
impl Scrap {
    /// Whether it is a feather of a bird of these colours.
    pub fn is_of(&self, feathers: &Feathers) -> bool {
        self.inks[usize::from(FIRST_SHADE)..] == feathers[..]
    }

    /// How fast it was thrown.
    pub fn speed(&self) -> Point {
        self.throw.speed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::riders::Livery;
    use crate::gfx::colour::{BLACK, rgb};
    use crate::sim::state::Class;

    const LUCK: [f32; 4] = [0.2, 0.7, 0.4, 0.5];

    #[test]
    fn every_shape_is_whole_and_has_a_line_of_ink_around_it() {
        for shape in Shapes::draw().shapes {
            let at = |x: usize, y: usize| shape[y][x];
            let last = SIDE - 1;
            assert!(
                (0..SIDE).all(|n| [
                    at(n, 0),
                    at(n, last),
                    at(0, n),
                    at(last, n)
                ] == [CLEAR; 4]),
                "it is cut off"
            );
            let painted = (1..last)
                .flat_map(|y| (1..last).map(move |x| (x, y)))
                .filter(|&(x, y)| at(x, y) >= FIRST_SHADE);
            for (x, y) in painted.clone() {
                assert!(
                    [at(x - 1, y), at(x + 1, y), at(x, y - 1), at(x, y + 1)]
                        .iter()
                        .all(|beside| *beside != CLEAR)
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
        let painted = |shape: &Shape| {
            shape.iter().flatten().filter(|shade| **shade != CLEAR).count()
        };
        let level = shapes.shape(Kind::Feather, 0.0, 1.0);
        let [across, down] = [
            (0..SIDE)
                .filter(|x| level.iter().any(|row| row[*x] != CLEAR))
                .count(),
            level
                .iter()
                .filter(|row| row.iter().any(|shade| *shade != CLEAR))
                .count(),
        ];
        assert!(across > 2 * down, "{across} by {down}");
        let edge = shapes.shape(Kind::Feather, 0.0, 0.2);
        assert!(
            painted(edge) < painted(level)
                && painted(shapes.shape(Kind::Down, 0.0, 1.0)) < painted(level)
        );
    }

    #[test]
    fn a_feather_comes_down_slowly_and_a_piece_of_shell_drops() {
        let fallen = |kind| {
            let scrap = Scrap::new(kind, &SHELL, [0.0, 0.0], [0.0, -4.0], LUCK);
            scrap.pose(60.0).0[1]
        };
        assert!(
            (0.0..60.0).contains(&fallen(Kind::Feather)),
            "a feather fell {}",
            fallen(Kind::Feather)
        );
        assert!(
            fallen(Kind::Shell) > 100.0,
            "a piece of shell fell {}",
            fallen(Kind::Shell)
        );
    }

    #[test]
    fn a_feather_is_painted_in_the_colours_of_its_bird_and_fades_away() {
        let feathers = Livery::of(Class::Shadow).feathers();
        let scrap = Scrap::new(
            Kind::Feather,
            &feathers,
            [60.0, 60.0],
            [0.0, 0.0],
            LUCK,
        );
        let shapes = Shapes::draw();
        let shown = |age: f32| {
            let mut frame = Surface::filled(768, 200, BLACK);
            let field = Rect::of(&frame);
            scrap.draw(
                age,
                &mut Sight {
                    frame: &mut frame,
                    shapes: &shapes,
                    field,
                    clear_from: 0,
                    top: 0.0,
                    since: 0.0,
                },
            );
            frame
        };
        let bright = shown(1.0);
        let inks = [
            BLACK,
            rgb(0x04060F),
            feathers[0],
            feathers[1],
            feathers[2],
            feathers[3],
        ];
        assert!(bright.pixels().iter().all(|pixel| inks.contains(pixel)));
        assert!(feathers[1..].iter().all(|ink| bright.pixels().contains(ink)));
        assert!(
            shown(scrap.ticks()).pixels().iter().all(|pixel| *pixel == BLACK),
            "it goes out softly"
        );
    }
}
