//! What each moment of a run throws into the air.
use super::cast::feet_at;
use super::law::{Drift, Throw, way};
use super::lights::Ripple;
use super::points::{FIGURES, GREAT_FIGURES, Points};
use super::scraps::Scrap;
use super::shapes::ScrapKind;
use super::sparks::Spark;
use super::*;
use crate::gfx::colour::{dimmed, rgb};
use crate::gfx::plane::moved;
use crate::gfx::{Pixel, Point};
use crate::sim::event::Death;
use crate::sim::state::{Body, Side};
use crate::sim::tower::GOLD_RING;

/// The light of steel on steel, of gold, of the rings, of blood and lava, and
/// of air and dust stirred up.
const STEEL: Pixel = rgb(0xCDEBFF);
const GOLD: Pixel = rgb(0xFFB63C);
const CYAN: Pixel = rgb(0x38C0FF);
const EMBER: Pixel = rgb(0xFF5430);
const AIR: Pixel = rgb(0x2E5E92);
pub(super) const DUST: Pixel = rgb(0x586C8C);

/// The plume of a fallen knight's helmet, and the shell of an egg.
const PLUME: Feathers =
    [rgb(0xFF9A86), rgb(0xF0483A), rgb(0xC4202A), rgb(0x7E1020)];
const SHELL: Feathers =
    [rgb(0xFFFBEE), rgb(0xF6E3BC), rgb(0xD0A86E), rgb(0x8A6238)];

/// What points are written in. The cream and the gold are those of the words in
/// `ui::palette`.
const POINTS_CREAM: Pixel = rgb(0xFBEBD3);
const POINTS_GOLD: Pixel = rgb(0xFFC83C);
const POINTS_CYAN: Pixel = rgb(0x5CD8FF);
/// An egg chain this long is worth shouting about.
const LONG_CHAIN: i64 = 4;

impl Effects {
    /// The points for something well done: the great ones are larger.
    pub(super) fn award(&mut self, award: Award, amount: i64, at: Point) {
        let (ink, figures) = match award {
            Award::Joust { .. } => (POINTS_CREAM, &FIGURES),
            Award::Ring { .. } => (POINTS_CYAN, &FIGURES),
            Award::Egg { chain: LONG_CHAIN.. } | Award::RoundClear { .. } => {
                (POINTS_GOLD, &GREAT_FIGURES)
            }
            _ => (POINTS_GOLD, &FIGURES),
        };
        self.rise(Points::won(amount, ink, figures, at));
    }

    /// Air goes down under the wing that beat.
    pub(super) fn wing_beat(&mut self, flap: Flap, feet: Point) {
        let aside = match flap {
            Flap::Left => -14.0,
            Flap::Right => 14.0,
            Flap::Straight | Flap::Late => 0.0,
        };
        let at = [feet[0] + aside, feet[1] + 4.0];
        let ripple = Ripple { at, reach: 34.0, squash: 0.3, light: AIR };
        self.air.ripples.add(ripple, 13.0);
    }

    /// The bird folds its wings and dives: it breaks through the air, which
    /// streams past.
    pub(super) fn dive(&mut self, side: Side, at: Point) {
        let light = dimmed(STEEL, 0.7);
        let ripple = Ripple { at, reach: 76.0, squash: 0.34, light };
        self.air.ripples.add(ripple, 16.0);
        for _ in 0..9 {
            let from = [
                at[0] + self.luck.roll(-44.0, 44.0),
                at[1] + self.luck.roll(-60.0, 40.0),
            ];
            let speed = [
                side.sign() as f32 * self.luck.roll(1.0, 3.0),
                self.luck.roll(16.0, 26.0),
            ];
            let tail = self.luck.roll(5.0, 9.0);
            let ticks = self.luck.roll(14.0, 24.0);
            let throw = Throw { from, speed, drift: Drift::WIND };
            let light = dimmed(STEEL, 0.6);
            let streak = Spark { throw, light, across: 2, tail };
            self.air.sparks.add(streak, ticks);
        }
    }

    pub(super) fn die(&mut self, player: Jouster, cause: Death) {
        let sparks = if cause == Death::Lava { EMBER } else { STEEL };
        self.flare_up(player.at, EMBER, 130.0);
        self.strike(player.at, sparks, 22, 12.0);
        self.pluck(player, [0.0, -2.0], 26, 11.0);
        self.pluck(Jouster { feathers: PLUME, ..player }, [0.0, -4.0], 4, 7.0);
        self.jolt.hit(Hit::Death);
    }

    /// The bird stands on an island that it will come back to.
    pub(super) fn reach_refuge(&mut self, feet: Point) {
        let light = dimmed(GOLD, 0.8);
        let ripple = Ripple { at: feet, reach: 130.0, squash: 0.12, light };
        self.air.ripples.add(ripple, 30.0);
        self.sprinkle(feet, GOLD, 6, 40.0);
    }

    /// Lances met level: steel on steel, and a feather or two from each.
    pub(super) fn clash(&mut self, a: Jouster, b: Jouster) {
        let between = moved(a.at, way(a.at, b.at), 0.5);
        self.flare_up(between, STEEL, 58.0);
        self.strike(between, STEEL, 12, 9.0);
        self.pluck(a, [0.0, 0.0], 2, 5.0);
        self.pluck(b, [0.0, 0.0], 2, 5.0);
        self.jolt.hit(Hit::Clash);
    }

    /// The player struck a rival from the saddle: its feathers fly on the way
    /// it was struck.
    pub(super) fn unseat(&mut self, player: Jouster, rival: Jouster) {
        let [across, down] = way(player.at, rival.at);
        // Never nothing, though a bird that rises straight up can be where the
        // rival is.
        let far = across.hypot(down).max(1.0);
        let push = [4.0 * across / far, 4.0 * down / far - 1.0];
        self.flare_up(rival.at, GOLD, 100.0);
        self.strike(rival.at, GOLD, 20, 13.0);
        self.pluck(rival, push, 15, 9.0);
        self.jolt.hit(Hit::Win);
    }

    /// The more eggs in a row, the more it glitters.
    pub(super) fn take_egg(&mut self, at: Point, chain: i64) {
        let row = chain.clamp(1, 6) as f32;
        self.flare(at, GOLD, 30.0 + 7.0 * row);
        self.sprinkle(at, GOLD, 4 + 2 * row as usize, 26.0 + 4.0 * row);
    }

    pub(super) fn hatch(&mut self, at: Point) {
        for _ in 0..9 {
            let speed = [self.luck.roll(-6.0, 6.0), self.luck.roll(-9.0, -2.0)];
            let throw = Throw { from: at, speed, drift: Drift::SHELL };
            let luck = self.luck.three();
            let ticks = self.luck.roll(50.0, 70.0);
            let scrap = Scrap::new(ScrapKind::Shell, &SHELL, throw, luck);
            self.air.scraps.add(scrap, ticks);
        }
        self.puff(at, 5, 3.0);
    }

    pub(super) fn take_ring(&mut self, at: Point) {
        self.flare_up(at, CYAN, 92.0);
        self.sprinkle(at, CYAN, 16, 58.0);
    }

    pub(super) fn open_gold_ring(&mut self) {
        self.flare(ring_at(GOLD_RING), GOLD, 120.0);
    }

    pub(super) fn take_gold_ring(&mut self) {
        let at = ring_at(GOLD_RING);
        self.flare_up(at, GOLD, 280.0);
        self.strike(at, GOLD, 48, 24.0);
        self.sprinkle(at, GOLD, 44, 190.0);
        self.jolt.hit(Hit::Win);
    }

    /// The gold ring strikes everyone else down: a rider in the saddle, or
    /// whatever was left of one.
    pub(super) fn blast(&mut self, victim: Jouster, armed: bool, amount: i64) {
        self.flare(victim.at, GOLD, 64.0);
        self.strike(victim.at, GOLD, 8, 9.0);
        if armed {
            self.pluck(victim, [0.0, -2.0], 9, 8.0);
        }
        if amount > 0 {
            self.rise(Points::won(amount, POINTS_GOLD, &FIGURES, victim.at));
        }
    }

    /// The player's bird is there, out of nothing.
    pub fn arrive(&mut self, state: &State) {
        let Body { x, y, .. } = state.player.body;
        let at = middle_at(x, y);
        let light = self.plumage[1];
        self.flare_up(at, light, 84.0);
        self.sprinkle(at, light, 14, 60.0);
    }

    /// The player's bird came down on an island: dust, and a small jolt.
    pub fn land(&mut self, state: &State) {
        let Body { x, y, .. } = state.player.body;
        let at = feet_at(x, y);
        let ripple = Ripple { at, reach: 52.0, squash: 0.2, light: DUST };
        self.air.ripples.add(ripple, 14.0);
        self.puff(at, 8, 5.0);
        self.jolt.hit(Hit::Landing);
    }
}
