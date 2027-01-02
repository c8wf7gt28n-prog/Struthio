//! The world drawn: the tower as the camera sees it, from the painted night
//! at the back to the riders at the front.
//!
//! `World::draw` is the list of its layers, and the files beside this one say
//! how each of them is drawn.
use super::backdrop::{Backdrop, Vantage, moon_turn_after_tick};
use super::shot::Shot;
use super::steady::{self, Position};
use crate::art::islands::Islands;
use crate::art::props::Props;
use crate::art::riders::{Feathers, Gait, Livery, Pose, Riders};
use crate::art::rings::{RingKind, Rings};
use crate::gfx::colour::{rgba, scaled};
use crate::gfx::{Pixel, Rect, Stamp, Surface};
use crate::sim::State;
use crate::sim::event::Event;
use crate::sim::rules::{PIXEL, TICKS_PER_SECOND};
use crate::sim::state::{PLAYER, Side};
use crate::sim::tower::GOLD_RING;

mod ghost;
mod islands;
mod loading;
mod player;
mod riders;
mod rings;

pub use loading::Loading;
use player::Passed;
use riders::Mount;
use rings::Burst;

/// The game's art, and the little that the picture remembers from tick to tick.
pub struct World {
    backdrop: Backdrop,
    islands: Islands,
    riders: Riders,
    props: Props,
    rings: Rings,
    /// The light around a ring, and the light around the player's bird.
    ring_light: Surface,
    halo: Surface,
    /// The colours of the player's bird, which its light has too.
    plumage: Feathers,
    /// Ticks this world has been alive: the clock of everything that moves by
    /// itself.
    age: f64,
    /// How much of a tick went by at the last one: less than the whole in slow
    /// motion.
    pace: f64,
    /// How far the moon has turned, in turns.
    moon_turn: f32,
    past: Past,
}

/// What is remembered of a run, and forgotten when another begins.
#[derive(Default)]
struct Past {
    /// How the riders move. The ghost is a bird of another run, and has a gait
    /// of its own.
    gait: Gait,
    ghost_gait: Gait,
    /// Whether the player's lance has met another since the last picture.
    clashed: bool,
    /// When the six rings of the round appeared, and the gold ring if it has.
    rings_born: f64,
    gold_born: Option<f64>,
    bursts: Vec<Burst>,
    /// When the player's bird last folded its wings and dived, and where its
    /// light still is.
    dived: Option<f64>,
    trail: Vec<Passed>,
}

impl World {
    /// Dresses the player's bird, and the light around it, in feathers of these
    /// colours.
    pub fn dress_player(&mut self, feathers: &Feathers) {
        self.riders.dress_player(feathers);
        self.plumage = *feathers;
    }

    /// A run, or a replay of one, begins: the rings appear afresh and nothing
    /// is left over.
    pub fn begin(&mut self) {
        self.past = Past { rings_born: self.age, ..Past::default() };
    }

    /// A tick has passed, leaving `state`: what happened in it is taken in. In
    /// slow motion less than a tick has, by the `pace` of it, and the rules may
    /// not have moved at all.
    pub fn tick(
        &mut self,
        state: &State,
        events: &[Event],
        beat: f32,
        pace: f64,
    ) {
        self.pace = pace;
        self.age += pace;
        self.moon_turn = moon_turn_after_tick(self.moon_turn, beat);
        for event in events {
            match *event {
                Event::RoundStart { .. } => self.begin(),
                Event::JoustClash { a: PLAYER, .. } => self.past.clashed = true,
                Event::Dart(_) => self.past.dived = Some(self.age),
                Event::Ring { order, .. } => {
                    if let Some(at) = state.rules().ring(order) {
                        self.burst(RingKind::Cyan, at);
                    }
                }
                Event::GoldRingOpen { .. } => {
                    self.past.gold_born = Some(self.age);
                }
                Event::GoldRing => self.burst(RingKind::Gold, GOLD_RING),
                _ => {}
            }
        }
        self.leave_light_behind(state);
    }

    /// Draws the world of `state` over the whole frame, from the back to the
    /// front.
    pub fn draw(&mut self, frame: &mut Surface, state: &State, shot: &Shot) {
        let clashed = std::mem::take(&mut self.past.clashed);
        self.past.gait.watch(state, clashed);
        self.draw_backdrop(frame, shot);
        self.draw_islands(frame, state, shot);
        self.draw_rings(frame, state, shot);
        self.draw_ghost(frame, shot);
        self.draw_props(frame, state, shot);
        self.draw_rivals(frame, state, shot);
        self.draw_player(frame, state, shot);
        if shot.scanlines {
            draw_scanlines(frame);
        }
    }

    fn draw_backdrop(&mut self, frame: &mut Surface, shot: &Shot) {
        let vantage = Vantage {
            climb: shot.places.view.altitude(),
            seconds: (self.age - self.pace * (1.0 - shot.share))
                / TICKS_PER_SECOND as f64,
            moon_turn: self.moon_turn,
            beat: shot.beat,
            calm: !shot.lively,
        };
        self.backdrop.draw(frame, shot.playfield.y as usize, &vantage);
    }

    /// Whole ticks of this world's clock since `born`.
    fn ticks_since(&self, born: f64) -> i64 {
        (self.age - born) as i64
    }

    /// The art of the rings.
    pub fn rings(&self) -> &Rings {
        &self.rings
    }

    pub fn islands(&self) -> &Islands {
        &self.islands
    }

    /// The moon by itself, on a clear ground, as it stands now.
    pub fn moon(&self) -> Surface {
        self.backdrop.moon(self.moon_turn)
    }

    /// How far the moon has turned, in turns.
    pub fn moon_turn(&self) -> f32 {
        self.moon_turn
    }
}

/// How dark a scanline is, and how many frame rows apart they lie.
const SCANLINE: Pixel = rgba(0x000000, 22);
const SCANLINE_ROWS: i32 = 3;

fn draw_scanlines(frame: &mut Surface) {
    let whole = frame.bounds();
    for y in (SCANLINE_ROWS - 1..whole.h).step_by(SCANLINE_ROWS as usize) {
        frame.fill(Rect { y, h: 1, ..whole }, SCANLINE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::riders::Action;
    use crate::view::camera::View;
    use crate::view::places::Places;

    /// Draws the world of `state` on a frame that nobody looks at.
    fn draw(world: &mut World, state: &State) {
        let mut frame = Surface::new(768, 1264);
        let places = Places::of(state, None, View::centred_on(state));
        let playfield = Rect { y: 112, h: 1152, ..frame.bounds() };
        let shot = Shot {
            places: &places,
            share: 1.0,
            ghost: None,
            playfield,
            beat: 0.0,
            lively: true,
            scanlines: false,
        };
        world.draw(&mut frame, state, &shot);
    }

    #[test]
    fn a_clash_is_seen_however_seldom_a_picture_is_drawn() {
        let mut world = World::load();
        let clash = Event::JoustClash { a: PLAYER, b: 2 };
        for ticks_to_a_picture in 1..=5 {
            world.begin();
            let mut state = State::new(7);
            draw(&mut world, &state);
            for tick in 0..ticks_to_a_picture {
                state.tick += 1;
                let events = if tick == 0 { vec![clash] } else { vec![] };
                world.tick(&state, &events, 0.0, 1.0);
            }
            draw(&mut world, &state);
            assert_eq!(
                world.past.gait.pose(PLAYER),
                Some(Action::Reel.at(0.0)),
                "the first of {ticks_to_a_picture} ticks was its clash"
            );
        }
    }
}
