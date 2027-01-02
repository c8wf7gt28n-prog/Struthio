//! The one law that everything thrown into the air obeys: it flies off, the air
//! slows it down, and in the end it falls as fast as the air lets it. So where
//! a thing is depends on nothing but how it was thrown and how long ago.
use crate::gfx::Point;
use crate::gfx::plane::from_to;
use crate::sim::rules::WORLD_WIDTH;
use crate::view::camera::ACROSS;

/// How the air takes a thing.
#[derive(Clone, Copy, Debug)]
pub struct Drift {
    /// The share of its speed that the air takes from it in a tick.
    pub drag: f32,
    /// How fast it falls in the end, in frame pixels a tick. What is lighter
    /// than air rises: less than nothing.
    pub fall: f32,
}

/// How it takes each of the things that are thrown into it.
impl Drift {
    pub const FEATHER: Drift = Drift { drag: 0.085, fall: 1.25 };
    pub const SHELL: Drift = Drift { drag: 0.03, fall: 9.0 };
    pub const SPARK: Drift = Drift { drag: 0.09, fall: 4.0 };
    pub const GLITTER: Drift = Drift { drag: 0.06, fall: 0.8 };
    pub const DUST: Drift = Drift { drag: 0.14, fall: -0.4 };
    pub const WIND: Drift = Drift { drag: 0.16, fall: 0.0 };
}

/// From where a thing was thrown, how fast in frame pixels a tick, and how the
/// air takes it.
#[derive(Clone, Copy, Debug)]
pub struct Throw {
    pub from: Point,
    pub speed: Point,
    pub drift: Drift,
}

impl Throw {
    /// Where the thing is so many ticks after it was thrown.
    pub fn at(&self, age: f32) -> Point {
        let Drift { drag, fall } = self.drift;
        let flown = (1.0 - (-drag * age).exp()) / drag;
        [
            self.from[0] + self.speed[0] * flown,
            self.from[1] + self.speed[1] * flown + fall * (age - flown),
        ]
    }
}

/// Once round the world, in frame pixels.
pub const AROUND: f32 = (WORLD_WIDTH * ACROSS) as f32;

/// How far it is from one place of the tower to another, across and down, the
/// short way round the world.
pub fn way(from: Point, to: Point) -> Point {
    const HALFWAY: f32 = AROUND / 2.0;
    let [across, down] = from_to(from, to);
    [(across + HALFWAY).rem_euclid(AROUND) - HALFWAY, down]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_thrown_flies_off_slows_down_and_falls_as_fast_as_the_air_lets_it()
     {
        let throw = Throw {
            from: [100.0, 200.0],
            speed: [6.0, -8.0],
            drift: Drift { drag: 0.1, fall: 1.5 },
        };
        assert_eq!(throw.at(0.0), [100.0, 200.0]);
        let step = |age: f32| {
            [0, 1].map(|axis| throw.at(age + 1.0)[axis] - throw.at(age)[axis])
        };
        assert!(
            step(0.0)[0] > 5.0 && step(0.0)[1] < -6.0,
            "at first it goes where it was thrown"
        );
        assert!(step(100.0)[0] < 0.01, "in the end it goes nowhere");
        assert!((step(100.0)[1] - 1.5).abs() < 0.01, "but down");
    }

    #[test]
    fn the_way_between_two_places_is_the_short_one() {
        assert_eq!(way([700.0, 10.0], [60.0, 30.0]), [128.0, 20.0]);
        assert_eq!(way([60.0, 30.0], [700.0, 10.0]), [-128.0, -20.0]);
        assert_eq!(way([100.0, 0.0], [400.0, 0.0]), [300.0, 0.0]);
    }
}
