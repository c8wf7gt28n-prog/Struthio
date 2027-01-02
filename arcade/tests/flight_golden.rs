//! Flights on record, proven on four of the recorded flights: recorded again,
//! written as text and read back, each is the same flight.
//!
//! Two of them are shielded, which is a device of the tests and no part of the
//! game: these two prove the text and nothing else. The replay, the proof of a
//! stored flight and the ghost are shown on the two mortal ones.
mod record;

use record::{CLIMB, MORTAL, Recording, WILD, WILD_MORTAL};
use struthio::flight::{
    self, Flight, Ghost, LONGEST_REPLAY_TICKS, Proof, Recorder, Replay,
    Verification,
};
use struthio::sim::state::Shell;
use struthio::sim::{State, step};

const ALL: [Recording; 4] = [CLIMB, MORTAL, WILD, WILD_MORTAL];

/// The first ticks of a flight, flown through a recorder: where they end, and
/// their record.
fn flown_for(ticks: usize, recording: &Recording) -> (State, Recorder) {
    let seed = recording.seed;
    let (mut state, mut recorder) = (State::new(seed), Recorder::new(seed));
    for input in recording.inputs().iter().take(ticks) {
        recording.prepare(&mut state);
        recorder.step(&mut state, input);
    }
    (state, recorder)
}

fn flown(recording: &Recording) -> (State, Recorder) {
    flown_for(usize::MAX, recording)
}

fn flight_of(recording: &Recording) -> Flight {
    flown(recording).1.flight().expect("recorded from its first tick")
}

fn proof_of(mut claim: Verification, slice: usize) -> Proof {
    loop {
        match claim.fly(slice) {
            Proof::Pending(rest) => claim = rest,
            proof => return proof,
        }
    }
}

#[test]
fn a_flight_written_as_text_and_read_back_is_the_same_flight() {
    for recording in ALL {
        let text = flight_of(&recording).to_text();
        let read = flight::read(&text)
            .unwrap_or_else(|damage| panic!("{}: {damage}", recording.name));
        assert_eq!(read.seed(), recording.seed, "{}", recording.name);
        assert!(
            read.inputs().eq(recording.inputs()),
            "{}: its inputs",
            recording.name
        );
    }
}

#[test]
fn ten_minutes_of_the_wildest_flying_is_well_under_twenty_kilobytes_of_text() {
    const TEN_MINUTES_TICKS: usize = 10 * 60 * 60;
    for recording in ALL {
        let bytes = flight_of(&recording).to_text().len();
        let ticks = recording.inputs().len();
        let bytes_in_ten_minutes = bytes * TEN_MINUTES_TICKS / ticks;
        assert!(
            bytes_in_ten_minutes < 20_000,
            "{}: {bytes_in_ten_minutes} bytes",
            recording.name
        );
    }
}

#[test]
fn a_mortal_run_read_back_from_text_is_trusted_and_a_shielded_one_is_refused() {
    for recording in ALL {
        let (end, recorder) = flown(&recording);
        let flight = recorder.flight().expect("whole");
        let claim = flight::read(&flight.to_text()).expect("undamaged");
        assert_eq!(
            (claim.summary().score, claim.summary().round),
            (end.score, end.climb.round)
        );
        match proof_of(claim, 4096) {
            Proof::Trusted(trusted) => {
                assert!(
                    !recording.shielded,
                    "{}: the rules alone do not fly a shielded run",
                    recording.name
                );
                assert_eq!(trusted, flight);
            }
            Proof::Refused => assert!(
                recording.shielded,
                "{} is a flight of the rules alone",
                recording.name
            ),
            Proof::Pending(_) => unreachable!("flown to its end"),
        }
    }
}

#[test]
fn the_last_flight_of_a_mortal_run_is_the_run_again_and_can_be_taken_over_anywhere()
 {
    for recording in [MORTAL, WILD_MORTAL] {
        let (end, recorder) = flown(&recording);
        assert_eq!(end.shell, Shell::GameOver, "{}", recording.name);
        let ticks = recording.inputs().len();
        let first = ticks - LONGEST_REPLAY_TICKS;
        let mut original = flown_for(first, &recording).0;
        let mut replay = Replay::last(&recorder, LONGEST_REPLAY_TICKS)
            .expect("ticks are on record");
        for (tick, input) in recording.inputs().iter().enumerate().skip(first) {
            assert_eq!(
                replay.state(),
                &original,
                "{} at tick {tick}",
                recording.name
            );
            if tick.is_multiple_of(97) {
                let chance = replay.clone().take_over();
                assert_eq!(
                    chance.state, original,
                    "{} taken over at tick {tick}",
                    recording.name
                );
                assert_eq!(
                    (chance.recorder.ticks(), chance.recorder.ranked()),
                    (tick, false)
                );
            }
            step(&mut original, input);
            while replay.state().tick < original.tick {
                assert!(!replay.finished());
                replay.step();
            }
        }
        assert!(replay.finished());
        assert_eq!(replay.state(), &end);
    }
}

#[test]
fn the_ghost_of_a_mortal_run_stays_in_step_and_ends_cleanly() {
    for recording in [MORTAL, WILD_MORTAL] {
        let Proof::Trusted(best) = proof_of(
            flight::read(&flight_of(&recording).to_text()).expect("undamaged"),
            4096,
        ) else {
            panic!("{} is a flight of the rules alone", recording.name)
        };
        let mut ghost = Ghost::of(&best);
        let mut original = State::new(recording.seed);
        for (tick, input) in recording.inputs().iter().enumerate() {
            assert_eq!(
                ghost.state(),
                Some(&original),
                "{} at tick {tick}",
                recording.name
            );
            step(&mut original, input);
            ghost.step();
        }
        assert!(ghost.finished());
        // The live run outlives it: the ghost stays gone.
        (0..600).for_each(|_| ghost.step());
        assert!(ghost.finished());
        assert_eq!(best.inputs().len(), recording.inputs().len());
        assert_eq!((ghost.state(), ghost.in_sight()), (None, None));
    }
}

#[test]
fn damaged_text_is_always_refused_and_never_a_panic() {
    let text = flight_of(&WILD_MORTAL).to_text();
    for cut in 0..text.len() {
        assert!(flight::read(&text[..cut]).is_err(), "cut to {cut} characters");
    }
    // Every character in turn becomes each of three others, then is left out,
    // then doubled.
    let mut dice = 0x2545_F491_u32;
    let mut roll = |limit: usize| {
        dice ^= dice << 13;
        dice ^= dice >> 17;
        dice ^= dice << 5;
        dice as usize % limit
    };
    let bytes = text.as_bytes();
    for place in 0..bytes.len() {
        for _ in 0..3 {
            let mut changed = bytes.to_vec();
            changed[place] = b' '
                + ((bytes[place] - b' ') as usize + 1 + roll(94)) as u8 % 95;
            let changed = String::from_utf8(changed).expect("still ASCII");
            assert!(
                flight::read(&changed).is_err(),
                "character {place} changed"
            );
        }
        let left_out = [&text[..place], &text[place + 1..]].concat();
        assert!(flight::read(&left_out).is_err(), "character {place} left out");
        let doubled = [&text[..=place], &text[place..]].concat();
        assert!(flight::read(&doubled).is_err(), "character {place} doubled");
    }
    for junk in [
        "",
        ".",
        ".......",
        "FLIGHT2",
        "FLIGHT2.......",
        "\u{1F426}",
        "FLIGHT2.1.1.0.1.R.\u{e9}.0",
    ] {
        assert!(flight::read(junk).is_err(), "{junk:?}");
    }
}
