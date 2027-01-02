//! How each sound stands beside the others: what is heard first when much
//! happens at once, what waits for the music, and what may be turned away.
use super::sound::Sound;
use super::tempo::BEAT_MS;

/// How one sound stands beside the others.
pub(super) struct Cue {
    /// The more important sounds of a tick are played first.
    pub priority: u8,
    /// Loudness beside the other sounds, 0 to 1.
    pub level: f32,
    /// A sound that keeps time is held for the music's next step, and this is
    /// how long such a step is.
    pub step_ms: Option<f64>,
    /// It is always played, however much is ringing.
    pub protected: bool,
    /// Each playing is moved by up to this many semitones, so that a sound
    /// heard often is not always the same.
    pub jitter_semitones: u8,
    /// The sound is not begun again within this long. Two that began in the
    /// same frame would only be one, louder.
    pub rest_ms: f64,
}

/// A sound that is played at once, if there is room for it.
fn cue(priority: u8) -> Cue {
    Cue {
        priority,
        level: 1.0,
        step_ms: None,
        protected: false,
        jitter_semitones: 0,
        rest_ms: 10.0,
    }
}

impl Cue {
    /// The cue sheet, the most important first. The nine sounds from the old
    /// game keep their priorities, and the flap its rest between two beats.
    pub fn of(sound: Sound) -> Cue {
        match sound {
            Sound::RoundClear => cue(10).protected().on_the_beat(),
            Sound::Win | Sound::Death => cue(10).protected(),
            Sound::Thud => cue(10).protected().at_level(0.6),
            Sound::Clash => cue(9).jittered(1),
            Sound::Sting => cue(8).protected().on_the_beat(),
            // On the beat, which also lets the fall of the last death be heard
            // first.
            Sound::GameOver | Sound::Record => {
                cue(8).protected().on_the_beat().at_level(0.9)
            }
            Sound::Shutter => cue(8).protected().at_level(0.8),
            Sound::RunStart => cue(8).at_level(0.8),
            Sound::Accept | Sound::Back => cue(6).at_level(0.7),
            Sound::Pause | Sound::Resume => cue(6).at_level(0.7),
            Sound::Replay => cue(6).at_level(0.7),
            Sound::MenuMove => cue(6).at_level(0.6),
            Sound::Hatch => cue(5).jittered(1),
            Sound::Ring | Sound::GoldRing => cue(4),
            // As many as there are rings: each has its own pitch, and together
            // they are a chord.
            Sound::Chime => {
                cue(4).on_the_quarter_beat().at_level(0.7).resting(0.0)
            }
            Sound::Egg => cue(3),
            Sound::Flap => cue(2).jittered(2).resting(85.0),
        }
    }

    fn at_level(self, level: f32) -> Cue {
        Cue { level, ..self }
    }

    fn on_the_beat(self) -> Cue {
        Cue { step_ms: Some(BEAT_MS), ..self }
    }

    fn on_the_quarter_beat(self) -> Cue {
        Cue { step_ms: Some(BEAT_MS / 4.0), ..self }
    }

    fn protected(self) -> Cue {
        Cue { protected: true, ..self }
    }

    fn jittered(self, jitter_semitones: u8) -> Cue {
        Cue { jitter_semitones, ..self }
    }

    fn resting(self, rest_ms: f64) -> Cue {
        Cue { rest_ms, ..self }
    }
}
