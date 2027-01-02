//! Nobody loses a score to a new version of the game. What two earlier ones had
//! stored is in `golden/saves/`: `released.stored` is from the last that flew
//! by the rules as they were before they were mended, and `first_game.stored`
//! from the first STRUTHIO ARCADE. Their scores and settings are still good.
//! What was flown by other rules, a run that waits or a best flight, is let
//! go.
mod record;

use struthio::flight::{self, Damage, Recorder};
use struthio::host::{Request, Signal};
use struthio::pilot::{Pilot, Skill};
use struthio::save::run::Rejected;
use struthio::save::{Entry, Memory, Plumage, Seat, Settings, Volume};
use struthio::sim::State;

/// A visit to this game by somebody whose storage is on record, one
/// `key<TAB>value` a line.
fn visit(storage: &str, seat: Seat) -> Memory {
    let stored = record::read(&format!("saves/{storage}"));
    let mut memory = Memory::default();
    for line in String::from_utf8(stored).expect("a text").lines() {
        let (key, value) = line.split_once('\t').expect("key<TAB>value");
        memory.hear(&Signal::Stored { key: key.into(), value: value.into() });
    }
    memory.sit(seat);
    memory
}

#[test]
fn the_scores_and_the_settings_of_the_released_game_are_still_here() {
    let memory = visit("released.stored", Seat::Web);
    let flown = Entry {
        score: 6750,
        round: 1,
        rivals: 20,
        deaths: 11,
        date: "2026-12-25".into(),
        daily: false,
    };
    assert_eq!(memory.records().best(), Some(&flown));
    assert_eq!(memory.records().table(), [flown]);
    let set = Settings {
        sound: Volume::new(7),
        music: Volume::new(6),
        shake: false,
        scanlines: true,
        plumage: Plumage::Azure,
        ..Settings::default()
    };
    assert_eq!(memory.settings(), set);
}

#[test]
fn the_high_score_of_the_first_game_is_still_the_record_at_either_seat() {
    for seat in Seat::BOTH {
        let memory = visit("first_game.stored", seat);
        let best = memory.records().best().expect("the first game's best");
        assert_eq!(
            (best.score, best.round, best.rivals, best.deaths),
            (48250, 3, 31, 4)
        );
        assert_eq!(memory.records().table().len(), 1);
    }
}

#[test]
fn what_was_flown_by_other_rules_is_let_go() {
    for storage in ["released.stored", "first_game.stored"] {
        let memory = visit(storage, Seat::Web);
        assert_eq!(memory.saved().refused, [Some(Rejected::Schema); 2]);
        assert_eq!(memory.run_to_continue(), None);
    }
    let memory = visit("released.stored", Seat::Web);
    let best = flight::read(memory.best_flight().expect("it is undamaged"));
    assert_eq!(best.err(), Some(Damage::OtherVersion));
}

/// Whoever changes this changes what players have stored: the version in it
/// goes up, or their runs are read as what they are not.
#[test]
fn what_this_game_stores_has_the_form_it_had() {
    let (mut state, mut recorder) = (State::new(7), Recorder::new(7));
    let mut pilot = Pilot::new(Skill::Steady, 7);
    for _ in 0..1800 {
        let input = pilot.fly(&state);
        recorder.step(&mut state, &input);
    }
    let flight = recorder.flight().expect("recorded from its start").to_text();

    let mut memory = Memory::default();
    memory.save_run(&state, Some(&flight));
    memory.record(Entry::of(&state, "2026-12-25", true));
    memory.keep_best_flight(&flight);
    memory.set_settings(Settings { scanlines: true, ..memory.settings() });
    let stored = memory.requests().into_iter().map(|request| match request {
        Request::Store { key, value } => format!("{key}\t{value}\n"),
        other => panic!("the host was asked for {other:?}"),
    });
    record::hold("saves/this_game.stored", &stored.collect::<String>());
}
