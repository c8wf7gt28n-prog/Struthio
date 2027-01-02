//! The light of a blow: the four-pointed gleam of the box where it was
//! struck, a ripple that runs out from there, and the light that both throw on
//! everything about them.
use super::air::{Passing, Sight};
use super::law::Throw;
use crate::gfx::colour::{WHITE, dimmed};
use crate::gfx::{Hoop, Pixel, Point};

/// A gleam and a flash take this long to flare up.
const FLARE_TICKS: f32 = 2.0;
/// The heart of a gleam is white, out to this share of its arms.
const GLEAM_HEART: f32 = 0.5;
/// How far the light of a ripple reaches to each side of it, as it sets out and
/// in the end.
const RIPPLE_REACH: [f32; 2] = [9.0, 3.0];

/// How far a light has flared up and died down again at an age, 0 to 1.
fn flared(age: f32, ticks: f32) -> f32 {
    (0.4 + 0.6 * age / FLARE_TICKS).min(1.0) * (1.0 - age / ticks)
}

/// A star of light with four points.
pub struct Gleam {
    pub at: Point,
    pub arm: f32,
    pub light: Pixel,
}

impl Passing for Gleam {
    fn draw(&self, age: f32, ticks: f32, sight: &mut Sight) {
        let strength = flared(age, ticks);
        let arm = self.arm * strength.sqrt();
        let [light, heart] =
            [self.light, WHITE].map(|light| dimmed(light, 2.0 * strength));
        for spot in sight.spots(self.at, self.arm) {
            sight.frame.star(spot, arm, light);
            sight.frame.star(spot, GLEAM_HEART * arm, heart);
        }
    }
}

/// A circle of light that runs out from where it began.
pub struct Ripple {
    pub at: Point,
    /// How far it runs, across.
    pub reach: f32,
    /// How high it is for its width: a ripple along the ground is nearly flat.
    pub squash: f32,
    pub light: Pixel,
}

impl Passing for Ripple {
    fn draw(&self, age: f32, ticks: f32, sight: &mut Sight) {
        let left = 1.0 - age / ticks;
        // It sets out fast and slows down as it fades.
        let radius = self.reach * (1.0 - left * left * left);
        let [first, last] = RIPPLE_REACH;
        let reach = last + (first - last) * left;
        let hoop = Hoop { radius, reach, squash: self.squash };
        for spot in sight.spots(self.at, self.reach + first) {
            sight.frame.hoop(spot, hoop, dimmed(self.light, left));
        }
    }
}

/// The light a blow throws on all that is about it.
pub struct Flash {
    pub at: Point,
    pub reach: f32,
    pub light: Pixel,
}

impl Passing for Flash {
    fn draw(&self, age: f32, ticks: f32, sight: &mut Sight) {
        let strength = flared(age, ticks);
        let light = dimmed(self.light, strength * strength);
        for spot in sight.spots(self.at, self.reach) {
            sight.frame.glow(spot, self.reach, light);
        }
    }
}

/// A soft puff of dust: it spreads as it drifts away.
pub struct Dust {
    pub throw: Throw,
    pub reach: f32,
    pub light: Pixel,
}

impl Passing for Dust {
    fn draw(&self, age: f32, ticks: f32, sight: &mut Sight) {
        let left = 1.0 - age / ticks;
        let reach = self.reach * (1.0 - 0.6 * left);
        for spot in sight.spots(self.throw.at(age), reach) {
            sight.frame.glow(spot, reach, dimmed(self.light, left));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::Surface;
    use crate::gfx::colour::{BLACK, unpack};
    use crate::view::fx::shapes::Shapes;

    /// How far from its middle a thing lights the frame, across, and how bright
    /// it is at its brightest.
    fn seen(thing: &impl Passing, age: f32, ticks: f32) -> (i32, u8) {
        let mut frame = Surface::filled(768, 400, BLACK);
        thing.draw(
            age,
            ticks,
            &mut Sight {
                frame: &mut frame,
                shapes: &Shapes::draw(),
                zero: 0.0,
                clear_from: 0,
                lag: 0.0,
            },
        );
        let lit = |x: &i32| frame.rows().any(|row| row[*x as usize] != BLACK);
        let brightest = frame
            .pixels()
            .iter()
            .map(|pixel| unpack(*pixel)[1])
            .max()
            .unwrap_or(0);
        ((384..768).filter(lit).max().map_or(0, |x| x - 384), brightest)
    }

    const MIDDLE: Point = [384.0, 200.0];

    #[test]
    fn a_gleam_flares_up_and_dies_down() {
        let gleam = Gleam { at: MIDDLE, arm: 90.0, light: WHITE };
        let arms = [0.0, 2.0, 6.0, 13.0].map(|age| seen(&gleam, age, 14.0).0);
        assert!(
            arms[0] < arms[1]
                && arms[1] > arms[2]
                && arms[2] > arms[3]
                && arms[3] > 0,
            "{arms:?}"
        );
    }

    #[test]
    fn a_ripple_runs_out_and_fades() {
        let ripple =
            Ripple { at: MIDDLE, reach: 120.0, squash: 1.0, light: WHITE };
        let [start, middle, end] =
            [1.0, 6.0, 18.0].map(|age| seen(&ripple, age, 20.0));
        assert!(
            start.0 < middle.0 && middle.0 < end.0 && end.0 <= 124,
            "{start:?} {middle:?} {end:?}"
        );
        assert!(start.1 > middle.1 && middle.1 > end.1);
    }

    #[test]
    fn a_flash_lights_all_that_is_near_and_is_soon_over() {
        let flash = Flash { at: MIDDLE, reach: 150.0, light: WHITE };
        let [bright, dim] = [2.0, 11.0].map(|age| seen(&flash, age, 12.0));
        assert!(
            bright.0 > 100 && bright.1 > 150 && dim.1 < 10,
            "{bright:?} {dim:?}"
        );
    }
}
