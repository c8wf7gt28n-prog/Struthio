//! The ways to throw things into the air, of which every moment is made.
use super::law::{Drift, Throw};
use super::lights::{Dust, Flash, Gleam, Ripple};
use super::moments::DUST;
use super::points::Points;
use super::scraps::Scrap;
use super::shapes::ScrapKind;
use super::sparks::{Glitter, Spark};
use super::*;
use crate::gfx::colour::dimmed;
use crate::gfx::plane::moved;
use crate::gfx::{Pixel, Point};

/// No light reaches further than this, in frame pixels: a wider one takes
/// longer to draw than it is worth.
const WIDEST_LIGHT: f32 = 460.0;

impl Effects {
    /// A blow of some size that lights up everything about it.
    pub(super) fn flare_up(&mut self, at: Point, light: Pixel, size: f32) {
        let reach = (3.2 * size).min(WIDEST_LIGHT);
        let flash = Flash { at, reach, light: dimmed(light, 0.6) };
        self.air.flashes.add(flash, shining(size));
        self.flare(at, light, size);
    }

    /// The light of a blow: a gleam with arms so long, and a ripple that runs
    /// out from it.
    pub(super) fn flare(&mut self, at: Point, light: Pixel, size: f32) {
        let soft = dimmed(light, 0.8);
        let ripple = Ripple { at, reach: 1.3 * size, squash: 1.0, light: soft };
        self.air.ripples.add(ripple, 1.5 * shining(size));
        self.air.gleams.add(Gleam { at, arm: size, light }, shining(size));
    }

    /// Strikes sparks from a place, the fastest at `speed` frame pixels a tick.
    pub(super) fn strike(
        &mut self,
        at: Point,
        light: Pixel,
        count: usize,
        speed: f32,
    ) {
        for _ in 0..count {
            let speed = self.luck.any_way(speed);
            let ticks = self.luck.roll(14.0, 32.0);
            let throw = Throw { from: at, speed, drift: Drift::SPARK };
            let spark = Spark { throw, light, across: 3, tail: 2.5 };
            self.air.sparks.add(spark, ticks);
        }
    }

    /// Feathers fly from a rider, the fastest at `speed`, and all of them
    /// pushed the same way besides.
    pub(super) fn pluck(
        &mut self,
        rider: Jouster,
        push: Point,
        count: usize,
        speed: f32,
    ) {
        let kinds = [ScrapKind::Feather, ScrapKind::Feather, ScrapKind::Down];
        for kind in kinds.into_iter().cycle().take(count) {
            let from = [
                rider.at[0] + self.luck.roll(-16.0, 16.0),
                rider.at[1] + self.luck.roll(-14.0, 14.0),
            ];
            let speed = moved(self.luck.any_way(speed), push, 1.0);
            let throw = Throw { from, speed, drift: Drift::FEATHER };
            let luck = self.luck.three();
            let ticks = self.luck.roll(78.0, 132.0);
            let scrap = Scrap::new(kind, &rider.feathers, throw, luck);
            self.air.scraps.add(scrap, ticks);
        }
    }

    /// Sprinkles glitter about a place.
    pub(super) fn sprinkle(
        &mut self,
        at: Point,
        light: Pixel,
        count: usize,
        reach: f32,
    ) {
        for _ in 0..count {
            let [across, down] = self.luck.any_way(reach);
            let throw = Throw {
                from: [at[0] + across, at[1] + down],
                speed: [0.04 * across, 0.04 * down - 0.8],
                drift: Drift::GLITTER,
            };
            let arm = self.luck.roll(9.0, 22.0);
            let phase = self.luck.roll(0.0, 1.0);
            let ticks = self.luck.roll(26.0, 60.0);
            self.air.glitter.add(Glitter { throw, arm, light, phase }, ticks);
        }
    }

    /// Blows dust along the ground, to the one side and the other in turn.
    pub(super) fn puff(&mut self, at: Point, count: usize, speed: f32) {
        for side in [1.0, -1.0].into_iter().cycle().take(count) {
            let along = side * self.luck.roll(speed / 4.0, speed);
            let speed = [along, self.luck.roll(-0.8, 0.0)];
            let reach = self.luck.roll(10.0, 20.0);
            let ticks = self.luck.roll(14.0, 26.0);
            let throw = Throw { from: at, speed, drift: Drift::DUST };
            self.air.dust.add(Dust { throw, reach, light: DUST }, ticks);
        }
    }

    /// Points rise, above all that are in their way.
    pub(super) fn rise(&mut self, points: Points) {
        let points = points.above(self.air.points.iter().collect());
        self.air.points.add(points, 58.0);
    }
}

/// How many ticks a light shines for its size.
fn shining(size: f32) -> f32 {
    11.0 + size / 14.0
}
