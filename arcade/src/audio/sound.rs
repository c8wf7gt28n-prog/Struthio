//! The instrument: every sound the game can make, written as a few notes for
//! the voices and synthesised once, as the game starts. Nine effects are the
//! old game's, with their recipes; the phrases for the menus and the ends of a
//! run are new, played on the same voices in the key of the music.
use super::note::{Note, SAMPLE_RATE, note, samples};
use super::voice::{
    CHIME, CLASH, DEATH, FLAP, PLINK, RING, SHUTTER, STING, THUD, WIN, fraction,
};
use crate::host::Request;
use crate::sim::rng;

/// Every sound the game can make. A host knows each by its `id`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Sound {
    /// A beat of the player's wings.
    Flap,
    /// One of the six rings taken.
    Ring,
    /// The gold ring at the moon.
    GoldRing,
    /// Lances met level.
    Clash,
    /// A rival unseated.
    Win,
    /// The weight under a won joust.
    Thud,
    /// The player unseated, or lost to the lava.
    Death,
    /// An egg taken.
    Egg,
    /// An egg hatched.
    Hatch,
    /// The gold ring has opened, or a round is starting.
    Sting,
    /// The round is won.
    RoundClear,
    MenuMove,
    Accept,
    Back,
    Pause,
    Resume,
    RunStart,
    GameOver,
    /// The run just ended is the best yet. It begins with `GameOver`, is silent
    /// while that falls and dies away, and then it rises.
    Record,
    /// The last run is about to be shown again.
    Replay,
    /// The shutter that opens and closes on the photograph of a run.
    Shutter,
    /// A ring of the run comes into its photograph.
    Chime,
}

impl Sound {
    /// Every sound, in the order of their ids.
    pub const ALL: [Sound; 22] = {
        use Sound::*;
        [
            Flap, Ring, GoldRing, Clash, Win, Thud, Death, Egg, Hatch, Sting,
            RoundClear, MenuMove, Accept, Back, Pause, Resume, RunStart,
            GameOver, Record, Replay, Shutter, Chime,
        ]
    };

    /// The number a host learns and plays this sound by.
    pub const fn id(self) -> u16 {
        self as u16
    }

    /// The notes that make the sound.
    fn recipe(self) -> Vec<Note> {
        match self {
            Sound::Flap => vec![note(FLAP, 84, 50)],
            Sound::Ring => vec![note(RING, 81, 160)],
            Sound::GoldRing => vec![
                note(RING, 81, 160).at_level(0.7),
                note(RING, 93, 220).at_level(0.5),
            ],
            Sound::Clash => vec![note(CLASH, 52, 70)],
            Sound::Win => vec![note(WIN, 76, 220)],
            Sound::Thud => vec![note(THUD, 45, 90)],
            Sound::Death => vec![note(DEATH, 60, 420)],
            Sound::Egg => vec![note(PLINK, 79, 80)],
            Sound::Hatch => vec![note(PLINK, 72, 140)],
            Sound::Sting => vec![note(STING, 76, 450)],
            Sound::RoundClear => vec![note(STING, 84, 800)],
            Sound::MenuMove => vec![note(PLINK, 84, 30)],
            Sound::Accept => {
                vec![note(PLINK, 77, 60), note(PLINK, 84, 90).starting(70)]
            }
            Sound::Back => {
                vec![note(PLINK, 77, 60), note(PLINK, 72, 90).starting(70)]
            }
            Sound::Pause => {
                vec![note(PLINK, 72, 80), note(PLINK, 65, 140).starting(90)]
            }
            Sound::Resume => {
                vec![note(PLINK, 65, 80), note(PLINK, 72, 140).starting(90)]
            }
            Sound::RunStart => vec![
                note(WIN, 65, 90).at_level(0.6),
                note(WIN, 72, 90).starting(110).at_level(0.6),
                note(WIN, 77, 220).starting(220).at_level(0.6),
            ],
            Sound::GameOver => vec![
                note(STING, 72, 300).at_level(0.8),
                note(STING, 68, 300).starting(330).at_level(0.8),
                note(STING, 65, 500).starting(660).at_level(0.8),
            ],
            // Three beats after `GameOver`, which begins with it.
            Sound::Record => vec![
                note(WIN, 77, 80).starting(1500).at_level(0.5),
                note(WIN, 80, 80).starting(1590).at_level(0.5),
                note(WIN, 84, 80).starting(1680).at_level(0.5),
                note(WIN, 89, 300).starting(1770).at_level(0.5),
            ],
            Sound::Replay => vec![
                note(PLINK, 84, 40),
                note(PLINK, 77, 40).starting(60),
                note(PLINK, 84, 90).starting(120),
            ],
            // The mirror goes up with a knock, and the two leaves of the
            // shutter follow.
            Sound::Shutter => vec![
                note(CLASH, 50, 16).at_level(0.45),
                note(SHUTTER, 100, 12),
                note(SHUTTER, 92, 14).starting(76).at_level(0.8),
            ],
            // The tine itself, its octave, and the tick of the pin that plucks
            // it.
            Sound::Chime => vec![
                note(CHIME, 77, 900),
                note(CHIME, 89, 400).at_level(0.22),
                note(CHIME, 109, 30).at_level(0.10),
            ],
        }
    }

    /// Whether a note of it holds on rather than dying away as a pluck does.
    pub(super) fn sustains(self) -> bool {
        self.recipe().iter().any(|note| note.voice.sustain > 0.0)
    }

    /// The sound as mono samples, `SAMPLE_RATE` a second, between -1 and 1.
    fn synthesise(self) -> Vec<f32> {
        // The seed of the old instrument, and anew for each sound, so that it
        // is the same every time.
        let mut dice = rng::seed(0);
        let mut mix = Vec::new();
        for note in self.recipe() {
            note.sing(&mut dice, &mut mix);
        }
        finish(mix)
    }
}

/// The loudest sound, finished at this gain, still leaves headroom below 1;
/// `Play` brings each down to its place in the mix.
const FINISH_GAIN: f64 = 2.5;
/// The old mixer's filter against a standing offset: each sample keeps this
/// much of the one before.
const OFFSET_BLOCK_KEEP: f64 = fraction(32_604);
/// Every sound is faded to nothing in the ten milliseconds after its last note.
const TAIL_SAMPLES: usize = samples(10);

/// Finishes a mix as the old mixer did, without its standing offset, and fades
/// the last of it to nothing so that the sound cannot end on a click.
fn finish(mut mix: Vec<f64>) -> Vec<f32> {
    let length = mix.len() + TAIL_SAMPLES;
    mix.resize(length, 0.0);
    let mut finished = Vec::with_capacity(length);
    let (mut before, mut blocked) = (0.0, 0.0);
    for (at, sample) in mix.into_iter().enumerate() {
        blocked = sample - before + OFFSET_BLOCK_KEEP * blocked;
        before = sample;
        let fade = ((length - at) as f64 / TAIL_SAMPLES as f64).min(1.0);
        finished.push((blocked * FINISH_GAIN * fade) as f32);
    }
    finished
}

/// Every sound, synthesised.
pub struct Instrument {
    sounds: [Vec<f32>; Sound::ALL.len()],
}

impl Instrument {
    /// Synthesises every sound. It takes a few hundredths of a second; do it
    /// once.
    pub fn build() -> Instrument {
        Instrument { sounds: Sound::ALL.map(Sound::synthesise) }
    }

    /// One sound's samples, `SAMPLE_RATE` a second.
    pub fn samples(&self, sound: Sound) -> &[f32] {
        &self.sounds[usize::from(sound.id())]
    }

    /// How long a sound rings at its own pitch.
    pub fn length_ms(&self, sound: Sound) -> f64 {
        self.samples(sound).len() as f64 * 1000.0 / f64::from(SAMPLE_RATE)
    }

    /// What teaches a host every sound: one `Request::Learn` each.
    pub fn lessons(self) -> Vec<Request> {
        let sounds = Sound::ALL.into_iter().zip(self.sounds);
        sounds
            .map(|(sound, samples)| Request::Learn {
                sound: sound.id(),
                rate: SAMPLE_RATE,
                samples,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Together the sounds must stay under six megabytes of samples.
    const MOST_SAMPLES: usize = 1_500_000;
    /// No sound may run longer than three seconds.
    const LONGEST_SOUND_MS: f64 = 3000.0;

    fn loudness(samples: &[f32]) -> f64 {
        (samples.iter().map(|&sample| f64::from(sample).powi(2)).sum::<f64>()
            / samples.len() as f64)
            .sqrt()
    }

    #[test]
    fn a_record_rises_when_the_end_of_its_run_has_died_away() {
        let [end, record] =
            [Sound::GameOver, Sound::Record].map(Sound::synthesise);
        let silent = record.iter().take_while(|at| **at == 0.0).count();
        assert!(loudness(&end[silent..]) < loudness(&end) / 10.0);
    }

    #[test]
    fn the_ids_count_up_in_the_order_of_all() {
        for (place, sound) in Sound::ALL.iter().enumerate() {
            assert_eq!(usize::from(sound.id()), place, "{sound:?}");
        }
    }

    #[test]
    fn every_sound_is_finite_and_stays_between_minus_one_and_one() {
        let instrument = Instrument::build();
        for sound in Sound::ALL {
            let peak = instrument
                .samples(sound)
                .iter()
                .fold(0f32, |peak, sample| peak.max(sample.abs()));
            assert!(
                instrument
                    .samples(sound)
                    .iter()
                    .all(|sample| sample.is_finite()),
                "{sound:?}"
            );
            assert!(peak <= 0.98, "{sound:?} peaks at {peak}");
        }
    }

    #[test]
    fn no_sound_is_silent() {
        let instrument = Instrument::build();
        for sound in Sound::ALL {
            let loudness = loudness(instrument.samples(sound));
            assert!(
                loudness > 0.02,
                "{sound:?} has a loudness of only {loudness}"
            );
        }
    }

    #[test]
    fn every_sound_begins_and_ends_near_zero_so_it_cannot_click() {
        let instrument = Instrument::build();
        for sound in Sound::ALL {
            let samples = instrument.samples(sound);
            let (first, last) = (samples[0], samples[samples.len() - 1]);
            assert!(first.abs() < 0.001, "{sound:?} begins at {first}");
            assert!(last.abs() < 0.001, "{sound:?} ends at {last}");
            let steepest = samples
                .windows(2)
                .take(48)
                .map(|pair| (pair[1] - pair[0]).abs())
                .fold(0f32, f32::max);
            assert!(
                steepest < 0.2,
                "{sound:?} leaps by {steepest} in its first millisecond"
            );
        }
    }

    #[test]
    fn the_sounds_fit_their_budgets() {
        let instrument = Instrument::build();
        let total: usize = Sound::ALL
            .iter()
            .map(|&sound| instrument.samples(sound).len())
            .sum();
        assert!(total < MOST_SAMPLES, "{total} samples in all");
        for sound in Sound::ALL {
            assert!(
                instrument.length_ms(sound) < LONGEST_SOUND_MS,
                "{sound:?} is too long"
            );
        }
    }

    #[test]
    fn synthesis_is_the_same_every_time() {
        assert_eq!(Sound::Flap.synthesise(), Sound::Flap.synthesise());
        assert_eq!(Sound::Record.synthesise(), Sound::Record.synthesise());
    }

    #[test]
    fn a_host_is_taught_every_sound_once_at_the_instrument_s_rate() {
        let lessons = Instrument::build().lessons();
        assert_eq!(lessons.len(), Sound::ALL.len());
        for (lesson, sound) in lessons.iter().zip(Sound::ALL) {
            let Request::Learn { sound: id, rate, samples } = lesson else {
                panic!("not a lesson: {lesson:?}")
            };
            assert_eq!((*id, *rate), (sound.id(), SAMPLE_RATE));
            assert!(!samples.is_empty());
        }
    }

    /// What the old game's own mixer made of each effect, run under node:
    /// samples until the note ended (in its blocks of 128), peak and loudness
    /// of its sixteen-bit output, and how many times the wave crossed zero.
    const OLD_GAME: [(Sound, usize, f64, f64, usize); 9] = [
        (Sound::Flap, 7680, 0.09055, 0.01394, 406),
        (Sound::Ring, 44_800, 0.11164, 0.02212, 2138),
        (Sound::Clash, 7680, 0.1045, 0.02013, 66),
        (Sound::Win, 49_536, 0.11277, 0.01912, 1958),
        (Sound::Death, 64_000, 0.12195, 0.02133, 294),
        (Sound::Egg, 14_976, 0.08054, 0.01678, 566),
        (Sound::Hatch, 15_872, 0.07935, 0.01638, 394),
        (Sound::Sting, 83_456, 0.10929, 0.01672, 2290),
        (Sound::RoundClear, 99_200, 0.10453, 0.01486, 4320),
    ];

    /// The old mixer's effects bus and master gain, which `Play` now carries.
    const OLD_BUS_GAIN: f64 = (17_449.0 / 32_768.0) * (26_214.0 / 32_768.0);

    #[test]
    fn the_old_effects_keep_their_length_loudness_and_pitch() {
        let instrument = Instrument::build();
        for (sound, old_samples, old_peak, old_loudness, old_crossings) in
            OLD_GAME
        {
            let samples = instrument.samples(sound);
            let rung = samples.len() - TAIL_SAMPLES;
            assert!(
                rung <= old_samples && old_samples - rung < 128,
                "{sound:?} rings for {rung}"
            );

            let heard = &samples[..rung];
            let as_old = OLD_BUS_GAIN / FINISH_GAIN;
            let peak = f64::from(
                heard.iter().fold(0f32, |peak, sample| peak.max(sample.abs())),
            ) * as_old;
            assert!(
                (peak - old_peak).abs() < 0.0005,
                "{sound:?} peaks at {peak}"
            );
            let loudness = loudness(heard)
                * (rung as f64 / old_samples as f64).sqrt()
                * as_old;
            assert!(
                (loudness - old_loudness).abs() < 0.0002,
                "{sound:?} has a loudness of {loudness}"
            );

            let crossings = heard
                .windows(2)
                .filter(|pair| (pair[0] < 0.0) != (pair[1] < 0.0))
                .count();
            let drift = crossings.abs_diff(old_crossings);
            assert!(
                drift * 50 <= old_crossings,
                "{sound:?} crosses zero {crossings} times"
            );
        }
    }
}
