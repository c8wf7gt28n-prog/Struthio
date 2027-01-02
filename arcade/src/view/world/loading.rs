//! The art of the world made ready, a piece at a time.
use super::player::HALO_REACH;
use super::rings::RING_LIGHT_REACH;
use super::{Past, World};
use crate::art::islands::Islands;
use crate::art::props::Props;
use crate::art::riders::{PLAYERS_OWN, Riders};
use crate::art::rings::Rings;
use crate::gfx::soft_light;
use crate::view::backdrop::{Backdrop, Rear};

/// How long each piece takes to load, in parts of the whole: the night and the
/// moon, the pillars before them, the islands, the riders, and the small
/// things.
const PIECES: [u8; 5] = [13, 7, 6, 3, 3];

/// The art being made ready, a piece at a time, so that a loading screen can
/// show how far it has got.
#[derive(Default)]
pub struct Loading {
    /// How many pieces are loaded.
    loaded: usize,
    rear: Option<Rear>,
    backdrop: Option<Backdrop>,
    islands: Option<Islands>,
    riders: Option<Riders>,
    props: Option<Props>,
    rings: Option<Rings>,
}

impl Loading {
    /// Loads the next piece. Each takes a moment: call it once a frame.
    pub fn step(&mut self) {
        match self.loaded {
            0 => self.rear = Some(Rear::load()),
            1 => self.backdrop = self.rear.take().map(Rear::with_pillars),
            2 => self.islands = Some(Islands::load()),
            3 => self.riders = Some(Riders::load()),
            4 => {
                self.props = Some(Props::load());
                self.rings = Some(Rings::load());
            }
            _ => return,
        }
        self.loaded += 1;
    }

    /// How much of the work is done, from 0 to 1 once every piece is loaded.
    pub fn progress(&self) -> f32 {
        let parts = |pieces: &[u8]| f32::from(pieces.iter().sum::<u8>());
        parts(&PIECES[..self.loaded]) / parts(&PIECES)
    }

    /// The world, once every piece is loaded.
    pub fn finish(&mut self) -> Option<World> {
        if self.loaded < PIECES.len() {
            return None;
        }
        Some(World {
            backdrop: self.backdrop.take()?,
            islands: self.islands.take()?,
            riders: self.riders.take()?,
            props: self.props.take()?,
            rings: self.rings.take()?,
            ring_light: soft_light(RING_LIGHT_REACH),
            halo: soft_light(HALO_REACH),
            plumage: PLAYERS_OWN,
            age: 0.0,
            pace: 1.0,
            moon_turn: 0.0,
            past: Past::default(),
        })
    }
}

impl World {
    /// Loads every piece at once, when nobody waits to see how far it has got.
    pub fn load() -> World {
        let mut loading = Loading::default();
        loop {
            match loading.finish() {
                Some(world) => return world,
                None => loading.step(),
            }
        }
    }
}
