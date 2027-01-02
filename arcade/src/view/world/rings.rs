//! The rings there to be taken, each in its light, and those just taken, flying
//! apart.
use super::*;
use crate::view::camera::column;

/// The light around a ring...
const RING_CYAN: u32 = 0x1488F0;
const RING_GOLD: u32 = 0xF08018;
/// ...how far it reaches, in frame pixels...
pub(super) const RING_LIGHT_REACH: usize = 104;
/// ...and how bright it is, of 255: at rest, and what a beat adds.
const RING_LIGHT: f32 = 100.0;
const RING_LIGHT_ON_THE_BEAT: f32 = 90.0;

/// The six rings of a round do not turn in step: each is drawn with its tick
/// this many ticks ahead of the ring before it.
const STAGGER_TICKS: i64 = 9;

/// A ring just taken, flying apart.
pub(super) struct Burst {
    kind: RingKind,
    /// The ring's place in the world, in pixels.
    at: [i64; 2],
    born: f64,
}

impl World {
    /// A ring is taken.
    pub(super) fn burst(&mut self, kind: RingKind, at: [i64; 2]) {
        self.past.bursts.push(Burst { kind, at, born: self.age });
    }

    pub(super) fn draw_rings(
        &self,
        frame: &mut Surface,
        state: &State,
        shot: &Shot,
    ) {
        let bright = RING_LIGHT + RING_LIGHT_ON_THE_BEAT * shot.beat;
        let mut hang = |kind, at, clock, age| {
            let centre = on_the_frame(at, shot);
            let light = match kind {
                RingKind::Cyan => RING_CYAN,
                RingKind::Gold => RING_GOLD,
            };
            let light = Stamp::LIGHT.tinted(light, bright as u32);
            frame.stamp_centred(&self.ring_light, centre, light);
            for picture in self.rings.of(kind).live(centre, clock, age) {
                picture.draw(frame);
            }
        };
        for (ring, &at) in state.rules().rings.iter().enumerate() {
            if !state.climb.has_ring(ring) {
                let clock = state.tick + STAGGER_TICKS * ring as i64;
                let age = self.ticks_since(self.past.rings_born);
                hang(RingKind::Cyan, at, clock, age);
            }
        }
        if state.climb.gold_open() {
            // A ring whose arrival nobody saw (a replay, a run continued) is
            // simply there.
            let born = self.past.gold_born;
            let age = born.map_or(-1, |born| self.ticks_since(born));
            hang(RingKind::Gold, GOLD_RING, state.tick, age);
        }
        for Burst { kind, at, born } in &self.past.bursts {
            let centre = on_the_frame(*at, shot);
            let age = self.ticks_since(*born);
            for picture in self.rings.of(*kind).burst(centre, age) {
                picture.draw(frame);
            }
        }
    }
}

/// Where on the frame the centre of a ring is that hangs at a pixel of the
/// world.
fn on_the_frame([x, y]: [i64; 2], shot: &Shot) -> (i32, i32) {
    (column(x * PIXEL) as i32, shot.row(y * PIXEL))
}
