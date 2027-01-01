//! What a moment of the run looks like beyond the world itself: the jolt of a
//! hit and the light it throws, the sparks and feathers that fly, and the
//! points rising from where they were won.
//!
//! This is where it is decided which moment throws what into the air. How each
//! of those things flies and looks is told in the modules below.
mod air;
mod lights;
mod points;
mod scraps;
mod sparks;

use super::camera::{ACROSS, DOWN};
use super::world::Shot;
use crate::art::riders::{Feathers, Livery, PLAYERS_OWN};
use crate::gfx::chance::chance;
use crate::gfx::colour::rgb;
use crate::gfx::light::dimmed;
use crate::gfx::{Pixel, Point, Rect, Surface};
use crate::sim::State;
use crate::sim::event::{Award, Death, Event};
use crate::sim::rules::BIRD;
use crate::sim::state::{Body, Flap, Side};
use crate::sim::tower::GOLD_RING;
use air::{Drift, Flock, Sight, Throw, way};
use lights::{Dust, Flash, Gleam, Wave};
use points::Points;
use scraps::{Kind, Scrap, Shapes};
use sparks::{Glitter, Spark};
use std::f32::consts::TAU;

/// The light of steel on steel, of gold, of the rings, of blood and lava, and
/// of air and dust stirred up.
const STEEL: Pixel = rgb(0xCDEBFF);
const GOLD: Pixel = rgb(0xFFB63C);
const CYAN: Pixel = rgb(0x38C0FF);
const EMBER: Pixel = rgb(0xFF5430);
const AIR: Pixel = rgb(0x2E5E92);
const DUST: Pixel = rgb(0x586C8C);

/// The plume of a fallen knight's helmet.
const PLUME: Feathers =
    [rgb(0xFF9A86), rgb(0xF0483A), rgb(0xC4202A), rgb(0x7E1020)];

const POINTS_CREAM: u32 = 0xFBEBD3;
const POINTS_GOLD: u32 = 0xFFC83C;
const POINTS_CYAN: u32 = 0x5CD8FF;
/// Points stand this far above the middle of a bird, in frame pixels.
const OVERHEAD: f32 = 48.0;
/// An egg chain this long is worth shouting about.
const LONG_CHAIN: i64 = 4;

/// No light reaches further than this, in frame pixels: a wider one takes
/// longer to draw than it is worth.
const WIDEST_LIGHT: f32 = 460.0;

const SPARK_IN_AIR: Drift = Drift { drag: 0.09, fall: 4.0 };
const GLITTER_IN_AIR: Drift = Drift { drag: 0.06, fall: 0.8 };
const DUST_IN_AIR: Drift = Drift { drag: 0.14, fall: -0.4 };
const WIND: Drift = Drift { drag: 0.16, fall: 0.0 };

/// Frame pixels to a pixel of the old game's art, by which it measured its
/// jolts.
const SCALE: i32 = 3;

/// The old game's jolt: where the picture sits, in pixels of its art, on each
/// tick of a hit.
const JOLT_STEPS: [[i32; 2]; 6] =
    [[1, 0], [-1, 1], [0, -1], [1, 1], [-1, 0], [0, 1]];
/// A hard hit jolts twice as far for this many ticks.
const HARD_TICKS: u8 = 3;

/// How a hit jolts the picture: for how long, and whether hard at first.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Hit {
    ticks: u8,
    hard: bool,
}

const LANDING: Hit = Hit { ticks: 3, hard: false };
const CLASH: Hit = Hit { ticks: 5, hard: false };
const WIN: Hit = Hit { ticks: 8, hard: true };
const DEATH: Hit = Hit { ticks: 11, hard: true };
const GOLDEN: Hit = Hit { ticks: 8, hard: true };

struct Jolt {
    age: u8,
    hit: Hit,
}

/// Everything in the air, in the order it is drawn.
#[derive(Default)]
struct Air {
    flashes: Flock<Flash>,
    waves: Flock<Wave>,
    dust: Flock<Dust>,
    scraps: Flock<Scrap>,
    sparks: Flock<Spark>,
    glitter: Flock<Glitter>,
    gleams: Flock<Gleam>,
    points: Flock<Points>,
}

/// Everything that is in the air after the moments of a run.
pub struct Effects {
    shapes: Shapes,
    /// The colours of the player's bird.
    plumage: Feathers,
    air: Air,
    jolt: Option<Jolt>,
    /// How much of a tick went by at the last one: less than the whole in slow
    /// motion.
    pace: f32,
    /// How often chance was asked where something flies: that is no part of the
    /// rules.
    asked: u32,
}

impl Default for Effects {
    fn default() -> Effects {
        Effects::new()
    }
}

impl Effects {
    pub fn new() -> Effects {
        let shapes = Shapes::draw();
        Effects {
            shapes,
            plumage: PLAYERS_OWN,
            air: Air::default(),
            jolt: None,
            pace: 1.0,
            asked: 0,
        }
    }

    /// The player's bird loses feathers of these colours.
    pub fn dress_player(&mut self, plumage: &Feathers) {
        self.plumage = *plumage;
    }

    /// Nothing is in the air: for a run that begins.
    pub fn clear(&mut self) {
        self.air = Air::default();
        self.jolt = None;
    }

    /// Takes in what happened in a tick of the run, which left it as `state`.
    pub fn take_in(&mut self, events: &[Event], state: &State) {
        let bird = &state.player.body;
        let player = Rider { at: middle(bird), feathers: self.plumage };
        let rider = |id: i64| {
            let rival = state.actors.iter().find(|actor| actor.id == id);
            rival.map_or(player, |rival| Rider {
                at: middle(&rival.body),
                feathers: Livery::of(rival.class).feathers(),
            })
        };
        // Points for a rival unseated stand above both riders, so that the blow
        // can be seen.
        let unseated = events.iter().find_map(|event| match event {
            Event::JoustWin { rival, .. } => Some(rider(*rival).at),
            _ => None,
        });
        // The points for a rival that is blasted come just before the blast.
        let mut blasted = player.feathers;
        for event in events {
            match *event {
                Event::Score { award: Award::Blast { class }, .. } => {
                    blasted = Livery::of(class).feathers()
                }
                Event::Score { award, amount } => {
                    let highest = unseated.map_or(player.at[1], |rival| {
                        rival[1].min(player.at[1])
                    });
                    self.award(
                        award,
                        amount,
                        [player.at[0], highest - OVERHEAD],
                    );
                }
                Event::Flap(flap) => self.wing_beat(flap, bird),
                Event::FlapChord => self.wing_beat(Flap::Straight, bird),
                Event::Dart(side) => self.dive(side, player.at),
                Event::JoustClash { a, b } => self.clash(&rider(a), &rider(b)),
                Event::JoustWin { rival, .. } => {
                    self.unseat(&player, &rider(rival))
                }
                Event::PlayerDeath(cause) => self.die(&player, cause),
                Event::EggTaken { actor, chain } => {
                    self.take_egg(rider(actor).at, chain)
                }
                Event::Hatch { actor } => self.hatch(rider(actor).at),
                Event::Check { .. } => self.reach_refuge(bird),
                Event::Ring { order, .. } => {
                    state
                        .rules()
                        .ring(order)
                        .into_iter()
                        .for_each(|ring| self.take_ring(painted(ring)));
                }
                Event::GoldRingOpen { .. } => {
                    self.flare(painted(GOLD_RING), GOLD, 120.0)
                }
                Event::GoldRing => self.take_gold_ring(),
                Event::Blast { x, y, armed, amount, .. } => {
                    let at = middle(&Body { x, y, ..*bird });
                    self.blast(&Rider { at, feathers: blasted }, armed, amount);
                }
                _ => {}
            }
        }
    }

    // ---- the moments
    // ----------------------------------------------------------------

    /// Lances met level: steel on steel, and a feather or two from each.
    fn clash(&mut self, a: &Rider, b: &Rider) {
        let [across, down] = way(a.at, b.at);
        let between = [a.at[0] + across / 2.0, a.at[1] + down / 2.0];
        self.flare_up(between, STEEL, 58.0);
        self.strike(between, STEEL, 12, 9.0);
        self.pluck(a, [0.0, 0.0], 2, 5.0);
        self.pluck(b, [0.0, 0.0], 2, 5.0);
        self.hit(CLASH);
    }

    /// The player struck a rival from the saddle: its feathers fly on the way
    /// it was struck.
    fn unseat(&mut self, player: &Rider, rival: &Rider) {
        let [across, down] = way(player.at, rival.at);
        let far = across.hypot(down).max(1.0);
        self.flare_up(rival.at, GOLD, 100.0);
        self.strike(rival.at, GOLD, 20, 13.0);
        self.pluck(
            rival,
            [4.0 * across / far, 4.0 * down / far - 1.0],
            15,
            9.0,
        );
        self.hit(WIN);
    }

    fn die(&mut self, player: &Rider, cause: Death) {
        self.flare_up(player.at, EMBER, 130.0);
        self.strike(
            player.at,
            if cause == Death::Lava { EMBER } else { STEEL },
            22,
            12.0,
        );
        self.pluck(player, [0.0, -2.0], 26, 11.0);
        self.pluck(&Rider { feathers: PLUME, ..*player }, [0.0, -4.0], 4, 7.0);
        self.hit(DEATH);
    }

    /// The more eggs in a row, the more it glitters.
    fn take_egg(&mut self, at: Point, chain: i64) {
        let row = chain.clamp(1, 6) as f32;
        self.flare(at, GOLD, 30.0 + 7.0 * row);
        self.sprinkle(at, GOLD, 4 + 2 * row as usize, 26.0 + 4.0 * row);
    }

    fn hatch(&mut self, at: Point) {
        for _ in 0..9 {
            let speed = [self.roll(-6.0, 6.0), self.roll(-9.0, -2.0)];
            let luck = self.luck();
            self.air.scraps.add(Scrap::of_shell(at, speed, luck));
        }
        self.puff(at, 5, 3.0);
    }

    fn take_ring(&mut self, at: Point) {
        self.flare_up(at, CYAN, 92.0);
        self.sprinkle(at, CYAN, 16, 58.0);
    }

    fn take_gold_ring(&mut self) {
        let at = painted(GOLD_RING);
        self.flare_up(at, GOLD, 280.0);
        self.strike(at, GOLD, 48, 24.0);
        self.sprinkle(at, GOLD, 44, 190.0);
        self.hit(GOLDEN);
    }

    /// The gold ring strikes everyone else down: a rider in the saddle, or
    /// whatever was left of one.
    fn blast(&mut self, victim: &Rider, armed: bool, amount: i64) {
        self.flare(victim.at, GOLD, 64.0);
        self.strike(victim.at, GOLD, 8, 9.0);
        if armed {
            self.pluck(victim, [0.0, -2.0], 9, 8.0);
        }
        if amount > 0 {
            self.rise(Points::won(amount, POINTS_GOLD, false, victim.at));
        }
    }

    /// The bird stands on an island that it will come back to.
    fn reach_refuge(&mut self, bird: &Body) {
        let at = feet(bird);
        self.air.waves.add(Wave {
            at,
            reach: 130.0,
            squash: 0.12,
            light: dimmed(GOLD, 0.8),
            ticks: 30.0,
        });
        self.sprinkle(at, GOLD, 6, 40.0);
    }

    /// Air goes down under the wing that beat.
    fn wing_beat(&mut self, flap: Flap, bird: &Body) {
        let [across, down] = feet(bird);
        let aside = match flap {
            Flap::Left => -14.0,
            Flap::Right => 14.0,
            Flap::Plain | Flap::Straight => 0.0,
        };
        let at = [across + aside, down + 4.0];
        self.air.waves.add(Wave {
            at,
            reach: 34.0,
            squash: 0.3,
            light: AIR,
            ticks: 13.0,
        });
    }

    /// The bird folds its wings and dives: it breaks through the air, which
    /// streams past.
    fn dive(&mut self, side: Side, at: Point) {
        self.air.waves.add(Wave {
            at,
            reach: 76.0,
            squash: 0.34,
            light: dimmed(STEEL, 0.7),
            ticks: 16.0,
        });
        for _ in 0..9 {
            let from = [
                at[0] + self.roll(-44.0, 44.0),
                at[1] + self.roll(-60.0, 40.0),
            ];
            let speed = [
                side.sign() as f32 * self.roll(1.0, 3.0),
                self.roll(16.0, 26.0),
            ];
            let (tail, ticks) = (self.roll(5.0, 9.0), self.roll(14.0, 24.0));
            let throw = Throw { from, speed, drift: WIND };
            self.air.sparks.add(Spark {
                throw,
                light: dimmed(STEEL, 0.6),
                across: 2,
                tail,
                ticks,
            });
        }
    }

    /// The player's bird is there, out of nothing.
    pub fn arrive(&mut self, state: &State) {
        let at = middle(&state.player.body);
        let light = self.plumage[1];
        self.flare_up(at, light, 84.0);
        self.sprinkle(at, light, 14, 60.0);
    }

    /// The player's bird came down on an island: dust, and a small jolt.
    pub fn land(&mut self, state: &State) {
        let at = feet(&state.player.body);
        self.air.waves.add(Wave {
            at,
            reach: 52.0,
            squash: 0.2,
            light: DUST,
            ticks: 14.0,
        });
        self.puff(at, 8, 5.0);
        self.hit(LANDING);
    }

    fn award(&mut self, award: Award, amount: i64, at: Point) {
        let (colour, big) = match award {
            Award::Joust { .. } => (POINTS_CREAM, false),
            Award::Ring { .. } => (POINTS_CYAN, false),
            Award::Egg { chain } => (POINTS_GOLD, chain >= LONG_CHAIN),
            Award::Blast { .. } | Award::CleanRound => (POINTS_GOLD, false),
            Award::RoundClear { .. } => (POINTS_GOLD, true),
        };
        self.rise(Points::won(amount, colour, big, at));
    }

    // ---- what they throw into the air
    // -------------------------------------------------

    /// The light of a blow of some size: a gleam with arms so long, and a wave
    /// that runs out from it.
    fn flare(&mut self, at: Point, light: Pixel, size: f32) {
        let ticks = 11.0 + size / 14.0;
        self.air.waves.add(Wave {
            at,
            reach: 1.3 * size,
            squash: 1.0,
            light: dimmed(light, 0.8),
            ticks: 1.5 * ticks,
        });
        self.air.gleams.add(Gleam { at, arm: size, light, ticks });
    }

    /// A blow that lights up everything about it.
    fn flare_up(&mut self, at: Point, light: Pixel, size: f32) {
        let reach = (3.2 * size).min(WIDEST_LIGHT);
        self.air.flashes.add(Flash {
            at,
            reach,
            light: dimmed(light, 0.6),
            ticks: 11.0 + size / 14.0,
        });
        self.flare(at, light, size);
    }

    /// Strikes sparks from a place, the fastest at `speed` frame pixels a tick.
    fn strike(&mut self, at: Point, light: Pixel, count: usize, speed: f32) {
        for _ in 0..count {
            let throw = Throw {
                from: at,
                speed: self.any_way(speed),
                drift: SPARK_IN_AIR,
            };
            let ticks = self.roll(14.0, 32.0);
            self.air.sparks.add(Spark {
                throw,
                light,
                across: 3,
                tail: 2.5,
                ticks,
            });
        }
    }

    /// Feathers fly from a rider, the fastest at `speed`, and all of them
    /// pushed the same way besides.
    fn pluck(&mut self, rider: &Rider, push: Point, count: usize, speed: f32) {
        for number in 0..count {
            let from = [
                rider.at[0] + self.roll(-16.0, 16.0),
                rider.at[1] + self.roll(-14.0, 14.0),
            ];
            let [across, down] = self.any_way(speed);
            let kind = if number % 3 == 2 { Kind::Down } else { Kind::Feather };
            let luck = self.luck();
            self.air.scraps.add(Scrap::new(
                kind,
                &rider.feathers,
                from,
                [across + push[0], down + push[1]],
                luck,
            ));
        }
    }

    /// Sprinkles glitter about a place.
    fn sprinkle(&mut self, at: Point, light: Pixel, count: usize, reach: f32) {
        for _ in 0..count {
            let [across, down] = self.any_way(reach);
            let throw = Throw {
                from: [at[0] + across, at[1] + down],
                speed: [across * 0.04, down * 0.04 - 0.8],
                drift: GLITTER_IN_AIR,
            };
            let (arm, phase, ticks) = (
                self.roll(9.0, 22.0),
                self.roll(0.0, 1.0),
                self.roll(26.0, 60.0),
            );
            self.air.glitter.add(Glitter { throw, arm, light, phase, ticks });
        }
    }

    /// Blows dust along the ground to both sides.
    fn puff(&mut self, at: Point, count: usize, speed: f32) {
        for number in 0..count {
            let side = if number % 2 == 0 { 1.0 } else { -1.0 };
            let speed =
                [side * self.roll(speed / 4.0, speed), self.roll(-0.8, 0.0)];
            let (reach, ticks) = (self.roll(10.0, 20.0), self.roll(14.0, 26.0));
            self.air.dust.add(Dust {
                throw: Throw { from: at, speed, drift: DUST_IN_AIR },
                reach,
                light: DUST,
                ticks,
            });
        }
    }

    /// Points rise, above all that are in their way.
    fn rise(&mut self, points: Points) {
        let points = points.above(self.air.points.iter());
        self.air.points.add(points);
    }

    /// A harder hit takes over from a softer one; a softer one waits its turn.
    fn hit(&mut self, hit: Hit) {
        if self.jolt.as_ref().is_none_or(|jolt| jolt.hit.ticks <= hit.ticks) {
            self.jolt = Some(Jolt { age: 0, hit });
        }
    }

    // ---- chance
    // -----------------------------------------------------------------------

    /// A number from `least` to `most`.
    fn roll(&mut self, least: f32, most: f32) -> f32 {
        const SALT: u32 = 41;
        self.asked = self.asked.wrapping_add(1);
        least + (most - least) * chance(self.asked, SALT)
    }

    /// Off any way, from a quarter of `most` up to all of it.
    fn any_way(&mut self, most: f32) -> Point {
        let (sin, cos) = self.roll(0.0, TAU).sin_cos();
        let far = self.roll(0.25 * most, most);
        [cos * far, sin * far]
    }

    fn luck(&mut self) -> [f32; 4] {
        std::array::from_fn(|_| self.roll(0.0, 1.0))
    }

    // ---- from tick to tick
    // ---------------------------------------------------------------

    /// A tick passes: everything in the air moves on, and what is spent goes.
    /// In slow motion less than a tick does, by its `pace`; but a blow is felt
    /// at full strength even then.
    pub fn tick(&mut self, pace: f32) {
        self.pace = pace;
        let air = &mut self.air;
        air.flashes.tick(pace);
        air.waves.tick(pace);
        air.dust.tick(pace);
        air.scraps.tick(pace);
        air.sparks.tick(pace);
        air.glitter.tick(pace);
        air.gleams.tick(pace);
        air.points.tick(pace);
        let next =
            self.jolt.take().map(|jolt| Jolt { age: jolt.age + 1, ..jolt });
        self.jolt = next.filter(|jolt| jolt.age < jolt.hit.ticks);
    }

    /// How far the picture of the world is knocked off its place, in frame
    /// pixels.
    pub fn jolt(&self) -> [i32; 2] {
        self.jolt.as_ref().map_or([0, 0], |jolt| {
            let reach = if jolt.hit.hard && jolt.age < HARD_TICKS {
                2 * SCALE
            } else {
                SCALE
            };
            JOLT_STEPS[usize::from(jolt.age) % JOLT_STEPS.len()]
                .map(|step| step * reach)
        })
    }

    /// Draws what is in the air over the world already drawn. The wide light of
    /// a blow is left out unless it may be `flashing`.
    pub fn draw(&self, frame: &mut Surface, shot: &Shot, flashing: bool) {
        let field = Rect::of(frame);
        let mut sight = Sight {
            frame,
            shapes: &self.shapes,
            field,
            clear_from: shot.playfield.y,
            top: (-shot.places.view.row(0)) as f32 - shot.playfield.y as f32,
            since: self.pace * (1.0 - shot.share as f32),
        };
        if flashing {
            self.air.flashes.draw(&mut sight);
        }
        self.air.waves.draw(&mut sight);
        self.air.dust.draw(&mut sight);
        self.air.scraps.draw(&mut sight);
        self.air.sparks.draw(&mut sight);
        self.air.glitter.draw(&mut sight);
        self.air.gleams.draw(&mut sight);
        self.air.points.draw(&mut sight);
    }
}

/// Someone who may lose feathers: where they are, and the colours of their
/// bird.
#[derive(Clone, Copy)]
struct Rider {
    at: Point,
    feathers: Feathers,
}

/// The middle of a body.
fn middle(body: &Body) -> Point {
    let half = |near: i64, far: i64| (near + far) * 256 / 2;
    painted_at([
        body.x + half(BIRD.left, BIRD.right),
        body.y + half(BIRD.top, BIRD.bottom),
    ])
}

/// Under the feet of a body, a little above the ground.
fn feet(body: &Body) -> Point {
    let half = (BIRD.left + BIRD.right) * 256 / 2;
    painted_at([body.x + half, body.y + (BIRD.bottom - 1) * 256])
}

/// Where a pixel of the rules is painted.
fn painted(pixel: [i64; 2]) -> Point {
    painted_at(pixel.map(|at| at * 256))
}

/// Where a place of the rules, in subpixels, is painted.
fn painted_at([x, y]: [i64; 2]) -> Point {
    [(x * ACROSS) as f32 / 256.0, (y * DOWN) as f32 / 256.0]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::Rect;
    use crate::gfx::colour::BLACK;
    use crate::sim::state::{self, Actor, Class, Ghost, Life};
    use crate::view::camera::View;
    use crate::view::places::Places;

    /// The start of a run, with a rival of each class in the air.
    fn joust() -> State {
        let mut state = State::new(7);
        let body = Body { x: 40 * 256, ..state.player.body };
        let rival = |id, class| Actor {
            id,
            kind: state::Kind::Rival,
            class,
            ghost: Ghost::Blinky,
            tier: 1,
            life: Life::Mounted,
            body,
            facing: 1,
            plan: crate::sim::rivals::Plan::default(),
            timer: 0,
            rng_draws: 0,
            awarded: None,
        };
        state.actors = vec![
            rival(2, Class::Bounder),
            rival(3, Class::Hunter),
            rival(4, Class::Shadow),
        ];
        state
    }

    fn after(events: &[Event], state: &State) -> Effects {
        let mut effects = Effects::new();
        effects.take_in(events, state);
        effects
    }

    /// What is in the air, on a frame that is black otherwise.
    fn seen(effects: &Effects, state: &State, flashing: bool) -> Surface {
        let places = Places::of(state, None, View::centred_on(state));
        let playfield = Rect::new(0, 100, 768, 1152);
        let mut frame = Surface::filled(768, 1400, BLACK);
        let shot = Shot {
            places: &places,
            share: 1.0,
            ghost: None,
            playfield,
            beat: 0.0,
            lively: true,
            scanlines: false,
        };
        effects.draw(&mut frame, &shot, flashing);
        frame
    }

    #[test]
    fn a_quiet_run_leaves_nothing_in_the_air() {
        let state = joust();
        let effects = after(&[Event::RespawnScheduled], &state);
        assert!(
            seen(&effects, &state, true)
                .pixels()
                .iter()
                .all(|pixel| *pixel == BLACK)
        );
        assert_eq!(effects.jolt(), [0, 0]);
    }

    #[test]
    fn a_landing_raises_dust_on_both_sides_and_jolts_for_three_ticks() {
        let mut effects = Effects::new();
        effects.land(&joust());
        let sides: Vec<bool> = effects
            .air
            .dust
            .iter()
            .map(|(dust, _)| dust.throw.speed[0] > 0.0)
            .collect();
        assert!(sides.contains(&true) && sides.contains(&false));
        assert_eq!(effects.jolt(), [3, 0]);
        (0..3).for_each(|_| effects.tick(1.0));
        assert_eq!(effects.jolt(), [0, 0]);
    }

    #[test]
    fn a_win_jolts_hard_at_first_then_softly_then_not_at_all() {
        let mut effects = after(
            &[Event::JoustWin { rival: 3, class: Class::Hunter }],
            &joust(),
        );
        assert_eq!(effects.jolt(), [6, 0]);
        let jolts: Vec<[i32; 2]> = (0..9)
            .map(|_| {
                effects.tick(1.0);
                effects.jolt()
            })
            .collect();
        assert_eq!(jolts[0], [-6, 6]);
        assert_eq!(
            jolts[2],
            [3, 3],
            "after three ticks the jolt is the soft one"
        );
        assert_eq!(jolts[7], [0, 0], "and after eight it is over");
    }

    #[test]
    fn a_soft_hit_does_not_cut_a_hard_one_short() {
        let mut effects = after(&[Event::PlayerDeath(Death::Joust)], &joust());
        effects.tick(1.0);
        effects.take_in(&[Event::JoustClash { a: 0, b: 2 }], &joust());
        assert_eq!(effects.jolt.as_ref().map(|jolt| jolt.hit), Some(DEATH));
    }

    #[test]
    fn a_rival_struck_down_loses_its_own_feathers_away_from_the_winner() {
        let mut state = joust();
        let me = state.player.body;
        state.actors[2].body = Body { x: me.x + 20 * 256, ..me };
        let effects = after(
            &[Event::JoustWin { rival: 4, class: Class::Shadow }],
            &state,
        );
        let feathers = Livery::of(Class::Shadow).feathers();
        let scraps: Vec<&Scrap> =
            effects.air.scraps.iter().map(|(scrap, _)| scrap).collect();
        assert!(
            !scraps.is_empty()
                && scraps.iter().all(|scrap| scrap.is_of(&feathers))
        );
        let drift: f32 = scraps.iter().map(|scrap| scrap.speed()[0]).sum();
        assert!(drift > 0.0, "the rival was to the right of the player");
    }

    #[test]
    fn lances_that_meet_across_the_seam_shine_on_the_seam() {
        let mut state = joust();
        state.player.body.x = 246 * 256;
        state.actors[0].body = Body { x: 2 * 256, ..state.player.body };
        let effects = after(&[Event::JoustClash { a: 0, b: 2 }], &state);
        let (gleam, _) =
            effects.air.gleams.iter().next().expect("steel on steel gleams");
        let [player, rival] =
            [state.player.body, state.actors[0].body].map(|body| middle(&body));
        assert_eq!(
            way(player, gleam.at)[0],
            way(gleam.at, rival)[0],
            "it is halfway between them"
        );
        assert_eq!(way(player, gleam.at)[0], 18.0);
    }

    #[test]
    fn a_ring_shines_where_it_hung() {
        let state = joust();
        for order in 1..=6 {
            let effects = after(&[Event::Ring { order, count: 1 }], &state);
            let shines: Vec<Point> =
                effects.air.gleams.iter().map(|(gleam, _)| gleam.at).collect();
            assert_eq!(
                shines,
                [painted(state.rules().rings[order as usize - 1])]
            );
        }
    }

    #[test]
    fn a_blasted_rival_loses_the_feathers_of_its_class_and_an_egg_none() {
        let state = joust();
        let blast = |armed| Event::Blast {
            actor: 3,
            x: 9000,
            y: 9000,
            armed,
            amount: 750,
        };
        let points = Event::Score {
            award: Award::Blast { class: Class::Bounder },
            amount: 750,
        };
        let effects = after(&[points, blast(true)], &state);
        let feathers = Livery::of(Class::Bounder).feathers();
        assert!(effects.air.scraps.iter().count() > 0);
        assert!(
            effects.air.scraps.iter().all(|(scrap, _)| scrap.is_of(&feathers))
        );
        assert_eq!(
            effects.air.points.iter().count(),
            1,
            "its points are told once"
        );
        assert_eq!(after(&[blast(false)], &state).air.scraps.iter().count(), 0);
    }

    #[test]
    fn slow_motion_slows_what_is_in_the_air() {
        let (won, state) =
            ([Event::JoustWin { rival: 3, class: Class::Hunter }], joust());
        let (mut full, mut slow) = (after(&won, &state), after(&won, &state));
        full.tick(1.0);
        (0..4).for_each(|_| slow.tick(0.25));
        slow.pace = 1.0;
        assert!(
            seen(&full, &state, true) == seen(&slow, &state, true),
            "four quarters of a tick are a tick"
        );
    }

    #[test]
    fn the_wide_light_of_a_blow_is_for_those_who_do_not_mind_it() {
        let state = joust();
        let mut effects = after(&[Event::PlayerDeath(Death::Joust)], &state);
        (0..2).for_each(|_| effects.tick(1.0));
        let lit = |flashing| {
            seen(&effects, &state, flashing)
                .pixels()
                .iter()
                .filter(|pixel| **pixel != BLACK)
                .count()
        };
        assert!(lit(true) > 4 * lit(false) && lit(false) > 1000);
    }

    #[test]
    fn wherever_it_is_everything_can_be_drawn_and_is_gone_in_the_end() {
        let state = joust();
        let mut effects = after(
            &[
                Event::GoldRing,
                Event::PlayerDeath(Death::Lava),
                Event::Dart(Side::Left),
                Event::Hatch { actor: 2 },
                Event::Score { award: Award::Ring { order: 1 }, amount: 250 },
                Event::Blast {
                    actor: 4,
                    x: -90_000,
                    y: 900_000,
                    armed: true,
                    amount: 750,
                },
            ],
            &state,
        );
        for tick in 0..140 {
            if tick % 10 == 0 {
                seen(&effects, &state, true);
            }
            effects.tick(1.0);
        }
        assert!(
            seen(&effects, &state, true)
                .pixels()
                .iter()
                .all(|pixel| *pixel == BLACK)
        );
    }
}
