//! The instrument: every sound the game can make, written as a few notes for
//! the voices and synthesised once, before the first frame. The nine effects
//! of the old game keep their recipes; the phrases for the menus and the ends
//! of a run are new, played on the same voices in the key of the music.
use super::voice::{self, Hiss, Note, SAMPLE_RATE, sing};
use crate::host::Request;

/// Every sound the game can make. A host knows each by its `id`.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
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
    /// The run just ended is the best yet.
    Record,
    /// The last run is about to be shown again.
    Replay,
    /// The shutter that opens and closes on the photograph of a run.
    Shutter,
    /// A ring of the run comes into its photograph.
    Chime,
}

/// The loudest voice, printed at this gain, still leaves headroom below 1;
/// `Play` brings each sound down to its place in the mix.
const PRINT_GAIN: f64 = 2.5;
/// The old mixer's filter against a standing offset: each sample keeps this
/// much of the one before.
const OFFSET_BLOCK_KEEP: f64 = 32_604.0 / 32_768.0;
/// Every sound is faded to nothing over this long after its last note.
const TAIL_SAMPLES: usize = SAMPLE_RATE as usize / 100;

const FLAP: [Note; 1] = [Note::new(&voice::FLAP, 84, 50)];
const RING: [Note; 1] = [Note::new(&voice::RING, 81, 160)];

const GOLD_RING: [Note; 2] = [
    Note::new(&voice::RING, 81, 160).at_level(0.7),
    Note::new(&voice::RING, 93, 220).at_level(0.5),
];

const CLASH: [Note; 1] = [Note::new(&voice::CLASH, 52, 70)];
const WIN: [Note; 1] = [Note::new(&voice::WIN, 76, 220)];
const THUD: [Note; 1] = [Note::new(&voice::THUD, 45, 90)];
const DEATH: [Note; 1] = [Note::new(&voice::DEATH, 60, 420)];
const EGG: [Note; 1] = [Note::new(&voice::PLINK, 79, 80)];
const HATCH: [Note; 1] = [Note::new(&voice::PLINK, 72, 140)];
const STING: [Note; 1] = [Note::new(&voice::STING, 76, 450)];
const ROUND_CLEAR: [Note; 1] = [Note::new(&voice::STING, 84, 800)];
const MENU_MOVE: [Note; 1] = [Note::new(&voice::PLINK, 84, 30)];

const ACCEPT: [Note; 2] = [
    Note::new(&voice::PLINK, 77, 60),
    Note::new(&voice::PLINK, 84, 90).starting(70),
];

const BACK: [Note; 2] = [
    Note::new(&voice::PLINK, 77, 60),
    Note::new(&voice::PLINK, 72, 90).starting(70),
];

const PAUSE: [Note; 2] = [
    Note::new(&voice::PLINK, 72, 80),
    Note::new(&voice::PLINK, 65, 140).starting(90),
];

const RESUME: [Note; 2] = [
    Note::new(&voice::PLINK, 65, 80),
    Note::new(&voice::PLINK, 72, 140).starting(90),
];

const RUN_START: [Note; 3] = [
    Note::new(&voice::WIN, 65, 90).at_level(0.6),
    Note::new(&voice::WIN, 72, 90).starting(110).at_level(0.6),
    Note::new(&voice::WIN, 77, 220).starting(220).at_level(0.6),
];

const GAME_OVER: [Note; 3] = [
    Note::new(&voice::STING, 72, 300).at_level(0.8),
    Note::new(&voice::STING, 68, 300).starting(330).at_level(0.8),
    Note::new(&voice::STING, 65, 500).starting(660).at_level(0.8),
];

const RECORD: [Note; 4] = [
    Note::new(&voice::WIN, 77, 80).at_level(0.5),
    Note::new(&voice::WIN, 80, 80).starting(90).at_level(0.5),
    Note::new(&voice::WIN, 84, 80).starting(180).at_level(0.5),
    Note::new(&voice::WIN, 89, 300).starting(270).at_level(0.5),
];

const REPLAY: [Note; 3] = [
    Note::new(&voice::PLINK, 84, 40),
    Note::new(&voice::PLINK, 77, 40).starting(60),
    Note::new(&voice::PLINK, 84, 90).starting(120),
];

/// The mirror goes up with a knock, and the two leaves of the shutter follow.
const SHUTTER: [Note; 3] = [
    Note::new(&voice::CLASH, 50, 16).at_level(0.45),
    Note::new(&voice::SHUTTER, 100, 12),
    Note::new(&voice::SHUTTER, 92, 14).starting(76).at_level(0.8),
];

/// The tine itself, its octave, and the tick of the pin that plucks it.
const CHIME: [Note; 3] = [
    Note::new(&voice::CHIME, 77, 900),
    Note::new(&voice::CHIME, 89, 400).at_level(0.22),
    Note::new(&voice::CHIME, 109, 30).at_level(0.10),
];

impl Sound {
    /// Every sound, in the order of their ids.
    pub const ALL: [Sound; 22] = [
        Sound::Flap,
        Sound::Ring,
        Sound::GoldRing,
        Sound::Clash,
        Sound::Win,
        Sound::Thud,
        Sound::Death,
        Sound::Egg,
        Sound::Hatch,
        Sound::Sting,
        Sound::RoundClear,
        Sound::MenuMove,
        Sound::Accept,
        Sound::Back,
        Sound::Pause,
        Sound::Resume,
        Sound::RunStart,
        Sound::GameOver,
        Sound::Record,
        Sound::Replay,
        Sound::Shutter,
        Sound::Chime,
    ];

    /// The number a host learns and plays this sound by.
    pub const fn id(self) -> u16 {
        self as u16
    }

    /// A name for files and logs.
    pub const fn name(self) -> &'static str {
        match self {
            Sound::Flap => "flap",
            Sound::Ring => "ring",
            Sound::GoldRing => "gold_ring",
            Sound::Clash => "clash",
            Sound::Win => "win",
            Sound::Thud => "thud",
            Sound::Death => "death",
            Sound::Egg => "egg",
            Sound::Hatch => "hatch",
            Sound::Sting => "sting",
            Sound::RoundClear => "round_clear",
            Sound::MenuMove => "menu_move",
            Sound::Accept => "accept",
            Sound::Back => "back",
            Sound::Pause => "pause",
            Sound::Resume => "resume",
            Sound::RunStart => "run_start",
            Sound::GameOver => "game_over",
            Sound::Record => "record",
            Sound::Replay => "replay",
            Sound::Shutter => "shutter",
            Sound::Chime => "chime",
        }
    }

    /// The notes that make the sound.
    const fn recipe(self) -> &'static [Note] {
        match self {
            Sound::Flap => &FLAP,
            Sound::Ring => &RING,
            Sound::GoldRing => &GOLD_RING,
            Sound::Clash => &CLASH,
            Sound::Win => &WIN,
            Sound::Thud => &THUD,
            Sound::Death => &DEATH,
            Sound::Egg => &EGG,
            Sound::Hatch => &HATCH,
            Sound::Sting => &STING,
            Sound::RoundClear => &ROUND_CLEAR,
            Sound::MenuMove => &MENU_MOVE,
            Sound::Accept => &ACCEPT,
            Sound::Back => &BACK,
            Sound::Pause => &PAUSE,
            Sound::Resume => &RESUME,
            Sound::RunStart => &RUN_START,
            Sound::GameOver => &GAME_OVER,
            Sound::Record => &RECORD,
            Sound::Replay => &REPLAY,
            Sound::Shutter => &SHUTTER,
            Sound::Chime => &CHIME,
        }
    }

    /// Whether a note of it holds on rather than dying away as a pluck does:
    /// fewer of these may ring at once.
    pub(super) fn sustains(self) -> bool {
        self.recipe().iter().any(|note| note.voice.sustain > 0.0)
    }

    /// The sound as mono samples, `SAMPLE_RATE` a second, between -1 and 1.
    fn synthesise(self) -> Vec<f32> {
        let mut hiss = Hiss::new();
        let mut mix = Vec::new();
        for note in self.recipe() {
            sing(note, &mut hiss, &mut mix);
        }
        print(mix)
    }
}

/// Finishes a mix as the old mixer did, without its standing offset, and fades
/// the last of it to nothing so that the sound cannot end on a click.
fn print(mut mix: Vec<f64>) -> Vec<f32> {
    let rung = mix.len();
    mix.resize(rung + TAIL_SAMPLES, 0.0);
    let (mut before, mut blocked) = (0.0, 0.0);
    mix.iter()
        .enumerate()
        .map(|(at, &sample)| {
            blocked = sample - before + OFFSET_BLOCK_KEEP * blocked;
            before = sample;
            let fade = (rung + TAIL_SAMPLES - at).min(TAIL_SAMPLES) as f64
                / TAIL_SAMPLES as f64;
            (blocked * PRINT_GAIN * fade) as f32
        })
        .collect()
}

/// Every sound, synthesised.
pub struct Instrument {
    sounds: Vec<Vec<f32>>,
}

impl Instrument {
    /// Synthesises every sound. It takes a few milliseconds; do it once.
    pub fn build() -> Instrument {
        Instrument {
            sounds: Sound::ALL.iter().map(|sound| sound.synthesise()).collect(),
        }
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
    pub fn lessons(&self) -> Vec<Request> {
        Sound::ALL
            .iter()
            .map(|&sound| Request::Learn {
                sound: sound.id(),
                rate: SAMPLE_RATE,
                samples: self.samples(sound).to_vec(),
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
    fn the_ids_count_up_in_the_order_of_all() {
        for (place, sound) in Sound::ALL.iter().enumerate() {
            assert_eq!(usize::from(sound.id()), place, "{}", sound.name());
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
                "{}",
                sound.name()
            );
            assert!(peak <= 0.98, "{} peaks at {peak}", sound.name());
        }
    }

    #[test]
    fn no_sound_is_silent() {
        let instrument = Instrument::build();
        for sound in Sound::ALL {
            let loudness = loudness(instrument.samples(sound));
            assert!(
                loudness > 0.02,
                "{} has a loudness of only {loudness}",
                sound.name()
            );
        }
    }

    #[test]
    fn every_sound_begins_and_ends_near_zero_so_it_cannot_click() {
        let instrument = Instrument::build();
        for sound in Sound::ALL {
            let samples = instrument.samples(sound);
            let (first, last) = (samples[0], samples[samples.len() - 1]);
            assert!(first.abs() < 0.001, "{} begins at {first}", sound.name());
            assert!(last.abs() < 0.001, "{} ends at {last}", sound.name());
            let steepest = samples
                .windows(2)
                .take(48)
                .map(|pair| (pair[1] - pair[0]).abs())
                .fold(0f32, f32::max);
            assert!(
                steepest < 0.2,
                "{} leaps by {steepest} in its first millisecond",
                sound.name()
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
                "{} is too long",
                sound.name()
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
                "{} rings for {rung}",
                sound.name()
            );

            let heard = &samples[..rung];
            let as_old = OLD_BUS_GAIN / PRINT_GAIN;
            let peak = f64::from(
                heard.iter().fold(0f32, |peak, sample| peak.max(sample.abs())),
            ) * as_old;
            assert!(
                (peak - old_peak).abs() < 0.0005,
                "{} peaks at {peak}",
                sound.name()
            );
            let loudness = loudness(heard)
                * (rung as f64 / old_samples as f64).sqrt()
                * as_old;
            assert!(
                (loudness - old_loudness).abs() < 0.0002,
                "{} has a loudness of {loudness}",
                sound.name()
            );

            let crossings = heard
                .windows(2)
                .filter(|pair| (pair[0] < 0.0) != (pair[1] < 0.0))
                .count();
            let drift = crossings.abs_diff(old_crossings);
            assert!(
                drift * 50 <= old_crossings,
                "{} crosses zero {crossings} times",
                sound.name()
            );
        }
    }
}
