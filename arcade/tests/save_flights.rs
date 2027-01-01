//! A save loses nothing: the four recorded flights of `golden.rs` are flown
//! again, and every few hundred ticks the run is saved, the tab is closed,
//! and the run that comes back flies on in place of the one that was saved.
//! Each flight must still end on the last link of its recorded chain.
mod digest;

use std::collections::BTreeMap;
use struthio::host::{Request, Signal};
use struthio::save::{Memory, Seat, run};
use struthio::sim::{Input, State, step};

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

/// Flies a recorded flight through a save every `SAVE_EVERY_TICKS` and
/// returns how many saves it came through.
fn replay_through_saves(frames: &[u8], chain: &str, seat: Seat) -> usize {
    let mut lines = chain.lines();
    let mut number = || {
        lines
            .next()
            .unwrap()
            .split(' ')
            .next_back()
            .unwrap()
            .parse::<u32>()
            .unwrap()
    };
    let (seed, shielded) = (number(), number() == 1);
    let mut state = State::new(seed);
    let mut link = digest::chain_start(seed);
    let mut storage = BTreeMap::new();
    let mut saves = 0;
    for (i, byte) in frames.iter().enumerate() {
        if shielded {
            state.lives = state.lives.max(3);
            state.player.invulnerable = state.player.invulnerable.max(2);
        }
        let events = step(&mut state, &Input::from_byte(*byte));
        link = digest::chain_next(&link, &digest::tick_digest(&state, &events));
        if (i + 1) % SAVE_EVERY_TICKS == 0 || i + 1 == frames.len() {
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
            saves += 1;
        }
    }
    assert_eq!(
        chain.lines().next_back(),
        Some(link.as_str()),
        "the flight ends differently"
    );
    assert_eq!(storage.len(), 3, "two slots and a pointer");
    saves
}

macro_rules! flights {
    ($($test:ident: $name:ident at $seat:ident, $saves:literal saves)+) => {$(
        #[test]
        fn $test() {
            let frames = include_bytes!(concat!("golden/", stringify!($name), ".frames"));
            let chain = include_str!(concat!("golden/", stringify!($name), ".chain"));
            assert_eq!(replay_through_saves(frames, chain, Seat::$seat), $saves);
        }
    )+};
}
flights! {
    the_ten_round_climb_flies_on_through_every_save: climb at Web, 104 saves
    the_run_to_its_game_over_flies_on_through_every_save: mortal at Desk, 60 saves
    the_wild_flight_flies_on_through_every_save: wild at Web, 222 saves
    the_wild_flight_to_its_end_flies_on_through_every_save: wild_mortal at Desk, 42 saves
}
