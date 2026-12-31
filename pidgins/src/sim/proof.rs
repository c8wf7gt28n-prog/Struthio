//! Flights that PIDGINS 6.0 flew first.
//!
//! While the rules of 6.0 were still here, they and these rules flew every
//! flight in this file side by side, and agreed after every tick on the
//! whole flight as a save holds it and on every event. The checksums are
//! those of 6.0, over the same.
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
    0x714e339b, 0x4f2ca079, 0x9e712482, 0x66f2b8f6, 0xa4ca48f0, 0x41ccf282,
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
    0xbdf9d1e4, 0xe5e85ef5, 0xd129fbfa, 0x35de90e9, 0x3d704230, 0x5e38dbd7, 0x5b0c807b, 0xd8f7e11a,
    0x8c9495e0, 0xfb5013dc, 0x456bd26c, 0xfb65f7da, 0xe58f3eb2, 0x4250acba, 0xd6f33a2a, 0xd2795446,
    0x63306b06, 0x7c810689, 0x2bb597f7, 0x757add2e, 0x4eba3d92, 0x29d7d279, 0x3686c6d2, 0xf713a5c2,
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
                        rival.as_object_mut().unwrap().remove("joustAwarded");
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
    0x634cf3c1, 0x83893a6d, 0x1a99f01d, 0x89664056, 0x6c55146c, 0xf03265cc,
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
        let rival = |id| Rival::new(id, Class::Bounder, Habit::Chase, 1, [0, 40]);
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
    0xd6b7e53e, 0x4238e0ac, 0x625536ac, 0x706302de, 0x1e8d4e2b, 0x9b871323, 0x5f085b62, 0x0757b2f7,
    0xcea61cb8, 0xddbb265d, 0x3e1b1e79, 0x5f591df2, 0xabcd542c, 0xeb153f4b, 0x3f593b02, 0xfc5dd228,
    0x7d9a9e67, 0xccfd4bd6, 0xc36a70ac, 0xe3e21db9, 0xb9fff1f3, 0x9076fef9, 0x6549299c, 0xe8cd874b,
];
