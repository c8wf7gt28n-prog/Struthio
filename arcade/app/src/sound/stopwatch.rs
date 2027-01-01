//! A stopwatch that both ends can see. The loudspeaker's sets it by the music
//! it plays, and the game's reads it.
use std::sync::OnceLock;
use std::sync::atomic::{AtomicI64, Ordering};
use std::time::Instant;
use struthio::audio::SAMPLE_RATE;

/// When the first sample of the music was played, or would have been, in
/// nanoseconds on the app's clock.
pub(super) struct Stopwatch(AtomicI64);

impl Stopwatch {
    /// Stands for no time at all: no music plays.
    const STOPPED: i64 = i64::MAX;

    pub fn new() -> Stopwatch {
        Stopwatch(AtomicI64::new(Stopwatch::STOPPED))
    }

    /// The music is so many samples from its start now; or it is not playing.
    pub fn set(&self, samples: Option<u64>) {
        let started = samples.map_or(Stopwatch::STOPPED, |samples| {
            let played = samples * 1_000_000_000 / u64::from(SAMPLE_RATE);
            nanoseconds() - played as i64
        });
        self.0.store(started, Ordering::Relaxed);
    }

    /// Milliseconds since the first sample of the music, while it plays.
    pub fn milliseconds(&self) -> Option<f64> {
        let started = self.0.load(Ordering::Relaxed);
        (started != Stopwatch::STOPPED)
            .then(|| (nanoseconds() - started) as f64 / 1e6)
    }
}

/// The app's clock: nanoseconds since it was first asked.
fn nanoseconds() -> i64 {
    static START: OnceLock<Instant> = OnceLock::new();
    START.get_or_init(Instant::now).elapsed().as_nanos() as i64
}
