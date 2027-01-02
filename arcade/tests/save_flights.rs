//! A save loses nothing: the recorded flights are flown again, and every few
//! hundred ticks the run is saved, the tab is closed, and the run that comes
//! back flies on in place of the one that was saved. It must be the same run.
mod record;

use record::{CLIMB, MORTAL, Recording, WILD, WILD_MORTAL};
use std::collections::BTreeMap;
use struthio::host::{Request, Signal};
use struthio::save::{Memory, Seat, run};
use struthio::sim::{State, step};

/// Ticks between saves: not a divisor of any island's period, so the saves
/// fall all round the islands' cycles.
const SAVE_EVERY_TICKS: usize = 271;

/// Saves the run, closes the tab, and opens the game again.
fn save_and_come_back(
    state: &State,
    storage: &mut BTreeMap<String, String>,
    seat: Seat,
) -> State {
    let mut memory = Memory::default();
    memory.sit(seat);
    for (key, value) in storage.iter() {
        memory.hear(&Signal::Stored { key: key.clone(), value: value.clone() });
    }
    memory.save_run(state, None);
    assert!(
        !memory.run_at_risk(),
        "the save at tick {} was not made",
        state.tick
    );
    for request in memory.requests() {
        match request {
            Request::Store { key, value } => storage.insert(key, value),
            other => panic!("saving a run asked the host for {other:?}"),
        };
    }
    let mut next_visit = Memory::default();
    next_visit.sit(seat);
    for (key, value) in storage.iter() {
        next_visit
            .hear(&Signal::Stored { key: key.clone(), value: value.clone() });
    }
    next_visit
        .saved()
        .run
        .as_ref()
        .expect("the run that was just saved")
        .0
        .clone()
}

fn fly_through_saves(flight: &Recording, seat: Seat) {
    let mut state = State::new(flight.seed);
    let mut storage = BTreeMap::new();
    for inputs in flight.inputs().chunks(SAVE_EVERY_TICKS) {
        for input in inputs {
            flight.prepare(&mut state);
            step(&mut state, input);
        }
        assert_eq!(
            run::read(&run::write(&state)).as_ref(),
            Ok(&state),
            "tick {}: text and back",
            state.tick
        );
        let restored = save_and_come_back(&state, &mut storage, seat);
        assert_eq!(
            restored, state,
            "tick {}: the run that came back is not the run that was saved",
            state.tick
        );
        state = restored;
    }
    assert_eq!(storage.len(), 3, "two slots and a pointer");
}

#[test]
fn the_ten_round_climb_flies_on_through_every_save() {
    fly_through_saves(&CLIMB, Seat::Web);
}

#[test]
fn the_run_to_its_game_over_flies_on_through_every_save() {
    fly_through_saves(&MORTAL, Seat::Desk);
}

#[test]
fn the_wild_flight_flies_on_through_every_save() {
    fly_through_saves(&WILD, Seat::Web);
}

#[test]
fn the_wild_flight_to_its_end_flies_on_through_every_save() {
    fly_through_saves(&WILD_MORTAL, Seat::Desk);
}
