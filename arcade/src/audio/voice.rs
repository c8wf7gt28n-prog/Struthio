//! The instrument's voices. A voice is a wave or a hiss, softened by a one-pole
//! filter and shaped by an envelope: a quick attack, a decay towards a
//! sustained level while the note is held, and a release once it is let go.
//! These are the old game's seven voices, number for number, and three new
//! ones.

/// How one kind of note sounds.
#[derive(Clone, Copy)]
pub(super) struct Voice {
    pub wave: Wave,
    /// How much of each new sample the low-pass filter lets in: 1 is wide open.
    pub openness: f64,
    pub attack_samples: f64,
    /// The time the decay takes to fall to 1/e of the way to `sustain`.
    pub decay_samples: f64,
    /// The level a held note settles at, 0 to 1. At 0 the note is a pluck.
    pub sustain: f64,
    /// The time the release takes to fall to 1/e.
    pub release_samples: f64,
    pub gain: f64,
    /// How far the pitch has slid, in semitones, by the time the note is let
    /// go.
    pub glide_semitones: f64,
}

/// What a voice's wave looks like.
#[derive(Clone, Copy)]
pub(super) enum Wave {
    Sine,
    Triangle,
    /// A square wave that is up for a quarter of each cycle.
    QuarterPulse,
    /// Stepped noise, clocked by the note's pitch.
    Hiss,
}

/// A row of the table below. These are its columns, in the old game's units:
/// samples, semitones, and fractions as `fraction` reads them.
const fn voice(
    wave: Wave,
    openness: i32,
    [attack, decay, sustain, release]: [i32; 4],
    gain: i32,
    glide_semitones: i32,
) -> Voice {
    Voice {
        wave,
        openness: fraction(openness),
        attack_samples: attack as f64,
        decay_samples: decay as f64,
        sustain: fraction(sustain),
        release_samples: release as f64,
        gain: fraction(gain),
        glide_semitones: glide_semitones as f64,
    }
}

/// The old game wrote a fraction as so many parts of 32 768; its numbers are
/// kept.
pub(super) const fn fraction(parts: i32) -> f64 {
    parts as f64 / 32_768.0
}

/// A wing beat: a puff of falling hiss.
pub(super) const FLAP: Voice =
    voice(Wave::Hiss, 5200, [72, 1300, 0, 900], 10_400, -7);

/// A ring taken: a bell that bends upwards.
pub(super) const RING: Voice =
    voice(Wave::Sine, 30_000, [60, 5200, 6000, 5600], 8600, 5);

/// Lances meeting level: a dull knock.
pub(super) const CLASH: Voice =
    voice(Wave::Hiss, 2600, [24, 2200, 0, 700], 9800, -12);

/// A rival unseated: a bright rising tone.
pub(super) const WIN: Voice =
    voice(Wave::Triangle, 20_000, [60, 5400, 7000, 6000], 9000, 7);

/// The player unseated: a long fall.
pub(super) const DEATH: Voice =
    voice(Wave::Triangle, 9000, [120, 9000, 4000, 7200], 9800, -19);

/// Eggs and menus: a small clear drop.
pub(super) const PLINK: Voice =
    voice(Wave::Sine, 30_000, [48, 2600, 0, 1800], 6200, 3);

/// The fanfares: a reedy held note.
pub(super) const STING: Voice =
    voice(Wave::QuarterPulse, 7000, [240, 7200, 9000, 9600], 6200, 0);

/// New in this game: the weight under a won joust, an octave's fall into the
/// bass, with enough edge left on it to be heard from a phone.
pub(super) const THUD: Voice =
    voice(Wave::Triangle, 6000, [48, 2600, 0, 1800], 11_000, -12);

/// New too: a tine of a music box, struck and left to ring.
pub(super) const CHIME: Voice =
    voice(Wave::Sine, 30_000, [40, 11_000, 0, 1800], 5200, 0);

/// And a leaf of a camera's shutter: the shortest click there is.
pub(super) const SHUTTER: Voice =
    voice(Wave::Hiss, 7600, [36, 460, 0, 320], 10_800, -9);
