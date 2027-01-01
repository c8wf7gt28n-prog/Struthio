//! Everything heard: the game's sounds and its music, mixed into one stream of
//! samples.
//!
//! There are two ends. `Sound` is the game's: it learns the sounds, passes on
//! what is to be played, and knows where the music is. `Mixer` is the
//! loudspeaker's: a thread that must never wait asks it for the next samples.
//! Orders go from one to the other, and nothing else is shared but the time.
//!
//! ```
//! use struthio_app::sound::{Sound, RATE};
//!
//! let (mut sound, mut mixer) = Sound::new();
//! sound.learn(7, RATE, vec![0.5; 480]);
//! sound.play(7, 1.0, 0.0, 1.0);
//!
//! let mut samples = [0.0; 2048]; // left, right, left, right
//! mixer.fill(&mut samples);
//! assert!(samples.iter().any(|sample| *sample != 0.0));
//! ```
mod compressor;
mod mixer;
mod music;
mod resampler;

pub use mixer::Mixer;

use std::collections::HashMap;
use std::sync::atomic::{AtomicI64, Ordering};
use std::sync::mpsc::{SyncSender, sync_channel};
use std::sync::{Arc, OnceLock};
use std::time::Instant;
use struthio::host::Music;

/// Samples a second, of each side. The game makes its sounds at this rate, and
/// nearly every phone plays at it.
pub const RATE: u32 = struthio::audio::SAMPLE_RATE;

/// Orders that can wait for the loudspeaker. Were there ever more, the latest
/// would go unheard.
const MOST_ORDERS: usize = 64;

/// What the game's end tells the loudspeaker's.
enum Order {
    Play { samples: Arc<[f32]>, speed: f64, gain: f32, pan: f32 },
    Music(Music),
}

/// The game's end.
pub struct Sound {
    learnt: HashMap<u16, (u32, Arc<[f32]>)>,
    orders: SyncSender<Order>,
    place: Arc<Place>,
    music: Option<Music>,
    gives_way: bool,
}

impl Sound {
    pub fn new() -> (Sound, Mixer) {
        let (orders, taken) = sync_channel(MOST_ORDERS);
        let place = Arc::new(Place::default());
        let mixer = Mixer::new(taken, place.clone());
        (
            Sound {
                learnt: HashMap::new(),
                orders,
                place,
                music: None,
                gives_way: false,
            },
            mixer,
        )
    }

    /// Keeps a sound, `rate` samples a second, for `play`.
    pub fn learn(&mut self, id: u16, rate: u32, samples: Vec<f32>) {
        self.learnt.insert(id, (rate, samples.into()));
    }

    pub fn play(&self, id: u16, gain: f32, pan: f32, pitch: f32) {
        if let Some((rate, samples)) = self.learnt.get(&id) {
            let speed = f64::from(pitch) * f64::from(*rate) / f64::from(RATE);
            self.order(Order::Play {
                samples: samples.clone(),
                speed,
                gain,
                pan,
            });
        }
    }

    /// How the music is to sound from now on.
    pub fn music(&mut self, wanted: Music) {
        self.music = Some(wanted);
        self.order(Order::Music(Music {
            playing: wanted.playing && !self.gives_way,
            ..wanted
        }));
    }

    /// Whether the player listens to music of their own. The game's is not
    /// played over it.
    pub fn give_way(&mut self, to_theirs: bool) {
        self.gives_way = to_theirs;
        if let Some(wanted) = self.music {
            self.music(wanted);
        }
    }

    /// Milliseconds from the start of the music to where it is now, while it
    /// plays.
    pub fn music_at(&self) -> Option<f64> {
        self.place.now()
    }

    fn order(&self, order: Order) {
        // The loudspeaker may be gone or far behind: the game goes on without
        // it.
        let _ = self.orders.try_send(order);
    }
}

/// Where the music is, as both ends know it: when its first sample was played,
/// or would have been.
struct Place(AtomicI64);

impl Default for Place {
    fn default() -> Place {
        Place(AtomicI64::new(Place::NOWHERE))
    }
}

impl Place {
    const NOWHERE: i64 = i64::MAX;

    fn nanoseconds() -> i64 {
        static START: OnceLock<Instant> = OnceLock::new();
        START.get_or_init(Instant::now).elapsed().as_nanos() as i64
    }

    /// The music is at this sample now; or it is not playing.
    fn set(&self, sample: Option<u64>) {
        let began = |sample: u64| {
            Place::nanoseconds()
                - (sample * 1_000_000_000 / u64::from(RATE)) as i64
        };
        self.0.store(sample.map_or(Place::NOWHERE, began), Ordering::Relaxed);
    }

    fn now(&self) -> Option<f64> {
        let began = self.0.load(Ordering::Relaxed);
        (began != Place::NOWHERE)
            .then(|| (Place::nanoseconds() - began) as f64 / 1e6)
    }
}

/// A gain in decibels, and back.
fn decibels(gain: f32) -> f32 {
    20.0 * gain.log10()
}

fn from_decibels(decibels: f32) -> f32 {
    10.0_f32.powf(decibels / 20.0)
}
