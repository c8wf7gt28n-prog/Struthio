//! The rules must never drift from the old game's. Every run on record in
//! `golden/` was flown by its rules; these rules must fly it again digest for
//! digest, and see the same things happen the same number of times.
//!
//! A flight starts from a seed. A scene starts from a save the old game
//! wrote, arranged to reach what no new run can: the lava under the grid
//! floor, a rival still arriving, a save from an earlier build.
//!
//! The last test is the table of contents: every event the rules can send,
//! and every turn of theirs that sends none, is on record somewhere.
use std::collections::BTreeMap;
use struthio::save;
use struthio::sim::event::Value;
use struthio::sim::rules::STALL_HUNT;
use struthio::sim::state::{Life, Shell};
use struthio::sim::{Event, Input, State, digest, step};

/// The chain's link is on record after every this many ticks, and at the end.
const LINK_EVERY: usize = 600;
/// The seed the old game chains a restored run from.
const SCENE_CHAIN_SEED: u32 = 1;

/// What happened in a run, and how many times.
type Seen = BTreeMap<String, usize>;

/// A run as the old game flew it.
struct Recording<'a> {
    start: State,
    chain_seed: u32,
    /// Lives and shimmer are topped up before every tick: a device of the
    /// test that made the recording, so that a bot could climb ten rounds.
    shielded: bool,
    frames: Vec<u8>,
    links: Vec<&'a str>,
    seen: Seen,
}

impl<'a> Recording<'a> {
    fn flight(frames: &[u8], chain: &'a str, seen: &str) -> Recording<'a> {
        let mut lines = chain.lines();
        let mut number = || {
            lines
                .next()
                .and_then(|line| line.rsplit(' ').next()?.parse::<u32>().ok())
        };
        let seed = number().expect("a flight's chain opens with its seed");
        let shielded =
            number().expect("and then says whether it was shielded") == 1;
        Recording {
            start: State::new(seed),
            chain_seed: seed,
            shielded,
            frames: frames.to_vec(),
            links: lines.collect(),
            seen: tally(seen.lines()),
        }
    }

    fn scene(text: &'a str) -> Recording<'a> {
        let lines = |word: &'static str| {
            text.lines().filter_map(move |line| {
                line.strip_prefix(word)?.strip_prefix(' ')
            })
        };
        let save = lines("save").next().expect("a scene opens with its save");
        let frames = lines("frames").next().expect("a scene has its frames");
        let byte = |i: usize| {
            u8::from_str_radix(&frames[2 * i..2 * i + 2], 16)
                .expect("frames are written in hex")
        };
        Recording {
            start: save::run::read(save)
                .expect("the old game's save is one this game reads"),
            chain_seed: SCENE_CHAIN_SEED,
            shielded: false,
            frames: (0..frames.len() / 2).map(byte).collect(),
            links: lines("chain").collect(),
            seen: tally(lines("seen")),
        }
    }

    /// Flies the recording through the Rust rules and holds them to it.
    fn replay(self) {
        let mut state = self.start;
        let mut link = digest::chain_start(self.chain_seed);
        let mut links = self.links.into_iter();
        let mut seen = Seen::new();
        for (i, byte) in self.frames.iter().enumerate() {
            if self.shielded {
                state.lives = state.lives.max(3);
                state.player.invulnerable = state.player.invulnerable.max(2);
            }
            let (before, input) = (state.clone(), Input::from_byte(*byte));
            let events = step(&mut state, &input);
            link = digest::chain_next(
                &link,
                &digest::tick_digest(&state, &events),
            );
            let tick = i + 1;
            if tick % LINK_EVERY == 0 {
                assert_eq!(
                    links.next(),
                    Some(link.as_str()),
                    "the run drifted in the {LINK_EVERY} ticks before {tick}"
                );
            }
            let labels = events.iter().map(label);
            for what in labels.chain(
                moments(&before, &input, &state, &events).map(String::from),
            ) {
                *seen.entry(what).or_default() += 1;
            }
        }
        assert_eq!(
            links.next(),
            Some(link.as_str()),
            "the run ends differently"
        );
        assert_eq!(seen, self.seen, "the run saw different things happen");
    }
}

/// "LABEL count" lines as a tally. A label may have spaces in it.
fn tally<'a>(lines: impl Iterator<Item = &'a str>) -> Seen {
    let entry = |line: &str| {
        let (what, count) = line.rsplit_once(' ')?;
        Some((what.to_string(), count.parse().ok()?))
    };
    lines
        .map(|line| {
            entry(line).expect("a line of what was seen is a label and a count")
        })
        .collect()
}

/// An event's label: its type, and the field that says which sort it is.
fn label(event: &Event) -> String {
    let fields = event.fields();
    let text = |key: &str| {
        fields.iter().find_map(|(name, value)| match value {
            Value::Text(text) if *name == key => Some(*text),
            _ => None,
        })
    };
    let kind = text("type").expect("every event has a type");
    let gold = fields.iter().any(|(name, _)| *name == "gold").then_some("GOLD");
    match ["kind", "cause", "reason", "side"]
        .into_iter()
        .find_map(text)
        .or(gold)
    {
        Some(sort) => format!("{kind}:{sort}"),
        None => kind.to_string(),
    }
}

/// Turns of the rules that send no event of their own, told from the state
/// before and after a tick, as the recordings tell them.
fn moments(
    before: &State,
    input: &Input,
    after: &State,
    events: &[Event],
) -> impl Iterator<Item = &'static str> {
    let flapped = events.iter().any(|event| matches!(event, Event::Flap(_)));
    let ready = before.player.flap_cooldown <= 1
        && before.player.invulnerable == 0
        && before.climb.hold == 0;
    let brooding = |a: &struthio::sim::state::Actor| {
        a.life == Life::Mounted
            && a.timer >= STALL_HUNT - 1
            && a.phase >> 7 == 0
    };
    let cap = after.rules().cap;
    let waiting = after.climb.go
        && after.climb.hold == 0
        && after.climb.cooldown == 0
        && after.player.active();
    let extra_life =
        events.iter().any(|event| matches!(event, Event::ExtraLife { .. }));
    [
        (
            "(a flap refused: the wing is empty)",
            before.shell == Shell::Play
                && input.flap.is_some()
                && before.player.wing == 0
                && ready
                && !flapped,
        ),
        (
            "(a rival left alone comes hunting)",
            before.shell == Shell::Play && before.actors.iter().any(brooding),
        ),
        (
            "(mercy keeps a rival away)",
            after.shell == Shell::Play
                && after.climb.mercy >= 3
                && waiting
                && cap > 2
                && after.actors.len() as i64 == cap - 1,
        ),
        (
            "(no room for an arrival)",
            before.climb.cooldown == 0 && after.climb.cooldown == 12,
        ),
        (
            "(a score band passed with every life in hand)",
            after.life_bands > before.life_bands && !extra_life,
        ),
        ("(a tick after the game is over)", before.shell == Shell::GameOver),
    ]
    .into_iter()
    .filter_map(|(moment, told)| told.then_some(moment))
}

/// One test for each flight, and `FLIGHTS`: what each of them saw.
macro_rules! flights {
    ($($name:ident)+) => {
        $(#[test]
        fn $name() {
            let frames = include_bytes!(concat!("golden/", stringify!($name), ".frames"));
            let chain = include_str!(concat!("golden/", stringify!($name), ".chain"));
            Recording::flight(frames, chain, include_str!(concat!("golden/", stringify!($name), ".seen"))).replay();
        })+
        const FLIGHTS: &[&str] = &[$(include_str!(concat!("golden/", stringify!($name), ".seen"))),+];
    };
}
flights! { climb mortal wild wild_mortal nought }

/// One test for each scene, and `SCENES`: the scenes themselves.
macro_rules! scenes {
    ($($name:ident)+) => {
        $(#[test]
        fn $name() {
            Recording::scene(include_str!(concat!("golden/scenes/", stringify!($name), ".txt"))).replay();
        })+
        const SCENES: &[&str] = &[$(include_str!(concat!("golden/scenes/", stringify!($name), ".txt"))),+];
    };
}
scenes! {
    rescued_from_the_lava
    rescued_by_a_wing_to_the_left
    rescued_by_the_second_wing
    rescued_from_deep_in_the_lava
    sinking_from_inside_the_floor
    lost_to_the_lava
    the_last_life_lost_to_the_lava
    a_dart_and_a_flap_too_late_in_the_lava
    sinking_where_there_is_no_lava
    the_lava_and_the_rivals
    a_joust_in_the_lava
    a_rival_still_arriving_mounts
    a_save_from_before_awards_were_kept
    an_egg_in_the_air
    a_rider_falling_a_long_way
    a_rival_that_waited_too_long
    a_rival_between_two_minds
    random_numbers_from_nought
    a_dart_at_two_rivals_equally_near
    the_gold_ring_taken_twice
    back_to_an_island_that_moves
    paused_and_waiting
}

/// Everything the rules can send (an event's type, and its sort where it has
/// one), and every turn of theirs that is told without an event.
const EVERYTHING: [&str; 46] = [
    "SCORE_AWARD:JOUST",
    "SCORE_AWARD:EGG",
    "SCORE_AWARD:RING",
    "SCORE_AWARD:BLAST",
    "SCORE_AWARD:SURVIVAL",
    "SCORE_AWARD:ROUND_CLEAR",
    "EXTRA_LIFE",
    "FLAP:LEGACY",
    "FLAP:LEFT",
    "FLAP:RIGHT",
    "FLAP:STRAIGHT",
    "FLAP_CHORD",
    "DART:LEFT",
    "DART:RIGHT",
    "LAVA_CONTACT",
    "LAVA_RESCUE",
    "JOUST_CLASH",
    "JOUST_WIN",
    "PLAYER_DEATH:JOUST",
    "PLAYER_DEATH:LAVA",
    "RESPAWN_SCHEDULED",
    "EGG",
    "HATCH",
    "MOUNT",
    "REMOUNT",
    "SPAWN",
    "DESPAWN",
    "TOWER_GO",
    "TOWER_CHECK",
    "RING",
    "GOLD_RING_OPEN",
    "RING:GOLD",
    "TOWER_BLAST",
    "ROUND_CLEAR",
    "ROUND_START",
    "GAMEOVER",
    "CHECKPOINT_REQUEST:DEATH",
    "CHECKPOINT_REQUEST:ROUND_START",
    "CHECKPOINT_REQUEST:ROUND_CLEAR",
    "CHECKPOINT_REQUEST:GAMEOVER",
    "(a flap refused: the wing is empty)",
    "(a rival left alone comes hunting)",
    "(mercy keeps a rival away)",
    "(no room for an arrival)",
    "(a score band passed with every life in hand)",
    "(a tick after the game is over)",
];

#[test]
fn everything_the_rules_can_do_is_on_record() {
    let of_scenes = SCENES.iter().flat_map(|scene| {
        scene.lines().filter_map(|line| line.strip_prefix("seen "))
    });
    let on_record =
        tally(FLIGHTS.iter().flat_map(|seen| seen.lines()).chain(of_scenes));
    for what in EVERYTHING {
        assert!(on_record.contains_key(what), "no recording reaches {what}");
    }
    for what in on_record.keys() {
        assert!(
            EVERYTHING.contains(&what.as_str()),
            "{what} is on record and not in the table"
        );
    }
}
