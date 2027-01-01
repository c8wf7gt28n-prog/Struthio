//! One note, from its strike until it is silent: what a recipe writes down, and
//! how it is sung.
use super::voice::{Voice, Wave};
use crate::sim::rng;
use std::f64::consts::TAU;

/// Samples a second, in every sound the instrument makes.
pub const SAMPLE_RATE: u32 = 48_000;

/// One note of a sound's recipe.
pub(super) struct Note {
    pub voice: Voice,
    /// The pitch as a MIDI note number.
    midi: i32,
    starts_ms: u32,
    /// How long the note is held before it is let go.
    held_ms: u32,
    /// Loudness beside the voice's own, for notes that share a phrase.
    level: f64,
}

/// A note held for `held_ms` from the start of its sound.
pub(super) fn note(voice: Voice, midi: i32, held_ms: u32) -> Note {
    Note { voice, midi, starts_ms: 0, held_ms, level: 1.0 }
}

/// A sliding pitch is moved once in this many samples.
const GLIDE_STRIDE_SAMPLES: usize = 32;

impl Note {
    pub fn starting(self, starts_ms: u32) -> Note {
        Note { starts_ms, ..self }
    }

    pub fn at_level(self, level: f64) -> Note {
        Note { level, ..self }
    }

    /// Adds the note to `mix`, which grows to hold as much of it as rings. A
    /// hiss is drawn with `dice`.
    pub fn sing(&self, dice: &mut u32, mix: &mut Vec<f64>) {
        let (start, held) = (samples(self.starts_ms), samples(self.held_ms));
        mix.resize(mix.len().max(start), 0.0);

        let voice = &self.voice;
        let first_step = hertz(self.midi) / f64::from(SAMPLE_RATE);
        let mut step = first_step;
        let mut tone = Tone::default();
        let mut softened = 0.0;
        for (t, loudness) in voice.envelope(held).enumerate() {
            if t.is_multiple_of(GLIDE_STRIDE_SAMPLES) {
                let along = (t as f64 / held as f64).min(1.0);
                step = first_step * interval(voice.glide_semitones * along);
            }
            let wave = tone.next(voice.wave, step, dice);
            softened += (wave - softened) * voice.openness;
            if start + t == mix.len() {
                mix.push(0.0);
            }
            mix[start + t] += softened * loudness * voice.gain * self.level;
        }
    }
}

/// How many samples a time is.
pub(super) const fn samples(ms: u32) -> usize {
    ms as usize * SAMPLE_RATE as usize / 1000
}

/// The pitch of a MIDI note number: 69 is the A at 440 Hz.
fn hertz(midi: i32) -> f64 {
    440.0 * interval(f64::from(midi - 69))
}

/// How many times as fast a wave goes that is so many semitones higher: twelve
/// of them are an octave, and double it.
pub(super) fn interval(semitones: f64) -> f64 {
    2f64.powf(semitones / 12.0)
}

/// An envelope below this is silence, and the note is over.
const SILENCE: f64 = 0.0005;

impl Voice {
    /// How loud a note is at each sample: held for so many of them, then let
    /// go, until it is silent.
    fn envelope(&self, held: usize) -> impl Iterator<Item = f64> {
        let holding = (0..held).map(|t| self.level_held(t as f64));
        let last = self.level_held(held as f64);
        let fading = (0..)
            .map(move |t| last * (-f64::from(t) / self.release_samples).exp())
            .take_while(|level| *level >= SILENCE);
        holding.chain(fading)
    }

    /// How loud it is `t` samples after the strike, while it is held.
    fn level_held(&self, t: f64) -> f64 {
        if t < self.attack_samples {
            return t / self.attack_samples;
        }
        let decayed = (-(t - self.attack_samples) / self.decay_samples).exp();
        self.sustain + (1.0 - self.sustain) * decayed
    }
}

/// A wave on its way round.
#[derive(Default)]
struct Tone {
    /// How far round it is, in turns: 0 to 1.
    phase: f64,
    /// A hiss is drawn afresh several times each turn, and holds its level in
    /// between.
    hiss_phase: f64,
    hiss_level: Option<f64>,
}

/// The hiss draws new noise eight times a cycle of the note it is played at.
const HISS_DRAWS_A_CYCLE: f64 = 8.0;

impl Tone {
    /// The wave where it is now, -1 to 1. Then it moves on by a `step`.
    fn next(&mut self, wave: Wave, step: f64, dice: &mut u32) -> f64 {
        let phase = self.phase;
        self.phase = (phase + step).fract();
        match wave {
            Wave::Sine => (phase * TAU).sin(),
            Wave::Triangle => 2.0 * (2.0 * phase - 1.0).abs() - 1.0,
            Wave::QuarterPulse if phase < 0.25 => 1.0,
            Wave::QuarterPulse => -1.0,
            Wave::Hiss => self.next_hiss(step, dice),
        }
    }

    fn next_hiss(&mut self, step: f64, dice: &mut u32) -> f64 {
        self.hiss_phase += step * HISS_DRAWS_A_CYCLE;
        if self.hiss_phase >= 1.0 {
            self.hiss_phase = self.hiss_phase.fract();
            self.hiss_level = None;
        }
        // The dice throw anything up to 2^32, and the level is from -1 to 1.
        let draw = || f64::from(rng::next(dice)) / 2f64.powi(31) - 1.0;
        *self.hiss_level.get_or_insert_with(draw)
    }
}

#[cfg(test)]
mod tests {
    use super::super::voice::*;
    use super::*;

    fn sung(note: Note) -> Vec<f64> {
        let mut mix = Vec::new();
        note.sing(&mut rng::seed(0), &mut mix);
        mix
    }

    #[test]
    fn a_note_rings_past_its_hold_and_then_ends() {
        let ring = sung(note(RING, 81, 160));
        assert!(ring.len() > samples(160));
        assert!(ring.len() < samples(3000));
    }

    #[test]
    fn a_note_starts_from_silence() {
        for voice in
            [FLAP, RING, CLASH, WIN, DEATH, PLINK, STING, THUD, CHIME, SHUTTER]
        {
            assert_eq!(sung(note(voice, 72, 100))[0], 0.0);
        }
    }

    #[test]
    fn a_later_note_leaves_the_start_of_the_mix_alone() {
        let late = sung(note(PLINK, 79, 80).starting(100));
        assert!(late[..samples(100)].iter().all(|&sample| sample == 0.0));
        assert!(late[samples(100) + 100] != 0.0);
    }

    #[test]
    fn a_quieter_note_is_the_same_note_scaled() {
        let full = sung(note(WIN, 76, 50));
        let half = sung(note(WIN, 76, 50).at_level(0.5));
        assert_eq!(full.len(), half.len());
        assert!(
            full.iter()
                .zip(&half)
                .all(|(full, half)| (full * 0.5 - half).abs() < 1e-12)
        );
    }
}
