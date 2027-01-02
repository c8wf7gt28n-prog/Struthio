//! Who is where when a tick is over, on the tower as it is painted: in frame
//! pixels from its height 0.
use crate::art::riders::{Feathers, Livery};
use crate::gfx::Point;
use crate::sim::State;
use crate::sim::event::Event;
use crate::sim::rules::{BIRD, PIXEL};
use crate::sim::state::Actor;
use crate::view::camera::{ACROSS, DOWN};

/// Someone who may lose feathers: where the middle of their bird is, and its
/// colours.
#[derive(Clone, Copy)]
pub struct Jouster {
    pub at: Point,
    pub feathers: Feathers,
}

pub struct Cast<'a> {
    pub player: Jouster,
    /// The place under the player's bird.
    pub feet: Point,
    rivals: &'a [Actor],
}

/// Points stand this far above the middle of a bird, in frame pixels.
const OVERHEAD: f32 = 48.0;

impl Cast<'_> {
    /// The player's bird is in feathers of these colours.
    pub fn of(state: &State, plumage: Feathers) -> Cast<'_> {
        let bird = &state.player.body;
        let at = middle_at(bird.x, bird.y);
        Cast {
            player: Jouster { at, feathers: plumage },
            feet: feet_at(bird.x, bird.y),
            rivals: &state.actors,
        }
    }

    /// The rival with this number; or the player, whose number no rival has. (A
    /// rival that the gold ring took in the same tick is gone: it is as if it
    /// were where the player is.)
    pub fn rider(&self, id: i64) -> Jouster {
        let rival = self.rivals.iter().find(|rival| rival.id == id);
        rival.map_or(self.player, |rival| Jouster {
            at: middle_at(rival.body.x, rival.body.y),
            feathers: Livery::of(rival.class).feathers(),
        })
    }

    /// Where the points stand that the player has won in this tick: overhead.
    /// If a rival was unseated they stand above both, so that the blow can be
    /// seen.
    pub fn overhead(&self, events: &[Event]) -> Point {
        let unseated = events.iter().find_map(|event| match event {
            Event::JoustWin { rival, .. } => Some(self.rider(*rival)),
            _ => None,
        });
        let [x, y] = self.player.at;
        let highest = unseated.map_or(y, |rival| y.min(rival.at[1]));
        [x, highest - OVERHEAD]
    }
}

/// The middle of a bird that is at a place of the world.
pub fn middle_at(x: i64, y: i64) -> Point {
    let (across, down) = (BIRD.left + BIRD.right, BIRD.top + BIRD.bottom);
    painted_at(x + across * PIXEL / 2, y + down * PIXEL / 2)
}

/// Under its feet, a little above the ground.
fn feet_at(x: i64, y: i64) -> Point {
    let across = BIRD.left + BIRD.right;
    painted_at(x + across * PIXEL / 2, y + (BIRD.bottom - 1) * PIXEL)
}

/// The middle of a ring that hangs at a pixel of the rules.
pub fn ring_at([x, y]: [i64; 2]) -> Point {
    painted_at(x * PIXEL, y * PIXEL)
}

fn painted_at(x: i64, y: i64) -> Point {
    [x * ACROSS, y * DOWN].map(|at| at as f32 / PIXEL as f32)
}
