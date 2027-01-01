//! Everything heard: the game's sounds and its music, mixed into one stream of
//! samples.
//!
//! There are two ends. `Jukebox` is the game's: it learns the sounds, passes on
//! what is to be played, and knows where the music is. `Mixer` is the
//! loudspeaker's: a thread that must never wait asks it for the next samples.
//! Commands go from one to the other, and nothing else is shared but a
//! stopwatch.
//!
//! | file         | what it is                                                 |
//! |--------------|------------------------------------------------------------|
//! | `jukebox`    | the game's end                                             |
//! | `mixer`      | the loudspeaker's end: all that is playing, added up       |
//! | `stopwatch`  | where the music is, for both ends                          |
//! | `compressor` | holds the loud moments back                                |
//! | `music`      | the recording, round and round, as loud and bright as asked |
//! | `resampler`  | from the recording's sample rate to the loudspeaker's      |
//! | `low_pass`   | the filter that muffles the music                          |
//!
//! ```
//! use struthio::audio::SAMPLE_RATE;
//! use struthio_app::sound::Jukebox;
//!
//! let (mut jukebox, mut mixer) = Jukebox::new();
//! jukebox.learn(7, SAMPLE_RATE, vec![0.5; 480]);
//! jukebox.play(7, 1.0, 0.0, 1.0);
//!
//! let mut samples = [0.0; 2048]; // left, right, left, right
//! mixer.fill(&mut samples);
//! assert!(samples.iter().any(|sample| *sample != 0.0));
//! ```
mod compressor;
mod jukebox;
mod low_pass;
mod mixer;
mod music;
mod resampler;
mod stopwatch;

pub use jukebox::Jukebox;
pub use mixer::Mixer;

use struthio::audio::SAMPLE_RATE;

/// How many samples a time is, on each side.
fn samples(seconds: f32) -> f32 {
    seconds * SAMPLE_RATE as f32
}

/// A gain in decibels.
fn decibels(gain: f32) -> f32 {
    20.0 * gain.log10()
}

/// And back.
fn from_decibels(decibels: f32) -> f32 {
    10.0_f32.powf(decibels / 20.0)
}
