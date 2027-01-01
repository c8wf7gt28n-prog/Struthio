//! The music: one recording, round and round without a seam, as loud and as
//! bright as the game wants it.
use super::low_pass::LowPass;
use super::resampler::Resampler;
use super::samples;
use nanomp3::SliceReader;
use struthio::audio::SAMPLE_RATE;
use struthio::host::Music;

pub struct MusicPlayer {
    recording: Recording,
    resampler: Resampler,
    filter: LowPass,
    gain: Glide,
    /// Where the filter closes.
    hertz: Glide,
    wanted: bool,
    /// Samples since the start of the recording, at the rate that is played;
    /// none while it is silent.
    place: Option<u64>,
    /// How many such samples there are in all.
    length: u64,
}

/// Where the filter closes when the music is fully muffled, and when it is as
/// recorded.
const MUFFLED_HERTZ: f32 = 300.0;
const BRIGHT_HERTZ: f32 = 20_000.0;
/// The filter follows its glide in steps of so many samples.
const FILTER_STEP: u64 = 32;
/// Music that was told to stop does so once it is this quiet.
const UNHEARD: f32 = 0.0005;

impl MusicPlayer {
    pub fn new() -> MusicPlayer {
        let recording = Recording::new();
        let (from, to) = (recording.rate(), SAMPLE_RATE);
        MusicPlayer {
            resampler: Resampler::new(from, to),
            filter: LowPass::new(BRIGHT_HERTZ),
            gain: Glide::at(0.0),
            hertz: Glide::at(BRIGHT_HERTZ),
            wanted: false,
            place: None,
            length: recording.length() * u64::from(to) / u64::from(from),
            recording,
        }
    }

    /// How the music is to sound from now on.
    pub fn set(&mut self, music: Music) {
        // After three times this long a glide is as near as makes no
        // difference. The shortest is just long enough not to click.
        let seconds = (f32::from(music.glide_ms) / 3000.0).max(0.01);
        let gain = if music.playing { music.gain } else { 0.0 };
        self.gain.towards(gain, seconds);
        self.hertz.towards(closing_hertz(music.brightness), seconds);
        self.wanted = music.playing;
        if self.wanted {
            self.place.get_or_insert(0);
        }
    }

    /// Samples since the start of the recording; none while it does not play.
    pub fn place(&self) -> Option<u64> {
        self.place
    }

    /// The next sample of both sides.
    pub fn next(&mut self) -> [f32; 2] {
        let Some(place) = self.place else { return [0.0; 2] };
        let gain = self.gain.next();
        let hertz = self.hertz.next();
        if !self.wanted && gain < UNHEARD {
            self.rewind();
            return [0.0; 2];
        }
        if place.is_multiple_of(FILTER_STEP) {
            self.filter.close_at(hertz);
        }
        self.place = Some((place + 1) % self.length);
        let sample = self.resampler.next(|| self.recording.next());
        self.filter.next(sample).map(|side| side * gain)
    }

    fn rewind(&mut self) {
        self.recording.rewind();
        self.resampler.rewind();
        self.place = None;
    }
}

/// Where the filter closes for a brightness from 0 to 1. Each step sounds as
/// big as the last.
fn closing_hertz(brightness: f32) -> f32 {
    MUFFLED_HERTZ * (BRIGHT_HERTZ / MUFFLED_HERTZ).powf(brightness)
}

/// A value on its way to another, ever slower the nearer it gets.
struct Glide {
    now: f32,
    to: f32,
    /// How much of the way is done with each sample.
    share: f32,
}

impl Glide {
    fn at(value: f32) -> Glide {
        Glide { now: value, to: value, share: 0.0 }
    }

    /// Nearly two thirds of the way are done after `seconds`.
    fn towards(&mut self, to: f32, seconds: f32) {
        self.to = to;
        self.share = 1.0 - (-1.0 / samples(seconds)).exp();
    }

    fn next(&mut self) -> f32 {
        self.now += (self.to - self.now) * self.share;
        self.now
    }
}

/// The recording, decoded a little at a time as it is played.
struct Recording {
    reader: SliceReader<'static, f32>,
    /// Samples of both sides. What is decoded and not yet played lies from
    /// `played` to `filled`.
    ready: [[f32; 2]; READ_AT_ONCE],
    filled: usize,
    played: usize,
}

/// Samples of both sides that are decoded at a time.
const READ_AT_ONCE: usize = 512;

static RECORDING: &[u8] =
    include_bytes!("../../../assets/audio/tarmac-at-midnight-loop.mp3");

impl Recording {
    fn new() -> Recording {
        let mut recording = Recording {
            reader: SliceReader::new(RECORDING),
            ready: [[0.0; 2]; READ_AT_ONCE],
            filled: 0,
            played: 0,
        };
        // The first time, the decoder looks where every frame starts. Later
        // there is no time for it.
        recording.rewind();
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
        // If it cannot, `next` finds nothing more to read and is silent.
        let _ = self.reader.seek(0);
        (self.filled, self.played) = (0, 0);
    }

    /// The next sample of both sides. After the last comes the first.
    fn next(&mut self) -> [f32; 2] {
        if self.played == self.filled {
            self.read_on();
        }
        if self.filled == 0 {
            self.rewind();
            self.read_on();
        }
        let decoded = &self.ready[..self.filled];
        let Some(&sample) = decoded.get(self.played) else {
            return [0.0; 2];
        };
        self.played += 1;
        sample
    }

    fn read_on(&mut self) {
        let ready = self.ready.as_flattened_mut();
        self.filled = self.reader.read(ready).unwrap_or(0) / 2;
        self.played = 0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOUD: Music =
        Music { playing: true, gain: 1.0, brightness: 1.0, glide_ms: 0 };

    fn play(player: &mut MusicPlayer, samples: u32) {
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
        let mut player = MusicPlayer::new();
        assert_eq!((player.next(), player.place()), ([0.0; 2], None));
        player.set(LOUD);
        play(&mut player, 480);
        assert_eq!(player.place(), Some(480));
        player.set(Music { playing: false, ..LOUD });
        assert_eq!(player.place(), Some(480), "it fades out first");
        play(&mut player, SAMPLE_RATE);
        assert_eq!((player.next(), player.place()), ([0.0; 2], None));
        player.set(LOUD);
        player.next();
        assert_eq!(player.place(), Some(1), "and starts from the beginning");
    }
}
