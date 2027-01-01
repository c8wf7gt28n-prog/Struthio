//! The tower can be climbed: every island can be reached from the grid floor,
//! and every ring of every round, and the gold ring, can be flown through.
//! From every island, from three places on it, a bank of 108 flap programs is
//! flown through the real physics (`sim::fly_player`), with the islands where
//! they are 0, 85, 170 and 255 ticks into a run. What is found must also be
//! exactly what the old game's physics found (`golden/layout.txt`).
use std::collections::BTreeMap;
use std::sync::LazyLock;
use struthio::sim::physics::{Area, platform_at};
use struthio::sim::rules::{BIRD, FLAP_COOLDOWN};
use struthio::sim::state::{Flap, Platform, Player};

use struthio::sim::tower::{
    GOLD_RING, GROUND, ISLAND_COUNT, ISLANDS, RING_RADIUS, RING_SETS,
};

use struthio::sim::{Input, State, fly_player};

/// The islands move, so the tower is surveyed at several points of their
/// cycles.
const SURVEYED_AT_TICKS: [i64; 4] = [0, 85, 170, 255];
const LONGEST_FLIGHT_TICKS: usize = 420;
/// Where on an island a flight starts: its left, its middle, its right.
const STARTS: [i64; 3] = [-1, 0, 1];

/// A way of flying: lean one way (or not at all) and flap every so often, so
/// many times.
struct Program {
    lean: i64,
    every: usize,
    flaps: usize,
}

fn programs() -> Vec<Program> {
    const FLAPS: [usize; 12] = [1, 2, 3, 4, 5, 6, 8, 10, 13, 16, 20, 26];
    let rhythms = [-1, 0, 1]
        .into_iter()
        .flat_map(|lean| [7, 10, 14].map(|every| (lean, every)));
    rhythms
        .flat_map(|(lean, every)| {
            FLAPS.map(|flaps| Program { lean, every, flaps })
        })
        .collect()
}

/// Every ring there is, by the name the old report gives it, and its centre.
fn rings() -> Vec<(String, [i64; 2])> {
    let of_sets = RING_SETS.iter().zip(1..).flat_map(|(set, number)| {
        set.iter()
            .zip(1..)
            .map(move |(centre, order)| (format!("S{number}.{order}"), *centre))
    });
    of_sets.chain([("GOLD".to_string(), GOLD_RING)]).collect()
}

/// What the flights from every island found, with the islands held still.
#[derive(Default, PartialEq, Debug)]
struct Survey {
    /// From one island to another, and the fewest flaps that got there.
    hops: BTreeMap<(usize, usize), usize>,
    /// The fewest flaps that took each ring.
    rings: BTreeMap<String, usize>,
}

impl Survey {
    fn at(tick: i64) -> Survey {
        let mut state = State::new(1);
        state.platforms = std::array::from_fn(|i| {
            platform_at(&ISLANDS[i], ISLANDS[i].motion.offset() + tick)
        });
        let (programs, rings) = (programs(), rings());
        let mut survey = Survey::default();
        for from in 0..ISLAND_COUNT {
            for start in STARTS {
                for program in &programs {
                    survey.fly(&mut state, from, start, program, &rings);
                }
            }
        }
        survey
    }

    /// One flight, until it lands somewhere after leaving its island.
    fn fly(
        &mut self,
        state: &mut State,
        from: usize,
        start: i64,
        program: &Program,
        rings: &[(String, [i64; 2])],
    ) {
        state.player = perched(&state.platforms[from], from, start);
        let kind = [Flap::Left, Flap::Straight, Flap::Right]
            [(program.lean + 1) as usize];
        let (mut flaps, mut airborne) = (0, false);
        for tick in 0..LONGEST_FLIGHT_TICKS {
            let flap = (flaps < program.flaps && tick % program.every == 0)
                .then_some(kind);
            fly_player(
                state,
                &Input {
                    left: program.lean < 0,
                    right: program.lean > 0,
                    flap,
                    ..Input::default()
                },
            );
            let player = &state.player;
            flaps += usize::from(player.flap_cooldown == FLAP_COOLDOWN);
            let bird = Area::of(player.body.x, player.body.y, &BIRD);
            for (name, centre) in rings {
                if bird.centred_within(*centre, RING_RADIUS) {
                    let fewest =
                        self.rings.entry(name.clone()).or_insert(flaps);
                    *fewest = flaps.min(*fewest);
                }
            }
            airborne |= player.grounded.is_none();
            if let Some(landed) =
                player.grounded.filter(|_| airborne && tick > 2)
            {
                if landed != from {
                    let fewest =
                        self.hops.entry((from, landed)).or_insert(flaps);
                    *fewest = flaps.min(*fewest);
                }
                return;
            }
        }
    }

    /// The islands a climb from the grid floor can get to, hop by hop.
    fn reached_from_the_ground(&self) -> [bool; ISLAND_COUNT] {
        let mut reached = [false; ISLAND_COUNT];
        let mut frontier = vec![GROUND];
        reached[GROUND] = true;
        while let Some(from) = frontier.pop() {
            for (_, to) in self.hops.keys().filter(|(start, _)| *start == from)
            {
                if !std::mem::replace(&mut reached[*to], true) {
                    frontier.push(*to);
                }
            }
        }
        reached
    }

    /// The survey as the old game's physics made it.
    fn of_the_old_game(tick: i64) -> Survey {
        let all = include_str!("golden/layout.txt");
        let lines = all
            .lines()
            .skip_while(|line| *line != format!("at {tick}"))
            .skip(1);
        let mut survey = Survey::default();
        for line in lines.take_while(|line| !line.starts_with("at ")) {
            let words: Vec<&str> = line.split(' ').collect();
            let number =
                |i: usize| words[i].parse::<usize>().expect("a whole number");
            match words[0] {
                "hop" => survey.hops.insert((number(1), number(2)), number(3)),
                _ => survey.rings.insert(words[1].to_string(), number(2)),
            };
        }
        survey
    }
}

/// The bird standing on an island, a little in from its edge or in its middle.
fn perched(platform: &Platform, island: usize, start: i64) -> Player {
    let [x, y, width, _] = platform.rect;
    let centre = if island == GROUND {
        128 + start * 40
    } else {
        x + width / 2 + start * (width / 2 - 8)
    };
    let mut player =
        Player::at([(centre - 14).rem_euclid(256), y - BIRD.bottom]);
    player.grounded = Some(island);
    player
}

/// The four surveys, made once and side by side: together they are some fifty
/// thousand flights.
static SURVEYS: LazyLock<Vec<(i64, Survey)>> = LazyLock::new(|| {
    std::thread::scope(|scope| {
        let surveys: Vec<_> = SURVEYED_AT_TICKS
            .iter()
            .map(|tick| (*tick, scope.spawn(|| Survey::at(*tick))))
            .collect();
        surveys
            .into_iter()
            .map(|(tick, survey)| {
                (tick, survey.join().expect("a survey finishes"))
            })
            .collect()
    })
});

#[test]
fn every_island_can_be_reached_from_the_grid_floor() {
    for (tick, survey) in SURVEYS.iter() {
        let reached = survey.reached_from_the_ground();
        let cut_off: Vec<&str> = ISLANDS
            .iter()
            .zip(reached)
            .filter(|(_, reached)| !reached)
            .map(|(i, _)| i.id)
            .collect();
        assert_eq!(
            cut_off,
            Vec::<&str>::new(),
            "with the islands where they are at tick {tick}"
        );
    }
}

#[test]
fn every_ring_and_the_gold_ring_can_be_flown_through() {
    for (tick, survey) in SURVEYS.iter() {
        let missed: Vec<String> = rings()
            .into_iter()
            .map(|(name, _)| name)
            .filter(|name| !survey.rings.contains_key(name))
            .collect();
        assert_eq!(
            missed,
            Vec::<String>::new(),
            "with the islands where they are at tick {tick}"
        );
    }
}

#[test]
fn the_flights_are_the_flights_the_old_game_flew() {
    for (tick, survey) in SURVEYS.iter() {
        let old = Survey::of_the_old_game(*tick);
        assert!(
            !old.hops.is_empty() && !old.rings.is_empty(),
            "the old survey at tick {tick} is on record"
        );
        assert_eq!(
            survey.hops, old.hops,
            "hops, with the islands where they are at tick {tick}"
        );
        assert_eq!(
            survey.rings, old.rings,
            "rings, with the islands where they are at tick {tick}"
        );
    }
}
