//! The world drawn: the tower as the camera sees it, from the painted night
//! at the back to the riders at the front.
use std::ops::Range;

use super::backdrop::{Backdrop, Moment, Motion, Rear, moon_turn_after_tick};
use super::camera::column;
use super::places::Places;
use super::steady::{self, Spot};
use crate::art::islands::{Flow, Glow, Islands, glow_gain};
use crate::art::look::Look;
use crate::art::props::{Placed, Props};

use crate::art::riders::{
    self, Feathers, Gait, Livery, PLAYERS_OWN, Pose, Riders,
};

use crate::art::rings::{
    RING_BURST_TICKS, RING_STAGGER_TICKS, RingKind, Rings,
};

use crate::gfx::colour::{lit, rgba, scaled};
use crate::gfx::light::Hoop;
use crate::gfx::shape::glow;
use crate::gfx::{Align, Pixel, Rect, Stamp, Surface, Typeface};
use crate::sim::State;
use crate::sim::event::Event;
use crate::sim::rules::SHIMMER;
use crate::sim::state::{Actor, Life, Side};
use crate::sim::tower::GOLD_RING;

/// The rules count sixty ticks to the second.
const TICKS_PER_SECOND: f64 = 60.0;
/// How long a rider shows the jolt of a clash, in ticks.
const HURT_TICKS: u8 = 8;
const RING_CYAN: u32 = 0x1488F0;
const RING_GOLD: u32 = 0xF08018;
/// How bright the light around a ring is, of 255: at rest, and what a beat
/// adds.
const RING_LIGHT: f32 = 100.0;
const RING_LIGHT_ON_THE_BEAT: f32 = 90.0;
/// How far the light of a ring reaches, and of the player's bird, in frame
/// pixels.
const RING_LIGHT_REACH: usize = 104;
const HALO_REACH: usize = 48;
/// How bright the light around the player's bird is, of 255.
const HALO_LIGHT: u32 = 90;
/// A dive leaves the light of the bird behind for so many ticks, at every so
/// many of them, and this bright at first.
const DIVE_TICKS: f64 = 18.0;
const TRAIL_TICKS: f64 = 12.0;
const TRAIL_EVERY: f64 = 2.0;
const TRAIL_LIGHT: f64 = 130.0;
/// The light that shields a bird just come back: how wide it is, how bright, of
/// 255, when it is whole and just before it is gone, and for how many ticks it
/// then blinks.
const SHIELD: Hoop = Hoop { radius: 45.0, reach: 6.0, squash: 1.0 };
const SHIELD_LIGHT: [i64; 2] = [190, 110];
const SHIELD_BLINKS: i64 = 48;
/// A ring further than this from the frame, in its pixels, is not drawn.
const RING_REACH: i32 = 150;
/// How dark a scanline is, of 255, and how many frame rows apart they lie.
const SCANLINE: u8 = 22;
const SCANLINE_ROWS: usize = 3;
/// The ghost is its bird made of moonlight: added to the night behind it, so
/// the night shows through.
const GHOST_TINT: u32 = 0x9FE8FF;
static GHOST_TAG: Typeface = Typeface::light(16);
const GHOSTLY: Stamp = Stamp::LIGHT.tinted(GHOST_TINT, 190);
/// How far its name hangs below the top of its cell, and how far inside the
/// edge it is marked when out of sight.
const GHOST_TAG_DROP: i32 = 14;
const GHOST_MARK_INSET: i32 = 12;

/// The art being made ready, a piece at a time, so that a loading screen can
/// show how far it has got.
#[derive(Default)]
pub struct Loading {
    rear: Option<Rear>,
    backdrop: Option<Backdrop>,
    islands: Option<Islands>,
    riders: Option<Riders>,
    small_things: Option<(Props, Rings)>,
}

impl Loading {
    /// Loads the next piece. Each takes a moment: call it once a frame.
    pub fn step(&mut self) {
        if self.backdrop.is_none() {
            match self.rear.take() {
                None => self.rear = Some(Rear::load()),
                Some(rear) => self.backdrop = Some(rear.with_pillars()),
            }
        } else if self.islands.is_none() {
            self.islands = Some(Islands::load_in(Look::Shown));
        } else if self.riders.is_none() {
            self.riders = Some(Riders::load());
        } else if self.small_things.is_none() {
            self.small_things =
                Some((Props::load(), Rings::load_in(Look::Shown)));
        }
    }

    /// How much of the work is done, from 0 to 1 once every piece is loaded.
    pub fn progress(&self) -> f32 {
        // How long each piece takes, in parts of the whole.
        const PARTS: u8 = 32;
        let done = [
            (self.rear.is_some() || self.backdrop.is_some(), 13),
            (self.backdrop.is_some(), 7),
            (self.islands.is_some(), 6),
            (self.riders.is_some(), 3),
            (self.small_things.is_some(), 3),
        ];
        let done: u8 = done
            .into_iter()
            .map(|(loaded, parts)| if loaded { parts } else { 0 })
            .sum();
        f32::from(done) / f32::from(PARTS)
    }

    /// The world, once every piece is loaded.
    pub fn finish(&mut self) -> Option<World> {
        if self.progress() < 1.0 {
            return None;
        }
        let (props, rings) = self.small_things.take()?;
        Some(World {
            backdrop: self.backdrop.take()?,
            islands: self.islands.take()?,
            riders: self.riders.take()?,
            props,
            rings,
            ring_light: glow(RING_LIGHT_REACH),
            halo: glow(HALO_REACH),
            halo_ink: scaled(PLAYERS_OWN[2], HALO_LIGHT),
            feather_light: PLAYERS_OWN[1],
            gait: Gait::new(),
            ghost_gait: Gait::new(),
            age: 0.0,
            pace: 1.0,
            moon_turn: 0.0,
            hurt: 0,
            rings_born: 0.0,
            gold_born: None,
            bursts: Vec::new(),
            dived: None,
            trail: Vec::new(),
        })
    }
}

/// A ring just taken, flying apart.
struct Burst {
    kind: RingKind,
    /// The ring's place in the world, in pixels.
    at: [i64; 2],
    born: f64,
}

/// The game's art, and the little that the picture remembers from tick to tick.
pub struct World {
    backdrop: Backdrop,
    islands: Islands,
    riders: Riders,
    props: Props,
    rings: Rings,
    ring_light: Surface,
    /// The light around the player's bird, and what it is inked in: some of the
    /// colour of its feathers.
    halo: Surface,
    halo_ink: Pixel,
    /// The colour of the light that its feathers shed.
    feather_light: Pixel,
    gait: Gait,
    /// Ticks this world has been alive: the clock of everything that moves by
    /// itself.
    age: f64,
    /// How much of a tick went by at the last one: less than the whole in slow
    /// motion.
    pace: f64,
    moon_turn: f32,
    /// Ticks left of the jolt of a clash.
    hurt: u8,
    /// How the ghost's bird moves: a bird of another run has a gait of its own.
    ghost_gait: Gait,
    /// When the six rings of the round appeared, and the gold ring if it has.
    rings_born: f64,
    gold_born: Option<f64>,
    bursts: Vec<Burst>,
    /// When the player's bird last folded its wings and dived, and where its
    /// light still is.
    dived: Option<f64>,
    trail: Vec<Passed>,
}

/// Where the player's bird was, and when.
struct Passed {
    at: Spot,
    then: f64,
}

/// A rider to draw: whose colours, how it stands, where, and in what ink.
struct Mount {
    livery: Livery,
    pose: Pose,
    at: Spot,
    facing: i64,
    ink: Stamp,
}

/// What a frame is drawn from, besides the run itself.
#[derive(Clone, Copy)]
pub struct Shot<'a> {
    /// Where everything is at the moment shown, and where it is seen from.
    pub places: &'a Places,
    /// How far that moment is from the tick before last to the last one, 0 to
    /// 1.
    pub share: f64,
    /// The best flight on record, as it stood at this tick of its own run.
    pub ghost: Option<&'a State>,
    /// Where on the frame the playfield is. The world goes on above it and
    /// beneath it, to the edges of the frame.
    pub playfield: Rect,
    /// The music's beat, 1 as it lands, falling to 0.
    pub beat: f32,
    /// False for a player who asked for less motion.
    pub lively: bool,
    /// Lay the lines of an old tube over the picture.
    pub scanlines: bool,
}

impl World {
    /// Loads every piece at once, when nobody waits to see how far it has got.
    pub fn load() -> World {
        let mut loading = Loading::default();
        loop {
            match loading.finish() {
                Some(world) => return world,
                None => loading.step(),
            }
        }
    }

    /// The art of the rings.
    pub fn rings(&self) -> &Rings {
        &self.rings
    }

    /// How far the moon has turned, in turns.
    pub fn moon_turn(&self) -> f32 {
        self.moon_turn
    }

    /// Dresses the player's bird, and the light around it, in feathers of these
    /// colours.
    pub fn dress_player(&mut self, feathers: &Feathers) {
        self.riders.dress_player(feathers);
        self.halo_ink = scaled(feathers[2], HALO_LIGHT);
        self.feather_light = feathers[1];
    }

    /// A run, or a replay of one, begins: the rings appear afresh and nothing
    /// is left over.
    pub fn begin(&mut self) {
        self.rings_born = self.age;
        self.gold_born = None;
        self.bursts.clear();
        self.dived = None;
        self.trail.clear();
        self.hurt = 0;
        self.gait = Gait::new();
        self.ghost_gait = Gait::new();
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
        let mut clashed = false;
        for event in events {
            match *event {
                Event::JoustClash { a: 0, .. }
                | Event::JoustClash { b: 0, .. } => clashed = true,
                Event::Dart(_) => self.dived = Some(self.age),
                Event::RoundStart { .. } => self.begin(),
                Event::GoldRingOpen { .. } => self.gold_born = Some(self.age),
                Event::Ring { order, .. } => {
                    let taken = state.rules().ring(order);
                    self.bursts.extend(taken.map(|at| Burst {
                        kind: RingKind::Cyan,
                        at,
                        born: self.age,
                    }));
                }
                Event::GoldRing => self.bursts.push(Burst {
                    kind: RingKind::Gold,
                    at: GOLD_RING,
                    born: self.age,
                }),
                _ => {}
            }
        }
        self.hurt =
            if clashed { HURT_TICKS } else { self.hurt.saturating_sub(1) };
        let age = self.age;
        self.bursts.retain(|burst| age - burst.born < RING_BURST_TICKS as f64);
        self.trail.retain(|passed| age - passed.then < TRAIL_TICKS);
        let airborne = state.player.active() && state.player.grounded.is_none();
        let diving =
            airborne && self.dived.is_some_and(|then| age - then < DIVE_TICKS);
        if diving
            && self
                .trail
                .last()
                .is_none_or(|passed| age - passed.then >= TRAIL_EVERY)
        {
            self.trail.push(Passed { at: steady::player(state), then: age });
        }
    }

    pub fn islands(&self) -> &Islands {
        &self.islands
    }

    /// The moon by itself, on a clear ground, as it stands now.
    pub fn moon(&self) -> Surface {
        self.backdrop.moon(self.moon_turn)
    }

    /// Draws the world of `state` over the whole frame.
    pub fn draw(&mut self, frame: &mut Surface, state: &State, shot: &Shot) {
        let moment = Moment {
            climb: shot.places.view.altitude(),
            seconds: (self.age - self.pace * (1.0 - shot.share))
                / TICKS_PER_SECOND,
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
        let (riding, afoot): (Vec<&Actor>, Vec<&Actor>) =
            state.actors.iter().partition(|actor| actor.life == Life::Mounted);
        for actor in afoot {
            self.draw_small_things(frame, actor, state.tick, shot);
        }
        for actor in riding {
            if let Some((pose, at)) =
                self.gait.rival(actor.id).zip(shot.places.actor(actor.id))
            {
                let livery = Livery::of(actor.class);
                self.draw_rider(
                    frame,
                    &Mount {
                        livery,
                        pose,
                        at,
                        facing: actor.facing,
                        ink: Stamp::OVER,
                    },
                    shot,
                );
            }
        }
        self.draw_player(frame, state, shot);
        if shot.scanlines {
            let whole = Rect::of(frame);
            for row in
                (0..whole.h).skip(SCANLINE_ROWS - 1).step_by(SCANLINE_ROWS)
            {
                frame.fill(
                    Rect { y: row, h: 1, ..whole },
                    rgba(0x000000, SCANLINE),
                );
            }
        }
    }

    /// The player's bird in its light, and in its shield if it has one, with
    /// what a dart leaves behind it.
    fn draw_player(&self, frame: &mut Surface, state: &State, shot: &Shot) {
        let Some(pose) = self.gait.player() else { return };
        let (at, facing) = (shot.places.player, state.player.facing);
        let shield = shield_light(state.player.invulnerable);
        for place in riders::places(at, shot.places.view) {
            let (across, down) = place.middle();
            let centre = (across + shot.playfield.x, down + shot.playfield.y);
            draw_light(
                frame,
                &self.halo,
                centre,
                Stamp::LIGHT.inked(self.halo_ink),
            );
            if shield > 0 {
                let centre = [centre.0 as f32, centre.1 as f32];
                frame.hoop(
                    centre,
                    SHIELD,
                    scaled(self.feather_light, shield),
                    Rect::of(frame),
                );
            }
        }
        for passed in &self.trail {
            let left = 1.0 - (self.age - passed.then) / TRAIL_TICKS;
            let ink = Stamp::LIGHT
                .inked(scaled(self.feather_light, (TRAIL_LIGHT * left) as u32));
            self.draw_rider(
                frame,
                &Mount {
                    livery: Livery::Player,
                    pose,
                    at: passed.at,
                    facing,
                    ink,
                },
                shot,
            );
        }
        self.draw_rider(
            frame,
            &Mount {
                livery: Livery::Player,
                pose,
                at,
                facing,
                ink: Stamp::OVER,
            },
            shot,
        );
    }

    fn draw_islands(&self, frame: &mut Surface, state: &State, shot: &Shot) {
        let gain = (glow_gain(state.tick, shot.beat) * 255.0) as u32;
        let whole = Rect::of(frame);
        for (number, spot) in shot.places.islands.into_iter().enumerate() {
            let art = self.islands.art(number);
            for [left, top] in art.places(spot, shot.places.view) {
                let (left, top) = (
                    left as i32 + shot.playfield.x,
                    top as i32 + shot.playfield.y,
                );
                let shown =
                    art.cutout.bounds().moved(left, top).intersection(whole);
                if shown.is_empty() {
                    continue;
                }
                frame.lay(&art.cutout, left, top, Stamp::OVER, whole);
                if shot.lively {
                    let flow = Flow::of(number, state.tick);
                    add_light(frame, &art.glow, (left, top), shown, |_| gain);
                    add_light(frame, &art.lava, (left, top), shown, |column| {
                        flow.heat(column)
                    });
                }
            }
        }
    }

    /// The rings there to be taken, each in its light, and those just taken
    /// flying apart.
    fn draw_rings(&self, frame: &mut Surface, state: &State, shot: &Shot) {
        let whole = Rect::of(frame);
        let lay = |frame: &mut Surface, placed: Vec<Placed>| {
            placed.iter().for_each(|placed| placed.draw(frame, whole));
        };
        let light = (RING_LIGHT
            + RING_LIGHT_ON_THE_BEAT * shot.beat.clamp(0.0, 1.0))
            as u8;
        let waiting = state
            .rules()
            .rings
            .iter()
            .zip(0..)
            .filter(|(_, order)| state.climb.ring_mask >> order & 1 == 0);
        for (&at, order) in waiting {
            if let Some(centre) = ring_centre(at, shot, whole) {
                draw_light(
                    frame,
                    &self.ring_light,
                    centre,
                    Stamp::LIGHT.tinted(RING_CYAN, light),
                );
                let live = self.rings.live(
                    RingKind::Cyan,
                    centre,
                    state.tick + RING_STAGGER_TICKS * order,
                    self.ticks_since(self.rings_born),
                );
                lay(frame, live);
            }
        }
        if state.climb.gold_open()
            && let Some(centre) = ring_centre(GOLD_RING, shot, whole)
        {
            // A ring whose arrival nobody saw (a replay, a run continued) is
            // simply there.
            let age = self.gold_born.map_or(-1, |born| self.ticks_since(born));
            draw_light(
                frame,
                &self.ring_light,
                centre,
                Stamp::LIGHT.tinted(RING_GOLD, light),
            );
            lay(
                frame,
                self.rings.live(RingKind::Gold, centre, state.tick, age),
            );
        }
        for burst in &self.bursts {
            if let Some(centre) = ring_centre(burst.at, shot, whole) {
                lay(
                    frame,
                    self.rings.burst(
                        burst.kind,
                        centre,
                        self.ticks_since(burst.born),
                    ),
                );
            }
        }
    }

    /// Whole ticks of this world's clock since `born`.
    fn ticks_since(&self, born: f64) -> i64 {
        (self.age - born) as i64
    }

    /// What stands where a rider is not riding: an egg, a fallen rider's egg
    /// rocking, the shimmer of an arrival.
    fn draw_small_things(
        &self,
        frame: &mut Surface,
        actor: &Actor,
        tick: i64,
        shot: &Shot,
    ) {
        let Some(at) = shot.places.actor(actor.id) else { return };
        let whole = Rect::of(frame);
        for cell in riders::places(at, shot.places.view) {
            let corner = (
                cell.left as i32 + shot.playfield.x,
                cell.top as i32 + shot.playfield.y,
            );
            self.props
                .shown_for(actor, corner, tick)
                .iter()
                .for_each(|placed| placed.draw(frame, whole));
        }
    }

    /// The ghost: the player's own bird as it flew its best flight, seen
    /// through. Out of sight above or below, it is marked at the edge it left
    /// by, so that the player knows which of them leads.
    fn draw_ghost(&mut self, frame: &mut Surface, ghost: &State, shot: &Shot) {
        self.ghost_gait.watch(ghost, false);
        let Some((pose, at)) = self.ghost_gait.player().zip(shot.places.ghost)
        else {
            return;
        };
        let mount = Mount {
            livery: Livery::Player,
            pose,
            at,
            facing: ghost.player.facing,
            ink: GHOSTLY,
        };
        self.draw_rider(frame, &mount, shot);
        let field = shot.playfield;
        for place in riders::places(at, shot.places.view) {
            let (centre, _) = place.middle();
            let (words, down) =
                ghost_tag(place.top as i32, &(0..field.h), GHOST_TAG.height());
            if (0..field.w).contains(&centre) {
                let half = GHOST_TAG.width(words) / 2 + 4;
                let (x, y) = (
                    centre.clamp(half, field.w - half) + field.x,
                    down + field.y,
                );
                frame.write(
                    words,
                    x,
                    y,
                    Align::Centre,
                    &GHOST_TAG,
                    rgba(GHOST_TINT, 230),
                );
            }
        }
    }

    fn draw_rider(&self, frame: &mut Surface, mount: &Mount, shot: &Shot) {
        let side = Side::of(mount.facing);
        let picture = self.riders.picture(mount.livery, mount.pose);
        let (ink, whole) =
            (mount.ink.mirrored(side == Side::Left), Rect::of(frame));
        for place in riders::places(mount.at, shot.places.view) {
            let (left, top) = picture.corner(place.standing(), side);
            frame.lay(
                picture.cutout(),
                left + shot.playfield.x,
                top + shot.playfield.y,
                ink,
                whole,
            );
        }
    }
}

/// How bright the shield is around a bird that cannot be harmed for so many
/// ticks more, of 255.
fn shield_light(ticks: i64) -> u32 {
    let shown = ticks > SHIELD_BLINKS || ticks & 4 != 0;
    let [whole, last] = SHIELD_LIGHT;
    if shown {
        (last + (whole - last) * ticks.min(SHIMMER) / SHIMMER) as u32
    } else {
        0
    }
}

/// Adds the light of a picture whose corner is at a place on the frame, where
/// it is `shown`: of every pixel as much as there is `of` it in its column of
/// the picture, of 255.
fn add_light(
    frame: &mut Surface,
    glow: &Glow,
    (left, top): (i32, i32),
    shown: Rect,
    of: impl Fn(usize) -> u32,
) {
    for run in glow.runs() {
        let lights = Rect::new(
            left + run.x as i32,
            top + run.y as i32,
            run.light.len() as i32,
            1,
        )
        .intersection(shown);
        if lights.is_empty() {
            continue;
        }
        let from = (lights.x - left - run.x as i32) as usize;
        let row = &mut frame.row_mut(lights.y as usize)
            [lights.x as usize..lights.right() as usize];
        for ((under, light), column) in
            row.iter_mut().zip(&run.light[from..]).zip(run.x + from..)
        {
            *under = lit(*under, scaled(*light, of(column)));
        }
    }
}

/// Draws a glow centred on a point of the frame.
fn draw_light(
    frame: &mut Surface,
    glow: &Surface,
    (x, y): (i32, i32),
    light: Stamp,
) {
    let reach = glow.width() as i32 / 2;
    frame.stamp(glow, x - reach, y - reach, light);
}

/// Where the centre of a ring at pixel `at` of the world is in the `whole`
/// frame; none if it is out of sight.
fn ring_centre(
    [x, y]: [i64; 2],
    shot: &Shot,
    whole: Rect,
) -> Option<(i32, i32)> {
    let down = shot.places.view.row(y * 256) as i32 + shot.playfield.y;
    (-RING_REACH..whole.h + RING_REACH)
        .contains(&down)
        .then_some((column(x * 256) as i32 + shot.playfield.x, down))
}

/// What the tag of a ghost says whose cell begins on row `top`, and which row a
/// tag so many rows `tall` stands on: its name, or the way to it once it is out
/// of `sight`.
fn ghost_tag(top: i32, sight: &Range<i32>, tall: i32) -> (&'static str, i32) {
    let words = if top + riders::CELL as i32 <= sight.start {
        "BEST ↑"
    } else if top >= sight.end {
        "BEST ↓"
    } else {
        "BEST"
    };
    let (highest, lowest) =
        (sight.start + GHOST_MARK_INSET, sight.end - GHOST_MARK_INSET - tall);
    (words, (top + GHOST_TAG_DROP).clamp(highest, lowest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shield_fades_as_it_runs_out_blinks_at_the_end_and_is_gone() {
        let lights: Vec<u32> = (0..=SHIMMER).rev().map(shield_light).collect();
        let steady = (SHIMMER - SHIELD_BLINKS) as usize;
        assert!(
            lights[..steady].iter().all(|light| *light > 0)
                && lights[..steady].is_sorted_by(|a, b| a >= b)
        );
        let blinks = lights[steady..]
            .windows(2)
            .filter(|pair| pair[0] == 0 && pair[1] > 0)
            .count();
        assert!(blinks >= 5, "{blinks} blinks");
        assert_eq!(lights.last(), Some(&0));
    }

    #[test]
    fn the_ghosts_tag_follows_it_and_stays_in_sight() {
        let (cell, sight, tall) = (riders::CELL as i32, 48..1152, 14);
        assert_eq!(
            ghost_tag(500, &sight, tall),
            ("BEST", 500 + GHOST_TAG_DROP)
        );
        let tags: Vec<_> = (-2 * cell..1152 + cell)
            .map(|top| ghost_tag(top, &sight, tall))
            .collect();
        assert!(
            tags.iter()
                .all(|(_, row)| *row > sight.start && row + tall < sight.end)
        );
        assert!(
            tags.windows(2)
                .all(|pair| (0..=1).contains(&(pair[1].1 - pair[0].1))),
            "it never jumps"
        );
        assert_eq!((tags[0].0, tags[tags.len() - 1].0), ("BEST ↑", "BEST ↓"));
    }
}
