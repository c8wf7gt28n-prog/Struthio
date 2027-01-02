//! Feathers and eggshell in the air: what a blow and a hatching leave there. A
//! feather flies off, stops, and rocks its way down; a piece of shell tumbles
//! and drops.
use super::air::{Passing, Sight};
use super::law::Throw;
use super::shapes::{SHADES, ScrapKind, Shape};
use crate::art::riders::Feathers;
use crate::gfx::colour::{of_255, rgb, scaled};
use crate::gfx::{Pixel, Point};
use crate::sim::rules::TICKS_PER_SECOND;
use std::f32::consts::{PI, TAU};

const OUTLINE_INK: Pixel = rgb(0x04060F);
/// A scrap fades over its last ticks.
const FADE_TICKS: f32 = 22.0;
/// A falling feather rocks this far to each side in frame pixels, tilts so far
/// in radians, and does it so fast.
const ROCK: f32 = 17.0;
const LEAN: f32 = 0.75;
const ROCKING: f32 = 0.075;
/// At first it spins, and in each tick it loses this share of what is left of
/// its spin.
const SPIN_LOST: f32 = 0.05;

/// A feather or a piece of shell in the air.
pub struct Scrap {
    kind: ScrapKind,
    /// What each shade of its shape is painted in.
    inks: [Pixel; SHADES],
    throw: Throw,
    /// How far it is turned when it is thrown, and its spin, in radians. A
    /// piece of shell turns by its spin in a second; a feather loses both, until
    /// it lies level.
    turn: f32,
    spin: f32,
    /// Where in its rocking it begins, in radians.
    phase: f32,
}

/// How a scrap hangs in the air: where, how far it is turned, in radians, and
/// how flat it lies to the eye, 0 to 1.
struct Bearing {
    at: Point,
    turn: f32,
    flat: f32,
}

impl Scrap {
    /// A scrap of these colours. `luck` makes it unlike any other: three
    /// numbers from 0 to 1.
    pub fn new(
        kind: ScrapKind,
        colours: &Feathers,
        throw: Throw,
        luck: [f32; 3],
    ) -> Scrap {
        let [light, pale, deep, dark] = *colours;
        let [turn, spin, phase] = luck;
        Scrap {
            kind,
            inks: [OUTLINE_INK, light, pale, deep, dark],
            throw,
            turn: turn * TAU,
            spin: (spin - 0.5) * 5.0 * TAU,
            phase: phase * TAU,
        }
    }

    fn bearing(&self, age: f32) -> Bearing {
        match self.kind {
            ScrapKind::Feather | ScrapKind::Down => self.rocking(age),
            ScrapKind::Shell => self.tumbling(age),
        }
    }

    fn rocking(&self, age: f32) -> Bearing {
        let [across, down] = self.throw.at(age);
        // What is left of the throw, 1 to 0: only once that is spent does a
        // feather rock.
        let thrown = (-SPIN_LOST * age).exp();
        let rock = 1.0 - thrown;
        let swing = self.phase + ROCKING * age;
        // At rest it lies level, one way round or the other, and leans the way
        // it rocks.
        let level = if self.spin < 0.0 { 0.0 } else { PI };
        Bearing {
            at: [
                across + ROCK * rock * swing.sin(),
                down - 0.35 * ROCK * rock * (2.0 * swing).cos(),
            ],
            turn: level
                + (self.turn + self.spin) * thrown
                + LEAN * rock * swing.cos(),
            flat: 0.35 + 0.65 * (self.phase + 0.11 * age).cos().abs(),
        }
    }

    fn tumbling(&self, age: f32) -> Bearing {
        Bearing {
            at: self.throw.at(age),
            turn: self.turn + self.spin * age / TICKS_PER_SECOND as f32,
            flat: (self.phase + 0.2 * age).cos().abs(),
        }
    }
}

impl Passing for Scrap {
    fn draw(&self, age: f32, ticks: f32, sight: &mut Sight) {
        let Bearing { at, turn, flat } = self.bearing(age);
        let shape = sight.shapes.shape(self.kind, turn, flat);
        let opacity = of_255((ticks - age) / FADE_TICKS);
        let inks = self.inks.map(|ink| scaled(ink, opacity));
        for spot in sight.spots(at, Shape::REACH) {
            shape.paint(sight.frame, spot, &inks);
        }
    }
}

/// What the tests of the effects ask of a scrap.
#[cfg(test)]
impl Scrap {
    /// Whether it is a feather of a bird of these colours.
    pub fn is_of(&self, feathers: &Feathers) -> bool {
        self.inks[1..] == feathers[..]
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
    use crate::gfx::Surface;
    use crate::gfx::colour::{BLACK, WHITE};
    use crate::sim::state::Class;
    use crate::view::fx::law::Drift;
    use crate::view::fx::shapes::Shapes;

    const LUCK: [f32; 3] = [0.2, 0.7, 0.4];

    #[test]
    fn a_feather_comes_down_slowly_and_a_piece_of_shell_drops() {
        let fallen = |kind, drift| {
            let throw = Throw { from: [0.0, 0.0], speed: [0.0, -4.0], drift };
            let scrap = Scrap::new(kind, &[WHITE; 4], throw, LUCK);
            scrap.bearing(60.0).at[1]
        };
        let feather = fallen(ScrapKind::Feather, Drift::FEATHER);
        let shell = fallen(ScrapKind::Shell, Drift::SHELL);
        assert!((0.0..60.0).contains(&feather), "a feather fell {feather}");
        assert!(shell > 100.0, "a piece of shell fell {shell}");
    }

    #[test]
    fn a_feather_is_painted_in_the_colours_of_its_bird_and_fades_away() {
        let feathers = Livery::of(Class::Shadow).feathers();
        let throw = Throw {
            from: [60.0, 60.0],
            speed: [0.0, 0.0],
            drift: Drift::FEATHER,
        };
        let scrap = Scrap::new(ScrapKind::Feather, &feathers, throw, LUCK);
        let shapes = Shapes::draw();
        let shown = |age: f32| {
            let mut frame = Surface::filled(768, 200, BLACK);
            scrap.draw(
                age,
                100.0,
                &mut Sight {
                    frame: &mut frame,
                    shapes: &shapes,
                    zero: 0.0,
                    clear_from: 0,
                    lag: 0.0,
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
            shown(100.0).pixels().iter().all(|pixel| *pixel == BLACK),
            "it goes out softly"
        );
    }
}
