//! What a moment of the run looks like beyond the world itself: the jolt of
//! a hit, the flash, the sparks, and the points rising from where they were
//! won.
use super::camera::{ACROSS, DOWN, View};
use crate::gfx::colour::rgba;
use crate::gfx::text::grouped;
use crate::gfx::{Align, Lettering, Rect, Surface};
use crate::sim::State;
use crate::sim::event::{Award, Death, Event};
use crate::sim::rules::BIRD;
use crate::sim::state::Body;
use crate::sim::tower::GOLD_RING;

/// Frame pixels to a pixel of the art.
const SCALE: i32 = 3;
/// The world is this many frame pixels round.
const AROUND: i32 = 768;
const GOLD: u32 = 0xFFC83C;
const WHITE: u32 = 0xF4F7FF;
const CYAN: u32 = 0x4CC8FF;
const LAVA: u32 = 0xFF5A36;
const FEATHER: u32 = 0xBFD4FF;
const DUST: u32 = 0x8FB4E8;
const INK: u32 = 0x01020A;

/// No more points than this rise at once; the oldest give way.
const MOST_POPUPS: usize = 12;
const POPUP_TICKS: f32 = 48.0;
/// Points rise this many frame pixels a tick, and fade over their last ticks.
const POPUP_RISE: f32 = 1.5;
const POPUP_FADE_TICKS: f32 = 12.0;
/// An egg chain this long is worth shouting about.
const LONG_CHAIN: i64 = 4;
const MOST_SPARKS: usize = 240;
/// What a spark gains in speed each tick, in frame pixels a tick.
const SPARK_GRAVITY: f32 = 0.19;

/// The old game's jolt: where the picture sits, in world pixels, on each tick
/// of a hit.
const JOLT_STEPS: [[i32; 2]; 6] = [[1, 0], [-1, 1], [0, -1], [1, 1], [-1, 0], [0, 1]];
/// A hard hit jolts twice as far for this many ticks.
const HARD_TICKS: u8 = 3;

/// How hard a moment hits: for how long the picture jolts, how hard at first,
/// and the flash that goes with it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Hit {
    jolt_ticks: u8,
    hard: bool,
    flash: Option<(u32, u8)>,
    flash_ticks: u8,
}

const LANDING: Hit = Hit { jolt_ticks: 3, hard: false, flash: None, flash_ticks: 0 };
const CLASH: Hit = Hit { jolt_ticks: 5, hard: false, flash: None, flash_ticks: 0 };
const WIN: Hit = Hit { jolt_ticks: 8, hard: true, flash: Some((WHITE, 70)), flash_ticks: 14 };
const DEATH: Hit = Hit { jolt_ticks: 11, hard: true, flash: Some((LAVA, 110)), flash_ticks: 18 };
const GOLDEN: Hit = Hit { jolt_ticks: 8, hard: true, flash: Some((GOLD, 120)), flash_ticks: 24 };

/// A place on the painted tower, in frame pixels: across, and down from the height 0.
type Point = [f32; 2];

/// Points rising from where they were won.
struct Popup {
    words: String,
    colour: u32,
    big: bool,
    at: Point,
    age: f32,
}

/// A fleck of light thrown off by a hit.
struct Spark {
    at: Point,
    speed: Point,
    colour: u32,
    age: f32,
    ticks: f32,
}

struct Jolt {
    age: u8,
    hit: Hit,
}

/// Everything that is in the air after the moments of a run.
#[derive(Default)]
pub struct Effects {
    popups: Vec<Popup>,
    sparks: Vec<Spark>,
    jolt: Option<Jolt>,
    flash: Option<Jolt>,
    /// How much of a tick went by at the last one: less than the whole in slow motion.
    pace: f32,
    /// The state of a small generator of chance: where sparks fly is no part of the rules.
    chance: u32,
}

impl Effects {
    pub fn new() -> Effects {
        Effects { chance: 0x2545_F491, ..Effects::default() }
    }

    /// Nothing is in the air: for a run that begins.
    pub fn clear(&mut self) {
        *self = Effects::new();
    }

    /// Takes in what happened in a tick of the run, which left it as `state`.
    pub fn take_in(&mut self, events: &[Event], state: &State) {
        let player = middle(&state.player.body);
        let of_actor =
            |id: i64| state.actors.iter().find(|actor| actor.id == id).map_or(player, |actor| middle(&actor.body));
        for event in events {
            match *event {
                Event::Score { award, amount } => self.award(award, amount, player),
                Event::Flap(_) => self.puff(feet(&state.player.body), 2, 0.8),
                Event::JoustClash { a, b } => {
                    let [first, second] = [a, b].map(|id| if id == 0 { player } else { of_actor(id) });
                    self.burst([0, 1].map(|axis| (first[axis] + second[axis]) / 2.0), WHITE, 10, 2.1);
                    self.hit(CLASH);
                }
                Event::JoustWin { rival, .. } => {
                    self.burst(of_actor(rival), GOLD, 26, 3.3);
                    self.hit(WIN);
                }
                Event::PlayerDeath(cause) => {
                    self.burst(player, if cause == Death::Lava { LAVA } else { FEATHER }, 34, 2.8);
                    self.hit(DEATH);
                }
                Event::EggTaken { .. } => self.burst(player, GOLD, 8, 1.6),
                Event::Ring { .. } => self.burst(player, CYAN, 22, 2.5),
                Event::GoldRing => {
                    self.burst(painted_at(GOLD_RING.map(|place| place * 256)), GOLD, 60, 4.4);
                    self.hit(GOLDEN);
                }
                Event::Blast { x, y, amount, .. } => {
                    let at = middle(&Body { x, y, ..state.player.body });
                    self.burst(at, GOLD, 18, 3.0);
                    if amount > 0 {
                        self.rise(grouped(amount), GOLD, false, at);
                    }
                }
                _ => {}
            }
        }
    }

    fn award(&mut self, award: Award, amount: i64, player: Point) {
        let (colour, big) = match award {
            Award::Joust { .. } => (WHITE, false),
            Award::Egg { chain } => (GOLD, chain >= LONG_CHAIN),
            Award::Ring { .. } => (CYAN, false),
            Award::CleanRound | Award::RoundClear { .. } => (GOLD, true),
            // A blast's points rise from the blast, not from the player.
            Award::Blast { .. } => return,
        };
        self.rise(grouped(amount), colour, big, [player[0], player[1] - 72.0]);
    }

    fn rise(&mut self, words: String, colour: u32, big: bool, at: Point) {
        if self.popups.len() == MOST_POPUPS {
            self.popups.remove(0);
        }
        // Points won in the same breath stack rather than hide each other.
        let crowded = self.popups.iter().filter(|popup| popup.age == 0.0 && popup.at[0] == at[0]).count() as f32;
        self.popups.push(Popup { words, colour, big, at: [at[0], at[1] - 54.0 * crowded], age: 0.0 });
    }

    /// Throws `count` sparks out from a place in the tower, the fastest at
    /// `speed` frame pixels a tick.
    fn burst(&mut self, at: Point, colour: u32, count: usize, speed: f32) {
        for _ in 0..count.min(MOST_SPARKS.saturating_sub(self.sparks.len())) {
            let across = self.roll(-speed, speed);
            // More are thrown up than down.
            let down = self.roll(-speed * 4.0 / 3.0, speed * 2.0 / 3.0);
            let ticks = self.roll(18.0, 40.0);
            self.sparks.push(Spark { at, speed: [across, down], colour, age: 0.0, ticks });
        }
    }

    /// The player's bird came down on an island: dust, and a small jolt.
    pub fn land(&mut self, state: &State) {
        self.puff(feet(&state.player.body), 9, 2.2);
        self.hit(LANDING);
    }

    /// Blows `count` flecks of dust along the ground to both sides, the fastest at `speed` frame pixels a tick.
    fn puff(&mut self, at: Point, count: usize, speed: f32) {
        for fleck in 0..count.min(MOST_SPARKS.saturating_sub(self.sparks.len())) {
            let side = if fleck % 2 == 0 { 1.0 } else { -1.0 };
            let across = side * self.roll(speed / 3.0, speed);
            let down = self.roll(-speed / 2.0, 0.0);
            let ticks = self.roll(9.0, 18.0);
            self.sparks.push(Spark { at, speed: [across, down], colour: DUST, age: 0.0, ticks });
        }
    }

    /// A harder hit takes over from a softer one; a softer one waits its turn.
    fn hit(&mut self, hit: Hit) {
        let softer = |held: &Option<Jolt>| held.as_ref().is_none_or(|held| held.hit.jolt_ticks <= hit.jolt_ticks);
        if softer(&self.jolt) {
            self.jolt = Some(Jolt { age: 0, hit });
        }
        if hit.flash.is_some() && softer(&self.flash) {
            self.flash = Some(Jolt { age: 0, hit });
        }
    }

    /// A number from `least` up to `most`.
    fn roll(&mut self, least: f32, most: f32) -> f32 {
        self.chance ^= self.chance << 13;
        self.chance ^= self.chance >> 17;
        self.chance ^= self.chance << 5;
        least + (most - least) * (self.chance >> 8) as f32 / (1 << 24) as f32
    }

    /// A tick passes: everything in the air moves on, and what is spent goes. In slow motion less than a
    /// tick does, by its `pace`; but a blow is felt at full strength even then.
    pub fn tick(&mut self, pace: f32) {
        self.pace = pace;
        self.popups.retain_mut(|popup| {
            popup.age += pace;
            popup.age < POPUP_TICKS
        });
        self.sparks.retain_mut(|spark| {
            spark.at = [spark.at[0] + spark.speed[0] * pace, spark.at[1] + spark.speed[1] * pace];
            spark.speed[1] += SPARK_GRAVITY * pace;
            spark.age += pace;
            spark.age < spark.ticks
        });
        let aged = |held: Option<Jolt>, ticks: fn(&Hit) -> u8| {
            held.map(|held| Jolt { age: held.age + 1, ..held }).filter(|held| held.age < ticks(&held.hit))
        };
        self.jolt = aged(self.jolt.take(), |hit| hit.jolt_ticks);
        self.flash = aged(self.flash.take(), |hit| hit.flash_ticks);
    }

    /// How far the picture of the world is knocked off its place, in frame pixels.
    pub fn jolt(&self) -> [i32; 2] {
        self.jolt.as_ref().map_or([0, 0], |jolt| {
            let reach = if jolt.hit.hard && jolt.age < HARD_TICKS { 2 * SCALE } else { SCALE };
            JOLT_STEPS[usize::from(jolt.age) % JOLT_STEPS.len()].map(|step| step * reach)
        })
    }

    /// Draws what is in the air over the world already drawn in `playfield`, with a `share` of the last tick gone.
    pub fn draw(&self, frame: &mut Surface, playfield: Rect, view: View, share: f64) {
        let since = self.pace * (1.0 - share as f32);
        let onto = |[x, y]: Point| {
            let across = (x.round() as i32).rem_euclid(AROUND) + playfield.x;
            (across, y.round() as i32 + view.row(0) as i32 + playfield.y)
        };
        for spark in &self.sparks {
            let left = (1.0 - spark.age / spark.ticks) * 255.0;
            let size = if left > 128.0 { 2 * SCALE } else { SCALE };
            let (x, y) = onto([0, 1].map(|axis| spark.at[axis] - spark.speed[axis] * since));
            frame.fill(Rect::new(x, y, size, size).intersection(playfield), rgba(spark.colour, left as u8));
        }
        for popup in &self.popups {
            let opacity = ((POPUP_TICKS - popup.age) / POPUP_FADE_TICKS).min(1.0) * 255.0;
            let lettering = Lettering::plain(if popup.big { 5 } else { 3 }, rgba(popup.colour, 255))
                .edged(rgba(INK, 255))
                .faded(opacity as u8);
            let (x, y) = onto([popup.at[0], popup.at[1] - (popup.age - since) * POPUP_RISE]);
            if y > playfield.y && y + lettering.height() < playfield.bottom() {
                frame.write(&popup.words, x, y, Align::Centre, &lettering);
            }
        }
    }

    /// Lays the flash of a hard hit over the playfield.
    pub fn draw_flash(&self, frame: &mut Surface, playfield: Rect) {
        if let Some(Jolt { age, hit: Hit { flash: Some((colour, strength)), flash_ticks, .. } }) = self.flash {
            let left = u32::from(flash_ticks - age) * u32::from(strength) / u32::from(flash_ticks);
            frame.fill(playfield, rgba(colour, left as u8));
        }
    }
}

/// The middle of a body.
fn middle(body: &Body) -> Point {
    let half = |near: i64, far: i64| (near + far) * 256 / 2;
    painted_at([body.x + half(BIRD.left, BIRD.right), body.y + half(BIRD.top, BIRD.bottom)])
}

/// Under the feet of a body, a little above the ground.
fn feet(body: &Body) -> Point {
    let half = (BIRD.left + BIRD.right) * 256 / 2;
    painted_at([body.x + half, body.y + (BIRD.bottom - 1) * 256])
}

/// Where a place of the rules, in subpixels, is painted.
fn painted_at([x, y]: [i64; 2]) -> Point {
    [(x * ACROSS) as f32 / 256.0, (y * DOWN) as f32 / 256.0]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::state::Class;

    fn after(events: &[Event]) -> Effects {
        let mut effects = Effects::new();
        effects.take_in(events, &State::new(7));
        effects
    }

    #[test]
    fn a_quiet_run_leaves_nothing_in_the_air() {
        let effects = after(&[Event::RespawnScheduled]);
        assert!(effects.popups.is_empty() && effects.sparks.is_empty());
        assert_eq!(effects.jolt(), [0, 0]);
    }

    #[test]
    fn a_landing_raises_dust_on_both_sides_and_jolts_for_three_ticks() {
        let mut effects = Effects::new();
        effects.land(&State::new(7));
        let sides = [0.0_f32.lt(&effects.sparks[0].speed[0]), 0.0_f32.lt(&effects.sparks[1].speed[0])];
        assert_eq!(sides, [true, false]);
        assert_eq!(effects.jolt(), [3, 0]);
        (0..3).for_each(|_| effects.tick(1.0));
        assert_eq!(effects.jolt(), [0, 0]);
    }

    #[test]
    fn a_win_jolts_hard_at_first_then_softly_then_not_at_all() {
        let mut effects = after(&[Event::JoustWin { rival: 3, class: Class::Bounder }]);
        assert_eq!(effects.jolt(), [6, 0]);
        let jolts: Vec<[i32; 2]> = (0..9)
            .map(|_| {
                effects.tick(1.0);
                effects.jolt()
            })
            .collect();
        assert_eq!(jolts[0], [-6, 6]);
        assert_eq!(jolts[2], [3, 3], "after three ticks the jolt is the soft one");
        assert_eq!(jolts[7], [0, 0], "and after eight it is over");
    }

    #[test]
    fn a_soft_hit_does_not_cut_a_hard_one_short() {
        let mut effects = after(&[Event::PlayerDeath(Death::Joust)]);
        effects.tick(1.0);
        effects.take_in(&[Event::JoustClash { a: 0, b: 2 }], &State::new(7));
        assert_eq!(effects.jolt.as_ref().map(|jolt| jolt.hit), Some(DEATH));
    }

    #[test]
    fn points_rise_for_forty_eight_ticks_and_only_twelve_at_once() {
        let award = Event::Score { award: Award::Egg { chain: 5 }, amount: 1500 };
        let mut effects = after(&[award; 20]);
        assert_eq!(effects.popups.len(), MOST_POPUPS);
        assert!(effects.popups[0].big && effects.popups[0].words == "1,500");
        (0..47).for_each(|_| effects.tick(1.0));
        assert_eq!(effects.popups.len(), MOST_POPUPS);
        effects.tick(1.0);
        assert!(effects.popups.is_empty());
    }

    #[test]
    fn slow_motion_slows_what_is_in_the_air() {
        let won = [Event::JoustWin { rival: 3, class: Class::Bounder }];
        let (mut full, mut slow) = (after(&won), after(&won));
        full.tick(1.0);
        (0..4).for_each(|_| slow.tick(0.25));
        let apart = |axis: usize| {
            full.sparks.iter().zip(&slow.sparks).map(|(a, b)| (a.at[axis] - b.at[axis]).abs()).fold(0.0, f32::max)
        };
        assert!(apart(0) < 0.01 && apart(1) < 0.2, "four quarters of a tick are a tick");
    }

    #[test]
    fn sparks_are_capped_and_fall_and_go_out() {
        let mut effects = after(&[Event::GoldRing; 12]);
        assert_eq!(effects.sparks.len(), MOST_SPARKS);
        (0..40).for_each(|_| effects.tick(1.0));
        assert!(effects.sparks.is_empty());
    }

    #[test]
    fn everything_draws_inside_the_playfield_wherever_it_is() {
        let mut frame = Surface::new(768, 600);
        let playfield = Rect::new(0, 100, 768, 400);
        let mut effects = after(&[
            Event::GoldRing,
            Event::PlayerDeath(Death::Lava),
            Event::Score { award: Award::Ring { order: 1 }, amount: 250 },
            Event::Blast { actor: 4, x: -90_000, y: 900_000, armed: true, amount: 750 },
        ]);
        for _ in 0..30 {
            effects.draw(&mut frame, playfield, View::centred_on(&State::new(7)), 0.5);
            effects.draw_flash(&mut frame, playfield);
            effects.tick(1.0);
        }
        let outside = frame.rows().take(100).chain(frame.rows().skip(500)).flatten().all(|pixel| *pixel == 0);
        assert!(outside, "nothing is drawn above or below the playfield");
    }
}
