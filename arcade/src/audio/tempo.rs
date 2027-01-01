//! The beat of the music, for all that keeps time with it. The host says every
//! frame where the loop is; this says which step of it has begun, and how fresh
//! the last beat is.

/// The loop is at 120 beats a minute.
pub(super) const BEAT_MS: f64 = 500.0;
/// Its first beat lands this far into the file, measured from its hi-hats.
const FIRST_BEAT_MS: f64 = 148.0;
/// The loop is 160 seconds long; its last beat runs over the join into the
/// first.
const LOOP_MS: f64 = 160_000.0;
/// With no word of the music for this long, it is taken to have stopped.
const LOST_MS: f64 = 250.0;
/// A step counts from this long before it lands: a sound held for it is then
/// let go when it is nearer than half a frame, not only after it.
const LEAD_MS: f64 = 8.0;
/// How quickly the flash of a beat dies away: the old game's own figure.
const BEAT_DECAY: f64 = 9.2;

/// The music's beat, as far as the host has told of it.
#[derive(Default)]
pub(super) struct Tempo {
    heard: Option<Heard>,
}

/// Where the loop was last said to be, in milliseconds from its start, and
/// when.
struct Heard {
    loop_ms: f64,
    at_ms: f64,
}

impl Tempo {
    /// The host says that the loop is `loop_ms` from its start.
    pub fn heard_at(&mut self, loop_ms: f64, now_ms: f64) {
        self.heard = Some(Heard { loop_ms, at_ms: now_ms });
    }

    /// Which step of the loop has begun, if it is playing, when each is
    /// `step_ms` long.
    pub fn step(&self, step_ms: f64, now_ms: f64) -> Option<i64> {
        let into_the_beats = self.place(now_ms)? + LEAD_MS - FIRST_BEAT_MS;
        let step = (into_the_beats / step_ms).floor() as i64;
        Some(step.rem_euclid((LOOP_MS / step_ms) as i64))
    }

    /// 1 as a beat lands, dying away before the next, and 0 while no music
    /// plays.
    pub fn beat(&self, now_ms: f64) -> f32 {
        let Some(loop_ms) = self.place(now_ms) else { return 0.0 };
        let into_the_beat =
            ((loop_ms - FIRST_BEAT_MS) / BEAT_MS).rem_euclid(1.0);
        (-into_the_beat * BEAT_DECAY).exp() as f32
    }

    /// Where the loop is, in milliseconds from its start, if it is playing. It
    /// is told anew every frame, so the time since is not added.
    fn place(&self, now_ms: f64) -> Option<f64> {
        let heard = self.heard.as_ref()?;
        (now_ms - heard.at_ms < LOST_MS).then_some(heard.loop_ms)
    }
}
