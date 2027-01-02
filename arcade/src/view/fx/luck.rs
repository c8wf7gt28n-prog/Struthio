//! Chance, where it is no part of the rules: no two sparks fly alike, and the
//! run knows nothing of it.
use crate::gfx::{Point, chance};
use std::f32::consts::TAU;

/// It counts how often it was asked, so that every answer is another.
#[derive(Default)]
pub struct Luck {
    asked: u32,
}

impl Luck {
    /// A number from `least` to `most`.
    pub fn roll(&mut self, least: f32, most: f32) -> f32 {
        const SALT: u32 = 41;
        self.asked += 1;
        least + (most - least) * chance(self.asked, SALT)
    }

    /// Three numbers from 0 to 1.
    pub fn three(&mut self) -> [f32; 3] {
        std::array::from_fn(|_| self.roll(0.0, 1.0))
    }

    /// Off any way, from a quarter of `most` up to all of it.
    pub fn any_way(&mut self, most: f32) -> Point {
        let (sin, cos) = self.roll(0.0, TAU).sin_cos();
        let far = self.roll(0.25 * most, most);
        [cos * far, sin * far]
    }
}
