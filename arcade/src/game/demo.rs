//! The demonstration: the cabinet playing to an empty room. A pilot flies a run
//! of its own, the wings on the deck move under its thumbs, and a line of
//! advice at a time says what there is to learn from watching.
use crate::input::Device;
use crate::pilot::{Pilot, Skill};
use crate::sim::state::{Flap, Side};
use crate::sim::{Input, State};

/// A demonstration ends with the first round, or after this long, and each
/// piece of advice stays this long.
const LONGEST_TICKS: usize = 80 * 60;
const TIP_TICKS: usize = 6 * 60;
/// A beat of the wings holds them down for this long, as a thumb does.
const PRESS_TICKS: u32 = 7;

const TIPS_FOR_THUMBS: [&str; 8] = [
    "TAP A SIDE TO FLAP THAT WAY",
    "BOTH WINGS LIFT YOU STRAIGHT UP",
    "FIND THE SIX RINGS",
    "THE HIGHER LANCE WINS THE JOUST",
    "RISE UPRIGHT AND YOU ALWAYS WIN",
    "FLICK A WING DOWN TO DART",
    "CATCH THE EGGS BEFORE THEY HATCH",
    "LAND TO REST YOUR WINGS",
];

const TIPS_FOR_KEYS: [&str; 8] = [
    "LEFT AND RIGHT FLAP THAT WAY",
    "UP LIFTS YOU STRAIGHT UP",
    "FIND THE SIX RINGS",
    "THE HIGHER LANCE WINS THE JOUST",
    "RISE UPRIGHT AND YOU ALWAYS WIN",
    "DOWN AND A SIDE DARTS THAT WAY",
    "CATCH THE EGGS BEFORE THEY HATCH",
    "LAND TO REST YOUR WINGS",
];

/// Once the gold ring is open nothing else is worth saying.
const TIP_FOR_GOLD: &str = "THE GOLD RING ENDS THE ROUND";

pub struct Demo {
    pilot: Pilot,
    ticks: usize,
    /// Ticks for which the left and the right wing stay down yet, and for which
    /// that is a dart.
    held: [u32; 2],
    dart: u32,
}

impl Demo {
    pub fn new(seed: u32) -> Demo {
        Demo {
            pilot: Pilot::new(Skill::Expert, seed),
            ticks: 0,
            held: [0; 2],
            dart: 0,
        }
    }

    /// The pilot's input for the tick about to be flown from `state`.
    pub fn fly(&mut self, state: &State) -> Input {
        let input = self.pilot.fly(state);
        self.ticks += 1;
        for (side, held) in
            [Side::Left, Side::Right].into_iter().zip(&mut self.held)
        {
            press(held, uses(&input, side));
        }
        press(&mut self.dart, input.dart.is_some());
        input
    }

    /// Whether the demonstration has shown a round of the run it flies, which
    /// is at `state`, or taken too long.
    pub fn over(&self, state: &State) -> bool {
        state.climb.round > 1 || self.ticks >= LONGEST_TICKS
    }

    /// Whether the left and the right wing are down.
    pub fn wings_held(&self) -> [bool; 2] {
        self.held.map(|ticks| ticks > 0)
    }

    pub fn darting(&self) -> bool {
        self.dart > 0
    }

    /// The advice of this moment, for whoever would play with that device.
    pub fn tip(&self, state: &State, device: Device) -> &'static str {
        let tips = if device == Device::Touch {
            &TIPS_FOR_THUMBS
        } else {
            &TIPS_FOR_KEYS
        };
        if state.climb.gold_open() {
            TIP_FOR_GOLD
        } else {
            tips[self.ticks / TIP_TICKS % tips.len()]
        }
    }
}

fn press(held: &mut u32, pressed: bool) {
    *held = if pressed { PRESS_TICKS } else { held.saturating_sub(1) };
}

/// Whether a thumb is on the wing of that side for this input: to steer, to
/// beat it, or to dart.
fn uses(input: &Input, side: Side) -> bool {
    let steers = if side == Side::Left { input.left } else { input.right };
    let beats = match input.flap {
        Some(Flap::Straight) => true,
        Some(Flap::Left) => side == Side::Left,
        Some(Flap::Right) => side == Side::Right,
        Some(Flap::Plain) | None => false,
    };
    steers || beats || input.dart == Some(side)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::words;
    use crate::sim::step;

    #[test]
    fn every_tip_fits_across_the_playfield() {
        for tip in
            TIPS_FOR_THUMBS.iter().chain(&TIPS_FOR_KEYS).chain([&TIP_FOR_GOLD])
        {
            assert!(words::fit_a_line(tip), "{tip:?}");
        }
    }

    #[test]
    fn a_demonstration_shows_both_wings_at_work_and_a_whole_round() {
        let (mut state, mut demo) = (State::new(11), Demo::new(11));
        let (mut wings, mut tips) = (Vec::new(), Vec::new());
        while !demo.over(&state) {
            let input = demo.fly(&state);
            step(&mut state, &input);
            wings.push(demo.wings_held());
            tips.push(demo.tip(&state, Device::Touch));
        }
        assert_eq!(state.climb.round, 2, "it ends as the next round begins");
        for hands in
            [[true, false], [false, true], [true, true], [false, false]]
        {
            assert!(wings.contains(&hands), "never seen: {hands:?}");
        }
        tips.dedup();
        assert_eq!(tips[..4], TIPS_FOR_THUMBS[..4]);
        assert!(tips.contains(&TIP_FOR_GOLD));
    }

    #[test]
    fn a_demonstration_that_goes_nowhere_ends_too() {
        let (state, mut demo) = (State::new(11), Demo::new(11));
        let ticks = (0..)
            .take_while(|_| (demo.fly(&state), !demo.over(&state)).1)
            .count();
        assert_eq!(ticks + 1, LONGEST_TICKS);
    }

    #[test]
    fn a_press_lasts_as_long_as_a_thumb_does() {
        let mut held = 0;
        press(&mut held, true);
        let ticks = 1
            + (0..100)
                .take_while(|_| (press(&mut held, false), held > 0).1)
                .count();
        assert_eq!(ticks, PRESS_TICKS as usize);
    }
}
