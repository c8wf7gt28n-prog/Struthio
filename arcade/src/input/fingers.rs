//! Fingers on the frame. In flight a finger on a wing pad beats that wing and
//! holds it, and a flick downwards is a dart. On a menu a finger taps.
use super::wing_pads::Flick;
use super::wings::Wings;
use super::{Controls, Device, Mode, Move};
use crate::host::Phase;

/// A finger that is down, and what it is there for.
pub enum Finger {
    /// It landed on a wing in flight, or on both.
    Flapping {
        /// The wings it holds, until the controls let go: a bird may die under
        /// a finger. A flick of the same finger still darts.
        holds: Option<Wings>,
        flick: Flick,
        darted: bool,
    },
    /// It landed on a menu.
    Pointing { landed: [f32; 2] },
}

impl Finger {
    /// The wings it holds.
    pub fn held(&self) -> Option<Wings> {
        match self {
            Finger::Flapping { holds, .. } => *holds,
            Finger::Pointing { .. } => None,
        }
    }
}

/// A finger that lifts within this many frame pixels of where it landed has
/// tapped; one that travelled further was doing something else.
const TAP_SLOP_PIXELS: f32 = 30.0;

impl Controls {
    /// A finger landed, moved or went, at a place in frame pixels.
    pub(super) fn touch(&mut self, id: u32, phase: Phase, at: [f32; 2]) {
        match phase {
            Phase::Down => {
                // Its last lift may have gone unheard.
                self.take_away(id);
                self.land(id, at);
            }
            Phase::Move => self.watch_for_dart(id, at),
            Phase::Up => {
                self.watch_for_dart(id, at);
                self.lift(id, at);
            }
            Phase::Cancel => self.take_away(id),
        }
    }

    fn land(&mut self, id: u32, at: [f32; 2]) {
        self.device = Device::Touch;
        let finger = match self.mode {
            Mode::Menu => Finger::Pointing { landed: at },
            Mode::Flying => {
                let Some(wings) = self.wing_pads.wings_at(at) else { return };
                self.press(wings);
                let flick = self.wing_pads.flick_from(wings, at);
                Finger::Flapping { holds: Some(wings), flick, darted: false }
            }
        };
        self.fingers.insert(id, finger);
    }

    /// Each finger darts at most once. If no more darts can wait, it may try
    /// again as it moves on.
    fn watch_for_dart(&mut self, id: u32, at: [f32; 2]) {
        let Some(Finger::Flapping { flick, darted, .. }) =
            self.fingers.get_mut(&id)
        else {
            return;
        };
        if !*darted && let Some(dart) = flick.dart(at) {
            *darted = self.beats.dart(dart);
        }
    }

    /// A finger that lifts from a menu may have tapped it.
    fn lift(&mut self, id: u32, at: [f32; 2]) {
        if let Some(Finger::Pointing { landed: [x, y] }) =
            self.fingers.remove(&id)
            && (at[0] - x).hypot(at[1] - y) <= TAP_SLOP_PIXELS
        {
            self.say(Move::Tap { x, y });
        }
    }

    /// The host has taken a finger for itself: whatever it was about to do, it
    /// does not do it now.
    fn take_away(&mut self, id: u32) {
        self.fingers.remove(&id);
    }
}
