//! Fingers on the frame. In flight a finger on a wing pad beats that wing and
//! holds it, and a flick downwards is a dart. On a menu a finger taps.
//!
//! The old game moved its menus by the wing pads too, and a finger on a wing
//! still does where a menu finds the pads within reach.
use super::wing_pads::Flick;
use super::wings::Wings;
use super::{Controls, Device, Mode, Move};
use crate::host::Phase;
use crate::sim::state::Side;

/// A finger that is down, and what it is there for.
#[derive(PartialEq)]
pub enum Finger {
    /// It landed on a wing in flight, or on both.
    Flapping {
        /// The wings it holds, until the controls let go: a bird may die under
        /// a finger. A flick of the same finger still darts.
        holds: Option<Wings>,
        flick: Flick,
        darted: bool,
    },
    /// It landed on a menu's wings, and moves the menu when it lifts. If the
    /// bird flies by then, it only lights the wings under it.
    Choosing { wings: Wings },
    /// It landed on a menu away from the wings.
    Pointing { landed: [f32; 2] },
}

impl Finger {
    /// The wings it holds.
    pub fn held(&self) -> Option<Wings> {
        match self {
            Finger::Flapping { holds, .. } => *holds,
            _ => None,
        }
    }

    /// The wings it lights.
    pub fn lit(&self) -> Option<Wings> {
        match self {
            Finger::Choosing { wings } => Some(*wings),
            _ => self.held(),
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
        let finger = match (self.mode, self.wing_pads.wings_at(at)) {
            (Mode::Flying, Some(wings)) => {
                self.press(wings);
                let flick = self.wing_pads.flick_from(wings, at);
                Finger::Flapping { holds: Some(wings), flick, darted: false }
            }
            (Mode::Flying, None) => return,
            (Mode::Menu, Some(wings)) => {
                self.choose(wings);
                Finger::Choosing { wings }
            }
            (Mode::Menu, None) => Finger::Pointing { landed: at },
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

    /// A lift means something only on a menu.
    fn lift(&mut self, id: u32, at: [f32; 2]) {
        let Some(finger) = self.fingers.remove(&id) else { return };
        match (self.mode, finger) {
            (Mode::Menu, Finger::Choosing { wings: Wings::One(side) }) => {
                let left = side == Side::Left;
                if !self.menu_answered {
                    self.say(if left { Move::Left } else { Move::Right });
                }
                // Once the last has lifted, the menu can be answered anew.
                self.menu_answered &= self.anybody_chooses();
            }
            (Mode::Menu, Finger::Pointing { landed: [x, y] })
                if (at[0] - x).hypot(at[1] - y) <= TAP_SLOP_PIXELS =>
            {
                self.say(Move::Tap { x, y });
            }
            _ => {}
        }
    }

    /// The host has taken a finger for itself: whatever it was about to do on
    /// a menu, neither it nor the one beside it does it now.
    fn take_away(&mut self, id: u32) {
        if let Some(Finger::Choosing { wings: Wings::One(_) }) =
            self.fingers.remove(&id)
        {
            self.menu_answered = self.anybody_chooses();
        }
    }

    /// A finger comes down on a menu's wings: with both of them down, the menu
    /// is answered.
    fn choose(&mut self, wings: Wings) {
        match wings {
            Wings::Both => self.say(Move::Accept),
            Wings::One(side) => {
                if self.chooses(side.other()) && !self.menu_answered {
                    self.menu_answered = true;
                    self.say(Move::Accept);
                }
            }
        }
    }

    fn chooses(&self, side: Side) -> bool {
        let choosing = Finger::Choosing { wings: Wings::One(side) };
        self.fingers.values().any(|finger| *finger == choosing)
    }

    fn anybody_chooses(&self) -> bool {
        self.chooses(Side::Left) || self.chooses(Side::Right)
    }
}
