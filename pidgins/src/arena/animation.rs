//! Presentation-only history for the 4.0 bird rig. All intervals are measured
//! in 60 Hz simulation ticks. Painting twice (e.g. on a 120 Hz phone) must
//! never advance a stroke or consume the first frame of a turn.
use super::{distance, f, rows, word};
use crate::{delta, flag, n, V};
use std::collections::BTreeMap;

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

fn perch(role: usize, t: usize) -> usize {
    let [span, breath, blink, every, first, second, _] = EXPRESSIONS[role];
    let (cycle, phase) = (t / span, t % span);
    let mut lid = phase as i64 - (blink + (cycle * 13) % 23) as i64;
    if cycle % every == 1 && lid >= 15 {
        lid -= 15;
    }
    if (0..9).contains(&lid) {
        return if (2..=6).contains(&lid) { 6 } else { HALF };
    }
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
    Joust,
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
    fn update(&mut self, tick: i64, events: &[V]) {
        if tick >= self.until {
            *self = Self::default();
        }
        for e in events {
            let (reaction, duration, priority) = match word(&e["type"]) {
                "RING" => (Reaction::Spark, 22, 3),
                "EGG" => (Reaction::Egg, 16, 3),
                "JOUST_CLASH" if e["a"] == 0 || e["b"] == 0 => (Reaction::Clash, 10, 4),
                "JOUST_WIN" => (Reaction::Joust, 18, 5),
                "BOSS_HIT" => (Reaction::BossHit, 24, 6),
                "PLAYER_DEATH" => (Reaction::Death, 20, 7),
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

fn aligned(a: &V, b: &V) -> bool {
    let dx = delta(n(&a["x"]), n(&b["x"]));
    let dy = n(&b["y"]) - n(&a["y"]);
    dx.abs() < 40 * 256 && dx * n(&a["facing"]) > 0 && (0..30 * 256).contains(&dy)
}

// Contact uses the exact feet. Anticipation considers the next twelve ticks
// of horizontal travel, independent of the shadow or the interpolated sprite.
fn footing(s: &V, r: &V) -> (bool, f32) {
    let center = f(&r["x"]) / 256. + 14.5;
    let feet = f(&r["y"]) / 256. + 25.;
    let vy = f(&r["vy"]) / 256.;
    let vx = f(&r["vx"]) / 256.;
    let mut standing = false;
    let mut nearest = f32::INFINITY;
    for p in rows(&s["world"]["platforms"]) {
        if !flag(&p["collidable"]) {
            continue;
        }
        let rect = &p["rect"];
        let gap = f(&rect[1]) - feet;
        if !(0.0..30.).contains(&gap) {
            continue;
        }
        let half = f(&rect[2]) * 0.5;
        let overlaps = |x| distance(x - f(&rect[0]) - half).abs() < half + 6.5;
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
    joust: bool,
    hurt: bool,
    cue: bool,
    threat: bool,
    reaction: Reaction,
    reaction_age: i64,
}

impl Sample {
    fn read(s: &V, r: &V, role: usize, feedback: &Feedback) -> Self {
        let tick = n(&s["sim"]["tick"]);
        let pilot = role == 0;
        let phase = n(&r["phase"]);
        let (period, cooldown) = if pilot {
            (7, n(&r["flapCooldown"]))
        } else {
            (if role == 1 { 10 } else { 8 }, (phase >> 3) & 15)
        };
        let (standing, gap) = footing(s, r);
        let grounded = if pilot {
            r["groundedPlatformId"].is_string()
        } else {
            standing
        };
        let boss_hurt = n(&s["boss"]["hurt"]) > 0;
        let (danger, joust) = if pilot {
            let mut danger = false;
            let mut joust = false;
            for a in rows(&s["actors"])
                .iter()
                .filter(|a| a["lifecycle"] == "MOUNTED")
            {
                danger |= !(a["class"] == "BOSS" && boss_hurt) && aligned(a, r);
                joust |= aligned(r, a);
            }
            (danger && n(&r["invulnerableTicks"]) == 0, joust)
        } else {
            (
                !(role >= 4 && boss_hurt) && aligned(&s["player"], r),
                aligned(r, &s["player"]),
            )
        };
        let reaction = if pilot {
            feedback.reaction
        } else {
            Reaction::None
        };
        Self {
            tick,
            role,
            offset: if pilot {
                0
            } else {
                (n(&r["id"]) as usize * 31 + role * 7) % 131
            },
            x: n(&r["x"]),
            y: n(&r["y"]),
            vx: n(&r["vx"]),
            vy: n(&r["vy"]),
            facing: if r["facing"] == -1 { -1 } else { 1 },
            grounded,
            footing_ticks: n(&r["footingTicks"]),
            flap_at: if cooldown > 0 && cooldown <= period {
                tick - (period - cooldown)
            } else {
                NEVER
            },
            gap,
            tumble: pilot && r["lavaPhase"] == "SINK",
            victory: pilot && s["sim"]["shell"] == "WINNER",
            danger,
            joust,
            hurt: reaction == Reaction::Clash || (role >= 4 && boss_hurt),
            cue: !pilot && grounded && phase & 4 != 0,
            threat: role >= 4 && s["boss"]["phase"] == "DUEL",
            reaction,
            reaction_age: tick - feedback.start,
        }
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
}

impl Track {
    fn new(s: Sample) -> Self {
        let land = if s.grounded && (1..=10).contains(&s.footing_ticks) {
            s.tick - s.footing_ticks + 1
        } else {
            NEVER
        };
        Self {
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
        }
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
                (true, true) => self.run += delta(p.x, s.x).abs() as f64 / (256. * 1.8),
                _ => {}
            }
            if s.facing != p.facing {
                self.turn = t;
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
                    && !s.joust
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
        self.last = s;
    }

    pub(super) fn grounded(&self) -> bool {
        self.last.grounded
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
            178 + tick / 3 % 8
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
        } else if pilot && roll < ROLL.len() && !s.joust && s.gap > 9. && s.vy < 650 {
            if roll == 0 {
                facing = self.roll_from;
            }
            (if s.facing < 0 { 74 } else { 84 }) + ROLL[roll]
        } else if s.vy < -360 && s.vx.abs() < 140 {
            186 + tick / 3 % 6
        } else if t - self.drop < 8 && self.flap < self.drop {
            150 + (t - self.drop) as usize * 12 / 8
        } else if beat < 4 {
            32 + beat * 3
        } else if beat < 12 {
            8 + (beat - 4) * 3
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
        } else if s.joust {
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
            Reaction::Spark | Reaction::Egg | Reaction::Joust | Reaction::BossHit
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
            && !s.joust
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

fn key(r: &V, role: usize) -> i64 {
    if role == 0 {
        PLAYER
    } else {
        n(&r["id"])
    }
}

pub(super) fn role(r: &V, c: &V) -> usize {
    match word(&r["class"]) {
        "BOSS" => 4 + (n(&c["record"]["act"]) - 1).clamp(0, 4) as usize,
        "HUNTER" => 2,
        "SHADOW" => 3,
        _ => 1,
    }
}

impl Cast {
    pub(super) fn get(&self, r: &V, role: usize) -> Option<&Track> {
        self.tracks.get(&key(r, role))
    }

    pub(super) fn sample(&mut self, s: &V, c: &V, events: &[V]) {
        let room = word(&s["world"]["contentId"]);
        let tick = n(&s["sim"]["tick"]);
        if self.room != room
            || self
                .tick
                .is_some_and(|old| !(0..=120).contains(&(tick - old)))
        {
            self.tracks.clear();
            self.room = room.to_owned();
            self.feedback = Feedback::default();
        } else if self.tick == Some(tick) {
            return;
        }
        self.tick = Some(tick);
        self.feedback.update(tick, events);
        if s["boss"]["phase"] == "TRANSITION" {
            self.tracks.clear();
            return;
        }
        if crate::player_active(s) {
            self.push(s, &s["player"], 0);
        } else {
            self.tracks.remove(&PLAYER);
        }
        for r in rows(&s["actors"]) {
            if r["lifecycle"] == "MOUNTED" {
                self.push(s, r, role(r, c));
            }
        }
        self.tracks.retain(|_, track| tick - track.last.tick <= 120);
    }

    fn push(&mut self, s: &V, r: &V, role: usize) {
        let sample = Sample::read(s, r, role, &self.feedback);
        let track = self
            .tracks
            .entry(key(r, role))
            .or_insert_with(|| Track::new(sample));
        if sample.tick - track.last.tick > 120 || role != track.last.role {
            *track = Track::new(sample);
        }
        track.advance(sample, self.reduced);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn state() -> V {
        json!({
            "sim":{"tick":0,"shell":"PLAY"},
            "world":{"contentId":"lot","platforms":[]},
            "actors":[],
            "player":{"x":96*256,"y":140*256,"facing":1,"vx":0,"vy":0}
        })
    }
    fn pilot(cast: &mut Cast, s: &mut V, tick: i64, events: &[V]) -> (usize, bool) {
        s["sim"]["tick"] = json!(tick);
        cast.sample(s, &V::Null, events);
        cast.get(&s["player"], 0).unwrap().pose(cast.reduced)
    }

    #[test]
    fn repeated_flaps_finish_both_halves_of_the_stroke() {
        let mut s = state();
        let mut cast = Cast::default();
        let expected = [32, 35, 38, 41, 8, 11, 14, 17, 20, 23, 26, 29, 134, 136];
        for t in 0..42 {
            s["player"]["flapCooldown"] = json!(7 - t % 7);
            let frame = pilot(&mut cast, &mut s, t, &[]);
            assert_eq!(frame.0, expected[t as usize % 14]);
            assert_eq!(pilot(&mut cast, &mut s, t, &[]), frame);
        }
    }

    #[test]
    fn takeoff_has_ten_exposures_then_vertical_climb_has_six_holds() {
        let mut s = state();
        let mut cast = Cast::default();
        s["player"]["groundedPlatformId"] = json!("deck");
        pilot(&mut cast, &mut s, 0, &[]);
        s["player"]["groundedPlatformId"] = V::Null;
        s["player"]["vy"] = json!(-512);
        for t in 1..=10 {
            s["player"]["flapCooldown"] = json!((8i64 - t).max(0));
            s["player"]["y"] = json!((140 - 2 * t) * 256);
            assert_eq!(pilot(&mut cast, &mut s, t, &[]).0, 113 + t as usize);
            let (x, y, _) = cast.get(&s["player"], 0).unwrap().launch_wind().unwrap();
            assert_eq!((x, y), (111., 165.));
        }
        for t in 11..54 {
            cast.reduced = t >= 36;
            assert_eq!(
                pilot(&mut cast, &mut s, t, &[]).0,
                186 + (t as usize % 18) / 3
            );
        }
        s["player"]["vy"] = json!(-360);
        assert!(pilot(&mut cast, &mut s, 54, &[]).0 < 186);
        s["player"]["vy"] = json!(-500);
        s["player"]["vx"] = json!(140);
        assert!(pilot(&mut cast, &mut s, 55, &[]).0 < 186);
    }

    #[test]
    fn countersteer_has_one_heading_transfer_and_uses_the_existing_beat() {
        let mut s = state();
        let mut cast = Cast::default();
        s["player"]["vx"] = json!(320);
        pilot(&mut cast, &mut s, 0, &[]);
        s["player"]["facing"] = json!(-1);
        for t in 1..=7 {
            s["player"]["vx"] = json!(180 - (t - 1) * 42);
            s["player"]["flapCooldown"] = json!(8 - t);
            let frame = pilot(&mut cast, &mut s, t, &[]);
            assert_eq!(frame, (74 + ROLL[t as usize - 1], t != 1));
        }
        s["player"]["flapCooldown"] = json!(7);
        assert_eq!(pilot(&mut cast, &mut s, 8, &[]), (17, true));
        s["world"]["contentId"] = json!("next");
        s["player"]["flapCooldown"] = json!(0);
        s["player"]["vy"] = json!(-500);
        s["player"]["vx"] = json!(0);
        assert_eq!(pilot(&mut cast, &mut s, 9, &[]), (189, true));
    }

    #[test]
    fn impact_selects_contact_sequence_and_running_tracks_wrapped_distance() {
        for (speed, squash) in [(180, 0), (540, 3), (840, 5)] {
            let mut s = state();
            let mut cast = Cast::default();
            s["player"]["vy"] = json!(speed);
            pilot(&mut cast, &mut s, 0, &[]);
            s["player"]["vy"] = json!(0);
            s["player"]["groundedPlatformId"] = json!("floor");
            s["player"]["x"] = json!(255 * 256);
            let frames: Vec<_> = (1..14)
                .map(|t| pilot(&mut cast, &mut s, t, &[]).0)
                .collect();
            assert_eq!(frames[0], 124);
            assert_eq!(
                frames.iter().filter(|&&f| (127..=129).contains(&f)).count(),
                squash
            );
            s["player"]["vx"] = json!(320);
            s["player"]["x"] = json!(256);
            assert_eq!(pilot(&mut cast, &mut s, 14, &[]).0, 95);
        }
    }

    #[test]
    fn rival_beats_use_class_cooldowns_and_continue_after_the_timer_ends() {
        for (class, role, period) in [
            ("BOUNDER", 1, 10),
            ("HUNTER", 2, 8),
            ("SHADOW", 3, 8),
            ("BOSS", 4, 8),
        ] {
            let mut cast = Cast::default();
            let mut s = state();
            s["actors"] = json!([{"class":class,"lifecycle":"MOUNTED","id":1,"x":0,"y":0}]);
            for (t, expected) in [
                32, 35, 38, 41, 8, 11, 14, 17, 20, 23, 26, 29, 134, 136, 139, 142, 144, 147,
            ]
            .into_iter()
            .enumerate()
            {
                s["sim"]["tick"] = json!(t);
                s["actors"][0]["phase"] = json!((period - t as i32).max(0) << 3);
                cast.sample(&s, &V::Null, &[]);
                assert_eq!(
                    cast.get(&s["actors"][0], role).unwrap().pose(false).0,
                    expected,
                    "{class}, tick {t}"
                );
            }
        }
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
        assert_eq!(pilot(&mut cast, &mut s, 0, &[json!({"type":"EGG"})]).0, UP);
        assert_eq!(pilot(&mut cast, &mut s, 5, &[]).0, BEAM);
        assert_eq!(pilot(&mut cast, &mut s, 10, &[]).0, DOWN);
        let other = json!({"type":"JOUST_CLASH","a":2,"b":3});
        assert_eq!(pilot(&mut cast, &mut s, 11, &[other]).0, DOWN);
        let hit = json!({"type":"JOUST_CLASH","a":0,"b":2});
        assert_eq!(pilot(&mut cast, &mut s, 12, &[hit]).0, 172);
        assert_eq!(pilot(&mut cast, &mut s, 23, &[]).0, 177);
    }

    #[test]
    fn anticipation_checks_travel_and_foot_contact_checks_exact_tick() {
        let mut s = state();
        s["world"]["platforms"] = json!([{"collidable":true,"rect":[120,175,20,4]}]);
        s["player"]["vy"] = json!(256);
        s["player"]["vx"] = json!(256);
        assert_eq!(footing(&s, &s["player"]), (false, 10.));
        s["player"]["vx"] = json!(-256);
        assert_eq!(footing(&s, &s["player"]), (false, f32::INFINITY));
        s["player"]["x"] = json!(112 * 256);
        s["player"]["y"] = json!(150 * 256);
        assert!(footing(&s, &s["player"]).0);
    }
}
