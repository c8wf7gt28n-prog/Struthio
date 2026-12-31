use super::{space::Room, RATE};
use std::{f32::consts::TAU, io::Cursor};
use symphonia::core::{
    audio::SampleBuffer,
    codecs::Decoder,
    formats::{FormatOptions, FormatReader},
    io::MediaSourceStream,
    probe::Hint,
};

const MUSIC: &[u8] = include_bytes!("../../assets/music.mp3");
const HZ: f32 = RATE as f32;

// Stream the enhanced master one MP3 packet at a time. Decoding the
// full track to floats at startup would use nearly 60 MiB on every device.
struct Music {
    reader: Box<dyn FormatReader>,
    decoder: Box<dyn Decoder>,
    pcm: SampleBuffer<f32>,
    at: usize,
}
impl Music {
    fn open() -> Option<Self> {
        let source = MediaSourceStream::new(Box::new(Cursor::new(MUSIC)), Default::default());
        let settings = FormatOptions {
            enable_gapless: true,
            ..Default::default()
        };
        let reader = symphonia::default::get_probe()
            .format(
                Hint::new().with_extension("mp3"),
                source,
                &settings,
                &Default::default(),
            )
            .ok()?
            .format;
        let params = &reader.default_track()?.codec_params;
        if params.sample_rate? != RATE || params.channels?.count() != 2 {
            return None;
        }
        let decoder = symphonia::default::get_codecs()
            .make(params, &Default::default())
            .ok()?;
        // An MPEG-1 Layer III packet contains two 576-frame granules.
        let frames = 2 * 576;
        let spec = symphonia::core::audio::SignalSpec::new(RATE, params.channels?);
        Some(Self {
            reader,
            decoder,
            pcm: SampleBuffer::new(frames, spec),
            at: 0,
        })
    }
    fn frame(&mut self) -> [f32; 2] {
        if self.at >= self.pcm.len() {
            let packet = match self.reader.next_packet() {
                Ok(packet) => packet,
                Err(_) => {
                    // The master already overlaps the ending and opening.
                    // Supply the next loop immediately, without a silent frame.
                    let Some(fresh) = Self::open() else {
                        return [0.; 2];
                    };
                    *self = fresh;
                    let Ok(first) = self.reader.next_packet() else {
                        return [0.; 2];
                    };
                    first
                }
            };
            let Ok(block) = self.decoder.decode(&packet) else {
                return [0.; 2];
            };
            self.pcm.copy_interleaved_ref(block);
            // Encoding nudges the master's quiet loop endpoints away from zero.
            // Cancel only the residual offset, tapering over 0.36 ms on each
            // side. Symphonia has already removed encoder delay and padding.
            if packet.trim_start() > 0 || packet.trim_end() > 0 {
                let pcm = self.pcm.samples_mut();
                let tail = packet.trim_end() > 0;
                let count = pcm.len() / 2;
                if count >= 16 {
                    let idx = |i| if tail { 2 * (count - 1 - i) } else { 2 * i };
                    let offset = [pcm[idx(0)], pcm[idx(0) + 1]];
                    for i in 0..16 {
                        let gain = 1. - i as f32 / 16.;
                        pcm[idx(i)] -= gain * offset[0];
                        pcm[idx(i) + 1] -= gain * offset[1];
                    }
                }
            }
            self.at = 0;
            if self.pcm.len() < 2 {
                return [0.; 2];
            }
        }
        let i = self.at;
        self.at += 2;
        [self.pcm.samples()[i], self.pcm.samples()[i + 1]]
    }
}

#[derive(Debug)]
pub(super) struct Cue {
    start: f32,
    end: f32,
    seconds: f32,
    amp: f32,
    noise: f32,
    pan: f32,
    pub(super) duck: f32,
    pub(super) stage: usize,
    delay: u32,
    pan_end: f32,
}
impl Cue {
    pub(super) fn new(start: f32, end: f32, seconds: f32, amp: f32, noise: f32, pan: f32) -> Self {
        Self {
            start,
            end,
            seconds,
            amp,
            noise,
            pan,
            duck: 0.,
            stage: 0,
            delay: 0,
            pan_end: pan,
        }
    }
    pub(super) fn after(mut self, ms: u32) -> Self {
        self.delay = ms * RATE / 1000;
        self
    }
    pub(super) fn sweep(mut self, to: f32) -> Self {
        self.pan_end = to.clamp(-0.8, 0.8);
        self
    }
}
struct Voice {
    cue: Cue,
    age: u32,
    duration: u32,
    phase: f32,
    air: f32,
    body: f32,
    rnd: u32,
    left: f32,
    right: f32,
    move_left: f32,
    move_right: f32,
}
impl Voice {
    fn new(cue: Cue, rnd: u32) -> Self {
        let left = (1. - cue.pan).sqrt();
        let right = (1. + cue.pan).sqrt();
        let duration = (cue.seconds * HZ) as u32;
        let move_left = ((1. - cue.pan_end).sqrt() - left) / duration as f32;
        let move_right = ((1. + cue.pan_end).sqrt() - right) / duration as f32;
        Self {
            move_left,
            move_right,
            cue,
            age: 0,
            duration,
            phase: 0.,
            air: 0.,
            body: 0.,
            rnd,
            left,
            right,
        }
    }
    fn tick(&mut self) -> [f32; 2] {
        if self.cue.delay > 0 {
            self.cue.delay -= 1;
            return [0.; 2];
        }
        self.left += self.move_left;
        self.right += self.move_right;
        let c = &self.cue;
        let t = self.age as f32 / self.duration as f32;
        let attack = if c.noise > 0.5 { 380. } else { 115. };
        let mut env = (self.age as f32 / attack).min(1.) * (1. - t).powi(4);
        // Two feather brushes with a short air gap for the same downstroke.
        if c.noise > 0.5 {
            env += 0.23 * (1. - ((t - 0.42) / 0.14).abs()).max(0.).powi(2);
        }
        self.age += 1;
        self.phase += TAU * (c.end + (c.start - c.end) * (1. - t).powi(5)) / HZ;
        self.rnd ^= self.rnd << 13;
        self.rnd ^= self.rnd >> 17;
        self.rnd ^= self.rnd << 5;
        let white = self.rnd as i32 as f32 / 2147483648.;
        self.air += 0.39 * (white - self.air);
        self.body += 0.056 * (self.air - self.body);
        let tone = 0.8 * self.phase.sin() + 0.2 * (2.67 * self.phase).sin();
        let hit = c.amp * env * ((1. - c.noise) * tone + c.noise * 2.8 * (self.air - self.body));
        [self.left * hit, self.right * hit]
    }
}
pub(super) struct Mixer {
    music: Option<Music>,
    voices: Vec<Voice>,
    seed: u32,
    duck: f32,
    target: f32,
    remain: u32,
    fade: f32,
    room: Room,
    music_low: [f32; 2],
}
fn limit(sample: f32) -> f32 {
    let a = sample.abs();
    if a < 0.68 {
        return sample;
    }
    sample.signum() * (0.68 + 0.26 * (1. - (-(a - 0.68) / 0.26).exp()))
}
impl Mixer {
    pub(super) fn new() -> Self {
        Self {
            music: Music::open(),
            voices: Vec::with_capacity(24),
            seed: 324451,
            duck: 0.,
            target: 0.,
            remain: 0,
            fade: 0.,
            room: Room::new(),
            music_low: [0.; 2],
        }
    }
    pub(super) fn quiet(&mut self) {
        if self.fade > 0. {
            self.room.clear();
            self.music_low.fill(0.);
        }
        self.voices.clear();
        self.fade = 0.;
        self.remain = 0;
        self.duck = 0.;
        self.target = 0.;
    }
    pub(super) fn play(&mut self, cue: Cue) {
        self.room.place(cue.stage);
        if self.voices.len() >= 24 {
            // Retire a fading decorative cue before a still-audible attack.
            let weight = |v: &Voice| {
                v.cue.amp * (1. - v.age as f32 / v.duration as f32).powi(4) + v.cue.duck
            };
            let victim = self
                .voices
                .iter()
                .enumerate()
                .min_by(|(_, a), (_, b)| weight(a).total_cmp(&weight(b)))
                .unwrap()
                .0;
            if weight(&self.voices[victim]) > cue.amp + cue.duck {
                return;
            }
            self.voices.swap_remove(victim);
        }
        if cue.duck > 0. {
            self.target = self.target.max(cue.duck);
            self.remain = (HZ * (0.038 + cue.duck * 0.10)) as u32;
        }
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        self.voices.push(Voice::new(cue, self.seed | 1));
    }
    pub(super) fn render(&mut self, out: &mut [f32]) {
        for pair in out.as_chunks_mut::<2>().0 {
            let music = self.music.as_mut().map_or([0.; 2], Music::frame);
            let (mut l, mut r) = (0., 0.);
            self.voices.retain_mut(|v| {
                let [a, b] = v.tick();
                l += a;
                r += b;
                v.age < v.duration
            });
            let mut signals = self.room.render([l, r]);
            if self.remain > 0 {
                self.remain -= 1;
            } else {
                self.target = 0.;
            }
            self.duck += (self.target - self.duck)
                * if self.target > self.duck {
                    0.0047
                } else {
                    0.00024
                };
            // Pull the music's presence range back for each priority effect
            // while retaining low-end weight. The split recombines exactly at rest.
            for ch in 0..2 {
                let low = &mut self.music_low[ch];
                *low += 0.069 * (music[ch] - *low); // approximately 500 Hz
                let bed = music[ch] * (1. - self.duck) + 0.64 * self.duck * *low;
                signals[ch] += 0.68 * bed;
            }
            self.fade = (self.fade + 1. / 640.).min(1.);
            // Link the soft knee between ears so overloads cannot steer the image.
            let peak = signals[0].abs().max(signals[1].abs());
            let makeup = if peak > 0.68 { limit(peak) / peak } else { 1. };
            pair[0] = self.fade * signals[0] * makeup;
            pair[1] = self.fade * signals[1] * makeup;
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn timed_reflections_and_pan() {
        let mut mix = Mixer::new();
        mix.music = None;
        let mut samples = vec![0.; RATE as usize];
        mix.play(
            Cue::new(1000., 200., 0.24, 0.3, 0.2, -0.7)
                .after(11)
                .sweep(0.7),
        );
        mix.render(&mut samples);
        let offset = (11 * RATE / 1000 * 2) as usize;
        assert!(samples[..offset].iter().all(|&s| s == 0.));
        let power = |slice: &[f32], ch: usize| {
            slice
                .as_chunks::<2>()
                .0
                .iter()
                .map(|p| p[ch] * p[ch])
                .sum::<f32>()
        };
        let head = &samples[offset..offset + 1024];
        let tail = &samples[offset + 13800..offset + 15800];
        assert!(power(head, 0) > power(head, 1) * 2.);
        assert!(power(tail, 1) > power(tail, 0));
    }
    #[test]
    fn entire_mp3_repeats_without_a_gap() {
        let mut music = Music::open().unwrap();
        let count = music
            .reader
            .default_track()
            .unwrap()
            .codec_params
            .n_frames
            .unwrap();
        assert_eq!(count, 7_814_812, "encoder delay or padding was not trimmed");
        let mut first = Vec::new();
        let mut prior = [0.; 2];
        let mut peak = 0f32;
        for i in 0..count {
            let frame = music.frame();
            if i < 8192 {
                first.push(frame);
            }
            peak = peak.max(frame[0].abs()).max(frame[1].abs());
            prior = frame;
        }
        assert!(peak > 0.7 && peak < 0.8);
        for (i, frame) in first.iter().enumerate() {
            let next = music.frame();
            if i == 0 {
                for ch in 0..2 {
                    assert!((next[ch] - prior[ch]).abs() <= 3. / 32768.);
                }
            }
            assert_eq!(&next, frame, "loop offset {i}");
        }
    }
    #[test]
    fn bundled_music_and_cues() {
        let mut mix = Mixer::new();
        assert!(mix.music.is_some());
        let mut samples = vec![0.; RATE as usize * 6];
        mix.render(&mut samples);
        assert!(samples.iter().any(|s| s.abs() > 0.02));
        assert!(samples.chunks(2).any(|s| (s[0] - s[1]).abs() > 0.002));
        mix.music = None;
        for _ in 0..38 {
            let mut hit = Cue::new(421., 106., 0.39, 0.41, 0.68, 0.55);
            hit.duck = 0.48;
            mix.play(hit);
        }
        assert_eq!(mix.voices.len(), 24);
        mix.render(&mut samples[..2048]);
        assert!(mix.duck > 0.4);
        assert!(samples.iter().all(|s| s.is_finite() && s.abs() <= 0.941));
        mix.quiet();
        mix.render(&mut samples);
        assert!(samples.iter().all(|&s| s == 0.));
    }
}
