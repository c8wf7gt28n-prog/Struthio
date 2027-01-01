//! Nobody loses a climb or a high score to the rebuild: saves written by the
//! old game's own code are read to the very state the old game reads, and fly
//! on exactly as the old game flies them on; and what this game writes, the
//! old game reads back.
//!
//! The old saves are in `golden/saves/`, and `golden/README.md` says how they
//! are written down. For the other direction the old game has been shown
//! `written_by_rust.stored`, and read it; the test below pins, byte for byte,
//! that this is still what this game writes.
use std::collections::BTreeMap;
use std::path::PathBuf;
use struthio::fingerprint;
use struthio::host::{Request, Signal};
use struthio::save::run::Rejected;
use struthio::save::state;
use struthio::save::{Entry, Memory, Seat, Settings, Slot, Volume};
use struthio::sim::state::{Flap, Shell};
use struthio::sim::{Input, State, step};

/// How far every restored run was flown on.
const FLOWN_ON_TICKS: i64 = 2400;

fn fixture(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("tests/golden/saves")
        .join(name)
}

fn read(name: &str) -> String {
    std::fs::read_to_string(fixture(name))
        .unwrap_or_else(|error| panic!("{name}: {error}"))
}

/// A host's storage, kept in a file as one `key<TAB>value` a line.
#[derive(Clone, PartialEq, Debug, Default)]
struct Storage(BTreeMap<String, String>);

impl Storage {
    fn from_file(name: &str) -> Storage {
        let text = read(name);
        Storage(
            text.lines()
                .map(|line| line.split_once('\t').expect("key<TAB>value"))
                .map(owned)
                .collect(),
        )
    }

    fn to_text(&self) -> String {
        self.0.iter().map(|(key, value)| format!("{key}\t{value}\n")).collect()
    }

    fn visit(&self, seat: Seat) -> Memory {
        let mut memory = Memory::default();
        for (key, value) in &self.0 {
            memory.hear(&Signal::Stored {
                key: key.clone(),
                value: value.clone(),
            });
        }
        memory.sit(seat);
        memory
    }

    fn carry_out(&mut self, memory: &mut Memory) {
        for request in memory.requests() {
            match request {
                Request::Store { key, value } => self.0.insert(key, value),
                Request::Forget { key } => self.0.remove(&key),
                other => panic!("memory asked the host for {other:?}"),
            };
        }
    }
}

fn owned((key, value): (&str, &str)) -> (String, String) {
    (key.to_string(), value.to_string())
}

/// The flight on which every restored run was flown.
fn input(tick: i64) -> Input {
    let flap = (tick % 9 == 0).then_some(Flap::Straight);
    Input {
        left: tick % 90 < 30,
        right: tick % 90 > 60,
        flap,
        ..Input::default()
    }
}

/// The old game's fingerprint of a state.
fn fingerprint(state: &State) -> String {
    fingerprint::fingerprint(state::write(state).as_bytes())
}

/// A restored run flown on as the old game resumes it: off the pause screen
/// first.
fn flown_on(state: &State) -> State {
    let mut state = state.clone();
    if state.shell == Shell::Pause {
        state.shell = Shell::Play;
    }
    for tick in state.tick..state.tick + FLOWN_ON_TICKS {
        step(&mut state, &input(tick));
    }
    state
}

fn seat_named(name: &str) -> Seat {
    match name {
        "web" => Seat::Web,
        "desk" => Seat::Desk,
        other => panic!("no seat is called {other}"),
    }
}

#[test]
fn every_save_the_old_game_wrote_is_read_as_the_old_game_reads_it() {
    let expected = read("expected.tsv");
    assert_eq!(expected.lines().count(), 14);
    for line in expected.lines() {
        let [name, seat, status, slot, tick, state_digest, flown_digest] = line
            .split('\t')
            .collect::<Vec<_>>()
            .try_into()
            .expect("seven columns");
        let memory = Storage::from_file(&format!("{name}.stored"))
            .visit(seat_named(seat));
        let saved = memory.saved();
        match status {
            "RESTORE" => {
                let (state, from) = saved.run.as_ref().unwrap_or_else(|| {
                    panic!("{name} at {seat}: no run was read")
                });
                assert_eq!(from.name(), slot, "{name} at {seat}: the slot");
                assert_eq!(
                    state.tick.to_string(),
                    tick,
                    "{name} at {seat}: the tick"
                );
                assert_eq!(
                    fingerprint(state),
                    state_digest,
                    "{name} at {seat}: the state"
                );
                assert_eq!(
                    fingerprint(&flown_on(state)),
                    flown_digest,
                    "{name} at {seat}: {FLOWN_ON_TICKS} ticks on"
                );
            }
            "REJECTED" => {
                assert_eq!(saved.run, None, "{name} at {seat}");
                assert!(
                    saved.refused.iter().any(Option::is_some),
                    "{name} at {seat}: nothing was refused"
                );
            }
            other => panic!("{name}: no fixture is {other}"),
        }
    }
}

#[test]
fn the_old_games_refusals_are_given_its_reasons() {
    let refused =
        |name: &str| Storage::from_file(name).visit(Seat::Web).saved().refused;
    assert_eq!(
        refused("junk.stored"),
        [Some(Rejected::Schema), Some(Rejected::Parse)]
    );
    assert_eq!(
        refused("foreign.stored"),
        [Some(Rejected::UnknownFormat), Some(Rejected::Parse)]
    );
    assert_eq!(refused("tampered.stored"), [None, Some(Rejected::Checksum)]);
    assert_eq!(refused("torn_write.stored"), [Some(Rejected::Parse), None]);
    assert_eq!(refused("mid_climb.stored"), [None, None]);
}

#[test]
fn an_old_run_that_is_over_is_read_but_not_offered_to_continue() {
    let memory = Storage::from_file("game_over.stored").visit(Seat::Web);
    assert_eq!(
        memory.saved().run.as_ref().map(|(state, _)| state.shell),
        Some(Shell::GameOver)
    );
    assert_eq!(memory.run_to_continue(), None);
    assert!(
        Storage::from_file("mid_climb.stored")
            .visit(Seat::Web)
            .run_to_continue()
            .is_some()
    );
}

#[test]
fn the_old_games_high_score_is_the_record_at_either_seat() {
    for seat in [Seat::Web, Seat::Desk] {
        let memory = Storage::from_file("desk_flown.stored").visit(seat);
        let best = memory.records().best().expect("the old best");
        assert_eq!(
            (best.score, best.round, best.rivals, best.deaths),
            (48250, 3, 31, 4)
        );
        assert_eq!((best.date.as_str(), best.daily), ("2026-11-02", false));
        assert_eq!(memory.records().table().len(), 1);
    }
}

#[test]
fn a_warning_the_old_game_left_says_nothing_of_this_ones_saves() {
    let storage = Storage::from_file("desk_flown.stored");
    assert!(storage.0.keys().any(|key| key.ends_with(".warning")));
    assert!(!storage.visit(Seat::Desk).run_at_risk());
}

#[test]
fn a_new_desk_run_is_the_old_games_desk_start() {
    let memory = Storage::from_file("desk_start.stored").visit(Seat::Desk);
    let start = State { shell: Shell::Pause, ..State::new(7) };
    assert_eq!(memory.run_to_continue(), Some(&start));
}

/// A visit to this game by someone who last played the old one: the climb is
/// continued and saved, a record is set, settings are changed, a best flight
/// is kept, and a desk run is begun and saved twice.
fn a_visit_after_the_old_game() -> (Storage, String) {
    let mut storage = Storage::from_file("mid_climb.stored");
    let mut web = storage.visit(Seat::Web);
    let mut state =
        web.run_to_continue().expect("the old game's climb").clone();
    for tick in state.tick..state.tick + 600 {
        step(&mut state, &input(tick));
    }
    web.save_run(&state, None);
    assert_eq!(
        web.saved().run.as_ref().map(|(_, slot)| *slot),
        Some(Slot::A),
        "the old save in B is spared"
    );
    let standing = web.record(Entry::of(
        &State { score: 61_500, ..state.clone() },
        "2026-12-25",
        true,
    ));
    assert!(standing.best);
    web.set_settings(Settings {
        music: Volume::new(4),
        scanlines: true,
        ..web.settings()
    });
    assert!(web.keep_best_flight("seed 5 AAEC//8= \"quoted\" \\ é 月"));
    storage.carry_out(&mut web);

    let mut desk = storage.visit(Seat::Desk);
    let mut desk_state = State { shell: Shell::Pause, ..State::new(7) };
    desk.save_run(&desk_state, None);
    desk_state.shell = Shell::Play;
    for tick in 0..900 {
        step(&mut desk_state, &input(tick));
    }
    desk.save_run(&desk_state, None);
    storage.carry_out(&mut desk);

    let row = |seat: &str, slot: Slot, state: &State| {
        let (now, later) = (fingerprint(state), fingerprint(&flown_on(state)));
        format!("{seat}\t{}\t{}\t{now}\t{later}\n", slot.name(), state.tick)
    };
    let expected =
        row("web", Slot::A, &state) + &row("desk", Slot::B, &desk_state);
    (storage, expected)
}

#[test]
fn what_this_game_writes_is_what_the_old_game_was_shown_to_read() {
    let (storage, expected) = a_visit_after_the_old_game();
    for (seat, state) in [(Seat::Web, 4200), (Seat::Desk, 900)] {
        assert_eq!(
            storage.visit(seat).run_to_continue().map(|state| state.tick),
            Some(state)
        );
    }
    let files = [
        ("written_by_rust.stored", storage.to_text()),
        ("written_by_rust.tsv", expected),
    ];
    if std::env::var_os("STRUTHIO_BLESS").is_some() {
        for (name, text) in &files {
            std::fs::write(fixture(name), text)
                .unwrap_or_else(|error| panic!("{name}: {error}"));
        }
    }
    for (name, text) in files {
        assert_eq!(
            read(name),
            text,
            "{name} is no longer what this game writes: see the top of this file"
        );
    }
}
