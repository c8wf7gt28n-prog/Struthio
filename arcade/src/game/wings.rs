//! The wings under the player's thumbs and keys, until the full controls
//! arrive: which are held, and the beats that are waiting to be flown.
use crate::host::{Phase, Signal, Tool};
use crate::sim::Input;
use crate::sim::state::Flap;
use crate::ui::Layout;
use std::collections::VecDeque;

/// Beats wait in line this deep at most; the rest are dropped.
const MOST_WAITING: usize = 4;
const LEFT: usize = 0;
const RIGHT: usize = 1;

#[derive(Default)]
pub struct Wings {
    keys: [bool; 2],
    /// Each finger that is down, and the wing it is on.
    fingers: Vec<(u32, usize)>,
    waiting: VecDeque<Flap>,
    touched: bool,
}

impl Wings {
    /// Takes a key or a pointer signal; anything else is ignored.
    pub fn hear(&mut self, signal: &Signal, layout: &Layout) {
        match signal {
            Signal::Key { code, down: true, repeat: false } => match code.as_str() {
                "ArrowLeft" | "KeyA" => self.press_key(LEFT),
                "ArrowRight" | "KeyD" => self.press_key(RIGHT),
                "ArrowUp" | "KeyW" | "Space" | "Enter" => self.queue(Flap::Straight),
                _ => {}
            },
            Signal::Key { code, down: false, .. } => match code.as_str() {
                "ArrowLeft" | "KeyA" => self.keys[LEFT] = false,
                "ArrowRight" | "KeyD" => self.keys[RIGHT] = false,
                _ => {}
            },
            Signal::Pointer { id, phase: Phase::Down, tool, x, .. } => {
                self.touched |= *tool == Tool::Finger;
                let wing =
                    if *x < (layout.wings[LEFT].right() + layout.wings[RIGHT].x) as f32 / 2.0 { LEFT } else { RIGHT };
                self.press(wing);
                self.fingers.push((*id, wing));
            }
            Signal::Pointer { id, phase: Phase::Up | Phase::Cancel, .. } => {
                self.fingers.retain(|(finger, _)| finger != id)
            }
            _ => {}
        }
    }

    /// Every wing is released and nothing waits: the game lost the player's attention.
    pub fn let_go(&mut self) {
        *self = Wings { touched: self.touched, ..Wings::default() };
    }

    /// The input for the next tick.
    pub fn beat(&mut self) -> Input {
        let flap = self.waiting.pop_front();
        let [left, right] = self.held();
        Input { left, right, flap, chord: flap == Some(Flap::Straight), dart: None }
    }

    /// Whether the left and the right wing are held now.
    pub fn held(&self) -> [bool; 2] {
        [LEFT, RIGHT].map(|wing| self.keys[wing] || self.fingers.iter().any(|(_, on)| *on == wing))
    }

    /// A finger has played: the wings are worth drawing.
    pub fn touched(&self) -> bool {
        self.touched
    }

    fn press_key(&mut self, wing: usize) {
        self.press(wing);
        self.keys[wing] = true;
    }

    /// One wing alone flaps to its side; with the other already held, both beat straight up.
    fn press(&mut self, wing: usize) {
        let other_held = self.held()[1 - wing];
        self.queue(match (other_held, wing) {
            (true, _) => Flap::Straight,
            (false, LEFT) => Flap::Left,
            (false, _) => Flap::Right,
        });
    }

    fn queue(&mut self, flap: Flap) {
        if self.waiting.len() < MOST_WAITING {
            self.waiting.push_back(flap);
        }
    }
}
