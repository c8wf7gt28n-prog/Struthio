//! Flights that PIDGINS 6.0 flew first.
//!
//! While the rules of 6.0 were still here, they and these rules flew every
//! flight in this file side by side, and agreed after every tick on the
//! whole flight as a save holds it and on every event. The checksums are
//! those of 6.0, over the same.
//!
//! 6.2 gave the three rivals, their habits and the meeting of two birds
//! words of PIDGINS' own. Every flight here was then summed twice at once,
//! as 6.0 worded it and with those words alone exchanged, and each sum of
//! 6.0 gave way to its twin. The rules did not change, and a save in the
//! old words is read as before.
//!
//! The recordings show what good pilots do. These flights go where no good
//! pilot would, and where only a save from an older version can be.
use super::{wire::wire, *};
use crate::{
    game::FILMS,
    pilot::{Flap, PilotInput, Wing},
    replay::input,
};
use serde_json::{json, Value as V};
use std::collections::BTreeMap;

pub const CAMPAIGN: &[u8] = include_bytes!("../../tests/campaign.bin");
pub const RUSH: [&[u8]; 5] = [
    include_bytes!("../../tests/rush1.bin"),
    include_bytes!("../../tests/rush2.bin"),
    include_bytes!("../../tests/rush3.bin"),
    include_bytes!("../../tests/rush4.bin"),
    include_bytes!("../../tests/rush5.bin"),
];

/// A flight under proof, summed up as 6.0 would have written it down.
pub struct Flight {
    rules: Rules,
    state: State,
    trace: crc32fast::Hasher,
    page: Vec<u8>,
    ticks: usize,
    /// How often each kind of event has come up.
    pub seen: BTreeMap<String, usize>,
}
impl Flight {
    pub fn of(state: State) -> Self {
        Self {
            rules: Rules::authored(),
            state,
            trace: crc32fast::Hasher::new(),
            page: Vec::with_capacity(16384),
            ticks: 0,
            seen: BTreeMap::new(),
        }
    }
    /// A flight as a save holds it.
    pub fn from_save(save: V) -> Self {
        Self::of(serde_json::from_value(save).expect("a save these rules can read"))
    }
    pub fn save(&self) -> V {
        serde_json::to_value(&self.state).expect("a flight is plain data")
    }
    pub fn state(&self) -> &State {
        &self.state
    }
    pub fn tick(&mut self, input: &PilotInput) -> Vec<Event> {
        let events = self.rules.tick(&mut self.state, input);
        let first = self.state.sim.event_serial - events.len() as i64 + 1;
        let written: Vec<V> = events
            .iter()
            .zip(first..)
            .map(|(event, serial)| wire(event, serial))
            .collect();
        for event in &written {
            *self
                .seen
                .entry(event["type"].as_str().expect("a kind").into())
                .or_default() += 1;
        }
        // The whole flight and its events, as compact JSON with sorted
        // keys, one tick after another.
        let save = self.save();
        self.page.clear();
        serde_json::to_writer(&mut self.page, &(&save, &written)).expect("plain data");
        self.trace.update(&self.page);
        self.ticks += 1;
        if self.ticks.is_multiple_of(61) {
            let read: State = serde_json::from_value(save).expect("a save these rules can read");
            assert!(
                read == self.state,
                "a save reads back changed at tick {}",
                self.state.sim.tick
            );
        }
        events
    }
    pub fn checksum(&self) -> u32 {
        self.trace.clone().finalize()
    }
    /// Fly on from here under another pilot, leaving this flight as it is.
    pub fn fork(&self) -> Self {
        Self::of(self.state.clone())
    }
    /// Wander for a while. A flight that runs out of lives flies on.
    pub fn wander(&mut self, seed: u32, ticks: usize) {
        let mut pilot = Wanderer::new(seed);
        for tick in 0..ticks {
            self.tick(&pilot.input(tick));
            if self.state.sim.shell == Shell::Gameover {
                self.rules.carry_on(&mut self.state);
            }
        }
    }
    pub fn count(&self, kind: &str) -> usize {
        self.seen.get(kind).copied().unwrap_or(0)
    }
    /// Put the flight somewhere else, as only a save can.
    pub fn set(&mut self, state: State) {
        self.state = state;
    }
}

/// One checksum for several flights.
fn fold(flights: impl IntoIterator<Item = u32>) -> u32 {
    let mut all = crc32fast::Hasher::new();
    for flight in flights {
        all.update(&flight.to_le_bytes());
    }
    all.finalize()
}

/// A pilot with no plan: moods of a few ticks, wings beaten at random,
/// darts, chord corrections, and wings held down.
pub struct Wanderer {
    dice: u32,
    mood: u32,
    until: usize,
}
impl Wanderer {
    pub fn new(seed: u32) -> Self {
        Self {
            dice: (seed + 1).wrapping_mul(0x9e37_79b9) | 1,
            mood: 0,
            until: 0,
        }
    }
    fn roll(&mut self) -> u32 {
        self.dice ^= self.dice << 13;
        self.dice ^= self.dice >> 17;
        self.dice ^= self.dice << 5;
        self.dice >> 8
    }
    fn wing(&mut self) -> Wing {
        if self.roll() & 1 == 0 {
            Wing::Left
        } else {
            Wing::Right
        }
    }
    pub fn input(&mut self, tick: usize) -> PilotInput {
        if tick >= self.until {
            self.mood = self.roll();
            self.until = tick + 4 + (self.roll() % 50) as usize;
        }
        let steer = [None, Some(Wing::Left), Some(Wing::Right)][(self.mood % 3) as usize];
        // A mood beats its wings never, now and then, often or always.
        let eager = [0, 14, 7, 3, 2][(self.mood >> 2) as usize % 5];
        let flap =
            (eager != 0 && self.roll().is_multiple_of(eager)).then(|| match self.roll() % 10 {
                0 => Flap::Straighten,
                1..=4 => Flap::Climb,
                _ => Flap::Bank(steer.unwrap_or_else(|| self.wing())),
            });
        PilotInput {
            steer,
            flap,
            dart: self.roll().is_multiple_of(70).then(|| self.wing()),
            held: self.mood >> 5 & 3 == 0,
        }
    }
}

/// Each recording with the flight it was flown from.
fn recordings(rules: &Rules) -> impl Iterator<Item = (&'static [u8], State)> + '_ {
    let duels = RUSH
        .iter()
        .enumerate()
        .map(|(boss, tape)| (*tape, rules.challenge(boss)));
    std::iter::once((CAMPAIGN, rules.begin())).chain(duels)
}

fn told(sums: &[u32], pinned: &[u32]) {
    assert!(
        sums == pinned,
        "the rules have drifted from 6.0:\n{sums:#010x?}"
    );
}

/// These flights leave the recordings at two hundred moments and wander for
/// fifteen seconds of the climb or a minute of a duel: into head bumps,
/// darts, chord corrections, missed trials, lost lives, games lost and
/// games won.
#[test]
fn wandering_pilots_fly_as_they_did() {
    let rules = Rules::authored();
    let mut seed = 0;
    let mut sums = Vec::new();
    for (tape, start) in recordings(&rules) {
        let (every, long) = if tape.len() == CAMPAIGN.len() {
            (131, 900)
        } else {
            (tape.len() / 5, 4000)
        };
        let mut flight = Flight::of(start);
        let mut forks = Vec::new();
        for (tick, &frame) in tape.iter().enumerate() {
            if tick % every == 0 {
                let mut fork = flight.fork();
                fork.wander(seed, long);
                forks.push(fork.checksum());
                seed += 1;
            }
            flight.tick(&input(frame));
        }
        sums.push(fold(forks));
    }
    assert_eq!(seed, 200);
    told(&sums, &WANDERERS);
}
const WANDERERS: [u32; 6] = [
    0xa8fa3294, 0x916c5951, 0x6ab39cd1, 0xe90aaebe, 0x4061c998, 0x4539241f,
];

/// The data keeps rooms that the climb of fifteen passes by. A save from an
/// older version may lie in one of them.
#[test]
fn every_room_flies_as_it_did() {
    let rules = Rules::authored();
    let mut sums = Vec::new();
    for level in (1..=29).filter(|level| !MILESTONES.contains(level)) {
        let mut state = rules.begin();
        state.circuit.level_cursor = level;
        state.circuit.wave_cursor = level;
        arena::activate(rules.game(), &mut state, &mut Vec::new());
        let flights = (0..3).map(|seed| {
            let mut flight = Flight::of(state.clone());
            flight.wander(1000 * level as u32 + seed, 2400);
            flight.checksum()
        });
        sums.push(fold(flights));
    }
    told(&sums, &ROOMS);
}
const ROOMS: [u32; 24] = [
    0x6a45aad9, 0x1c4602a8, 0x643cafcd, 0x35de90e9, 0x3d704230, 0x6a09c440, 0x1e00e1f9, 0xd8f7e11a,
    0x220cd237, 0xfb5013dc, 0xa609ddb7, 0xed3db891, 0x65520955, 0x3148da13, 0xd5a2a50d, 0xe6d440db,
    0x63306b06, 0xdd98f55a, 0x7c73f2fc, 0xefc1bd0c, 0x4eba3d92, 0x29d7d279, 0x2c6d8bd2, 0x30a57c63,
];

/// Every film watched through, tapped through at several paces, skipped at
/// several moments, and mashed.
#[test]
fn films_play_as_they_did() {
    let rules = Rules::authored();
    let idle = PilotInput::default();
    let tap = PilotInput {
        flap: Some(Flap::Climb),
        held: true,
        ..idle
    };
    let hold = PilotInput { held: true, ..idle };
    let mut sums = Vec::new();
    for film in FILMS {
        let mut scripts: Vec<Box<dyn FnMut(usize) -> PilotInput>> = vec![Box::new(|_| idle)];
        for pace in [2, 3, 7, 26, 31, 60] {
            scripts.push(Box::new(
                move |tick| if tick % pace == 0 { tap } else { idle },
            ));
        }
        for from in [0, 1, 5, 23, 24, 25, 100] {
            scripts.push(Box::new(move |tick| match tick.cmp(&from) {
                std::cmp::Ordering::Less => idle,
                std::cmp::Ordering::Equal => tap,
                std::cmp::Ordering::Greater => hold,
            }));
        }
        for seed in 0..6 {
            let mut pilot = Wanderer::new(seed);
            scripts.push(Box::new(move |tick| pilot.input(tick)));
        }
        let showings = scripts.into_iter().map(|mut script| {
            let mut flight = Flight::of(rules.screening(film));
            for tick in 0..7000 {
                flight.tick(&script(tick));
            }
            assert_eq!(flight.state().sim.shell, Shell::FilmEnd);
            flight.checksum()
        });
        sums.push(fold(showings));
    }
    told(&sums, &SHOWINGS);
}
const SHOWINGS: [u32; 6] = [
    0x729362e8, 0xbb96536f, 0x3d6cb98e, 0x2b7c6e02, 0xe38de9df, 0x00157db1,
];

/// What saves from older versions may hold: a pilot caught in lava that is
/// no longer there, falls with no mark of having paid, a trial half flown
/// and not on the ledger, and a climb whose halves are a level apart.
#[test]
fn old_saves_fly_as_they_did() {
    let rules = Rules::authored();
    let mut seed = 5000;
    let mut dice = Wanderer::new(77);
    let mut sums = Vec::new();
    for (tape, start) in recordings(&rules) {
        let every = if tape.len() == CAMPAIGN.len() { 97 } else { 53 };
        let mut flight = Flight::of(start);
        let mut forks = Vec::new();
        for (tick, &frame) in tape.iter().enumerate() {
            flight.tick(&input(frame));
            if tick % every != 0 || flight.state().sim.shell != Shell::Play {
                continue;
            }
            let mut save = flight.save();
            let room = flight.state().boss.phase == Showdown::None;
            let next = flight.state().circuit.level_cursor + 1;
            match dice.roll() % 6 {
                0 => {
                    save["player"]["lavaPhase"] = json!("SINK");
                    save["player"]["lavaTicks"] = json!(30);
                    save["player"]["y"] = json!(340 * 256);
                }
                1 => save["player"]["lavaPhase"] = json!("RESCUED"),
                2 => {
                    for rival in save["actors"].as_array_mut().unwrap() {
                        rival.as_object_mut().unwrap().remove("bonkPaid");
                    }
                }
                3 => save["oneTime"]["courseAwards"] = json!([]),
                4 if room => save["circuit"]["waveCursor"] = json!(next),
                5 if room && !MILESTONES.contains(&next) => {
                    save["circuit"]["levelCursor"] = json!(next);
                    save["circuit"]["levelReady"] = json!(dice.roll() & 1 == 0);
                }
                _ => save["circuit"]["waveReady"] = json!(room),
            }
            let mut fork = Flight::from_save(save);
            fork.wander(seed, 1500);
            forks.push(fork.checksum());
            seed += 1;
        }
        sums.push(fold(forks));
    }
    assert_eq!(seed - 5000, 254);
    told(&sums, &OLD_SAVES);
}
const OLD_SAVES: [u32; 6] = [
    0xf54fad37, 0x8ea35cf5, 0x189b285c, 0x42c2d19f, 0x9ac76de4, 0x25a9a641,
];

/// A room with its end in reach: the rivals all beaten (0), or five Sparks
/// flown and the pilot in the sixth, in peace (1) or with rivals about (2).
fn near_its_end(rules: &Rules, (by_rings, by_rivals): (i64, i64), owed: u8, finish: u8) -> State {
    let room = by_rings.min(by_rivals);
    let mut state = rules.begin();
    state.circuit.level_cursor = by_rings;
    state.circuit.wave_cursor = by_rivals;
    state.circuit.level_ready = owed & 1 != 0;
    state.circuit.wave_ready = owed & 2 != 0;
    state.boss.cleared = MILESTONES.into_iter().filter(|&boss| boss < room).collect();
    arena::activate(rules.game(), &mut state, &mut Vec::new());
    let arena = rules.arena(&state);
    state.objectives.spawn_cursor = arena.roster.len() as i64;
    if finish > 0 {
        let [x, y] = arena.rings[5].center;
        state.objectives.ring_mask = 0b11111;
        state.player.body.x = x * UNIT - 29 * UNIT / 2;
        state.player.body.y = y * UNIT - 39 * UNIT / 2;
    }
    if finish == 2 {
        let rival = |id| Rival::new(id, Class::Dawdler, Habit::Chase, 1, [0, 40]);
        state.actors = vec![rival(1), rival(2), rival(3)];
        state.objectives.authorized_actor_ids = vec![1, 2, 3];
        state.sim.next_actor_id = 4;
    }
    state
}

/// Every way the two halves of the climb can stand to each other in a room,
/// met by every way a room can end.
///
/// In fifteen of them 6.0 stopped dead: the rivals beaten with something
/// still owed, and the Sparks a level ahead at a boss's door. No flight of
/// 6.0 comes to that, but a save may. These rules go on to the boss.
#[test]
fn every_turn_of_the_climb_falls_as_it_did() {
    let rules = Rules::authored();
    let idle = PilotInput::default();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    let (mut turns, mut forgiven, mut seed) = (0, 0, 9000);
    let mut sums = Vec::new();
    for room in (1..29).filter(|level| !MILESTONES.contains(level)) {
        let mut flights = Vec::new();
        for cursors in [(room, room), (room, room + 1), (room + 1, room)] {
            for (owed, finish) in (0..4).flat_map(|owed| (0..3).map(move |finish| (owed, finish))) {
                let mut flight = Flight::of(near_its_end(&rules, cursors, owed, finish));
                flight.tick(&idle);
                let at_the_door = MILESTONES.contains(&cursors.0) && cursors.0 > room;
                if finish == 0 && owed != 0 && at_the_door {
                    let climb = &flight.state().circuit;
                    assert_eq!(flight.count("BOSS_ENTER"), 1);
                    assert!(!climb.level_ready && !climb.wave_ready);
                    flight.wander(0, 150);
                    forgiven += 1;
                    continue;
                }
                flight.wander(seed, 150);
                for (kind, count) in &flight.seen {
                    *seen.entry(kind.clone()).or_default() += count;
                }
                flights.push(flight.checksum());
                turns += 1;
                seed += 1;
            }
        }
        sums.push(fold(flights));
    }
    assert_eq!((turns, forgiven), (849, 15));
    for kind in [
        "WAVE_READY",
        "WAVE_SCORE_ONLY",
        "LEVEL_READY_COMMIT",
        "CIRCUIT_SYNC",
        "BOSS_ENTER",
        "SPARK_CLEAR",
    ] {
        assert!(seen.contains_key(kind), "no flight came to {kind}");
    }
    told(&sums, &TURNS);
}
const TURNS: [u32; 24] = [
    0xcff180cb, 0x258ef116, 0x31d14b62, 0x50b5b593, 0xc58b9a26, 0x7a509076, 0x7caf6099, 0x709905b2,
    0x4d74013f, 0x9b140c69, 0x354fcead, 0x83f2a903, 0x965f5c3a, 0xf21864d6, 0xfbf96cdd, 0xd5799cb7,
    0x6beb4bc3, 0x8da53e6b, 0xf7b141ca, 0xe4b2c10e, 0x9086c5b5, 0x03543bbd, 0xfb6bdaa5, 0xefd298a1,
];

/// A rival that has made up its mind to do nothing for fifty ticks. Put in
/// the air with the pilot's own speed it falls as the pilot falls, and the
/// two end the tick exactly as far apart as they were put.
const SETTLED: i64 = 50 << 7;

/// Each line and a 256th of a pixel to either side of it.
fn around(lines: &[i64]) -> Vec<i64> {
    lines
        .iter()
        .flat_map(|&line| [line - 1, line, line + 1])
        .collect()
}

/// The first room, with the pilot falling through the open air above its
/// perches and one settled rival for company.
fn open_air(rules: &Rules) -> State {
    let mut state = rules.begin();
    state.player = Pilot::at([120, 50]);
    state.player.body.vy = 100;
    state.actors = vec![Rival {
        phase: SETTLED,
        ..Rival::new(1, Class::Cruiser, Habit::Chase, 2, [120, 50])
    }];
    state.objectives.spawn_cursor = 1;
    state.objectives.authorized_actor_ids = vec![1];
    state.sim.next_actor_id = 2;
    state
}

/// The same flight with its first rival this far from the pilot and moving
/// as the pilot moves.
fn apart(state: &State, dx: i64, dy: i64) -> State {
    let mut state = state.clone();
    let pilot = state.player.body;
    state.actors[0].body = Body {
        x: (pilot.x + dx).rem_euclid(WIDTH),
        y: pilot.y + dy,
        ..pilot
    };
    state
}

/// Every pairing of the one with the other.
fn each<'a>(across: &'a [i64], down: &'a [i64]) -> impl Iterator<Item = (i64, i64)> + 'a {
    across
        .iter()
        .flat_map(move |&dx| down.iter().map(move |&dy| (dx, dy)))
}

/// Birds a 256th of a pixel above and below every line the rules draw:
/// where two birds touch, where the higher bird wins, where the pilot's
/// grace runs out, where coming back shields the pilot, and where a climb
/// comes to rest. In a room and with a boss, struck fresh, reeling, and for
/// the last time.
#[test]
fn birds_meet_as_they_did() {
    let rules = Rules::authored();
    let idle = PilotInput::default();
    let k = &rules.game().flight;
    let level = k.tie_band;
    let heights = around(&[-11 * UNIT, -level, 0, level + k.player_grace, 11 * UNIT]);
    let sides = around(&[-13 * UNIT, 0, 13 * UNIT]);
    // A coarser net, should 6.0 have drawn a line where none is known.
    let quarters: Vec<i64> = (-52..=52).map(|quarter| quarter * UNIT / 4).collect();
    let strides: Vec<i64> = (-5..=5).map(|stride| stride * 3 * UNIT).collect();

    let base = open_air(&rules);
    let mut room = Flight::of(base.clone());
    for (shield, speed) in [0, 1, 2, 91, 92]
        .into_iter()
        .flat_map(|shield| [(shield, 100), (shield, -600)])
    {
        for (paid, x) in [(None, 120), (Some(true), 120), (None, 2)] {
            let mut start = base.clone();
            start.player.invulnerable_ticks = shield;
            start.player.body.vy = speed;
            start.player.body.x = x * UNIT;
            start.actors[0].bonk_paid = paid;
            for (dx, dy) in each(&sides, &heights) {
                room.set(apart(&start, dx, dy));
                room.tick(&idle);
            }
        }
    }
    for speed in [100, -600] {
        let mut start = base.clone();
        start.player.body.vy = speed;
        for (dx, dy) in each(&strides, &quarters) {
            room.set(apart(&start, dx, dy));
            room.tick(&idle);
        }
    }
    // A climb bonks on the way up and no longer: a tick's fall short of
    // rest the climb ends at rest, and the birds meet level again.
    for speed in around(&[-k.gravity]) {
        let mut start = base.clone();
        start.player.body.vy = speed;
        for (dx, dy) in each(&sides, &heights) {
            room.set(apart(&start, dx, dy));
            room.tick(&idle);
        }
    }
    // Three rivals in a heap with the pilot, listed as a flight lists them
    // and in every order a save could.
    for order in [
        [1, 2, 3],
        [1, 3, 2],
        [2, 1, 3],
        [2, 3, 1],
        [3, 1, 2],
        [3, 2, 1],
    ] {
        let mut state = base.clone();
        let pilot = state.player.body;
        let rival = |id: i64| Rival {
            phase: SETTLED,
            body: Body {
                x: pilot.x + (id - 2) * 6 * UNIT,
                y: pilot.y + (id - 2) * 3 * UNIT,
                ..pilot
            },
            ..Rival::new(id, Class::Cruiser, Habit::Chase, 2, [0, 0])
        };
        state.actors = order.map(rival).to_vec();
        state.objectives.spawn_cursor = 3;
        state.objectives.authorized_actor_ids = order.to_vec();
        state.sim.next_actor_id = 4;
        room.set(state);
        room.tick(&idle);
        room.tick(&idle);
    }
    for kind in ["CLASH", "BONK", "PLAYER_DEATH"] {
        assert!(room.count(kind) > 0, "no meeting came to {kind}");
    }

    let mut sums = vec![room.checksum()];
    for boss in [0, 4] {
        let mut duel = Flight::of(rules.challenge(boss));
        let mut tape = RUSH[boss].iter();
        while duel.state().boss.phase != Showdown::Duel {
            duel.tick(&input(*tape.next().expect("a duel on the tape")));
        }
        let mut base = duel.state().clone();
        let arena = rules.arena(&base);
        base.world
            .set_clock(arena.as_lair().expect("a lair").duel_starts);
        base.player = Pilot::at([120, 150]);
        base.player.body.vy = 100;
        base.actors[0].phase = SETTLED;
        for (hits, hurt) in [0, 2]
            .into_iter()
            .flat_map(|hits| [0, 1, 2].map(|hurt| (hits, hurt)))
        {
            for (shield, speed) in [(0, 100), (0, -600), (2, 100), (2, -600)] {
                let mut start = base.clone();
                start.boss.hits = hits;
                start.boss.hurt = hurt;
                start.player.invulnerable_ticks = shield;
                start.player.body.vy = speed;
                for (dx, dy) in each(&sides, &heights) {
                    duel.set(apart(&start, dx, dy));
                    duel.tick(&idle);
                }
            }
        }
        for (dx, dy) in each(&strides, &quarters) {
            duel.set(apart(&base, dx, dy));
            duel.tick(&idle);
        }
        // A boss on its last bonk whose reward a save says was paid.
        let mut paid = base.clone();
        paid.boss.hits = 2;
        paid.one_time.boss_rewards.push(paid.boss.milestone);
        for dy in [-4 * UNIT, 6 * UNIT] {
            duel.set(apart(&paid, 0, dy));
            duel.tick(&idle);
            duel.tick(&idle);
        }
        for kind in ["CLASH", "BOSS_HIT", "BOSS_CLEAR", "PLAYER_DEATH"] {
            assert!(duel.count(kind) > 0, "no meeting came to {kind}");
        }
        sums.push(duel.checksum());
    }
    told(&sums, &BONKS);
}
const BONKS: [u32; 3] = [0x98d71d21, 0x044473ba, 0x4bfd3103];

/// Eggs and thrown riders at the edge of the pilot's reach: a rider in the
/// ticks before it can be caught, an egg on the tick it would hatch, a
/// rival that is not to be caught at all, and a pilot not yet back.
#[test]
fn eggs_and_riders_are_caught_as_they_were() {
    let rules = Rules::authored();
    let idle = PilotInput::default();
    let soonest = rules.game().timers.dismount_minimum - 6;
    let heights = [around(&[-12 * UNIT, 20 * UNIT]), vec![0]].concat();
    let sides = [around(&[-16 * UNIT, 16 * UNIT]), vec![0]].concat();
    let lives = [
        (Life::Egg, Kind::Egg, 200),
        (Life::Egg, Kind::Egg, 1),
        (Life::Dismounted, Kind::Rider, soonest),
        (Life::Dismounted, Kind::Rider, soonest + 1),
        (Life::Dismounted, Kind::Rider, soonest + 2),
        (Life::Hatching, Kind::Egg, 30),
        (Life::Remounting, Kind::Egg, 30),
        (Life::Spawning, Kind::Rival, 30),
    ];
    let base = open_air(&rules);
    let mut flight = Flight::of(base.clone());
    for (lifecycle, kind, timer) in lives {
        for (shield, x) in [(0, 120), (0, 2), (91, 120), (92, 120)] {
            let mut start = base.clone();
            start.player.invulnerable_ticks = shield;
            start.player.body.x = x * UNIT;
            let rival = &mut start.actors[0];
            (rival.lifecycle, rival.kind, rival.timer) = (lifecycle, kind, timer);
            for (dx, dy) in each(&sides, &heights) {
                flight.set(apart(&start, dx, dy));
                flight.tick(&idle);
            }
        }
    }
    for kind in ["EGG", "HATCH"] {
        assert!(flight.count(kind) > 0, "no catch came to {kind}");
    }
    told(&[flight.checksum()], &CATCHES);
}
const CATCHES: [u32; 1] = [0x02132fe4];

/// Darts at a rival on every edge of the dive: straight below, as far
/// aside as down, at the limits of reach, and two rivals equally near.
#[test]
fn darts_find_their_mark_as_they_did() {
    let rules = Rules::authored();
    let base = open_air(&rules);
    let mut flight = Flight::of(base.clone());
    let depths = [around(&[4 * UNIT, 104 * UNIT]), vec![50 * UNIT]].concat();
    for wing in [Wing::Left, Wing::Right] {
        let dart = PilotInput {
            dart: Some(wing),
            ..PilotInput::default()
        };
        let side = wing.sign();
        for &dy in &depths {
            for (aside, speed) in each(&around(&[0, dy, 72 * UNIT]), &[0, 300]) {
                let mut start = base.clone();
                start.player.body.vx = speed;
                flight.set(apart(&start, side * aside, dy));
                flight.tick(&dart);
            }
        }
        // Two equally near, counting across and down, listed as a flight
        // lists them and as only a save could.
        for order in [[1, 2], [2, 1]] {
            let mut state = base.clone();
            let pilot = state.player.body;
            let rival = |id: i64| {
                let [across, down] = [[20, 40], [30, 30]][id as usize - 1];
                Rival {
                    phase: SETTLED,
                    body: Body {
                        x: pilot.x + side * across * UNIT,
                        y: pilot.y + down * UNIT,
                        ..pilot
                    },
                    ..Rival::new(id, Class::Cruiser, Habit::Chase, 2, [0, 0])
                }
            };
            state.actors = order.map(rival).to_vec();
            state.objectives.spawn_cursor = 2;
            state.objectives.authorized_actor_ids = order.to_vec();
            state.sim.next_actor_id = 3;
            flight.set(state);
            flight.tick(&dart);
        }
    }
    assert!(flight.count("DART") > 0, "no dart was thrown");
    told(&[flight.checksum()], &DARTS);
}
const DARTS: [u32; 1] = [0x8f9d22fa];

/// A flight at the door of a room, of the climb or off it, as it is on
/// arriving there.
fn at_the_door(rules: &Rules, level: i64) -> State {
    let mut state = rules.begin();
    state.circuit.level_cursor = level;
    state.circuit.wave_cursor = level;
    state.boss.cleared = MILESTONES
        .into_iter()
        .filter(|&boss| boss < level)
        .collect();
    arena::activate(rules.game(), &mut state, &mut Vec::new());
    state
}

/// In every room: a rival due on the room's beat and a tick off it, with
/// each count of Sparks flown, behind one still arriving with every count
/// left to go, into a room as full as it may be, and while a pilot who
/// fell is on the way back.
#[test]
fn rivals_arrive_as_they_did() {
    let rules = Rules::authored();
    let idle = PilotInput::default();
    let visitor = |id: i64, lifecycle: Life, timer: i64, place: [i64; 2]| Rival {
        lifecycle,
        timer,
        phase: SETTLED,
        ..Rival::new(id, Class::Dawdler, Habit::Chase, 1, place)
    };
    let mut sums = Vec::new();
    let mut arrivals = 0;
    for level in (1..29).filter(|level| !MILESTONES.contains(level)) {
        let base = at_the_door(&rules, level);
        let arena = rules.arena(&base);
        let room = arena.as_room().expect("a room").clone();
        let all = arena.roster.len() as i64;
        let mut flight = Flight::of(base.clone());
        for beat in [3 * room.cadence, 3 * room.cadence + 1] {
            let mut on_beat = base.clone();
            on_beat.sim.tick = beat;
            // No one about, and so many of the room's Sparks flown.
            for (flown, cursor) in
                (1..=5).flat_map(|flown| (0..all).map(move |cursor| (flown, cursor)))
            {
                let mut state = on_beat.clone();
                state.objectives.ring_mask = (1 << flown) - 1;
                state.objectives.spawn_cursor = cursor;
                flight.set(state);
                flight.tick(&idle);
            }
            // From here on five Sparks are flown, and every rival is due.
            on_beat.objectives.ring_mask = 0b11111;
            for (cursor, shield) in [0, 1]
                .into_iter()
                .flat_map(|cursor| (128..=132).map(move |shield| (cursor, shield)))
            {
                let mut state = on_beat.clone();
                state.objectives.spawn_cursor = cursor;
                state.player.invulnerable_ticks = shield;
                flight.set(state);
                flight.tick(&idle);
            }
            for (cursor, timer) in [1, all - 1]
                .into_iter()
                .flat_map(|cursor| (0..=40).map(move |timer| (cursor, timer)))
            {
                let mut state = on_beat.clone();
                state.objectives.spawn_cursor = cursor;
                state.objectives.authorized_actor_ids = vec![cursor];
                state.sim.next_actor_id = cursor + 1;
                state.actors = vec![visitor(cursor, Life::Spawning, timer, [200, 40])];
                flight.set(state);
                flight.tick(&idle);
            }
            for crowd in [room.max_mounted - 1, room.max_mounted] {
                let mut state = on_beat.clone();
                state.objectives.spawn_cursor = crowd;
                state.objectives.authorized_actor_ids = (1..=crowd).collect();
                state.sim.next_actor_id = crowd + 1;
                state.actors = (1..=crowd)
                    .map(|id| visitor(id, Life::Mounted, 5, [40 * id, 40]))
                    .collect();
                flight.set(state);
                flight.tick(&idle);
            }
        }
        arrivals += flight.count("SPAWN");
        sums.push(flight.checksum());
    }
    assert!(arrivals > 0, "no rival arrived");
    told(&sums, &ARRIVALS);
}
const ARRIVALS: [u32; 24] = [
    0xdc687305, 0x59273d5f, 0x6e7d3fa4, 0xf3ad0862, 0x7d75f722, 0xfabea3ca, 0x80562262, 0x52ef9b10,
    0x06e8139c, 0xda5aeb4c, 0xda227ab4, 0xc40cdd3e, 0xabb0d946, 0x6372840d, 0x76ade036, 0xa60743c0,
    0xe0a814be, 0x7a6c8a56, 0x3bc94567, 0x12efc013, 0x6c63fd08, 0x059cde3e, 0x9e928a94, 0x2d890c21,
];

/// The three Sparks of each trial with a pilot hanging at the edge of each:
/// just inside and just outside, rising, falling and at rest, at the start
/// of the trial, on its last tick and after it.
#[test]
fn trial_sparks_are_taken_as_they_were() {
    let rules = Rules::authored();
    let idle = PilotInput::default();
    let gravity = rules.game().flight.gravity;
    let mut sums = Vec::new();
    for boss in 0..5 {
        let base = rules.challenge(boss);
        let arena = rules.arena(&base);
        let mut flight = Flight::of(base.clone());
        for ring in &arena.rings {
            let radius = ring.radius * UNIT;
            let below = [
                around(&[-radius, 2 * UNIT, radius, 22 * UNIT]),
                vec![12 * UNIT, 16 * UNIT],
            ]
            .concat();
            for (clock, drift) in [0, rings::TRIAL - 1, rings::TRIAL]
                .into_iter()
                .flat_map(|clock| [-1, 0, 1].map(|drift| (clock, drift)))
            {
                for (dx, dy) in each(&[0, 5 * UNIT], &below) {
                    let mut state = base.clone();
                    state.world.set_clock(clock);
                    // Gravity is undone, so that the pilot ends the tick
                    // where it is put, moving by a hair or not at all.
                    state.player.body = Body {
                        x: ring.center[0] * UNIT - 29 * UNIT / 2 + dx,
                        y: ring.center[1] * UNIT - 39 * UNIT / 2 + dy - drift,
                        vx: 0,
                        vy: drift - gravity,
                    };
                    flight.set(state);
                    flight.tick(&idle);
                }
            }
        }
        for kind in ["RING", "BOSS_TRIAL_TIMEOUT"] {
            assert!(flight.count(kind) > 0, "no trial came to {kind}");
        }
        sums.push(flight.checksum());
    }
    told(&sums, &SPARKS);
}
const SPARKS: [u32; 5] = [0xcaa5ec43, 0x141f6ea4, 0xf671f1b3, 0x8c33a98a, 0xfdedf377];

/// What no room of the game has and only a save could hold: two perches
/// level and side by side. Where a bird comes down on both, 6.0 went by
/// their names, whichever the save listed first.
#[test]
fn level_perches_side_by_side_are_met_as_they_would_have_been() {
    let rules = Rules::authored();
    let idle = PilotInput::default();
    let perch = |id: &str, left: i64| Perch {
        id: id.into(),
        phase: Motion::Static,
        tick: 0,
        rect: [left, 60, 20, 8],
        collidable: true,
    };
    let mut flight = Flight::of(rules.begin());
    for pair in [
        [perch("B", 100), perch("A", 120)],
        [perch("A", 120), perch("B", 100)],
        [perch("A", 100), perch("B", 120)],
    ] {
        let mut base = open_air(&rules);
        base.world.platforms.extend(pair);
        // The pilot comes down across the seam, from a hair above it and
        // from further.
        for (x, gap) in each(
            &[around(&[99 * UNIT, 112 * UNIT]), vec![105 * UNIT]].concat(),
            &[1, 100],
        ) {
            let mut state = base.clone();
            state.actors.clear();
            state.objectives.authorized_actor_ids.clear();
            state.player.body = Body {
                x,
                y: 35 * UNIT - gap,
                vx: 0,
                vy: 300,
            };
            flight.set(state);
            flight.tick(&idle);
        }
        // A thrown rider slides off the one and onto the other as its time
        // runs out, with the pilot well away.
        base.player.body.x = 220 * UNIT;
        for x in (100 * UNIT..=112 * UNIT).step_by(64) {
            for (vx, timer) in [(393, 1), (393, 2), (-393, 1), (-393, 2)] {
                let mut state = base.clone();
                let rider = &mut state.actors[0];
                (rider.lifecycle, rider.kind, rider.timer) = (Life::Dismounted, Kind::Rider, timer);
                rider.body = Body {
                    x,
                    y: 35 * UNIT,
                    vx,
                    vy: 0,
                };
                flight.set(state);
                flight.tick(&idle);
            }
        }
    }
    told(&[flight.checksum()], &SEAMS);
}
const SEAMS: [u32; 1] = [0xc3d62f02];

/// A rival making up its mind with its mark on every line it judges by:
/// dead ahead and a hair to either side, level with the height it keeps
/// and a hair above and below, at the edge of a shy one's nerve, over the
/// ground it fears with its mark above it and below, with the pilot away,
/// and stale enough to hunt. Every breed and habit, timid and bold, on
/// several rolls of the dice.
#[test]
fn rivals_make_up_their_minds_as_they_did() {
    let rules = Rules::authored();
    let idle = PilotInput::default();
    let base = open_air(&rules);
    let breeds = [Class::Dawdler, Class::Cruiser, Class::Swooper];
    let habits = [Habit::Chase, Habit::Ambush, Habit::Mirror, Habit::Shy];
    // A rival about to decide, and a pilot at rest where the rival's habit
    // puts its mark this far from it.
    let decide =
        |class: Class, habit: Habit, tier: i64, dice: u32, [x, y]: [i64; 2], dx: i64, dy: i64| {
            let mut state = base.clone();
            state.rng.gameplay_state = dice;
            state.actors[0] = Rival {
                body: Body { x, y, vx: 0, vy: 0 },
                ..Rival::new(1, class, habit, tier, [0, 0])
            };
            let (mx, my) = (x + dx, y + dy);
            let (px, py) = match habit {
                Habit::Mirror => (WIDTH - mx, 384 * UNIT - my),
                _ => (mx, my),
            };
            state.player.body = Body {
                x: px.rem_euclid(WIDTH),
                y: py,
                vx: 0,
                vy: 0,
            };
            state
        };
    let home = [120 * UNIT, 150 * UNIT];
    let ahead = [around(&[-2 * UNIT, 2 * UNIT]), vec![-40 * UNIT, 40 * UNIT]].concat();
    let above = [
        around(&[-10 * UNIT, -2 * UNIT, 4 * UNIT]),
        vec![-40 * UNIT, 40 * UNIT],
    ]
    .concat();
    let nerve = around(&[-72 * UNIT, 72 * UNIT]);
    let mut flight = Flight::of(base.clone());
    for (class, habit) in breeds
        .into_iter()
        .flat_map(|class| habits.map(|habit| (class, habit)))
    {
        for (tier, dice) in [0, 5]
            .into_iter()
            .flat_map(|tier| [1, 7, 0x51ed_270b, 0x9e37_79b9].map(|dice| (tier, dice)))
        {
            for (dx, dy) in each(&ahead, &above)
                .chain(each(&nerve, &[0]))
                .chain(each(&[0], &nerve))
            {
                flight.set(decide(class, habit, tier, dice, home, dx, dy));
                flight.tick(&idle);
            }
            // Over the ground it fears: with its mark above, and with its
            // mark below, when nothing but the ground makes it climb.
            for (y, mark) in each(&around(&[303 * UNIT]), &[-200 * UNIT, 30 * UNIT]) {
                flight.set(decide(
                    class,
                    habit,
                    tier,
                    dice,
                    [home[0], y],
                    60 * UNIT,
                    mark,
                ));
                flight.tick(&idle);
            }
            // With the pilot away, or back this very tick.
            for (y, shield) in each(&around(&[192 * UNIT]), &[91, 92]) {
                let mut state = decide(class, habit, tier, dice, [home[0], y], 60 * UNIT, 0);
                state.player.invulnerable_ticks = shield;
                flight.set(state);
                flight.tick(&idle);
            }
            // Flying so long that it drops its habit and hunts.
            for age in [1198, 1199] {
                let mut state = decide(class, habit, tier, dice, home, 60 * UNIT, 30 * UNIT);
                state.actors[0].timer = age;
                flight.set(state);
                flight.tick(&idle);
            }
        }
    }
    told(&[flight.checksum()], &MINDS);
}
const MINDS: [u32; 1] = [0x125e46f4];

/// What no flight comes to, and a save may hold all the same: a boss fought
/// while the save lists it as beaten, an unseated rival in a lair from
/// before falls were marked, rivals of tiers no roster has, and a pilot so
/// fast that the air stops it within the tick.
#[test]
fn a_save_may_hold_what_no_flight_comes_to() {
    let rules = Rules::authored();
    let idle = PilotInput::default();
    let mut sums = Vec::new();

    for (boss, tape) in RUSH.iter().enumerate() {
        let mut start = rules.challenge(boss);
        start.boss.cleared.push(start.boss.milestone);
        assert!(rules.accepts(&start));
        let mut duel = Flight::of(start);
        for &frame in tape.iter() {
            duel.tick(&input(frame));
        }
        assert_eq!(duel.count("BOSS_CLEAR"), 1, "boss {boss} stands");
        sums.push(duel.checksum());
    }

    let lair = rules.challenge(0);
    let mut trial = Flight::of(lair.clone());
    for (lifecycle, kind) in [
        (Life::Dismounted, Kind::Rider),
        (Life::Egg, Kind::Egg),
        (Life::Hatching, Kind::Egg),
        (Life::Remounting, Kind::Egg),
    ] {
        let mut start = lair.clone();
        start.actors = vec![Rival {
            lifecycle,
            kind,
            timer: 20,
            ..Rival::new(1, Class::Cruiser, Habit::Chase, 2, [40, 60])
        }];
        trial.set(start);
        for _ in 0..240 {
            trial.tick(&idle);
        }
    }
    sums.push(trial.checksum());

    let base = open_air(&rules);
    let mut room = Flight::of(base.clone());
    for (class, tier) in [Class::Dawdler, Class::Cruiser, Class::Swooper]
        .into_iter()
        .flat_map(|class| [-3, 6, 7, 8, 9].map(|tier| (class, tier)))
    {
        let mut start = base.clone();
        start.actors[0] = Rival {
            body: Body::at([60, 150]),
            ..Rival::new(1, class, Habit::Chase, tier, [0, 0])
        };
        room.set(start);
        for _ in 0..12 {
            room.tick(&idle);
        }
    }
    for speed in (32_100..=32_200).chain([651, 5_000, 40_000]) {
        for way in [-1, 1] {
            let mut start = base.clone();
            start.player.body.vx = way * speed;
            room.set(start);
            room.tick(&idle);
        }
    }
    sums.push(room.checksum());
    told(&sums, &ODDITIES);
}
const ODDITIES: [u32; 7] = [
    0x348947c7, 0x1e5bcf96, 0xe03f0d0b, 0x5e18d303, 0x1b9d8bc8, 0xf6e0b8ce, 0xa46fe1cf,
];

/// A boss through every part of its round, a tick to either side of each
/// change: with the pilot dead ahead and a hair to either side, at the
/// heights where it beats its wings to wind up, to charge and to reel.
#[test]
fn bosses_charge_as_they_did() {
    let rules = Rules::authored();
    let idle = PilotInput::default();
    let mut sums = Vec::new();
    for boss in [0, 4] {
        let mut duel = Flight::of(rules.challenge(boss));
        let mut tape = RUSH[boss].iter();
        while duel.state().boss.phase != Showdown::Duel {
            duel.tick(&input(*tape.next().expect("a duel on the tape")));
        }
        let base = duel.state().clone();
        let arena = rules.arena(&base);
        let starts = arena.as_lair().expect("a lair").duel_starts;
        let [scout, windup, commit, rest] = Round::of_act(arena.act).parts;
        let beats = [
            around(&[0, windup, windup + commit]),
            vec![
                -scout,
                12,
                windup + 8,
                windup + 9,
                windup + 10,
                windup + commit + rest - 1,
                windup + commit + rest,
            ],
        ]
        .concat();
        // The boss at this height, and the pilot at that one and this far
        // across from it.
        let meet = |y: i64, py: i64, dx: i64| {
            let mut state = base.clone();
            state.player = Pilot::at([0, 0]);
            state.player.body = Body {
                x: 120 * UNIT + dx,
                y: py,
                vx: 0,
                vy: 0,
            };
            let boss = &mut state.actors[0];
            boss.phase = SETTLED;
            boss.body = Body {
                x: 120 * UNIT,
                y,
                vx: 0,
                vy: 0,
            };
            state
        };
        // The heights it judges by: one of its own to wind up, and one
        // twelve pixels over the pilot to charge, kept within bounds.
        let heights: Vec<(i64, i64)> = around(&[260 * UNIT])
            .into_iter()
            .map(|y| (y, 200 * UNIT))
            .chain(around(&[188 * UNIT]).into_iter().map(|y| (y, 200 * UNIT)))
            .chain(around(&[72 * UNIT]).into_iter().map(|y| (y, 40 * UNIT)))
            .chain(around(&[280 * UNIT]).into_iter().map(|y| (y, 310 * UNIT)))
            .collect();
        for &beat in &beats {
            for &(y, py) in &heights {
                for dx in [-1, 0, 1, 40 * UNIT] {
                    let mut state = meet(y, py, dx);
                    state.world.set_clock(starts + scout + beat);
                    duel.set(state);
                    duel.tick(&idle);
                }
            }
        }
        // Reeling from a bonk, it backs away and beats its wings by turns.
        for (y, hurt) in each(&around(&[140 * UNIT]), &[9, 10]) {
            for dx in [-1, 0, 1] {
                let mut state = meet(y, 200 * UNIT, dx);
                state.world.set_clock(starts);
                state.boss.hurt = hurt;
                duel.set(state);
                duel.tick(&idle);
            }
        }
        for kind in ["BOSS_WINDUP", "BOSS_COMMIT"] {
            assert!(duel.count(kind) > 0, "no boss came to {kind}");
        }
        sums.push(duel.checksum());
    }
    told(&sums, &CHARGES);
}
const CHARGES: [u32; 2] = [0x3a959f86, 0x99e16845];
