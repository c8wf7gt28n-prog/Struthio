//! Specks of light: the sparks a blow strikes, and the glitter of something
//! won.
use super::air::{Passing, Sight};
use super::law::Throw;
use crate::gfx::Pixel;
use crate::gfx::colour::dimmed;
use crate::gfx::plane::{from_to, moved};
use std::f32::consts::TAU;

/// How often a point of glitter twinkles in a tick.
const TWINKLES: f32 = 0.09;

/// A streak of light that flies off.
pub struct Spark {
    pub throw: Throw,
    pub light: Pixel,
    /// How broad it is, and of how many of its last ticks it draws the light
    /// behind it.
    pub across: i32,
    pub tail: f32,
}

impl Passing for Spark {
    fn draw(&self, age: f32, ticks: f32, sight: &mut Sight) {
        let head = self.throw.at(age);
        let tail = self.throw.at((age - self.tail).max(0.0));
        let back = from_to(head, tail);
        let reach = back[0].abs().max(back[1].abs()) + self.across as f32;
        let light = dimmed(self.light, 1.0 - age / ticks);
        for spot in sight.spots(head, reach) {
            let tail = moved(spot, back, 1.0);
            sight.frame.streak(tail, spot, self.across, light);
        }
    }
}

/// A small star that twinkles as it drifts down.
pub struct Glitter {
    pub throw: Throw,
    pub arm: f32,
    pub light: Pixel,
    /// Where in its twinkling it begins, in turns.
    pub phase: f32,
}

impl Passing for Glitter {
    fn draw(&self, age: f32, ticks: f32, sight: &mut Sight) {
        let twinkle = 0.6 + 0.4 * ((self.phase + age * TWINKLES) * TAU).sin();
        let strength = twinkle * (1.5 * (1.0 - age / ticks)).min(1.0);
        let light = dimmed(self.light, strength);
        for spot in sight.spots(self.throw.at(age), self.arm) {
            sight.frame.star(spot, self.arm * strength, light);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::Surface;
    use crate::gfx::colour::{BLACK, WHITE, unpack};
    use crate::view::fx::law::Drift;
    use crate::view::fx::shapes::Shapes;

    /// All the light a speck sheds at an age.
    fn shed(speck: &impl Passing, age: f32, ticks: f32) -> u32 {
        let mut frame = Surface::filled(768, 300, BLACK);
        let shapes = Shapes::draw();
        let mut sight = Sight {
            frame: &mut frame,
            shapes: &shapes,
            zero: 0.0,
            clear_from: 0,
            lag: 0.0,
        };
        speck.draw(age, ticks, &mut sight);
        frame.pixels().iter().map(|pixel| u32::from(unpack(*pixel)[1])).sum()
    }

    fn thrown(speed: [f32; 2]) -> Throw {
        Throw {
            from: [300.0, 150.0],
            speed,
            drift: Drift { drag: 0.1, fall: 1.0 },
        }
    }

    #[test]
    fn a_spark_is_a_streak_that_shortens_as_it_slows_and_goes_out() {
        let spark = Spark {
            throw: thrown([12.0, 0.0]),
            light: WHITE,
            across: 3,
            tail: 2.5,
        };
        let [early, late, last] =
            [4.0, 20.0, 29.9].map(|age| shed(&spark, age, 30.0));
        assert!(
            early > 2 * late && late > last && last < 200,
            "{early} {late} {last}"
        );
    }

    #[test]
    fn glitter_twinkles_and_goes_out() {
        let glitter = Glitter {
            throw: thrown([0.0, 0.0]),
            arm: 16.0,
            light: WHITE,
            phase: 0.0,
        };
        let light: Vec<u32> =
            (0..24).map(|age| shed(&glitter, age as f32, 60.0)).collect();
        let rises = light.windows(2).any(|pair| pair[1] > pair[0]);
        let falls = light.windows(2).any(|pair| pair[1] < pair[0]);
        assert!(rises && falls && shed(&glitter, 59.9, 60.0) < 50);
    }
}
