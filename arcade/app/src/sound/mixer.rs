//! The loudspeaker's end: every sound that is playing, and the music, added up.
use super::compressor::Compressor;
use super::music::Player;
use super::{Order, Place};
use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;
use std::sync::mpsc::Receiver;

/// Sounds that can play at once. One more cuts off the oldest.
const MOST_VOICES: usize = 32;

/// The game's sounds go through the compressor; the music does not. Nothing
/// here waits, and nothing asks for memory or gives it back once it plays: the
/// thread that calls `fill` has a few thousandths of a second.
pub struct Mixer {
    orders: Receiver<Order>,
    voices: Vec<Voice>,
    compressor: Compressor,
    music: Player,
    place: Arc<Place>,
}

impl Mixer {
    pub(super) fn new(orders: Receiver<Order>, place: Arc<Place>) -> Mixer {
        let voices = Vec::with_capacity(MOST_VOICES);
        Mixer {
            orders,
            voices,
            compressor: Compressor::new(),
            music: Player::new(),
            place,
        }
    }

    /// The next samples, `RATE` a second: left, right, left, right.
    pub fn fill(&mut self, samples: &mut [f32]) {
        while let Ok(order) = self.orders.try_recv() {
            self.obey(order);
        }
        self.place.set(self.music.place());
        for both in samples.as_chunks_mut::<2>().0 {
            *both = self.next();
        }
    }

    fn next(&mut self) -> [f32; 2] {
        let mut sounds = [0.0; 2];
        self.voices.retain_mut(|voice| match voice.next() {
            Some([left, right]) => {
                sounds[0] += left;
                sounds[1] += right;
                true
            }
            None => false,
        });
        let (sounds, music) = (self.compressor.next(sounds), self.music.next());
        [0, 1].map(|side| (sounds[side] + music[side]).clamp(-1.0, 1.0))
    }

    fn obey(&mut self, order: Order) {
        match order {
            Order::Music(music) => self.music.set(music),
            Order::Play { samples, speed, gain, pan } => {
                if self.voices.len() == MOST_VOICES {
                    self.voices.remove(0);
                }
                // As loud in the middle as at either side.
                let (right, left) =
                    ((pan.clamp(-1.0, 1.0) + 1.0) / 2.0 * FRAC_PI_2).sin_cos();
                self.voices.push(Voice {
                    samples,
                    place: 0.0,
                    speed,
                    sides: [left * gain, right * gain],
                });
            }
        }
    }
}

/// A sound that is playing.
struct Voice {
    samples: Arc<[f32]>,
    place: f64,
    speed: f64,
    /// How loud it is on the left and on the right.
    sides: [f32; 2],
}

impl Voice {
    fn next(&mut self) -> Option<[f32; 2]> {
        let before = self.place as usize;
        let one = *self.samples.get(before)?;
        let next = self.samples.get(before + 1).copied().unwrap_or(0.0);
        let sample = one + (next - one) * self.place.fract() as f32;
        self.place += self.speed;
        Some(self.sides.map(|side| side * sample))
    }
}
