//! Four recorded flights, pose by pose: how every rider holds itself in every
//! picture, on a screen that shows each tick once and on one that does not.
//!
//! Nobody can read a fingerprint. These are on record so that nobody changes
//! how the riders move without knowing it.
mod record;

use record::{CLIMB, MORTAL, Recording, WILD, WILD_MORTAL};
use std::fmt::Write;
use struthio::art::riders::{Gait, Pose};
use struthio::fingerprint::fingerprint;
use struthio::sim::state::PLAYER;
use struthio::sim::{Event, State, step};

/// The ticks from each picture to the next, over and over: every tick is shown,
/// or some are shown twice, some are skipped, and now and then the screen
/// stalls.
const STEADY: &[usize] = &[1];
const RAGGED: &[usize] = &[1, 1, 2, 1, 3, 6, 1, 0, 4, 9];

#[test]
fn every_rider_moves_as_it_did() {
    let mut prints = String::new();
    for flight in [CLIMB, MORTAL, WILD, WILD_MORTAL] {
        for (screen, cadence) in [("steady", STEADY), ("ragged", RAGGED)] {
            let print = poses(&flight, cadence);
            prints += &format!("{print} {}, {screen}\n", flight.name);
        }
    }
    record::hold("riders.txt", &prints);
}

/// The fingerprint of a flight's poses: everybody's in every picture.
fn poses(flight: &Recording, cadence: &[usize]) -> String {
    let (mut state, mut gait) = (State::new(flight.seed), Gait::default());
    let (mut next_picture, mut cadence) = (0, cadence.iter().cycle());
    let (mut clashed, mut poses) = (false, String::new());
    for (tick, input) in flight.inputs().iter().enumerate() {
        flight.prepare(&mut state);
        let events = step(&mut state, input);
        clashed |= events
            .iter()
            .any(|event| matches!(event, Event::JoustClash { a: PLAYER, .. }));
        while next_picture <= tick {
            gait.watch(&state, std::mem::take(&mut clashed));
            let rivals = state.actors.iter().map(|actor| actor.id);
            for id in std::iter::once(PLAYER).chain(rivals) {
                if let Some(Pose { action, step }) = gait.pose(id) {
                    writeln!(poses, "{id} {action:?} {step}").unwrap();
                }
            }
            next_picture += cadence.next().unwrap();
        }
    }
    fingerprint(poses.as_bytes())[..16].to_string()
}
