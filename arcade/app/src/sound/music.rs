//! The music: one recording, round and round without a seam, as loud and as
//! bright as the game wants it.
use super::{RATE, from_decibels, resampler::Resampler};
use nanomp3::SliceReader;
use std::f32::consts::TAU;
use struthio::host::Music;

static RECORDING: &[u8] =
    include_bytes!("../../../assets/audio/tarmac-at-midnight-loop.mp3");

/// Where the low-pass filter closes when the music is fully muffled, and when
/// it is as recorded.
const MUFFLED_HERTZ: f32 = 300.0;
const BRIGHT_HERTZ: f32 = 20_000.0;
/// The filter's bump just before it closes, in decibels: the usual one in a
/// browser.
const BUMP: f32 = 1.0;
/// The filter follows its glide in steps of so many samples.
const FILTER_STEP: u32 = 32;
/// Music that was told to stop does so once it is this quiet.
const UNHEARD: f32 = 0.0005;

pub struct Player {
    recording: Recording,
    resampler: Resampler,
    filter: LowPass,
    gain: Glide,
    hertz: Glide,
    wanted: bool,
    /// Samples since the start of the recording, at the rate that is played;
    /// none while it is silent.
    place: Option<u64>,
}

impl Player {
    pub fn new() -> Player {
        let recording = Recording::new();
        let resampler = Resampler::new(recording.rate(), RATE);
        let hertz = Glide::at(BRIGHT_HERTZ);
        Player {
            recording,
            resampler,
            filter: LowPass::new(BRIGHT_HERTZ),
            gain: Glide::at(0.0),
            hertz,
            wanted: false,
            place: None,
        }
    }

    pub fn set(&mut self, music: Music) {
        // Three glides of this length get as near as makes no difference.
        let seconds = (f32::from(music.glide_ms) / 3000.0).max(0.01);
        let hertz = MUFFLED_HERTZ
            * (BRIGHT_HERTZ / MUFFLED_HERTZ)
                .powf(music.brightness.clamp(0.0, 1.0));
        self.gain
            .towards(if music.playing { music.gain } else { 0.0 }, seconds);
        self.hertz.towards(hertz, seconds);
        self.wanted = music.playing;
        if self.wanted && self.place.is_none() {
            self.place = Some(0);
        }
    }

    /// Samples since the start of the recording; none while it does not play.
    pub fn place(&self) -> Option<u64> {
        self.place
    }

    pub fn next(&mut self) -> [f32; 2] {
        let Some(place) = self.place else { return [0.0; 2] };
        let (gain, hertz) = (self.gain.next(), self.hertz.next());
        if !self.wanted && gain < UNHEARD {
            self.rewind();
            return [0.0; 2];
        }
        if place.is_multiple_of(u64::from(FILTER_STEP)) {
            self.filter.close_at(hertz);
        }
        let length = self.recording.length() * u64::from(RATE)
            / u64::from(self.recording.rate());
        self.place = Some((place + 1) % length.max(1));
        let sample = self.resampler.next(|| self.recording.next());
        self.filter.next(sample).map(|side| side * gain)
    }

    fn rewind(&mut self) {
        self.recording.rewind();
        self.resampler = Resampler::new(self.recording.rate(), RATE);
        self.place = None;
    }
}

/// The recording, decoded a little at a time as it is played.
struct Recording {
    reader: SliceReader<'static, f32>,
    /// What is decoded: left, right, left, right.
    ready: [f32; 1024],
    filled: usize,
    played: usize,
}

impl Recording {
    fn new() -> Recording {
        let mut recording = Recording {
            reader: SliceReader::new(RECORDING),
            ready: [0.0; 1024],
            filled: 0,
            played: 0,
        };
        recording.rewind(); // The first time, the decoder looks where every frame starts. Later there is no time for it.
        recording
    }

    fn rate(&self) -> u32 {
        self.reader.sample_rate()
    }

    /// Samples of one side.
    fn length(&self) -> u64 {
        self.reader.total_samples().unwrap_or(0)
    }

    fn rewind(&mut self) {
        let _ = self.reader.seek(0); // If it cannot, `next` finds nothing more to read and is silent.
        (self.filled, self.played) = (0, 0);
    }

    /// The next sample of both sides. After the last comes the first.
    fn next(&mut self) -> [f32; 2] {
        if self.played == self.filled {
            self.read_on();
            if self.filled == 0 {
                self.rewind();
                self.read_on();
            }
        }
        let Some(&[left, right]) =
            self.ready[self.played..self.filled].first_chunk()
        else {
            return [0.0; 2];
        };
        self.played += 2;
        [left, right]
    }

    fn read_on(&mut self) {
        self.played = 0;
        self.filled = self.reader.read(&mut self.ready).unwrap_or(0);
    }
}

/// A value on its way to another, ever slower the nearer it gets.
struct Glide {
    now: f32,
    to: f32,
    share: f32,
}

impl Glide {
    fn at(value: f32) -> Glide {
        Glide { now: value, to: value, share: 0.0 }
    }

    /// Two thirds of the way are done after `seconds`.
    fn towards(&mut self, to: f32, seconds: f32) {
        self.to = to;
        self.share = 1.0 - (-1.0 / (seconds * RATE as f32)).exp();
    }

    fn next(&mut self) -> f32 {
        self.now += (self.to - self.now) * self.share;
        self.now
    }
}

/// Keeps what is below a pitch and takes away what is above it: the filter of
/// second order that Web Audio calls "lowpass".
struct LowPass {
    input: [f32; 3],
    output: [f32; 2],
    /// What each side still has to come from the samples before.
    left_over: [[f32; 2]; 2],
}

impl LowPass {
    fn new(hertz: f32) -> LowPass {
        let mut filter = LowPass {
            input: [0.0; 3],
            output: [0.0; 2],
            left_over: [[0.0; 2]; 2],
        };
        filter.close_at(hertz);
        filter
    }

    fn close_at(&mut self, hertz: f32) {
        let (sine, cosine) = (TAU * hertz / RATE as f32).sin_cos();
        let width = sine / (2.0 * from_decibels(BUMP));
        let whole = 1.0 + width;
        self.input = [
            (1.0 - cosine) / 2.0 / whole,
            (1.0 - cosine) / whole,
            (1.0 - cosine) / 2.0 / whole,
        ];
        self.output = [-2.0 * cosine / whole, (1.0 - width) / whole];
    }

    fn next(&mut self, sample: [f32; 2]) -> [f32; 2] {
        std::array::from_fn(|side| {
            let (x, later) = (sample[side], &mut self.left_over[side]);
            let y = self.input[0] * x + later[0];
            later[0] = self.input[1] * x - self.output[0] * y + later[1];
            later[1] = self.input[2] * x - self.output[1] * y;
            y
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOUD: Music =
        Music { playing: true, gain: 1.0, brightness: 1.0, glide_ms: 0 };

    fn play(player: &mut Player, samples: u32) {
        for _ in 0..samples {
            player.next();
        }
    }

    #[test]
    fn the_recording_goes_round_without_a_seam() {
        let mut recording = Recording::new();
        assert_eq!(
            (recording.rate(), recording.length()),
            (44_100, 160 * 44_100)
        );
        assert_eq!(
            recording.reader.channels(),
            Some(nanomp3::Channels::Stereo)
        );
        let start: Vec<[f32; 2]> =
            (0..5000).map(|_| recording.next()).collect();
        assert!(
            start
                .iter()
                .any(|[left, right]| left.abs() > 0.05 && left != right)
        );
        for _ in 5000..recording.length() - 1 {
            recording.next();
        }
        let last = recording.next();
        let again: Vec<[f32; 2]> =
            (0..5000).map(|_| recording.next()).collect();
        assert_eq!(start, again, "it starts again from its very first sample");
        assert!((last[0] - again[0][0]).abs() < 0.1, "with no click");
    }

    #[test]
    fn its_place_is_told_only_while_it_plays() {
        let mut player = Player::new();
        assert_eq!((player.next(), player.place()), ([0.0; 2], None));
        player.set(LOUD);
        play(&mut player, 480);
        assert_eq!(player.place(), Some(480));
        player.set(Music { playing: false, ..LOUD });
        assert_eq!(player.place(), Some(480), "it fades out first");
        play(&mut player, RATE);
        assert_eq!((player.next(), player.place()), ([0.0; 2], None));
        player.set(LOUD);
        player.next();
        assert_eq!(player.place(), Some(1), "and starts from the beginning");
    }

    #[test]
    fn the_filter_lets_low_tones_through_and_stops_high_ones() {
        let loudest = |hertz: f32| {
            let mut filter = LowPass::new(1000.0);
            let tone = |n: u32| (TAU * hertz * n as f32 / RATE as f32).sin();
            (0..RATE / 4)
                .map(|n| filter.next([tone(n); 2])[1].abs())
                .skip(4000)
                .fold(0.0, f32::max)
        };
        assert!((loudest(100.0) - 1.0).abs() < 0.01, "{}", loudest(100.0));
        assert!(
            (loudest(1000.0) - from_decibels(BUMP)).abs() < 0.01,
            "{}",
            loudest(1000.0)
        );
        assert!(loudest(8000.0) < 0.02, "{}", loudest(8000.0));
    }
}
