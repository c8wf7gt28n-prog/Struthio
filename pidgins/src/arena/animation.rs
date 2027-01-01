//! Presentation-only history for the 4.0 bird rig. All intervals are measured
//! in 60 Hz simulation ticks. Painting twice (e.g. on a 120 Hz phone) must
//! never advance a stroke or consume the first frame of a turn.
use super::{distance, interp, smooth};
use crate::art::{Bill, Lids, Mood};
use crate::sim::{across, Body, Class, Event, Lava, Life, Rival, Shell, Showdown, State, World};
use std::collections::BTreeMap;
use std::f32::consts::TAU;

const NEVER: i64 = -1_000_000_000;
const PLAYER: i64 = -1;
const HALF: usize = 192;
const TUCK: usize = 193;
const CHEEP: usize = 194;
const TILT: usize = 195;
const READY: usize = 196;
const ALERT: usize = 197;
const UP: usize = 198;
const DOWN: usize = 199;
const BEAM: usize = 200;
const PECK: usize = 201;

// Cycle, breath, first blink, double-blink interval, alternating gestures,
// and the brief free-flight expression, in the order of the atlas banks.
const EXPRESSIONS: [[usize; 7]; 10] = [
    [209, 91, 94, 2, TILT, CHEEP, UP],
    [164, 68, 81, 2, PECK, TILT, UP],
    [222, 84, 136, 4, READY, CHEEP, DOWN],
    [265, 118, 105, 3, HALF, TILT, ALERT],
    [262, 111, 154, 4, TILT, READY, DOWN],
    [185, 73, 88, 2, CHEEP, PECK, UP],
    [216, 100, 103, 2, TILT, CHEEP, BEAM],
    [158, 64, 78, 3, READY, TILT, ALERT],
    [298, 130, 175, 5, PECK, TUCK, DOWN],
    [149, 61, 69, 2, CHEEP, TILT, BEAM],
];
const ROLL: [usize; 7] = [0, 1, 1, 5, 6, 8, 9];
const SOFT: &[usize] = &[0, 1, 6, 7, 8, 9];
const NORMAL: &[usize] = &[0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
const HARD: &[usize] = &[0, 1, 3, 4, 4, 5, 5, 6, 7, 7, 8, 9];

/// How far a bird's own rhythm has shut its eyes at a tick. It blinks once
/// in every cycle of its expressions, a little sooner or later each time,
/// and in some cycles twice.
fn blink(role: usize, t: usize) -> Lids {
    let [span, _, blink, every, ..] = EXPRESSIONS[role];
    let (cycle, phase) = (t / span, t % span);
    let mut lid = phase as i64 - (blink + (cycle * 13) % 23) as i64;
    if cycle % every == 1 && lid >= 15 {
        lid -= 15;
    }
    match lid {
        2..=6 => Lids::Shut,
        0..=8 => Lids::Half,
        _ => Lids::Open,
    }
}

/// The drawing of a bird at rest on a perch. Its lids are not a drawing:
/// they are laid over whichever one it is in.
fn perch(role: usize, t: usize) -> usize {
    let [span, breath, _, _, first, second, _] = EXPRESSIONS[role];
    let (cycle, phase) = (t / span, t % span);
    let gesture = if cycle.is_multiple_of(2) {
        first
    } else {
        second
    };
    let duration = match gesture {
        PECK => 9,
        TILT => 23,
        _ => 14,
    };
    if (32..32 + duration).contains(&phase) || (gesture == PECK && (49..57).contains(&phase)) {
        return gesture;
    }
    if role == 0 && cycle.is_multiple_of(3) && (59..75).contains(&phase) {
        return CHEEP;
    }
    if role == 0 && cycle % 3 == 2 && (138..181).contains(&phase) {
        return if (144..176).contains(&phase) {
            TUCK
        } else {
            HALF
        };
    }
    let beat = t % breath * 100;
    if !(24 * breath..=82 * breath).contains(&beat) {
        0
    } else if beat > 43 * breath && beat < 63 * breath {
        4
    } else {
        1
    }
}

// Only the highest-priority active reaction can change the pilot's pose.
// A collision between two rivals never makes the pilot flinch.
#[derive(Default, Clone, Copy, PartialEq, Eq, Debug)]
enum Reaction {
    #[default]
    None,
    Spark,
    Egg,
    Clash,
    Bonk,
    BossHit,
    Death,
}

#[derive(Default)]
struct Feedback {
    reaction: Reaction,
    start: i64,
    until: i64,
    priority: u8,
}
impl Feedback {
    fn update(&mut self, tick: i64, events: &[Event]) {
        if tick >= self.until {
            *self = Self::default();
        }
        for event in events {
            let (reaction, duration, priority) = match event {
                Event::Ring { .. } | Event::TrialRing { .. } => (Reaction::Spark, 22, 3),
                Event::Egg { .. } => (Reaction::Egg, 16, 3),
                // The pilot flies as number zero.
                Event::Clash { a, b, .. } if *a == 0 || *b == 0 => (Reaction::Clash, 10, 4),
                Event::Bonk { .. } => (Reaction::Bonk, 18, 5),
                Event::BossHit { .. } => (Reaction::BossHit, 24, 6),
                Event::PlayerDeath { .. } => (Reaction::Death, 20, 7),
                _ => continue,
            };
            if self.priority > priority
                || (self.start == tick
                    && self.reaction == Reaction::Spark
                    && reaction == Reaction::Egg)
            {
                continue;
            }
            *self = Self {
                reaction,
                start: tick,
                until: tick + duration,
                priority,
            };
        }
    }
}

/// Whether a bird has another before it and a little below, where a bonk
/// would land.
fn aligned(bird: &Body, facing: i64, other: &Body) -> bool {
    let dx = across(bird.x, other.x);
    let dy = other.y - bird.y;
    dx.abs() < 40 * 256 && dx * facing > 0 && (0..30 * 256).contains(&dy)
}

// Contact uses the exact feet. Anticipation considers the next twelve ticks
// of horizontal travel, independent of the shadow or the interpolated sprite.
fn footing(world: &World, bird: &Body) -> (bool, f32) {
    let center = bird.x as f32 / 256. + 14.5;
    let feet = bird.y as f32 / 256. + 25.;
    let vy = bird.vy as f32 / 256.;
    let vx = bird.vx as f32 / 256.;
    let mut standing = false;
    let mut nearest = f32::INFINITY;
    for perch in world.platforms.iter().filter(|perch| perch.collidable) {
        let [left, top, width, _] = perch.rect.map(|side| side as f32);
        let gap = top - feet;
        if !(0.0..30.).contains(&gap) {
            continue;
        }
        let half = width * 0.5;
        let overlaps = |x| distance(x - left - half).abs() < half + 6.5;
        standing |= gap == 0. && overlaps(center);
        if vy > 0. && overlaps(center + vx * (gap / vy.max(0.25)).min(12.)) {
            nearest = nearest.min(gap);
        }
    }
    (standing, nearest)
}

#[derive(Clone, Copy)]
struct Sample {
    tick: i64,
    role: usize,
    offset: usize,
    x: i64,
    y: i64,
    vx: i64,
    vy: i64,
    facing: i64,
    grounded: bool,
    footing_ticks: i64,
    flap_at: i64,
    gap: f32,
    tumble: bool,
    victory: bool,
    danger: bool,
    poised: bool,
    hurt: bool,
    cue: bool,
    threat: bool,
    reaction: Reaction,
    reaction_age: i64,
}

impl Sample {
    fn pilot(s: &State, feedback: &Feedback) -> Self {
        let pilot = &s.player;
        let tick = s.sim.tick;
        let boss_hurt = s.boss.hurt > 0;
        let (mut danger, mut poised) = (false, false);
        for rival in s
            .actors
            .iter()
            .filter(|rival| rival.lifecycle == Life::Mounted)
        {
            let harmless = rival.class == Class::Boss && boss_hurt;
            danger |= !harmless && aligned(&rival.body, rival.facing, &pilot.body);
            poised |= aligned(&pilot.body, pilot.facing, &rival.body);
        }
        Self {
            role: 0,
            offset: 0,
            grounded: pilot.grounded_platform_id.is_some(),
            footing_ticks: pilot.footing_ticks,
            flap_at: stroke(tick, 7, pilot.flap_cooldown),
            tumble: pilot.lava_phase == Lava::Sink,
            victory: s.sim.shell == Shell::Winner,
            danger: danger && pilot.invulnerable_ticks == 0,
            poised,
            hurt: feedback.reaction == Reaction::Clash,
            cue: false,
            threat: false,
            reaction: feedback.reaction,
            ..Self::of(s, &pilot.body, pilot.facing, feedback)
        }
    }
    fn rival(s: &State, rival: &Rival, role: usize, feedback: &Feedback) -> Self {
        let pilot = &s.player;
        let boss_hurt = role >= 4 && s.boss.hurt > 0;
        let sample = Self::of(s, &rival.body, rival.facing, feedback);
        Self {
            role,
            offset: (rival.id as usize * 31 + role * 7) % 131,
            // A rival keeps the ticks to its next beat in its standing decision.
            flap_at: stroke(
                s.sim.tick,
                if role == 1 { 10 } else { 8 },
                (rival.phase >> 3) & 15,
            ),
            danger: !boss_hurt && aligned(&pilot.body, pilot.facing, &rival.body),
            poised: aligned(&rival.body, rival.facing, &pilot.body),
            hurt: boss_hurt,
            cue: sample.grounded && rival.phase & 4 != 0,
            threat: role >= 4 && s.boss.phase == Showdown::Duel,
            ..sample
        }
    }
    /// What can be said of any bird: where it is, and what is under it.
    fn of(s: &State, bird: &Body, facing: i64, feedback: &Feedback) -> Self {
        let (standing, gap) = footing(&s.world, bird);
        Self {
            tick: s.sim.tick,
            role: 0,
            offset: 0,
            x: bird.x,
            y: bird.y,
            vx: bird.vx,
            vy: bird.vy,
            facing: if facing == -1 { -1 } else { 1 },
            grounded: standing,
            footing_ticks: 0,
            flap_at: NEVER,
            gap,
            tumble: false,
            victory: false,
            danger: false,
            poised: false,
            hurt: false,
            cue: false,
            threat: false,
            reaction: Reaction::None,
            reaction_age: s.sim.tick - feedback.start,
        }
    }
}

/// How far a bird in the air leans forward from upright, in radians. It
/// rises and sinks on the spot upright, and stretches out along its path the
/// faster it travels: nose up in a climb and down in a dive. Carried
/// backwards it leans back, and over a perch it is about to reach it
/// straightens up to set its feet down.
fn carriage(s: &Sample) -> f32 {
    /// The attitude of the flight illustration.
    const FLIGHT: f32 = 0.575;
    let ahead = (s.vx * s.facing) as f32 / 256.;
    let rise = -s.vy as f32 / 256.;
    let travel = smooth(ahead.abs() / 1.2);
    let (up, down) = ((rise / 2.).clamp(0., 1.), (-rise / 2.5).clamp(0., 1.));
    let hover = 0.08 * down - 0.19 * up;
    let lean = if ahead < 0. {
        hover - 0.14 * travel
    } else {
        interp(hover, FLIGHT + 0.26 * down - 0.30 * up, travel)
    };
    if s.gap < 30. && s.vy > 0 {
        lean * (s.gap / 30.).clamp(0., 1.)
    } else {
        lean
    }
}

/// The ticks in which a tumbling bird goes head over heels once.
const TUMBLE: i64 = 24;
/// The ticks a pilot left standing takes to let its lids droop, and then
/// to nod off.
const DROWSY: i64 = 600;
const ASLEEP: i64 = 840;

/// The tick of the wing beat a bird is resting from, if it is.
fn stroke(tick: i64, period: i64, cooldown: i64) -> i64 {
    if cooldown > 0 && cooldown <= period {
        tick - (period - cooldown)
    } else {
        NEVER
    }
}

pub(super) struct Track {
    last: Sample,
    run: f64,
    land_speed: i64,
    roll_from: i64,
    roll: i64,
    land: i64,
    launch: i64,
    lift: (i64, i64),
    drop: i64,
    turn: i64,
    flap: i64,
    beat: i64,
    hurt: i64,
    bank: i64,
    still: i64,
    worried: i64,
    /// How far the body leaned forward from upright a tick ago, how far it
    /// leans now, and how fast it is swinging.
    lean: (f32, f32),
    swing: f32,
    /// The turn it last blinked at.
    glance: i64,
    /// The last tick on which it moved, or anything happened to it.
    roused: i64,
    /// How far its bill is shut, and the tick it last moved on.
    bill: (Bill, i64),
}

impl Track {
    fn new(s: Sample) -> Self {
        let land = if s.grounded && (1..=10).contains(&s.footing_ticks) {
            s.tick - s.footing_ticks + 1
        } else {
            NEVER
        };
        let lean = if s.grounded { 0. } else { carriage(&s) };
        let mut track = Self {
            lean: (lean, lean),
            swing: 0.,
            glance: NEVER,
            roused: s.tick,
            bill: (Bill::Open, NEVER),
            last: Sample {
                danger: false,
                hurt: false,
                ..s
            },
            run: 0.,
            land_speed: 480,
            roll_from: s.facing,
            roll: NEVER,
            land,
            launch: NEVER,
            lift: (0, 0),
            drop: NEVER,
            turn: NEVER,
            flap: NEVER,
            beat: NEVER,
            hurt: NEVER,
            bank: NEVER,
            still: s.tick,
            worried: NEVER,
        };
        track.bill.0 = track.aim();
        track
    }

    fn advance(&mut self, s: Sample, reduced: bool) {
        let p = self.last;
        let t = s.tick;
        let dt = t - p.tick;
        let pilot = s.role == 0 && !reduced;
        let stroke = s.flap_at > self.flap;
        if stroke {
            // Physics accepts inputs seven ticks apart. Finish the twelve
            // drawings of this stroke before starting another visual beat.
            if s.flap_at - self.flap >= 16 || s.flap_at - self.beat >= 12 {
                self.beat = s.flap_at;
            }
            self.flap = s.flap_at;
        }
        if dt > 0 {
            match (p.grounded, s.grounded) {
                (true, false) if s.vy < 0 || stroke => {
                    self.launch = t;
                    self.lift = (p.x, p.y);
                }
                (true, false) => self.drop = t,
                (false, true) => {
                    self.land = t;
                    self.land_speed = if dt <= 4 { p.vy.max(0) } else { 480 };
                    self.roll = NEVER;
                }
                (true, true) => self.run += across(p.x, s.x).abs() as f64 / (256. * 1.8),
                _ => {}
            }
            // A turn mirrors the drawing. Mirror the lean with it, and the
            // body holds its tilt on the glass and swings round from there.
            if s.facing != p.facing {
                self.lean = (-self.lean.0, -self.lean.1);
                self.swing = -self.swing;
            }
            // The body swings after its carriage as on a damped spring.
            for _ in 0..dt.min(30) {
                self.swing += (carriage(&s) - self.lean.1) * 0.085 - self.swing * 0.48;
                self.lean = (self.lean.1, self.lean.1 + self.swing);
            }
            if s.grounded {
                (self.lean, self.swing) = ((0., 0.), 0.);
            }
            if s.facing != p.facing {
                self.turn = t;
                // A bird blinks as it turns about, unless it has just done so.
                if t - self.glance > 90 {
                    self.glance = t;
                }
                if pilot
                    && !s.grounded
                    && !p.grounded
                    && dt <= 4
                    && t - self.roll >= ROLL.len() as i64
                    && p.vx.abs().max(s.vx.abs()) > 60
                    && t - self.launch >= 10
                    && !s.tumble
                    && !s.hurt
                    && !s.victory
                    && !s.poised
                    && s.gap > 9.
                {
                    self.roll = t;
                    self.roll_from = p.facing;
                }
            }
            if !s.grounded
                && !stroke
                && (!pilot || (t - self.bank >= 10 && t - self.roll >= 12))
                && ((s.vx - p.vx).abs() >= 10 * dt || s.facing != p.facing)
            {
                self.bank = t;
            }
        }
        if s.hurt && !p.hurt {
            self.hurt = t;
        }
        if !p.grounded || !s.grounded || s.vx.abs() > 20 {
            self.still = t;
        }
        if s.danger && !p.danger && t - self.worried > 70 {
            self.worried = t;
        }
        if self.still == t || s.danger || s.reaction != Reaction::None {
            self.roused = t;
        }
        self.last = s;
        // The bill opens as fast as a cheep and shuts at its ease.
        let aim = self.aim();
        if aim < self.bill.0 || (aim > self.bill.0 && t - self.bill.1 >= 3) {
            self.bill = (self.bill.0.toward(aim), t);
        }
    }

    /// How far a pilot that has been left standing, with nothing
    /// happening to it, has dozed off.
    fn dozing(&self) -> Lids {
        let s = self.last;
        match s.tick - self.roused {
            _ if s.role != 0 => Lids::Open,
            ASLEEP.. => Lids::Shut,
            DROWSY.. => Lids::Half,
            _ => Lids::Open,
        }
    }

    /// How far shut the bird would have its bill just now. The laugh it
    /// was painted with is for effort and for feeling: a beat of the wings,
    /// a climb, a dive, a fright, a joy, a word. Gliding on, the bill eases
    /// shut, and a bird at rest keeps it shut until it has something to say.
    fn aim(&self) -> Bill {
        let s = self.last;
        let t = s.tick;
        let stirred = s.tumble
            || s.victory
            || s.hurt
            || t - self.hurt < 12
            || t - self.worried < 30
            || (s.reaction != Reaction::None && s.reaction_age < 24);
        if stirred {
            return Bill::Open;
        }
        if s.grounded {
            return match self.pose(false).0 {
                _ if self.dozing() != Lids::Open => Bill::Shut,
                CHEEP | BEAM => Bill::Open,
                READY | PECK => Bill::Ajar,
                _ if t - self.land < 10 || s.vx.abs() > 20 => Bill::Ajar,
                _ => Bill::Shut,
            };
        }
        let rest = t - self.beat;
        if rest < 12 || t - self.launch < 14 || s.vy < -360 || s.vy >= 650 {
            Bill::Open
        } else if s.poised {
            Bill::Shut
        } else if rest < 30 {
            Bill::Ajar
        } else if rest < 55 {
            Bill::Half
        } else {
            Bill::Shut
        }
    }

    /// How far the bird's eyes are shut just now.
    fn lids(&self) -> Lids {
        let s = self.last;
        let t = s.tick;
        // A knock shuts them tight, and so does a hard landing.
        if t - self.hurt < 9 || (t - self.land < 6 && self.land_speed >= 640) {
            return Lids::Shut;
        }
        if t - self.hurt < 12 {
            return Lids::Half;
        }
        let glance = match t - self.glance {
            1..=4 => Lids::Shut,
            0..=6 => Lids::Half,
            _ => Lids::Open,
        };
        blink(s.role, t as usize + s.offset)
            .max(glance)
            .max(self.dozing())
    }

    /// What the bird's face is doing. With motion reduced it keeps the face
    /// it was painted with.
    pub(super) fn mood(&self, reduced: bool) -> Mood {
        if reduced {
            return Mood::default();
        }
        let lids = self.lids();
        Mood {
            near: lids,
            far: lids,
            bill: self.bill.0,
        }
    }

    pub(super) fn grounded(&self) -> bool {
        self.last.grounded
    }

    /// How far the body leans forward from upright, in radians, `alpha` of
    /// the way from the tick before into this one. A bird on its feet is
    /// drawn as its pose was painted, and one that tumbles goes head over
    /// heels once in `TUMBLE` ticks.
    pub(super) fn lean(&self, alpha: f32, reduced: bool) -> Option<f32> {
        let s = self.last;
        if s.tumble {
            let turns = (s.tick % TUMBLE) as f32 + alpha;
            return (!reduced).then(|| TAU * turns / TUMBLE as f32);
        }
        (!s.grounded).then(|| interp(self.lean.0, self.lean.1, alpha))
    }

    pub(super) fn launch_wind(&self) -> Option<(f32, f32, f32)> {
        let age = self.last.tick - self.launch;
        (age < 12 && !self.last.grounded && self.last.role == 0).then_some((
            self.lift.0 as f32 / 256. + 15.,
            self.lift.1 as f32 / 256. + 25.,
            age as f32 / 12.,
        ))
    }

    pub(super) fn feather(&self) -> Option<i64> {
        let t = self.last.tick;
        if t == self.roll && self.last.vx.abs() > 100 {
            Some(self.roll_from)
        } else if t == self.beat && t - self.launch > 14 {
            Some(-self.last.facing)
        } else {
            None
        }
    }

    /// The selected exposure and the direction to show for that drawing.
    pub(super) fn pose(&self, reduced: bool) -> (usize, bool) {
        let s = self.last;
        let t = s.tick;
        let tick = t as usize;
        let pilot = s.role == 0 && !reduced;
        let contact = if pilot && self.land_speed < 310 {
            SOFT
        } else if pilot && self.land_speed >= 640 {
            HARD
        } else {
            NORMAL
        };
        let land = (t - self.land) as usize;
        let roll = (t - self.roll) as usize;
        let beat = (t - self.beat) as usize;
        let mut facing = s.facing;
        let frame = if s.tumble {
            // One drawing turns smoothly. Three stand in for it at rest.
            178 + if reduced { tick / 3 % 8 } else { 0 }
        } else if t - self.hurt < 12 {
            172 + ((t - self.hurt) / 2) as usize
        } else if s.victory {
            8 + tick / 2 % 24
        } else if s.grounded {
            if land < contact.len() {
                124 + contact[land]
            } else if t - self.turn < 6 {
                150 + (t - self.turn) as usize * 2
            } else if s.vx.abs() > 20 {
                94 + self.run as usize % 20
            } else if reduced {
                0
            } else if s.cue || t - self.worried < 9 {
                READY
            } else if land < 16 {
                1
            } else if land < 22 {
                0
            } else {
                perch(s.role, (t - self.still) as usize + s.offset)
            }
        } else if t - self.launch < 10 && self.flap <= self.launch {
            114 + (t - self.launch) as usize
        } else if pilot && roll < ROLL.len() && !s.poised && s.gap > 9. && s.vy < 650 {
            if roll == 0 {
                facing = self.roll_from;
            }
            (if s.facing < 0 { 74 } else { 84 }) + ROLL[roll]
        } else if t - self.drop < 8 && self.flap < self.drop {
            150 + (t - self.drop) as usize * 12 / 8
        } else if beat < 4 {
            32 + beat * 3
        } else if beat < 12 {
            8 + (beat - 4) * 3
        } else if s.vy < -360 && s.vx.abs() < 140 {
            // Between the strokes of a climb straight up the wings keep
            // fluttering.
            186 + tick / 3 % 6
        } else if beat < 18 {
            134 + (beat - 12) * 16 / 6
        } else if s.gap < 30. && s.vy > 0 {
            if s.gap < 10. {
                124
            } else {
                134 + (s.gap * 16. / 30.) as usize
            }
        } else if s.vy >= 650 {
            162 + (t - self.flap.max(0)) as usize % 10
        } else if s.poised {
            if s.vx.abs() > 180 {
                170
            } else {
                164
            }
        } else if t - self.bank < 10 && s.vx.abs() > 60 {
            (if s.vx < 0 { 74 } else { 84 }) + (t - self.bank) as usize
        } else if s.vy < -90 {
            54 + ((-s.vy - 90) / 60).min(9) as usize
        } else if s.vy > 150 {
            64 + ((s.vy - 150) / 55).min(9) as usize
        } else {
            44 + tick / 4 % 10
        };

        if reduced || s.tumble || s.hurt || t - self.hurt < 12 || s.victory {
            return (frame, facing < 0);
        }
        let perk = matches!(
            s.reaction,
            Reaction::Spark | Reaction::Egg | Reaction::Bonk | Reaction::BossHit
        );
        let free = !s.grounded && t - self.launch >= 10 && s.gap > 9.;
        let expression = if s.grounded
            && land >= contact.len()
            && !s.cue
            && s.vx.abs() <= 20
            && perk
            && s.reaction_age < 14
        {
            CHEEP
        } else if free && t - self.worried < 8 {
            ALERT
        } else if free && perk && s.reaction_age < 13 {
            if s.reaction == Reaction::Egg && (5..10).contains(&s.reaction_age) {
                BEAM
            } else if beat < 12 {
                if (6..11).contains(&beat) {
                    DOWN
                } else {
                    UP
                }
            } else if s.reaction_age < 6 {
                UP
            } else {
                DOWN
            }
        } else if free
            && !pilot
            && !s.poised
            && !s.threat
            && beat >= 12
            && s.vy < 400
            && (tick + s.offset) % EXPRESSIONS[s.role][0] < 7
        {
            EXPRESSIONS[s.role][6]
        } else {
            return (frame, facing < 0);
        };
        (expression, s.facing < 0)
    }
}

#[derive(Default)]
pub(super) struct Cast {
    tracks: BTreeMap<i64, Track>,
    feedback: Feedback,
    room: String,
    tick: Option<i64>,
    pub(super) reduced: bool,
}

/// Which of the ten birds a rival is drawn as. A boss is the bird of its act.
pub(super) fn role(rival: &Rival, act: i64) -> usize {
    match rival.class {
        Class::Boss => 4 + (act - 1).clamp(0, 4) as usize,
        Class::Cruiser => 2,
        Class::Swooper => 3,
        Class::Dawdler => 1,
    }
}

impl Cast {
    pub(super) fn pilot(&self) -> Option<&Track> {
        self.tracks.get(&PLAYER)
    }
    pub(super) fn rival(&self, rival: &Rival) -> Option<&Track> {
        self.tracks.get(&rival.id)
    }

    /// Take in a tick of the flight, in the act of the climb it plays in.
    pub(super) fn sample(&mut self, s: &State, act: i64, events: &[Event]) {
        let room = &s.world.content_id;
        let tick = s.sim.tick;
        if self.room != *room
            || self
                .tick
                .is_some_and(|old| !(0..=120).contains(&(tick - old)))
        {
            self.tracks.clear();
            self.room.clone_from(room);
            self.feedback = Feedback::default();
        } else if self.tick == Some(tick) {
            return;
        }
        self.tick = Some(tick);
        self.feedback.update(tick, events);
        if s.boss.phase == Showdown::Transition {
            self.tracks.clear();
            return;
        }
        if s.player.flies() {
            self.push(PLAYER, Sample::pilot(s, &self.feedback));
        } else {
            self.tracks.remove(&PLAYER);
        }
        for rival in s
            .actors
            .iter()
            .filter(|rival| rival.lifecycle == Life::Mounted)
        {
            self.push(
                rival.id,
                Sample::rival(s, rival, role(rival, act), &self.feedback),
            );
        }
        self.tracks.retain(|_, track| tick - track.last.tick <= 120);
    }

    fn push(&mut self, key: i64, sample: Sample) {
        let track = self.tracks.entry(key).or_insert_with(|| Track::new(sample));
        if sample.tick - track.last.tick > 120 || sample.role != track.last.role {
            *track = Track::new(sample);
        }
        track.advance(sample, self.reduced);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::{Habit, Motion, Perch, Pilot, Sim};

    /// A flight in the first act with the pilot in mid air and nothing else.
    fn state() -> State {
        State {
            sim: Sim {
                shell: Shell::Play,
                ..Sim::default()
            },
            world: World {
                content_id: "lot".into(),
                ..World::default()
            },
            player: Pilot {
                body: Body::at([96, 140]),
                facing: 1,
                ..Pilot::default()
            },
            ..State::default()
        }
    }
    fn pilot(cast: &mut Cast, s: &mut State, tick: i64, events: &[Event]) -> (usize, bool) {
        s.sim.tick = tick;
        cast.sample(s, 1, events);
        cast.pilot().unwrap().pose(cast.reduced)
    }

    #[test]
    fn repeated_flaps_finish_both_halves_of_the_stroke() {
        let mut s = state();
        let mut cast = Cast::default();
        let expected = [32, 35, 38, 41, 8, 11, 14, 17, 20, 23, 26, 29, 134, 136];
        for t in 0..42 {
            s.player.flap_cooldown = 7 - t % 7;
            let frame = pilot(&mut cast, &mut s, t, &[]);
            assert_eq!(frame.0, expected[t as usize % 14]);
            assert_eq!(pilot(&mut cast, &mut s, t, &[]), frame);
        }
    }

    #[test]
    fn takeoff_has_ten_exposures_and_a_climb_straight_up_flutters_after_the_stroke() {
        let mut s = state();
        let mut cast = Cast::default();
        s.player.grounded_platform_id = Some("deck".into());
        pilot(&mut cast, &mut s, 0, &[]);
        s.player.grounded_platform_id = None;
        s.player.body.vy = -512;
        for t in 1..=10 {
            s.player.flap_cooldown = (8i64 - t).max(0);
            s.player.body.y = (140 - 2 * t) * 256;
            assert_eq!(pilot(&mut cast, &mut s, t, &[]).0, 113 + t as usize);
            let (x, y, _) = cast.pilot().unwrap().launch_wind().unwrap();
            assert_eq!((x, y), (111., 165.));
        }
        // The stroke that launched the bird ends in its last two drawings.
        for (t, frame) in [(11, 26), (12, 29)] {
            assert_eq!(pilot(&mut cast, &mut s, t, &[]).0, frame);
        }
        for t in 13..54 {
            cast.reduced = t >= 36;
            assert_eq!(
                pilot(&mut cast, &mut s, t, &[]).0,
                186 + (t as usize % 18) / 3
            );
        }
        s.player.body.vy = -360;
        assert!(pilot(&mut cast, &mut s, 54, &[]).0 < 186);
        s.player.body.vy = -500;
        s.player.body.vx = 140;
        assert!(pilot(&mut cast, &mut s, 55, &[]).0 < 186);
    }

    /// The pilot's lean, a number of ticks into a flight at one velocity.
    fn lean_after(ticks: i64, vx: i64, vy: i64, facing: i64) -> f32 {
        let mut s = state();
        let mut cast = Cast::default();
        s.player.facing = facing;
        (s.player.body.vx, s.player.body.vy) = (vx, vy);
        for t in 0..=ticks {
            pilot(&mut cast, &mut s, t, &[]);
        }
        cast.pilot().unwrap().lean(1., false).unwrap()
    }

    #[test]
    fn a_bird_rises_upright_and_stretches_out_along_its_path() {
        let level = lean_after(60, 444, 0, 1);
        let (rising, diving) = (lean_after(60, 444, -600, 1), lean_after(60, 444, 700, 1));
        assert!((0.5..0.65).contains(&level), "level flight leans {level}");
        assert!(rising < level - 0.2 && diving > level + 0.2);
        // Straight up and straight down the body stays on end.
        for vy in [-640, -300, 0, 300, 900] {
            let lean = lean_after(60, 0, vy, 1);
            assert!(
                lean.abs() < 0.2,
                "at {vy} straight up or down it leans {lean}"
            );
        }
        assert!(
            lean_after(60, 0, -640, 1) < 0.,
            "a climb leans back a little"
        );
        // Carried backwards, a bird leans away from the way it goes.
        assert!(lean_after(60, -300, 0, 1) < -0.05);
        // The way it faces changes nothing but the side.
        assert_eq!(lean_after(60, -444, 0, -1), level);
    }

    #[test]
    fn the_lean_swings_without_a_jump_through_a_flight() {
        /// A tick of the flight: the lean it ends on, which it must reach
        /// from `last` without a jump.
        fn step(cast: &mut Cast, s: &mut State, t: i64, last: f32) -> f32 {
            pilot(cast, s, t, &[]);
            let track = cast.pilot().unwrap();
            let (from, to) = (
                track.lean(0., false).unwrap(),
                track.lean(1., false).unwrap(),
            );
            assert!(
                (from - last).abs() < 1e-6,
                "tick {t} starts where the last ended"
            );
            assert!((to - from).abs() < 0.12, "tick {t} swings by {}", to - from);
            to
        }
        let mut s = state();
        let mut cast = Cast::default();
        s.player.grounded_platform_id = Some("deck".into());
        pilot(&mut cast, &mut s, 0, &[]);
        assert_eq!(cast.pilot().unwrap().lean(1., false), None, "on its feet");
        s.player.grounded_platform_id = None;
        // Up off the deck, away to the right, and round to the left.
        (s.player.body.vx, s.player.body.vy) = (0, -500);
        let mut lean = (1..20).fold(0., |lean, t| step(&mut cast, &mut s, t, lean));
        (s.player.body.vx, s.player.body.vy) = (444, 0);
        lean = (20..60).fold(lean, |lean, t| step(&mut cast, &mut s, t, lean));
        assert!(lean > 0.5);
        // A turn mirrors the drawing, and the lean with it: the body keeps
        // its tilt on the glass.
        s.player.facing = -1;
        lean = (60..100).fold(-lean, |lean, t| step(&mut cast, &mut s, t, lean));
        assert!(lean < -0.1, "flying backwards it leans back: {lean}");
    }

    #[test]
    fn a_bird_straightens_up_to_land_and_tumbles_head_over_heels() {
        let mut s = state();
        let mut cast = Cast::default();
        (s.player.body.vx, s.player.body.vy) = (300, 400);
        s.player.body.y = 100 * 256;
        for t in 0..40 {
            pilot(&mut cast, &mut s, t, &[]);
        }
        let high = cast.pilot().unwrap().lean(1., false).unwrap();
        // A deck comes up five pixels under its feet.
        s.world.platforms = vec![Perch {
            id: "deck".into(),
            phase: Motion::Static,
            tick: 0,
            rect: [0, 130, 256, 8],
            collidable: true,
        }];
        for t in 40..80 {
            pilot(&mut cast, &mut s, t, &[]);
        }
        let low = cast.pilot().unwrap().lean(1., false).unwrap();
        assert!(
            high > 0.5 && low.abs() < 0.15,
            "from {high} it flares to {low}"
        );

        s.player.lava_phase = Lava::Sink;
        let mut turned = 0.;
        for t in 80..80 + TUMBLE {
            assert_eq!(pilot(&mut cast, &mut s, t, &[]).0, 178);
            let track = cast.pilot().unwrap();
            let (from, to) = (
                track.lean(0., false).unwrap(),
                track.lean(1., false).unwrap(),
            );
            assert!((to - from - TAU / TUMBLE as f32).abs() < 1e-4);
            turned += to - from;
        }
        assert!((turned - TAU).abs() < 1e-3);
        assert_eq!(cast.pilot().unwrap().lean(0.5, true), None);
    }

    #[test]
    fn countersteer_has_one_heading_transfer_and_uses_the_existing_beat() {
        let mut s = state();
        let mut cast = Cast::default();
        s.player.body.vx = 320;
        pilot(&mut cast, &mut s, 0, &[]);
        s.player.facing = -1;
        for t in 1..=7 {
            s.player.body.vx = 180 - (t - 1) * 42;
            s.player.flap_cooldown = 8 - t;
            let frame = pilot(&mut cast, &mut s, t, &[]);
            assert_eq!(frame, (74 + ROLL[t as usize - 1], t != 1));
        }
        s.player.flap_cooldown = 7;
        assert_eq!(pilot(&mut cast, &mut s, 8, &[]), (17, true));
        s.world.content_id = "next".into();
        s.player.flap_cooldown = 0;
        s.player.body.vy = -500;
        s.player.body.vx = 0;
        assert_eq!(pilot(&mut cast, &mut s, 9, &[]), (189, true));
    }

    #[test]
    fn impact_selects_contact_sequence_and_running_tracks_wrapped_distance() {
        for (speed, squash) in [(180, 0), (540, 3), (840, 5)] {
            let mut s = state();
            let mut cast = Cast::default();
            s.player.body.vy = speed;
            pilot(&mut cast, &mut s, 0, &[]);
            s.player.body.vy = 0;
            s.player.grounded_platform_id = Some("floor".into());
            s.player.body.x = 255 * 256;
            let frames: Vec<_> = (1..14)
                .map(|t| pilot(&mut cast, &mut s, t, &[]).0)
                .collect();
            assert_eq!(frames[0], 124);
            assert_eq!(
                frames.iter().filter(|&&f| (127..=129).contains(&f)).count(),
                squash
            );
            s.player.body.vx = 320;
            s.player.body.x = 256;
            assert_eq!(pilot(&mut cast, &mut s, 14, &[]).0, 95);
        }
    }

    #[test]
    fn rival_beats_use_class_cooldowns_and_continue_after_the_timer_ends() {
        for (class, bird, period) in [
            (Class::Dawdler, 1, 10),
            (Class::Cruiser, 2, 8),
            (Class::Swooper, 3, 8),
            (Class::Boss, 4, 8),
        ] {
            let mut cast = Cast::default();
            let mut s = state();
            s.actors = vec![Rival::new(1, class, Habit::Chase, 1, [0, 0])];
            assert_eq!(role(&s.actors[0], 1), bird);
            for (t, expected) in [
                32, 35, 38, 41, 8, 11, 14, 17, 20, 23, 26, 29, 134, 136, 139, 142, 144, 147,
            ]
            .into_iter()
            .enumerate()
            {
                s.sim.tick = t as i64;
                s.actors[0].phase = (period - t as i64).max(0) << 3;
                cast.sample(&s, 1, &[]);
                assert_eq!(
                    cast.rival(&s.actors[0]).unwrap().pose(false).0,
                    expected,
                    "{class:?}, tick {t}"
                );
            }
        }
    }

    #[test]
    fn every_bird_blinks_in_its_own_rhythm_whatever_drawing_it_is_in() {
        for (role, [span, ..]) in EXPRESSIONS.into_iter().enumerate() {
            let lids: Vec<Lids> = (0..40 * span).map(|t| blink(role, t)).collect();
            // A blink is nine ticks: the lids drop, stay shut and lift.
            let blinks: Vec<usize> = (1..lids.len())
                .filter(|&t| lids[t - 1] == Lids::Open && lids[t] != Lids::Open)
                .collect();
            for &start in &blinks {
                use Lids::{Half, Shut};
                let shown = &lids[start..start + 9];
                assert_eq!(
                    shown,
                    [Half, Half, Shut, Shut, Shut, Shut, Shut, Half, Half]
                );
            }
            // Once in a cycle, and in some cycles twice.
            let each = blinks.len() as f32 / 40.;
            assert!(
                (1.0..1.6).contains(&each),
                "bird {role} blinks {each} times"
            );
            // No drawing of a perched bird has its lids in it.
            assert!((0..40 * span).all(|t| perch(role, t) != 6));
        }
    }

    /// The pilot's face, a tick on.
    fn face(cast: &mut Cast, s: &mut State, tick: i64) -> Mood {
        pilot(cast, s, tick, &[]);
        cast.pilot().unwrap().mood(cast.reduced)
    }

    #[test]
    fn a_beat_of_the_wings_opens_the_bill_and_a_glide_eases_it_shut() {
        let mut s = state();
        let mut cast = Cast::default();
        s.player.body.vx = 300;
        let mut bills = vec![];
        for t in 0..200 {
            // One beat at the hundredth tick of a long glide.
            s.player.flap_cooldown = (107 - t).clamp(0, 7) * i64::from(t >= 100);
            bills.push(face(&mut cast, &mut s, t).bill);
        }
        assert_eq!(
            (bills[99], bills[103], bills[199]),
            (Bill::Shut, Bill::Open, Bill::Shut)
        );
        // A stage at a time: open in three ticks, and shut in no fewer than nine.
        for pair in bills.windows(2) {
            assert!((pair[0] as i64 - pair[1] as i64).abs() <= 1, "{pair:?}");
        }
        let open = |from: usize| {
            bills[from..]
                .iter()
                .take_while(|&&b| b != Bill::Shut)
                .count()
        };
        assert!(
            open(103) >= 12 + 9,
            "shut {} ticks after the beat",
            open(103)
        );
        cast.reduced = true;
        assert_eq!(face(&mut cast, &mut s, 200), Mood::default());
    }

    #[test]
    fn left_standing_the_pilot_nods_off_and_a_step_wakes_it() {
        let mut s = state();
        let mut cast = Cast::default();
        s.player.grounded_platform_id = Some("deck".into());
        s.world.platforms = vec![Perch {
            id: "deck".into(),
            phase: Motion::Static,
            tick: 0,
            rect: [0, 165, 256, 8],
            collidable: true,
        }];
        let mut moods = vec![];
        for t in 0..=ASLEEP + 60 {
            moods.push(face(&mut cast, &mut s, t));
        }
        let lids = |t: i64| moods[t as usize].near;
        // Awake it blinks, and no more than that.
        assert!((0..DROWSY).filter(|&t| lids(t) != Lids::Open).count() < 60);
        assert!((DROWSY..ASLEEP).all(|t| lids(t) >= Lids::Half));
        assert!((ASLEEP..ASLEEP + 60).all(|t| lids(t) == Lids::Shut));
        assert_eq!(moods[ASLEEP as usize + 20].bill, Bill::Shut);
        // An egg won beside it wakes it, and so does a step.
        let egg = Event::Egg {
            actor: 1,
            airborne: false,
            x: 110,
            y: 158,
        };
        let woken = ASLEEP + 61;
        pilot(&mut cast, &mut s, woken, &[egg]);
        assert_eq!(cast.pilot().unwrap().mood(false).near, Lids::Open);
        let later: Vec<Lids> = (woken + 1..=woken + ASLEEP + 30)
            .map(|t| face(&mut cast, &mut s, t).near)
            .collect();
        let blinking = later[..DROWSY as usize].iter();
        assert!(blinking.filter(|&&lids| lids != Lids::Open).count() < 60);
        assert_eq!(later.last(), Some(&Lids::Shut));
        s.player.body.vx = 200;
        let awake = (1..40).map(|t| face(&mut cast, &mut s, woken + ASLEEP + 30 + t));
        assert!(awake.filter(|mood| mood.near == Lids::Open).count() > 25);
    }

    #[test]
    fn perch_gestures_and_expressions_are_role_specific() {
        assert_eq!(perch(0, 32), TILT);
        assert_eq!(perch(0, 209 + 32), CHEEP);
        assert_eq!(perch(0, 418 + 145), TUCK);
        assert_eq!(perch(1, 49), PECK);
        assert_eq!(perch(2, 32), READY);
        assert_eq!(perch(3, 32), HALF);
        let mut cast = Cast::default();
        let mut s = state();
        let egg = Event::Egg {
            actor: 1,
            airborne: false,
            x: 110,
            y: 158,
        };
        let clash = |a, b| Event::Clash {
            a,
            b,
            x: 110,
            y: 158,
        };
        assert_eq!(pilot(&mut cast, &mut s, 0, &[egg]).0, UP);
        assert_eq!(pilot(&mut cast, &mut s, 5, &[]).0, BEAM);
        assert_eq!(pilot(&mut cast, &mut s, 10, &[]).0, DOWN);
        assert_eq!(pilot(&mut cast, &mut s, 11, &[clash(2, 3)]).0, DOWN);
        assert_eq!(pilot(&mut cast, &mut s, 12, &[clash(0, 2)]).0, 172);
        assert_eq!(pilot(&mut cast, &mut s, 23, &[]).0, 177);
    }

    #[test]
    fn anticipation_checks_travel_and_foot_contact_checks_exact_tick() {
        let mut s = state();
        s.world.platforms = vec![Perch {
            id: "deck".into(),
            phase: Motion::Static,
            tick: 0,
            rect: [120, 175, 20, 4],
            collidable: true,
        }];
        s.player.body.vy = 256;
        s.player.body.vx = 256;
        assert_eq!(footing(&s.world, &s.player.body), (false, 10.));
        s.player.body.vx = -256;
        assert_eq!(footing(&s.world, &s.player.body), (false, f32::INFINITY));
        s.player.body.x = 112 * 256;
        s.player.body.y = 150 * 256;
        assert!(footing(&s.world, &s.player.body).0);
    }
}
