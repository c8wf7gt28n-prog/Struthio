//! Four recorded flights, pose by pose: how every rider holds itself in every
//! picture, on a screen that shows each tick once and on one that does not.
//!
//! Nobody can read a fingerprint. These are here so that nobody changes how the
//! riders move without knowing it; whoever means to puts here what the test
//! then says.
use std::fmt::Write;
use struthio::art::riders::{Gait, Pose};
use struthio::fingerprint::fingerprint;
use struthio::sim::state::PLAYER;
use struthio::sim::{Event, Input, State, step};

/// The ticks from each picture to the next, over and over: every tick is shown,
/// or some are shown twice, some are skipped, and now and then the screen
/// stalls.
const STEADY: &[usize] = &[1];
const RAGGED: &[usize] = &[1, 1, 2, 1, 3, 6, 1, 0, 4, 9];

/// The fingerprint of a flight's poses: everybody's in every picture.
fn poses(
    seed: u32,
    shielded: bool,
    frames: &[u8],
    cadence: &[usize],
) -> String {
    let (mut state, mut gait) = (State::new(seed), Gait::default());
    let (mut next_picture, mut cadence) = (0, cadence.iter().cycle());
    let (mut clashed, mut poses) = (false, String::new());
    for (tick, byte) in frames.iter().enumerate() {
        if shielded {
            state.lives = state.lives.max(3);
            state.player.invulnerable = state.player.invulnerable.max(2);
        }
        let events = step(&mut state, &Input::from_byte(*byte));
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

macro_rules! flights {
    ($($name:ident: seed $seed:literal, shielded $shielded:literal,
       $recorded:expr;)+) => {$(
        #[test]
        fn $name() {
            let frames = include_bytes!(
                concat!("golden/", stringify!($name), ".frames")
            );
            let flown = [STEADY, RAGGED]
                .map(|cadence| poses($seed, $shielded, frames, cadence));
            assert_eq!(flown, $recorded);
        }
    )+};
}

flights! {
    climb: seed 11, shielded true,
        ["25cfbe33c136ee6f", "084a8bd137ce0ac7"];
    mortal: seed 77, shielded false,
        ["21c82404a4feea3e", "07b1b31be1df8b6c"];
    wild: seed 2024, shielded true,
        ["d4b789656c80b7f2", "074dc2f3ac78fcf7"];
    wild_mortal: seed 5, shielded false,
        ["cd8b6f55142d97da", "8e0f3c53c01d7b4d"];
}
