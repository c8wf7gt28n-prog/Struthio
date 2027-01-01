//! The instrument's voices. A voice is an oscillator or a hiss, softened by a
//! one-pole filter and shaped by an envelope: a quick attack, a decay towards a
//! sustained level while the note is held, and a release once it is let go.
//! These are the old game's seven voices, number for number, and three new
//! ones.
use std::f64::consts::TAU;

/// Samples a second, in every sound the instrument makes.
pub const SAMPLE_RATE: u32 = 48_000;

/// One turn of an oscillator's phase: the old instrument counted in 32 bits.
const TURN: f64 = 4_294_967_296.0;
/// The hiss draws new noise eight times a cycle of the note it is played at.
const HISS_DRAWS_A_CYCLE: f64 = 8.0;
/// An envelope below this is silence, and the note is over.
const SILENCE: f64 = 0.0005;
/// A sliding pitch is moved once in this many samples.
const GLIDE_STRIDE_SAMPLES: usize = 32;
/// No note rings for longer than this, whatever its voice says.
const LONGEST_NOTE_SAMPLES: usize = 3 * SAMPLE_RATE as usize;

/// What a voice's oscillator draws.
#[derive(Clone, Copy, PartialEq, Debug)]
pub(super) enum Wave {
    Sine,
    Triangle,
    /// A square wave that is up for a quarter of each cycle.
    QuarterPulse,
    /// Stepped noise, clocked by the note's pitch.
    Hiss,
}

/// How one kind of note sounds.
#[derive(Debug)]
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

/// The old game wrote levels as fifteen-bit fractions; its numbers are kept.
const fn q15(level: i32) -> f64 {
    level as f64 / 32_768.0
}

const fn voice(
    wave: Wave,
    openness: i32,
    envelope: [i32; 4],
    gain: i32,
    glide_semitones: i32,
) -> Voice {
    let [attack, decay, sustain, release] = envelope;
    Voice {
        wave,
        openness: q15(openness),
        attack_samples: attack as f64,
        decay_samples: decay as f64,
        sustain: q15(sustain),
        release_samples: release as f64,
        gain: q15(gain),
        glide_semitones: glide_semitones as f64,
    }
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

/// One note of a sound's recipe.
#[derive(Debug)]
pub(super) struct Note {
    pub voice: &'static Voice,
    /// The pitch as a MIDI note number: 69 is the A at 440 Hz.
    pub midi: i32,
    pub starts_ms: u32,
    /// How long the note is held before it is let go.
    pub held_ms: u32,
    /// Loudness beside the voice's own, for notes that share a phrase.
    pub level: f64,
}

impl Note {
    /// A note held for `held_ms` from the start of its sound.
    pub const fn new(voice: &'static Voice, midi: i32, held_ms: u32) -> Note {
        Note { voice, midi, starts_ms: 0, held_ms, level: 1.0 }
    }

    pub const fn starting(self, starts_ms: u32) -> Note {
        Note { starts_ms, ..self }
    }

    pub const fn at_level(self, level: f64) -> Note {
        Note { level, ..self }
    }
}

/// The noise behind every hiss: the old instrument's xorshift, from its seed.
pub(super) struct Hiss(u32);

impl Hiss {
    pub fn new() -> Hiss {
        Hiss(0x6d2b_79f5)
    }

    /// The next step of noise, -1 to 1.
    fn draw(&mut self) -> f64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        f64::from(self.0) / 2_147_483_648.0 - 1.0
    }
}

const fn samples(ms: u32) -> usize {
    (ms as usize) * (SAMPLE_RATE as usize) / 1000
}

/// How far the phase moves each sample at a pitch.
fn phase_step(midi: f64) -> f64 {
    440.0 * 2f64.powf((midi - 69.0) / 12.0) / f64::from(SAMPLE_RATE) * TURN
}

impl Voice {
    fn attack(&self) -> f64 {
        self.attack_samples.max(1.0)
    }

    /// How loud it is `t` samples after it was struck, while it is held.
    fn level_held(&self, t: f64) -> f64 {
        if t < self.attack() {
            t / self.attack()
        } else {
            self.sustain
                + (1.0 - self.sustain)
                    * (-(t - self.attack()) / self.decay_samples).exp()
        }
    }

    /// How much of its loudness is left `t` samples after it was let go.
    fn fading(&self, t: f64) -> f64 {
        (-t / self.release_samples).exp()
    }
}

/// The wave of a voice, on its way round.
#[derive(Default)]
struct Tone {
    phase: f64,
    /// A hiss is drawn afresh several times each turn, and holds its level in
    /// between.
    hiss_phase: f64,
    hiss_level: f64,
}

impl Tone {
    /// The wave where it is now, -1 to 1. Then it moves on by a `step`.
    fn next(&mut self, wave: Wave, step: f64, hiss: &mut Hiss) -> f64 {
        let phase = self.phase;
        self.phase = (phase + step) % TURN;
        match wave {
            Wave::Sine => (phase * (TAU / TURN)).sin(),
            Wave::Triangle => 2.0 * (phase / (TURN / 2.0) - 1.0).abs() - 1.0,
            Wave::QuarterPulse if phase < TURN / 4.0 => 1.0,
            Wave::QuarterPulse => -1.0,
            Wave::Hiss => {
                let next = self.hiss_phase + step * HISS_DRAWS_A_CYCLE;
                if next >= TURN || self.hiss_level == 0.0 {
                    self.hiss_level = hiss.draw();
                }
                self.hiss_phase = next % TURN;
                self.hiss_level
            }
        }
    }
}

/// Plays one note into `mix`, which grows to hold as much of it as rings.
pub(super) fn sing(note: &Note, hiss: &mut Hiss, mix: &mut Vec<f64>) {
    let voice = note.voice;
    let start = samples(note.starts_ms);
    let held = samples(note.held_ms).max(1);
    let let_go = voice.level_held(held as f64);
    let first_step = phase_step(f64::from(note.midi));
    let (mut step, mut tone, mut filtered) = (first_step, Tone::default(), 0.0);
    for t in 0..LONGEST_NOTE_SAMPLES {
        let level = if t < held {
            voice.level_held(t as f64)
        } else {
            let_go * voice.fading((t - held) as f64)
        };
        if t >= held && level < SILENCE {
            break;
        }
        if voice.glide_semitones != 0.0
            && t.is_multiple_of(GLIDE_STRIDE_SAMPLES)
        {
            let along = (t as f64 / held as f64).min(1.0);
            step = first_step * 2f64.powf(voice.glide_semitones * along / 12.0);
        }
        filtered +=
            (tone.next(voice.wave, step, hiss) - filtered) * voice.openness;
        if mix.len() <= start + t {
            mix.resize(start + t + 1, 0.0);
        }
        mix[start + t] += filtered * level * voice.gain * note.level;
        // A pluck that dies while it is still held is over.
        if t as f64 >= voice.attack() && level < SILENCE {
            break;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sung(note: &Note) -> Vec<f64> {
        let mut mix = Vec::new();
        sing(note, &mut Hiss::new(), &mut mix);
        mix
    }

    #[test]
    fn a_note_rings_past_its_hold_and_then_ends() {
        let ring = sung(&Note::new(&RING, 81, 160));
        assert!(ring.len() > samples(160));
        assert!(ring.len() < LONGEST_NOTE_SAMPLES);
    }

    #[test]
    fn a_note_starts_from_silence() {
        for voice in [
            &FLAP, &RING, &CLASH, &WIN, &DEATH, &PLINK, &STING, &THUD, &CHIME,
            &SHUTTER,
        ] {
            assert_eq!(sung(&Note::new(voice, 72, 100))[0], 0.0);
        }
    }

    #[test]
    fn a_later_note_leaves_the_start_of_the_mix_alone() {
        let late = sung(&Note::new(&PLINK, 79, 80).starting(100));
        assert!(late[..samples(100)].iter().all(|&sample| sample == 0.0));
        assert!(late[samples(100) + 100] != 0.0);
    }

    #[test]
    fn a_quieter_note_is_the_same_note_scaled() {
        let full = sung(&Note::new(&WIN, 76, 50));
        let half = sung(&Note::new(&WIN, 76, 50).at_level(0.5));
        assert_eq!(full.len(), half.len());
        assert!(
            full.iter()
                .zip(&half)
                .all(|(full, half)| (full * 0.5 - half).abs() < 1e-12)
        );
    }
}
