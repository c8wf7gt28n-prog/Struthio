//! Who is where when a tick is over, on the tower as it is painted: in frame
//! pixels from its height 0.
use crate::art::riders::{Feathers, Livery};
use crate::gfx::Point;
use crate::sim::State;
use crate::sim::event::Event;
use crate::sim::rules::{BIRD, PIXEL};
use crate::sim::state::{Actor, Body, Class, PLAYER};
use crate::view::camera::{ACROSS, DOWN};

/// Someone who may lose feathers: where the middle of their bird is, and its
/// colours.
#[derive(Clone, Copy)]
pub struct Jouster {
    pub at: Point,
    pub feathers: Feathers,
}

impl Jouster {
    /// A rival of this class at a place of the world.
    pub fn rival(class: Class, x: i64, y: i64) -> Jouster {
        Jouster { at: middle_at(x, y), feathers: Livery::of(class).feathers() }
    }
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
    /// After a tick in which this happened. A bird that was struck down in it
    /// is where it was struck, though by now the rules have it where it will
    /// come back. The player's feathers are of these colours.
    pub fn of<'a>(
        state: &'a State,
        events: &[Event],
        plumage: Feathers,
    ) -> Cast<'a> {
        let struck = events.iter().find_map(|event| match *event {
            Event::PlayerDeath { x, y, .. } => Some((x, y)),
            _ => None,
        });
        let Body { x, y, .. } = state.player.body;
        let (x, y) = struck.unwrap_or((x, y));
        Cast {
            player: Jouster { at: middle_at(x, y), feathers: plumage },
            feet: feet_at(x, y),
            rivals: &state.actors,
        }
    }

    /// Whoever has this number, if they are still there. The gold ring may have
    /// struck down a rival later in the same tick.
    pub fn rider(&self, id: i64) -> Option<Jouster> {
        if id == PLAYER {
            return Some(self.player);
        }
        let rival = self.rivals.iter().find(|rival| rival.id == id)?;
        Some(Jouster::rival(rival.class, rival.body.x, rival.body.y))
    }

    /// Where the points stand that the player has won in this tick: overhead,
    /// and above every rival that was unseated, so that each blow can be seen.
    pub fn overhead(&self, events: &[Event]) -> Point {
        let unseated = events.iter().filter_map(|event| match *event {
            Event::JoustWin { x, y, .. } => Some(middle_at(x, y)[1]),
            _ => None,
        });
        let [x, y] = self.player.at;
        [x, unseated.fold(y, f32::min) - OVERHEAD]
    }
}

/// The middle of a bird that is at a place of the world.
pub fn middle_at(x: i64, y: i64) -> Point {
    let (across, down) = (BIRD.left + BIRD.right, BIRD.top + BIRD.bottom);
    painted_at(x + across * PIXEL / 2, y + down * PIXEL / 2)
}

/// Under its feet, a little above the ground.
pub fn feet_at(x: i64, y: i64) -> Point {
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
