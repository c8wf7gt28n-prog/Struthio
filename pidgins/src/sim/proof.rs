//! The typed rules flown side by side with the rules of 6.0, tick for tick:
//! the same state on the wire and the same events, over the recordings and
//! over flights no good pilot would fly.
use super::*;
use crate::{
    game::{engine, start, FILMS},
    pilot::{Flap, Wing},
    replay::input,
    Engine,
};
use serde_json::{json, Value as V};

const CAMPAIGN: &[u8] = include_bytes!("../../tests/campaign.bin");
const RUSH: [&[u8]; 5] = [
    include_bytes!("../../tests/rush1.bin"),
    include_bytes!("../../tests/rush2.bin"),
    include_bytes!("../../tests/rush3.bin"),
    include_bytes!("../../tests/rush4.bin"),
    include_bytes!("../../tests/rush5.bin"),
];

/// An event as 6.0 wrote it.
pub(crate) fn wire(event: &Event, serial: i64) -> V {
    use Event::*;
    let lunge = |kind: &str, l: &Lunge| json!({"type":kind,"actor":l.actor,"milestone":l.milestone,"x":l.x,"y":l.y,"direction":l.direction});
    let mut v = match event {
        ArenaActivate {
            content_id,
            audio_state,
        } => json!({"type":"ARENA_ACTIVATE","contentId":content_id,"audioState":audio_state}),
        Flap(lean) => json!({"type":"FLAP","kind":lean.map_or("STRAIGHT", Wing::label)}),
        FlapChord => json!({"type":"FLAP_CHORD"}),
        Dart(wing) => json!({"type":"DART","side":wing.label()}),
        HeadBump { x, y } => json!({"type":"HEAD_BUMP","x":x,"y":y}),
        Land {
            platform,
            x,
            y,
            impact,
        } => json!({"type":"LAND","platform":platform,"x":x,"y":y,"impact":impact}),
        WingRefill { wing } => json!({"type":"WING_REFILL","wing":wing}),
        Spawn {
            actor,
            class,
            habit,
        } => json!({"type":"SPAWN","actor":actor,"cls":class,"ghost":habit}),
        Mount { actor } => json!({"type":"MOUNT","actor":actor}),
        Remount { actor } => json!({"type":"REMOUNT","actor":actor}),
        Hatch { actor } => json!({"type":"HATCH","actor":actor}),
        JoustClash { a, b, x, y } => json!({"type":"JOUST_CLASH","a":a,"b":b,"x":x,"y":y}),
        JoustWin { rival, class, x, y } => {
            json!({"type":"JOUST_WIN","rival":rival,"cls":class,"x":x,"y":y})
        }
        Egg {
            actor,
            airborne,
            x,
            y,
        } => json!({"type":"EGG","actor":actor,"airborne":airborne,"x":x,"y":y}),
        PlayerDeath { x, y } => json!({"type":"PLAYER_DEATH","cause":"JOUST","x":x,"y":y}),
        RespawnScheduled => json!({"type":"RESPAWN_SCHEDULED"}),
        ExtraLife { lives } => json!({"type":"EXTRA_LIFE","lives":lives}),
        Gameover => json!({"type":"GAMEOVER"}),
        Ring {
            ring_id,
            order,
            progression,
        } => json!({"type":"RING","ringId":ring_id,"order":order,"progression":progression}),
        TrialRing { ring_id, mask } => {
            json!({"type":"RING","ringId":ring_id,"boss":true,"mask":mask})
        }
        SparkClear { remaining } => json!({"type":"SPARK_CLEAR","remaining":remaining}),
        HostileClear { progression } => json!({"type":"HOSTILE_CLEAR","progression":progression}),
        LevelCommit => json!({"type":"LEVEL_COMMIT"}),
        LevelReadyCommit => json!({"type":"LEVEL_READY_COMMIT"}),
        WaveCommit => json!({"type":"WAVE_COMMIT"}),
        WaveReady => json!({"type":"WAVE_READY"}),
        WaveScoreOnly => json!({"type":"WAVE_SCORE_ONLY"}),
        CircuitSync => json!({"type":"CIRCUIT_SYNC"}),
        BossEnter => json!({"type":"BOSS_ENTER"}),
        BossRingsComplete { milestone } => {
            json!({"type":"BOSS_RINGS_COMPLETE","milestone":milestone})
        }
        BossTrialTimeout { milestone } => {
            json!({"type":"BOSS_TRIAL_TIMEOUT","milestone":milestone})
        }
        BossPlatformsRemoved { phase_tick } => {
            json!({"type":"BOSS_PLATFORMS_REMOVED","phaseTick":phase_tick})
        }
        BossGroundRestored { phase_tick } => {
            json!({"type":"BOSS_GROUND_RESTORED","phaseTick":phase_tick})
        }
        BossActorsPlaced { phase_tick, actor } => {
            json!({"type":"BOSS_ACTORS_PLACED","phaseTick":phase_tick,"actor":actor})
        }
        BossDuelUnlock { phase_tick } => json!({"type":"BOSS_DUEL_UNLOCK","phaseTick":phase_tick}),
        BossWindup(l) => lunge("BOSS_WINDUP", l),
        BossCommit(l) => lunge("BOSS_COMMIT", l),
        BossHit {
            rival,
            hits,
            remaining,
            x,
            y,
        } => json!({"type":"BOSS_HIT","rival":rival,"hits":hits,"remaining":remaining,"x":x,"y":y}),
        BossClear { milestone } => json!({"type":"BOSS_CLEAR","milestone":milestone}),
        CinemaStart { film_id, milestone } => {
            json!({"type":"CINEMA_START","filmId":film_id,"milestone":milestone})
        }
        CinemaShot {
            shot_index,
            shot_id,
        } => json!({"type":"CINEMA_SHOT","shotIndex":shot_index,"shotId":shot_id}),
        CinemaHold {
            shot_index,
            shot_id,
        } => json!({"type":"CINEMA_HOLD","shotIndex":shot_index,"shotId":shot_id}),
        CinemaAdvance { shot_index } => json!({"type":"CINEMA_ADVANCE","shotIndex":shot_index}),
        CinemaComplete { milestone, how } => {
            let how = match how {
                Ending::Watched => "WATCHED",
                Ending::Advanced => "ADVANCED",
                Ending::Skipped => "SKIPPED",
            };
            json!({"type":"CINEMA_COMPLETE","milestone":milestone,"how":how})
        }
        Winner => json!({"type":"WINNER"}),
        Checkpoint(reason) => {
            let name = match reason {
                Reason::CircuitTransaction => "CIRCUIT_TRANSACTION",
                Reason::ArenaActivate => "ARENA_ACTIVATE",
                Reason::BossEnter => "BOSS_ENTER",
                Reason::BossTrialRetry => "BOSS_TRIAL_RETRY",
                Reason::BossDuel => "BOSS_DUEL",
                Reason::BossClear => "BOSS_CLEAR",
                Reason::CinemaComplete => "CINEMA_COMPLETE",
                Reason::Death => "DEATH",
                Reason::Gameover => "GAMEOVER",
            };
            let mut v = json!({"type":"CHECKPOINT_REQUEST","reason":name});
            if *reason == Reason::BossClear {
                v["forced"] = json!(true);
            }
            v
        }
    };
    v["serial"] = json!(serial);
    v
}

/// Where two values part, for a failure worth reading.
fn differences(path: &str, old: &V, new: &V, out: &mut Vec<String>) {
    match (old, new) {
        (V::Object(a), V::Object(b)) => {
            for key in a.keys().chain(b.keys().filter(|key| !a.contains_key(*key))) {
                differences(
                    &format!("{path}/{key}"),
                    a.get(key).unwrap_or(&V::Null),
                    b.get(key).unwrap_or(&V::Null),
                    out,
                );
            }
        }
        (V::Array(a), V::Array(b)) if a.len() == b.len() => {
            for (i, (a, b)) in a.iter().zip(b).enumerate() {
                differences(&format!("{path}/{i}"), a, b, out);
            }
        }
        _ if old != new => out.push(format!("{path}: 6.0 has {old}, typed has {new}")),
        _ => {}
    }
}

/// One flight, flown by both sets of rules.
struct Pair {
    old: Engine,
    new: Rules,
    json: V,
    typed: State,
    ticks: usize,
    kinds: std::collections::BTreeMap<String, usize>,
}
impl Pair {
    fn of(json: V) -> Self {
        let typed = serde_json::from_value(json.clone()).expect("a state the typed rules can read");
        let pair = Self {
            old: engine(),
            new: Rules::authored(),
            json,
            typed,
            ticks: 0,
            kinds: Default::default(),
        };
        pair.agree("at the start", &[], &[]);
        pair
    }
    fn agree(&self, when: &str, old_events: &[V], new_events: &[Event]) {
        let typed = serde_json::to_value(&self.typed).unwrap();
        let first = self.typed.sim.event_serial - new_events.len() as i64 + 1;
        let new_events: Vec<V> = new_events
            .iter()
            .zip(first..)
            .map(|(event, serial)| wire(event, serial))
            .collect();
        let mut parted = Vec::new();
        differences("state", &self.json, &typed, &mut parted);
        differences(
            "events",
            &json!(old_events),
            &json!(new_events),
            &mut parted,
        );
        assert!(
            parted.is_empty(),
            "the rules part {when}, tick {}:\n{}",
            self.typed.sim.tick,
            parted.join("\n")
        );
    }
    fn tick(&mut self, input: &PilotInput) -> Vec<Event> {
        let old_events = self.old.tick(&mut self.json, input);
        let new_events = self.new.tick(&mut self.typed, input);
        self.agree(&format!("after {input:?}"), &old_events, &new_events);
        self.ticks += 1;
        for event in &old_events {
            *self
                .kinds
                .entry(event["type"].as_str().unwrap().into())
                .or_default() += 1;
        }
        // A save reads back as the flight it was written from.
        if self.ticks.is_multiple_of(61) {
            let read: State = serde_json::from_value(self.json.clone()).unwrap();
            assert!(
                read == self.typed,
                "a save reads back changed at tick {}",
                self.typed.sim.tick
            );
        }
        new_events
    }
    /// Fly on from here under another pilot, leaving this flight as it is.
    fn fork(&self) -> Self {
        Self::of(self.json.clone())
    }
}

/// A pilot with no plan: moods of a few ticks, wings beaten at random,
/// darts, chord corrections, and wings held down.
struct Wanderer {
    dice: u32,
    mood: u32,
    until: usize,
}
impl Wanderer {
    fn new(seed: u32) -> Self {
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
    fn input(&mut self, tick: usize) -> PilotInput {
        if tick >= self.until {
            self.mood = self.roll();
            self.until = tick + 4 + (self.roll() % 50) as usize;
        }
        let steer = [None, Some(Wing::Left), Some(Wing::Right)][(self.mood % 3) as usize];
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

impl Pair {
    /// Wander for a while. A flight that runs out of lives flies on.
    fn wander(&mut self, seed: u32, ticks: usize) {
        let mut pilot = Wanderer::new(seed);
        for tick in 0..ticks {
            self.tick(&pilot.input(tick));
            if self.typed.sim.shell == Shell::Gameover {
                self.json["sim"]["lives"] = json!(3);
                self.json["sim"]["shell"] = json!("PLAY");
                self.new.carry_on(&mut self.typed);
                self.agree("on flying on", &[], &[]);
            }
        }
    }
}

fn tally(into: &mut std::collections::BTreeMap<String, usize>, pair: &Pair) {
    for (kind, count) in &pair.kinds {
        *into.entry(kind.clone()).or_default() += count;
    }
}

#[test]
fn fresh_flights_start_alike() {
    let (old, new) = (engine(), Rules::authored());
    assert_eq!(
        serde_json::to_value(new.begin()).unwrap(),
        start(&old, None)
    );
    for boss in 0..5 {
        assert_eq!(
            serde_json::to_value(new.challenge(boss)).unwrap(),
            start(&old, Some(boss))
        );
    }
}

#[test]
fn the_recordings_fly_alike() {
    let old = engine();
    let mut seen = Default::default();
    let mut flights = vec![(CAMPAIGN, start(&old, None))];
    flights.extend(
        RUSH.iter()
            .enumerate()
            .map(|(boss, tape)| (*tape, start(&old, Some(boss)))),
    );
    for (tape, state) in flights {
        let mut pair = Pair::of(state);
        for &frame in tape {
            pair.tick(&input(frame));
        }
        tally(&mut seen, &pair);
    }
    println!("{seen:?}");
}

#[test]
fn wandering_pilots_fly_alike() {
    let old = engine();
    let mut seen = Default::default();
    let mut ticks = 0;
    let mut seed = 0;
    let climb = (CAMPAIGN, start(&old, None), 131, 900);
    let duels = RUSH
        .iter()
        .enumerate()
        .map(|(boss, tape)| (*tape, start(&old, Some(boss)), tape.len() / 5, 4000));
    for (tape, state, every, long) in std::iter::once(climb).chain(duels) {
        let mut pair = Pair::of(state);
        for (tick, &frame) in tape.iter().enumerate() {
            if tick % every == 0 {
                let mut fork = pair.fork();
                fork.wander(seed, long);
                tally(&mut seen, &fork);
                ticks += fork.ticks;
                seed += 1;
            }
            pair.tick(&input(frame));
        }
    }
    println!("{seed} flights, {ticks} ticks\n{seen:?}");
}

/// The data keeps rooms that the climb of fifteen passes by. An old save
/// may lie in one of them.
#[test]
fn every_room_flies_alike() {
    let old = engine();
    let rules = Rules::authored();
    let mut seen = Default::default();
    for level in 1..=29 {
        if MILESTONES.contains(&level) {
            continue;
        }
        let mut state = start(&old, None);
        state["circuit"]["levelCursor"] = json!(level);
        state["circuit"]["waveCursor"] = json!(level);
        old.activate(&mut state);
        let mut typed = rules.begin();
        typed.circuit.level_cursor = level;
        typed.circuit.wave_cursor = level;
        arena::activate(rules.game(), &mut typed, &mut Vec::new());
        assert_eq!(serde_json::to_value(&typed).unwrap(), state);
        for seed in 0..3 {
            let mut pair = Pair::of(state.clone());
            pair.wander(1000 * level as u32 + seed, 2400);
            tally(&mut seen, &pair);
        }
    }
    println!("{seen:?}");
}

#[test]
fn films_play_alike() {
    let old = engine();
    let rules = Rules::authored();
    let idle = PilotInput::default();
    let tap = PilotInput {
        flap: Some(Flap::Climb),
        held: true,
        ..idle
    };
    let hold = PilotInput { held: true, ..idle };
    let mut seen = Default::default();
    for film in FILMS {
        let mut state = old.new_state("CAMPAIGN", 1);
        state["sim"]["shell"] = json!("CINEMA_SKY");
        state["cinema"]["filmId"] = json!(film);
        assert_eq!(serde_json::to_value(rules.screening(film)).unwrap(), state);
        // Watched through, tapped through at several paces, skipped at
        // several moments, and mashed.
        let mut scripts: Vec<Box<dyn FnMut(usize) -> PilotInput>> = vec![Box::new(|_| idle)];
        for pace in [2, 3, 7, 26, 31, 60] {
            scripts.push(Box::new(
                move |tick| if tick % pace == 0 { tap } else { idle },
            ));
        }
        for from in [0, 1, 5, 23, 24, 25, 100] {
            scripts.push(Box::new(move |tick| {
                if tick < from {
                    idle
                } else if tick == from {
                    tap
                } else {
                    hold
                }
            }));
        }
        for seed in 0..6 {
            let mut pilot = Wanderer::new(seed);
            scripts.push(Box::new(move |tick| pilot.input(tick)));
        }
        for mut script in scripts {
            let mut pair = Pair::of(state.clone());
            for tick in 0..7000 {
                pair.tick(&script(tick));
            }
            assert_eq!(pair.typed.sim.shell, Shell::FilmEnd);
            tally(&mut seen, &pair);
        }
    }
    println!("{seen:?}");
}

/// What saves from older versions may hold: a pilot caught in lava that is
/// no longer there, falls with no mark of having paid, a trial half flown
/// and not on the ledger, and a climb whose halves are a level apart.
#[test]
fn old_saves_fly_alike() {
    let old = engine();
    let mut seen = Default::default();
    let mut seed = 5000;
    let mut dice = Wanderer::new(77);
    let climb = (CAMPAIGN, start(&old, None), 97);
    let duels = RUSH
        .iter()
        .enumerate()
        .map(|(boss, tape)| (*tape, start(&old, Some(boss)), 53));
    for (tape, state, every) in std::iter::once(climb).chain(duels) {
        let mut pair = Pair::of(state);
        for (tick, &frame) in tape.iter().enumerate() {
            pair.tick(&input(frame));
            if tick % every != 0 || pair.typed.sim.shell != Shell::Play {
                continue;
            }
            let mut save = pair.json.clone();
            let room = save["boss"]["phase"] == "NONE";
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
                4 if room => {
                    save["circuit"]["waveCursor"] = json!(pair.typed.circuit.level_cursor + 1)
                }
                5 if room && !MILESTONES.contains(&(pair.typed.circuit.level_cursor + 1)) => {
                    save["circuit"]["levelCursor"] = json!(pair.typed.circuit.level_cursor + 1);
                    save["circuit"]["levelReady"] = json!(dice.roll() & 1 == 0);
                }
                _ => save["circuit"]["waveReady"] = json!(room),
            }
            let mut fork = Pair::of(save);
            fork.wander(seed, 1500);
            tally(&mut seen, &fork);
            seed += 1;
        }
    }
    println!("{} flights\n{seen:?}", seed - 5000);
}

/// A room with its end in reach: the rivals all beaten (0), or five Sparks
/// flown and the pilot in the sixth, in peace (1) or with rivals about (2).
fn near_its_end(old: &Engine, rules: &Rules, cursors: (i64, i64), owed: u8, finish: u8) -> V {
    let room = cursors.0.min(cursors.1);
    let mut save = start(old, None);
    save["circuit"]["levelCursor"] = json!(cursors.0);
    save["circuit"]["waveCursor"] = json!(cursors.1);
    save["circuit"]["levelReady"] = json!(owed & 1 != 0);
    save["circuit"]["waveReady"] = json!(owed & 2 != 0);
    let beaten: Vec<_> = MILESTONES.into_iter().filter(|&boss| boss < room).collect();
    save["boss"]["cleared"] = json!(beaten);
    old.activate(&mut save);
    let typed: State = serde_json::from_value(save.clone()).unwrap();
    let arena = rules.arena(&typed);
    save["objectives"]["spawnCursor"] = json!(arena.roster.len());
    if finish > 0 {
        let [x, y] = arena.rings[5].center;
        save["objectives"]["ringMask"] = json!(0b11111);
        save["player"]["x"] = json!(x * UNIT - 29 * UNIT / 2);
        save["player"]["y"] = json!(y * UNIT - 39 * UNIT / 2);
    }
    if finish == 2 {
        let rival = |id| {
            json!({"id":id,"kind":"RIVAL","class":"BOUNDER","ghost":"BLINKY","tier":1,"lifecycle":"MOUNTED",
                "x":0,"y":40 * UNIT,"vx":0,"vy":0,"facing":1,"phase":0,"timer":0,"rngDraws":0})
        };
        save["actors"] = json!([rival(1), rival(2), rival(3)]);
        save["objectives"]["authorizedActorIds"] = json!([1, 2, 3]);
        save["sim"]["nextActorId"] = json!(4);
    }
    save
}

/// Every way the two halves of the climb can stand to each other in a room,
/// met by every way a room can end. Where 6.0 held a state to be impossible
/// and stopped, so do these rules, and nowhere else.
#[test]
fn every_turn_of_the_climb_falls_alike() {
    use std::panic::{catch_unwind, AssertUnwindSafe};
    let old = engine();
    let rules = Rules::authored();
    let idle = PilotInput::default();
    let mut seen = Default::default();
    let (mut turns, mut refused, mut seed) = (0, 0, 9000);
    for room in (1..29).filter(|level| !MILESTONES.contains(level)) {
        for cursors in [(room, room), (room, room + 1), (room + 1, room)] {
            for (owed, finish) in (0..4).flat_map(|owed| (0..3).map(move |finish| (owed, finish))) {
                let save = near_its_end(&old, &rules, cursors, owed, finish);
                let mut probe = Pair::of(save.clone());
                let old_stops =
                    catch_unwind(AssertUnwindSafe(|| probe.old.tick(&mut probe.json, &idle)))
                        .is_err();
                let new_stops =
                    catch_unwind(AssertUnwindSafe(|| probe.new.tick(&mut probe.typed, &idle)))
                        .is_err();
                assert_eq!(
                    old_stops, new_stops,
                    "only one stops at {cursors:?}, owed {owed}, finish {finish}"
                );
                if old_stops {
                    refused += 1;
                    continue;
                }
                let mut pair = Pair::of(save);
                pair.tick(&idle);
                pair.wander(seed, 150);
                tally(&mut seen, &pair);
                turns += 1;
                seed += 1;
            }
        }
    }
    println!("{turns} turns of the climb, {refused} that both sets of rules refuse\n{seen:?}");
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
}
