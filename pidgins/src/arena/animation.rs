//! Presentation-only history for the 4.0 bird rig. All intervals are measured
//! in 60 Hz simulation ticks. Painting twice (e.g. on a 120 Hz phone) must
//! never advance a stroke or consume the first frame of a turn.
use super::{distance, interp, smooth};
use crate::art::{Bill, Lids, Mood};
use crate::sim::{across, Body, Class, Event, Lava, Life, Rival, Shell, Showdown, State, World};
use std::collections::BTreeMap;
use std::f32::consts::{PI, TAU};

const NEVER: i64 = -1_000_000_000;
const PLAYER: i64 = -1;
const HALF: usize = 192;
const TUCK: usize = 193;
const CHEEP: usize = 194;
const TILT: usize = 195;
const READY: usize = 196;
// Frames 197 to 200 are four greetings on the wing. Only the portraits show
// them: in the air a bird's wings are busy, and its face does the greeting.
const PECK: usize = 201;
// The drawings a gesture passes through on its way in and on its way out: a
// cheep raises the wing in two steps, and a peck and a crouch go down in one.
const CHEEP_LOW: usize = 202;
const CHEEP_HIGH: usize = 203;
const PECK_HALF: usize = 204;
const READY_HALF: usize = 205;

// Cycle, breath, first blink, double-blink interval and the alternating
// gestures, in the order of the atlas banks.
const EXPRESSIONS: [[usize; 6]; 10] = [
    [209, 91, 94, 2, TILT, CHEEP],
    [164, 68, 81, 2, PECK, TILT],
    [222, 84, 136, 4, READY, CHEEP],
    [265, 118, 105, 3, HALF, TILT],
    [262, 111, 154, 4, TILT, READY],
    [185, 73, 88, 2, CHEEP, PECK],
    [216, 100, 103, 2, TILT, CHEEP],
    [158, 64, 78, 3, READY, TILT],
    [298, 130, 175, 5, PECK, TUCK],
    [149, 61, 69, 2, CHEEP, TILT],
];
const ROLL: [usize; 7] = [0, 1, 1, 5, 6, 8, 9];
/// The drawings of a bird that rides its rise and its fall between two
/// strokes of its wings, from its steepest climb to its steepest fall: seven
/// poses, and the two steps the studio drew from each to the next.
const ARC: [usize; 19] = [
    61, 206, 207, 57, 208, 209, 54, 210, 211, 44, 212, 213, 64, 214, 215, 67, 216, 217, 71,
];
/// How much faster a bird falls, in 256ths of a pixel a tick, from one
/// drawing of the arc to the next, and how fast it climbs in the first.
const ARC_STEP: i64 = 66;
const ARC_TOP: i64 = -600;

/// The drawing of a bird that rides on at this speed downwards.
fn riding(vy: i64) -> usize {
    let along = (vy - ARC_TOP + ARC_STEP / 2).div_euclid(ARC_STEP);
    ARC[along.clamp(0, ARC.len() as i64 - 1) as usize]
}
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

/// The drawing of a gesture `age` ticks into the `span` it lasts. It goes in
/// through the drawings between, two ticks on each, and comes out the same
/// way, so no gesture is there all at once or gone all at once.
fn passing(gesture: usize, age: usize, span: usize) -> usize {
    let from_an_end = age.min(span.saturating_sub(age + 1));
    match (gesture, from_an_end / 2) {
        (CHEEP, 0) => CHEEP_LOW,
        (CHEEP, 1) => CHEEP_HIGH,
        (PECK, 0) => PECK_HALF,
        (READY, 0) => READY_HALF,
        _ => gesture,
    }
}

/// The drawing of a bird at rest on a perch. Its lids are not a drawing:
/// they are laid over whichever one it is in.
fn perch(role: usize, t: usize) -> usize {
    let [span, breath, _, _, first, second] = EXPRESSIONS[role];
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
    if (32..32 + duration).contains(&phase) {
        return passing(gesture, phase - 32, duration);
    }
    // A bird that pecks pecks twice.
    if gesture == PECK && (49..57).contains(&phase) {
        return passing(PECK, phase - 49, 8);
    }
    if role == 0 && cycle.is_multiple_of(3) && (59..75).contains(&phase) {
        return passing(CHEEP, phase - 59, 16);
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
            reaction: Reaction::None,
            reaction_age: s.sim.tick - feedback.start,
        }
    }
    /// Whether something good has just happened to the bird.
    fn perk(&self) -> bool {
        matches!(
            self.reaction,
            Reaction::Spark | Reaction::Egg | Reaction::Bonk | Reaction::BossHit
        )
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
/// The ticks a bird takes to turn about in the air.
const WHEEL: i64 = 8;
/// How deep a bird is from breast to back, against how wide its drawing
/// shows it from wing to wing.
const DEPTH: f32 = 0.4;
/// How much shorter and how much taller than it was painted a body may get,
/// as parts of its height.
const GIVE: (f32, f32) = (-0.16, 0.10);
/// How much taller a full breath makes a bird at rest.
const BREATH: f32 = 0.011;
/// How much shorter a bird stands that has gathered itself.
const CROUCH: f32 = -0.045;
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
    /// The tick on which it last began to turn about in the air.
    wheel: i64,
    land: i64,
    launch: i64,
    lift: (i64, i64),
    drop: i64,
    turn: i64,
    flap: i64,
    beat: i64,
    hurt: i64,
    still: i64,
    worried: i64,
    /// The tick on which it last gathered itself to take off.
    braced: i64,
    /// How far the body leaned forward from upright a tick ago, how far it
    /// leans now, and how fast it is swinging.
    lean: (f32, f32),
    swing: f32,
    /// How much taller than it was painted the body stood a tick ago and
    /// stands now, as a part of its height, and how fast that is changing.
    /// It gives under a landing and a beat of the wings, stretches as it
    /// springs up, and comes back to itself as on a spring.
    stretch: (f32, f32),
    rebound: f32,
    /// How much of its breath shows: none while it is busy, all of it once
    /// it has been at rest a while.
    calm: f32,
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
            stretch: (0., 0.),
            rebound: 0.,
            calm: 0.,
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
            wheel: NEVER,
            land,
            launch: NEVER,
            lift: (0, 0),
            drop: NEVER,
            turn: NEVER,
            flap: NEVER,
            beat: NEVER,
            hurt: NEVER,
            still: s.tick,
            worried: NEVER,
            braced: NEVER,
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
                    self.rebound += 0.06;
                }
                (true, false) => self.drop = t,
                (false, true) => {
                    self.land = t;
                    self.land_speed = if dt <= 4 { p.vy.max(0) } else { 480 };
                    self.roll = NEVER;
                    // The harder it comes down, the more it gives.
                    self.rebound -= 0.09 * (self.land_speed as f32 / 640.).clamp(0.35, 1.3);
                }
                (false, false) if stroke => self.rebound -= 0.012,
                (true, true) => self.run += across(p.x, s.x).abs() as f64 / (256. * 1.8),
                _ => {}
            }
            // In the air a bird wheels about through its edge, and its lean
            // goes round with it. Any other turn mirrors the drawing at
            // once: mirror the lean with it, and the body holds its tilt on
            // the glass and swings round from there.
            if s.facing != p.facing {
                if !s.grounded && !p.grounded && dt <= 4 && !s.tumble {
                    self.wheel = t;
                } else {
                    self.lean = (-self.lean.0, -self.lean.1);
                    self.swing = -self.swing;
                }
            }
            // The body swings after its carriage as on a damped spring.
            for _ in 0..dt.min(30) {
                self.swing += (carriage(&s) - self.lean.1) * 0.085 - self.swing * 0.48;
                self.lean = (self.lean.1, self.lean.1 + self.swing);
            }
            if s.grounded {
                (self.lean, self.swing) = ((0., 0.), 0.);
            }
            // Its height comes back to rest on a spring of its own. Rising
            // or falling fast, it rests a little drawn out, and gathered to
            // take off or to take a knock it rests a little low.
            let rest = if !s.grounded {
                0.03 * smooth((s.vy.abs() as f32 - 250.) / 450.)
            } else if self.ready(&s) {
                CROUCH
            } else {
                0.
            };
            for _ in 0..dt.min(30) {
                self.rebound += (rest - self.stretch.1) * 0.18 - self.rebound * 0.36;
                let next = (self.stretch.1 + self.rebound).clamp(GIVE.0, GIVE.1);
                self.stretch = (self.stretch.1, next);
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
        }
        if s.hurt && !p.hurt {
            self.hurt = t;
        }
        if s.cue && !p.cue {
            self.braced = t;
        }
        // Good news lifts a bird in the air, where it has no wing to wave.
        if !s.grounded && s.perk() && !(p.perk() && p.reaction_age <= s.reaction_age) {
            self.rebound += 0.04;
        }
        if !p.grounded || !s.grounded || s.vx.abs() > 20 {
            self.still = t;
        }
        if s.danger && !p.danger && t - self.worried > 70 {
            self.worried = t;
            // It starts. On its feet it crouches instead.
            if !s.grounded {
                self.rebound -= 0.035;
            }
        }
        if self.still == t || s.danger || s.reaction != Reaction::None {
            self.roused = t;
        }
        // A bird that has stood a while and has its feet under it lets its
        // breath show, and a busy one holds it.
        let resting = s.grounded && t - self.still > 20 && t - self.land > 22;
        let aim = if resting { 1. } else { 0. };
        self.calm += (aim - self.calm) * (1. - 0.94f32.powi(dt.clamp(0, 120) as i32));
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
                CHEEP | CHEEP_LOW | CHEEP_HIGH => Bill::Open,
                READY | READY_HALF | PECK | PECK_HALF => Bill::Ajar,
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
        // An egg won makes it beam: its eyes shut for a moment in delight.
        let beam = match s.reaction_age {
            5..=9 if s.reaction == Reaction::Egg => Lids::Shut,
            4 | 10 if s.reaction == Reaction::Egg => Lids::Half,
            _ => Lids::Open,
        };
        blink(s.role, t as usize + s.offset)
            .max(glance)
            .max(beam)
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

    /// Whether a bird on its feet has gathered itself: to take off, as a
    /// rival shows before it does, or against a rival that has it in line.
    fn ready(&self, s: &Sample) -> bool {
        s.cue || s.tick - self.worried < 9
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

    /// How much wider and how much taller than it was painted the body is
    /// just now, `alpha` of the way from the tick before into this one:
    /// what is left of a landing or a leap, and at rest the rise and fall of
    /// its breath. A pilot that nods off breathes deeper.
    pub(super) fn build(&self, alpha: f32, reduced: bool) -> (f32, f32) {
        if reduced {
            return (1., 1.);
        }
        let s = self.last;
        let give = interp(self.stretch.0, self.stretch.1, alpha);
        let span = EXPRESSIONS[s.role][1];
        let phase = ((s.tick as usize + s.offset) % span) as f32 - 1. + alpha;
        let asleep = (s.tick - self.roused - DROWSY) as f32 / (ASLEEP - DROWSY) as f32;
        let depth = if s.role == 0 {
            1. + 0.7 * smooth(asleep)
        } else {
            1.
        };
        let air = BREATH * depth * self.calm * (TAU * phase / span as f32).sin();
        // A body that gives keeps its bulk, and a breath fills it.
        (
            (1. - 0.55 * give) * (1. + 0.45 * air),
            (1. + give) * (1. + air),
        )
    }

    /// How much of its width the bird shows just now, `alpha` of the way
    /// from the tick before into this one, and which side of it: 1 is the
    /// whole of the side it faces with, and below nothing it is the side it
    /// showed before. A bird that turns about in the air comes round like
    /// the solid thing it is: quickly out of the old side, more slowly into
    /// the new one, and end on it is as wide as a bird is deep.
    pub(super) fn side(&self, alpha: f32, reduced: bool) -> f32 {
        let turned = ((self.last.tick - self.wheel) as f32 + alpha) / WHEEL as f32;
        if reduced || turned >= 1. {
            return 1.;
        }
        let (end_on, side_on) = (PI * (1. - (1. - turned).powi(2))).sin_cos();
        -side_on.signum() * side_on.hypot(DEPTH * end_on)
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
            } else if s.perk() && s.reaction_age < 14 && !s.cue {
                // It greets a prize with a wave of the wing.
                passing(CHEEP, s.reaction_age as usize, 14)
            } else if s.cue {
                passing(READY, (t - self.braced) as usize, usize::MAX)
            } else if self.ready(&s) {
                passing(READY, (t - self.worried) as usize, 9)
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
        } else {
            riding(s.vy)
        };

        (frame, s.facing < 0)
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
        // Slower, or carried aside, it rides its arc.
        s.player.body.vy = -360;
        assert_eq!(pilot(&mut cast, &mut s, 54, &[]).0, riding(-360));
        s.player.body.vy = -500;
        s.player.body.vx = 140;
        assert_eq!(pilot(&mut cast, &mut s, 55, &[]).0, riding(-500));
    }

    #[test]
    fn between_strokes_a_bird_rides_its_arc_a_drawing_at_a_time() {
        // The seven poses are where they were,
        for (vy, pose) in [
            (-640, 61),
            (-402, 57),
            (-204, 54),
            (0, 44),
            (192, 64),
            (390, 67),
            (649, 71),
        ] {
            assert_eq!(riding(vy), pose, "at {vy}");
        }
        // and as the climb turns into the fall, under its own weight, a bird
        // passes through every drawing in order and holds none for long.
        let fall = (0..)
            .map(|tick| -640 + 21 * tick)
            .take_while(|&vy| vy < 650);
        let mut shown = Vec::new();
        for frame in fall.map(riding) {
            match shown.last_mut() {
                Some((last, held)) if *last == frame => *held += 1,
                _ => shown.push((frame, 1)),
            }
        }
        let order: Vec<usize> = shown.iter().map(|&(frame, _)| frame).collect();
        assert_eq!(order, ARC);
        assert!(shown.iter().all(|&(_, held)| held <= 5), "{shown:?}");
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
        // It wheels about with its lean as it is, and swings on from there.
        s.player.facing = -1;
        lean = (60..100).fold(lean, |lean, t| step(&mut cast, &mut s, t, lean));
        assert!(lean < -0.1, "flying backwards it leans back: {lean}");
    }

    #[test]
    fn a_bird_wheels_about_in_the_air_and_is_never_a_line() {
        let mut s = state();
        let mut cast = Cast::default();
        (s.player.body.vx, s.player.body.vy) = (300, 0);
        for t in 0..10 {
            pilot(&mut cast, &mut s, t, &[]);
        }
        assert_eq!(cast.pilot().unwrap().side(1., false), 1.);
        s.player.facing = -1;
        // It sets out from the whole of the side it showed,
        pilot(&mut cast, &mut s, 10, &[]);
        assert_eq!(cast.pilot().unwrap().side(0., false), -1.);
        // comes round without ever going back, and never thinner than it
        // is deep,
        let mut last = -1.;
        for t in 10..10 + WHEEL {
            pilot(&mut cast, &mut s, t, &[]);
            for part in 1..=4 {
                let side = cast.pilot().unwrap().side(part as f32 / 4., false);
                assert!(
                    side >= last && side.abs() >= DEPTH,
                    "{t}: {last} then {side}"
                );
                last = side;
            }
        }
        // and ends on the whole of the side it faces with.
        assert_eq!(last, 1.);
        // Where motion is reduced it is turned at once.
        s.player.facing = 1;
        pilot(&mut cast, &mut s, 10 + WHEEL, &[]);
        assert_eq!(cast.pilot().unwrap().side(0.5, true), 1.);
        assert!(cast.pilot().unwrap().side(0.5, false) < 0.);
    }

    #[test]
    fn on_its_feet_a_bird_turns_with_drawings_of_its_own() {
        let mut s = state();
        let mut cast = Cast::default();
        s.player.grounded_platform_id = Some("deck".into());
        for t in 0..30 {
            pilot(&mut cast, &mut s, t, &[]);
        }
        s.player.facing = -1;
        assert_eq!(pilot(&mut cast, &mut s, 30, &[]), (150, true));
        assert_eq!(cast.pilot().unwrap().side(0., false), 1.);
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
            assert_eq!(frame, (74 + ROLL[t as usize - 1], true));
            // It shows the side it had for the first of the turn, then the new.
            let side = cast.pilot().unwrap().side(1., false);
            assert_eq!(side < 0., t < 3, "{t}: {side}");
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

    /// A deck under the pilot's feet, and the pilot standing on it.
    fn stand(s: &mut State) {
        s.player.body = Body::at([96, 140]);
        s.player.grounded_platform_id = Some("deck".into());
        s.world.platforms = vec![Perch {
            id: "deck".into(),
            phase: Motion::Static,
            tick: 0,
            rect: [0, 165, 256, 8],
            collidable: true,
        }];
    }
    /// How much wider and taller than painted the pilot is at a tick.
    fn build(cast: &mut Cast, s: &mut State, tick: i64) -> (f32, f32) {
        pilot(cast, s, tick, &[]);
        cast.pilot().unwrap().build(1., cast.reduced)
    }

    #[test]
    fn a_landing_gives_and_a_leap_stretches_and_both_come_back() {
        let mut s = state();
        let mut cast = Cast::default();
        // Coming down fast, a little above the deck it will land on.
        s.player.body.vy = 600;
        for t in 0..10 {
            build(&mut cast, &mut s, t);
        }
        stand(&mut s);
        let landed: Vec<(f32, f32)> = (10..40).map(|t| build(&mut cast, &mut s, t)).collect();
        let low = landed.iter().map(|b| b.1).fold(1., f32::min);
        let high = landed.iter().map(|b| b.1).fold(0., f32::max);
        assert!((0.90..0.94).contains(&low), "it gives {low}");
        assert!((1.005..1.03).contains(&high), "it comes back to {high}");
        // At its lowest it is at its widest, and it keeps its bulk.
        let lowest = landed.iter().find(|b| b.1 == low).unwrap();
        assert!(lowest.0 > 1.03 && (lowest.0 * lowest.1 - 1.).abs() < 0.04);
        assert!((landed[29].1 - 1.).abs() < 0.004, "still {}", landed[29].1);
        // Nothing of it jumps from one tick to the next.
        for pair in landed.windows(2) {
            assert!((pair[0].1 - pair[1].1).abs() < 0.06, "{pair:?}");
        }
        // It springs up taller than it stood.
        s.player.grounded_platform_id = None;
        s.player.body.vy = -400;
        let leapt: Vec<f32> = (40..70)
            .map(|t| {
                s.player.body.y -= 400;
                build(&mut cast, &mut s, t).1
            })
            .collect();
        let tall = leapt.iter().copied().fold(0., f32::max);
        assert!((1.04..1.09).contains(&tall), "it stretches to {tall}");
        // With motion reduced it is as it was painted.
        cast.reduced = true;
        assert_eq!(build(&mut cast, &mut s, 70), (1., 1.));
    }

    #[test]
    fn a_bird_at_rest_breathes_and_a_busy_one_holds_its_breath() {
        let mut s = state();
        let mut cast = Cast::default();
        stand(&mut s);
        let swell = |heights: &[f32]| {
            heights.iter().copied().fold(0., f32::max) - heights.iter().copied().fold(1., f32::min)
        };
        let rested: Vec<f32> = (0..400).map(|t| build(&mut cast, &mut s, t).1).collect();
        // It lets its breath come slowly, then breathes in full.
        assert!(swell(&rested[..20]) < 0.001);
        let full = swell(&rested[200..]);
        assert!((1.9 * BREATH..2.01 * BREATH).contains(&full), "{full}");
        for pair in rested.windows(2) {
            assert!((pair[0] - pair[1]).abs() < 0.002, "{pair:?}");
        }
        // A breath fills it: taller and wider together.
        let (wide, tall) = build(&mut cast, &mut s, 400);
        assert_eq!(wide > 1., tall > 1.);
        // Walking, it holds its breath.
        s.player.body.vx = 200;
        let busy: Vec<f32> = (401..520).map(|t| build(&mut cast, &mut s, t).1).collect();
        assert!(swell(&busy[80..]) < 0.001, "{}", swell(&busy[80..]));
        // Asleep, it breathes deeper.
        s.player.body.vx = 0;
        let asleep: Vec<f32> = (520..520 + ASLEEP + 300)
            .map(|t| build(&mut cast, &mut s, t).1)
            .collect();
        let deep = swell(&asleep[ASLEEP as usize + 60..]);
        assert!(deep > 1.5 * full, "{deep} over {full}");
    }

    #[test]
    fn perch_gestures_are_role_specific_and_ease_in_and_out() {
        assert_eq!(perch(0, 32), TILT);
        assert_eq!(perch(0, 418 + 145), TUCK);
        assert_eq!(perch(3, 32), HALF);
        let shown = |role, from: usize, ticks: usize| -> Vec<usize> {
            (from..from + ticks).map(|t| perch(role, t)).collect()
        };
        // A wave of the wing goes up through two drawings and comes down
        // through the same two.
        let (low, high) = (CHEEP_LOW, CHEEP_HIGH);
        for (from, ticks) in [(209 + 32, 14), (59, 16)] {
            let wave = shown(0, from, ticks);
            assert_eq!(wave[..4], [low, low, high, high]);
            assert!(wave[4..ticks - 4].iter().all(|&frame| frame == CHEEP));
            assert_eq!(wave[ticks - 4..], [high, high, low, low]);
        }
        // A peck goes down through one, and a bird that pecks pecks twice.
        let (half, peck) = (PECK_HALF, PECK);
        assert_eq!(
            shown(1, 32, 9),
            [half, half, peck, peck, peck, peck, peck, half, half]
        );
        assert_eq!(
            shown(1, 49, 8),
            [half, half, peck, peck, peck, peck, half, half]
        );
        // So does a crouch.
        let crouch = shown(2, 32, 14);
        assert_eq!(crouch[..2], [READY_HALF; 2]);
        assert_eq!(crouch[2..12], [READY; 10]);
        assert_eq!(crouch[12..], [READY_HALF; 2]);
        // Before a gesture and after it the bird stands as it breathes.
        for (role, from, ticks) in [
            (0, 241, 14),
            (0, 59, 16),
            (1, 32, 9),
            (1, 49, 8),
            (2, 32, 14),
        ] {
            assert!(perch(role, from - 1) < 8 && perch(role, from + ticks) < 8);
        }
    }

    fn egg() -> Event {
        Event::Egg {
            actor: 1,
            airborne: false,
            x: 110,
            y: 158,
        }
    }

    #[test]
    fn a_prize_is_greeted_with_a_wave_on_a_perch() {
        let mut cast = Cast::default();
        let mut s = state();
        stand(&mut s);
        // Begin where no gesture of its own is near.
        for t in 0..80 {
            pilot(&mut cast, &mut s, t, &[]);
        }
        let mut wave = vec![pilot(&mut cast, &mut s, 80, &[egg()]).0];
        wave.extend((81..94).map(|t| pilot(&mut cast, &mut s, t, &[]).0));
        let (low, high) = (CHEEP_LOW, CHEEP_HIGH);
        assert_eq!(wave[..4], [low, low, high, high]);
        assert_eq!(wave[4..10], [CHEEP; 6]);
        assert_eq!(wave[10..], [high, high, low, low]);
        assert!(pilot(&mut cast, &mut s, 94, &[]).0 < 8);
        // With motion reduced it stands as it was painted.
        cast.reduced = true;
        assert_eq!(pilot(&mut cast, &mut s, 100, &[egg()]).0, 0);
    }

    #[test]
    fn in_the_air_a_prize_shows_in_the_face_and_the_wings_fly_on() {
        let clash = |a, b| Event::Clash {
            a,
            b,
            x: 110,
            y: 158,
        };
        let (mut s, mut cast) = (state(), Cast::default());
        let (mut plain, mut other) = (state(), Cast::default());
        s.player.body.vx = 300;
        plain.player.body.vx = 300;
        let mut lifts = vec![];
        for t in 0..60 {
            let won = if t == 20 { vec![egg()] } else { vec![] };
            let frame = pilot(&mut cast, &mut s, t, &won);
            // No drawing is put in the way of the flight.
            assert_eq!(frame, pilot(&mut other, &mut plain, t, &[]), "tick {t}");
            let mood = cast.pilot().unwrap().mood(false);
            // It beams: its eyes shut in delight, and its bill is open.
            let lids = match t - 20 {
                5..=9 => Lids::Shut,
                4 | 10 => Lids::Half,
                _ => Lids::Open,
            };
            assert_eq!((mood.near, mood.far), (lids, lids), "tick {t}");
            // The bill opens a stage a tick, and stays open while the
            // delight lasts.
            if (23..36).contains(&t) {
                assert_eq!(mood.bill, Bill::Open, "tick {t}");
            }
            // And it lifts: for a moment it is taller than a bird to which
            // nothing has happened.
            let tall = |cast: &Cast| cast.pilot().unwrap().build(1., false).1;
            lifts.push(tall(&cast) - tall(&other));
        }
        assert!(lifts[..20].iter().all(|&lift| lift == 0.));
        let peak = lifts.iter().copied().fold(0., f32::max);
        assert!((0.03..0.08).contains(&peak), "{peak}");
        assert!(lifts[21..26].iter().all(|&lift| lift > 0.02), "{lifts:?}");
        // It comes back to itself without sagging far below.
        assert!(lifts.iter().all(|&lift| lift > -0.02), "{lifts:?}");
        assert!(
            lifts[45..].iter().all(|&lift| lift.abs() < 0.004),
            "{lifts:?}"
        );
        // A knock between two others is nothing to it, and one of its own
        // is still a knock.
        assert_eq!(
            pilot(&mut cast, &mut s, 60, &[clash(2, 3)]),
            pilot(&mut other, &mut plain, 60, &[])
        );
        assert_eq!(pilot(&mut cast, &mut s, 61, &[clash(0, 2)]).0, 172);
        assert_eq!(pilot(&mut cast, &mut s, 72, &[]).0, 177);
    }

    #[test]
    fn a_rival_gathers_itself_before_it_takes_off() {
        let mut cast = Cast::default();
        let mut s = state();
        stand(&mut s);
        s.actors = vec![Rival::new(1, Class::Cruiser, Habit::Chase, 1, [170, 140])];
        let mut seen = |s: &mut State, tick: i64, cue: bool| -> (usize, f32) {
            s.sim.tick = tick;
            s.actors[0].phase = if cue { 4 } else { 0 };
            cast.sample(s, 1, &[]);
            let track = cast.rival(&s.actors[0]).unwrap();
            assert!(track.grounded());
            (track.pose(false).0, track.build(1., false).1)
        };
        for t in 0..30 {
            // Its own idle gesture is over after the first tick.
            let (frame, tall) = seen(&mut s, t, false);
            assert!(t == 0 || frame < 8, "tick {t}: {frame}");
            assert!((tall - 1.).abs() < 0.02);
        }
        // It goes down into its crouch through the drawing between, and its
        // body gives with it: a tell a pilot can read.
        let told: Vec<(usize, f32)> = (30..50).map(|t| seen(&mut s, t, true)).collect();
        assert_eq!((told[0].0, told[1].0), (READY_HALF, READY_HALF));
        assert!(told[2..].iter().all(|&(frame, _)| frame == READY));
        assert!(told.windows(2).all(|pair| pair[1].1 <= pair[0].1 + 0.004));
        let low = told[19].1;
        assert!(
            (1. + CROUCH - 0.012..1. + CROUCH + 0.012).contains(&low),
            "{low}"
        );
        // Let off, it stands up again.
        let after: Vec<f32> = (50..90).map(|t| seen(&mut s, t, false).1).collect();
        assert!((after[39] - 1.).abs() < 0.02);
    }

    #[test]
    fn a_rival_in_line_makes_a_bird_start() {
        // On its feet the pilot crouches a moment, through the drawing
        // between. In the air it starts, and flies on as it was flying.
        let mut rival = Rival::new(1, Class::Cruiser, Habit::Chase, 1, [70, 130]);
        rival.body.vx = 0;
        let (mut s, mut cast) = (state(), Cast::default());
        stand(&mut s);
        for t in 0..80 {
            pilot(&mut cast, &mut s, t, &[]);
        }
        s.actors = vec![rival.clone()];
        let crouch: Vec<usize> = (80..90)
            .map(|t| pilot(&mut cast, &mut s, t, &[]).0)
            .collect();
        assert_eq!(crouch[..2], [READY_HALF; 2]);
        assert_eq!(crouch[2..7], [READY; 5]);
        assert_eq!(crouch[7..9], [READY_HALF; 2]);
        assert!(crouch[9] < 8);
        let (mut s, mut cast) = (state(), Cast::default());
        let (mut plain, mut other) = (state(), Cast::default());
        for t in 0..30 {
            pilot(&mut cast, &mut s, t, &[]);
            pilot(&mut other, &mut plain, t, &[]);
        }
        s.actors = vec![rival];
        let mut lowest = 0f32;
        for t in 30..60 {
            let frame = pilot(&mut cast, &mut s, t, &[]);
            assert_eq!(frame, pilot(&mut other, &mut plain, t, &[]), "tick {t}");
            let tall = |cast: &Cast| cast.pilot().unwrap().build(1., false).1;
            lowest = lowest.min(tall(&cast) - tall(&other));
            // Its bill comes open, a stage a tick.
            let bill = cast.pilot().unwrap().mood(false).bill;
            assert!(t < 33 || bill == Bill::Open, "tick {t}");
        }
        assert!((-0.06..-0.02).contains(&lowest), "{lowest}");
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
