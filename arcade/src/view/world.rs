//! The world drawn: the tower as the camera sees it, from the painted night
//! at the back to the riders at the front.
use super::backdrop::{Backdrop, Moment, Motion, moon_turn_after_tick};
use super::camera::View;
use crate::art::islands::{Islands, glow_gain};
use crate::art::look::Look;
use crate::art::riders::{self, Gait, Livery, Pose, Riders};
use crate::gfx::colour::{lit, rgb, rgba, scaled};
use crate::gfx::shape::glow;
use crate::gfx::{Align, Lettering, Rect, Stamp, Surface};
use crate::sim::event::Event;
use crate::sim::state::{Actor, Body, Life, Side};
use crate::sim::tower::GOLD_RING;
use crate::sim::{State, physics::WRAP};

/// Frame pixels to each pixel across the world, and to each line down the screen.
const SCALE: i32 = 3;
/// The world repeats every this many frame pixels.
const AROUND: i32 = (WRAP / 256) as i32 * SCALE;
/// The rules count sixty ticks to the second.
const TICKS_PER_SECOND: f64 = 60.0;
/// How long a rider shows the jolt of a clash, in ticks.
const HURT_TICKS: u8 = 8;
const RING_CYAN: u32 = 0x40D6E8;
const RING_GOLD: u32 = 0xFFC83C;
const EGG: u32 = 0xFFE9A8;
/// The ghost is its bird in moonlight, half there.
const GHOST_TINT: u32 = 0x9FE8FF;
const GHOSTLY: Stamp = Stamp::OVER.tinted(GHOST_TINT, 120);

/// The art being made ready, a piece at a time, so that a loading screen can
/// show how far it has got.
#[derive(Default)]
pub struct Loading {
    backdrop: Option<Backdrop>,
    islands: Option<Islands>,
    riders: Option<Riders>,
}

impl Loading {
    /// The pieces there are to load.
    pub const STEPS: usize = 3;

    /// Loads the next piece. Each takes a moment: call it once a frame.
    pub fn step(&mut self) {
        if self.backdrop.is_none() {
            self.backdrop = Some(Backdrop::load_in(Look::Shown));
        } else if self.islands.is_none() {
            self.islands = Some(Islands::load_in(Look::Shown));
        } else if self.riders.is_none() {
            self.riders = Some(Riders::load_in(Look::Shown));
        }
    }

    /// How many pieces are loaded.
    pub fn done(&self) -> usize {
        usize::from(self.backdrop.is_some()) + usize::from(self.islands.is_some()) + usize::from(self.riders.is_some())
    }

    /// The world, once every piece is loaded.
    pub fn finish(&mut self) -> Option<World> {
        if self.done() < Loading::STEPS {
            return None;
        }
        Some(World {
            backdrop: self.backdrop.take()?,
            islands: self.islands.take()?,
            riders: self.riders.take()?,
            light: glow(48),
            gait: Gait::new(),
            ghost_gait: Gait::new(),
            age: 0,
            moon_turn: 0.0,
            hurt: 0,
        })
    }
}

/// The game's art, and the little that the picture remembers from tick to tick.
pub struct World {
    backdrop: Backdrop,
    islands: Islands,
    riders: Riders,
    light: Surface,
    gait: Gait,
    /// Ticks this world has been alive: the clock of everything that moves by itself.
    age: u64,
    moon_turn: f32,
    /// Ticks left of the jolt of a clash.
    hurt: u8,
    /// How the ghost's bird moves: a bird of another run has a gait of its own.
    ghost_gait: Gait,
}

/// A rider to draw: whose colours, how it stands, where, and in what ink.
struct Mount<'a> {
    livery: Livery,
    pose: Pose,
    body: &'a Body,
    facing: i64,
    ink: Stamp,
}

/// What a frame is drawn from, besides the run itself.
#[derive(Clone, Copy)]
pub struct Shot<'a> {
    /// The best flight on record, as it stood at this tick of its own run.
    pub ghost: Option<&'a State>,
    /// The rows of the frame the playfield fills.
    pub playfield: Rect,
    pub view: View,
    /// The music's beat, 1 as it lands, falling to 0.
    pub beat: f32,
    /// False for a player who asked for less motion.
    pub lively: bool,
}

impl World {
    /// A tick has passed: the moon turns, and what happened in the rules is taken in.
    pub fn tick(&mut self, events: &[Event], beat: f32) {
        self.age += 1;
        self.moon_turn = moon_turn_after_tick(self.moon_turn, beat);
        let clashed =
            events.iter().any(|event| matches!(event, Event::JoustClash { a: 0, .. } | Event::JoustClash { b: 0, .. }));
        self.hurt = if clashed { HURT_TICKS } else { self.hurt.saturating_sub(1) };
    }

    /// Draws the world of `state` over the playfield.
    pub fn draw(&mut self, frame: &mut Surface, state: &State, shot: &Shot) {
        let moment = Moment {
            climb: shot.view.altitude(),
            seconds: self.age as f64 / TICKS_PER_SECOND,
            moon_turn: self.moon_turn,
            beat: shot.beat,
            motion: if shot.lively { Motion::Full } else { Motion::Reduced },
        };
        self.backdrop.draw(frame, shot.playfield.y as usize, &moment);
        self.draw_islands(frame, state, shot);
        self.draw_rings(frame, state, shot);
        if let Some(ghost) = shot.ghost {
            self.draw_ghost(frame, ghost, shot);
        }
        self.gait.watch(state, self.hurt == HURT_TICKS);
        for actor in &state.actors {
            self.draw_actor(frame, actor, shot);
        }
        let flickering = state.player.invulnerable > 0 && state.tick & 2 != 0;
        if let (Some(pose), false) = (self.gait.player(), flickering) {
            let player = &state.player;
            self.draw_rider(
                frame,
                &Mount { livery: Livery::Player, pose, body: &player.body, facing: player.facing, ink: Stamp::OVER },
                shot,
            );
        }
    }

    fn draw_islands(&self, frame: &mut Surface, state: &State, shot: &Shot) {
        let gain = if shot.lively { (glow_gain(state.tick, shot.beat) * 255.0) as u32 } else { 0 };
        for (number, platform) in state.platforms.iter().enumerate() {
            let art = self.islands.art(number);
            for [left, top] in art.places(platform.rect[0], shot.view.line(platform.rect[1])) {
                let (left, top) = (left as i32 + shot.playfield.x, top as i32 + shot.playfield.y);
                let shown = Rect::new(left, top, art.picture.width() as i32, art.picture.height() as i32)
                    .intersection(shot.playfield);
                if shown.is_empty() {
                    continue;
                }
                frame.stamp_part(&art.picture, shown.moved(-left, -top), shown.x, shown.y, Stamp::OVER);
                for run in art.glow.runs() {
                    let lights = Rect::new(left + run.x as i32, top + run.y as i32, run.light.len() as i32, 1)
                        .intersection(shown);
                    if lights.is_empty() {
                        continue;
                    }
                    let from = (lights.x - left - run.x as i32) as usize;
                    let row = &mut frame.row_mut(lights.y as usize)[lights.x as usize..lights.right() as usize];
                    for (under, light) in row.iter_mut().zip(&run.light[from..]) {
                        *under = lit(*under, scaled(*light, gain));
                    }
                }
            }
        }
    }

    fn draw_rings(&self, frame: &mut Surface, state: &State, shot: &Shot) {
        let waiting = state.rules().rings.iter().zip(0..).filter(|(_, bit)| state.climb.ring_mask >> bit & 1 == 0);
        for (&[x, y], _) in waiting {
            self.draw_light(frame, x, y, RING_CYAN, shot);
        }
        if state.climb.gold_open() {
            self.draw_light(frame, GOLD_RING[0], GOLD_RING[1], RING_GOLD, shot);
        }
    }

    fn draw_actor(&self, frame: &mut Surface, actor: &Actor, shot: &Shot) {
        let (x, y) = (actor.body.x.div_euclid(256), actor.body.y.div_euclid(256));
        match actor.life {
            Life::Mounted => {
                if let Some(pose) = self.gait.rival(actor.id) {
                    let livery = Livery::of(actor.class);
                    self.draw_rider(
                        frame,
                        &Mount { livery, pose, body: &actor.body, facing: actor.facing, ink: Stamp::OVER },
                        shot,
                    );
                }
            }
            Life::Spawning | Life::Remounting => self.draw_light(frame, x + 14, y + 18, RING_CYAN, shot),
            Life::Egg | Life::Hatching | Life::Dismounted => {
                let egg =
                    Rect::new((x as i32 + 9) * SCALE, shot.view.line(y + 14) as i32 * SCALE, 10 * SCALE, 12 * SCALE);
                for lap in [-AROUND, 0, AROUND] {
                    frame.fill(
                        egg.moved(shot.playfield.x + lap, shot.playfield.y).intersection(shot.playfield),
                        rgb(EGG),
                    );
                }
            }
        }
    }

    /// The ghost: the player's own bird as it flew its best flight, seen through.
    fn draw_ghost(&mut self, frame: &mut Surface, ghost: &State, shot: &Shot) {
        self.ghost_gait.watch(ghost, false);
        let Some(pose) = self.ghost_gait.player() else { return };
        let bird = &ghost.player;
        self.draw_rider(
            frame,
            &Mount { livery: Livery::Player, pose, body: &bird.body, facing: bird.facing, ink: GHOSTLY },
            shot,
        );
        let tag = Lettering::plain(2, rgba(GHOST_TINT, 150));
        for cell in riders::places(bird.body.x, bird.body.y, shot.view.top) {
            let (x, y) = (cell.left as i32 + riders::CELL as i32 / 2, cell.top as i32 + 14);
            if (0..shot.playfield.h - 30).contains(&y) {
                frame.write("BEST", x + shot.playfield.x, y + shot.playfield.y, Align::Centre, &tag);
            }
        }
    }

    fn draw_rider(&self, frame: &mut Surface, mount: &Mount, shot: &Shot) {
        let side = Side::of(mount.facing);
        let picture = self.riders.picture(mount.livery, mount.pose);
        let surface = picture.surface();
        let ink = mount.ink.mirrored(side == Side::Left);
        for cell in riders::places(mount.body.x, mount.body.y, shot.view.top) {
            let left = (cell.left + picture.left(side)) as i32 + shot.playfield.x;
            let top = (cell.top + picture.top()) as i32 + shot.playfield.y;
            let whole = Rect::new(left, top, surface.width() as i32, surface.height() as i32);
            // Cut by the top or the foot of the playfield: only the rows that lie in it.
            let shown = whole.intersection(Rect::new(whole.x, shot.playfield.y, whole.w, shot.playfield.h));
            frame.stamp_part(surface, Rect::new(0, shown.y - top, whole.w, shown.h), left, shown.y, ink);
        }
    }

    /// A soft light centred on a point of the world.
    fn draw_light(&self, frame: &mut Surface, x: i64, y: i64, colour: u32, shot: &Shot) {
        let reach = self.light.width() as i32 / 2;
        let left = x as i32 * SCALE - reach + shot.playfield.x;
        let top = shot.view.line(y) as i32 * SCALE - reach + shot.playfield.y;
        let shown = Rect::new(left, top, 2 * reach, 2 * reach).intersection(shot.playfield);
        if shown.is_empty() {
            return;
        }
        for lap in [-AROUND, 0, AROUND] {
            let part = Rect::new(0, shown.y - top, 2 * reach, shown.h);
            frame.stamp_part(&self.light, part, left + lap, shown.y, Stamp::LIGHT.tinted(colour, 255));
        }
    }
}
