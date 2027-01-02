//! The game's sounds, written out to be listened to: each sound as its own
//! WAV, all of them one after another with a second between, and a short
//! scene directed as the game directs it (panned, pitched, capped, and with
//! the music dipped and muffled under it).
//!
//!     cargo run --release --example audio_show -- some/directory music.f32
//!
//! writes `some/directory/audio/<name>.wav`, `some/directory/audio_reel.wav`
//! and `some/directory/audio_scene.wav`. The music is optional; the game's
//! loop, decoded to what this reads, is made by
//!
//!     ffmpeg -i assets/audio/tarmac-at-midnight-loop.mp3 -ac 1 -ar 48000 -f f32le music.f32
use std::f32::consts::{FRAC_PI_4, TAU};
use std::path::{Path, PathBuf};
use std::time::Instant;

use struthio::audio::{Director, Instrument, Moment, SAMPLE_RATE, Sound};
use struthio::host::{Music, Request};
use struthio::sim::event::{Death, Event};
use struthio::sim::state::{Class, Flap, State};

/// The silence between the sounds of the reel.
const REEL_GAP_SAMPLES: usize = SAMPLE_RATE as usize;
/// The scene is brought up to this peak, to be heard without the music.
const SCENE_PEAK: f32 = 0.9;
/// Music that has been stopped and has faded below this is switched off.
const FADED_OUT_GAIN: f32 = 0.001;
/// The scene is directed sixty times a second.
const SAMPLES_A_FRAME: usize = SAMPLE_RATE as usize / 60;

fn main() -> std::io::Result<()> {
    let mut arguments = std::env::args().skip(1);
    let directory =
        PathBuf::from(arguments.next().unwrap_or_else(|| "audio_show".into()));
    let music = arguments
        .next()
        .map(|path| read_music(&path))
        .transpose()?
        .unwrap_or_default();
    std::fs::create_dir_all(directory.join("audio"))?;

    let started = Instant::now();
    let instrument = Instrument::build();
    let took = started.elapsed();

    let mut reel = Vec::new();
    let mut total = 0;
    println!(
        "{:<12} {:>8} {:>8} {:>7} {:>9}",
        "sound", "samples", "ms", "peak", "loudness"
    );
    for sound in Sound::ALL {
        let samples = instrument.samples(sound);
        let peak =
            samples.iter().fold(0f32, |peak, sample| peak.max(sample.abs()));
        let loudness =
            (samples.iter().map(|sample| sample * sample).sum::<f32>()
                / samples.len() as f32)
                .sqrt();
        let ms = instrument.length_ms(sound);
        let name = format!("{sound:?}");
        println!(
            "{name:<12} {:>8} {ms:>8.0} {peak:>7.3} {loudness:>9.4}",
            samples.len()
        );
        write_wav(
            &directory.join("audio").join(format!("{name}.wav")),
            samples,
            1,
        )?;
        reel.extend_from_slice(samples);
        reel.resize(reel.len() + REEL_GAP_SAMPLES, 0.0);
        total += samples.len();
    }
    write_wav(&directory.join("audio_reel.wav"), &reel, 1)?;
    write_wav(
        &directory.join("audio_scene.wav"),
        &scene(&instrument, &music),
        2,
    )?;
    println!(
        "{total} samples in all ({:.2} MB), synthesised in {took:.1?}",
        total as f64 * 4.0 / 1e6
    );
    Ok(())
}

/// What the rules report in the scene: when, what, and where the player was.
fn script() -> Vec<(f64, Event, i64)> {
    let mut script = Vec::new();
    for flap in 0..10 {
        script.push((
            1000.0 + 180.0 * flap as f64,
            Event::Flap(Flap::Straight),
            10 + 24 * flap,
        ));
    }
    for chain in 1..=6 {
        script.push((
            3000.0 + 260.0 * chain as f64,
            Event::EggTaken { actor: chain, chain },
            30 * chain,
        ));
    }
    for count in 1..=6 {
        script.push((
            5000.0 + 650.0 * count as f64,
            Event::Ring { order: count, count },
            240 - 36 * count,
        ));
    }
    script.push((10_000.0, Event::GoldRingOpen { round: 1 }, 114));
    script.push((12_000.0, Event::GoldRing, 114));
    script.push((
        12_050.0,
        Event::RoundClear { round: 1, blasted: 3, clean: true },
        114,
    ));
    script.push((17_000.0, Event::JoustClash { a: 0, b: 2 }, 30));
    script.push((
        17_600.0,
        Event::JoustWin { rival: 2, class: Class::Bounder, x: 0, y: 0 },
        30,
    ));
    script.push((
        18_600.0,
        Event::JoustWin { rival: 3, class: Class::Hunter, x: 0, y: 0 },
        114,
    ));
    script.push((
        19_600.0,
        Event::JoustWin { rival: 4, class: Class::Shadow, x: 0, y: 0 },
        200,
    ));
    script.push((
        21_000.0,
        Event::PlayerDeath { cause: Death::Joust, x: 0, y: 0 },
        114,
    ));
    script
}

/// What the session tells the director in the scene, and when.
const MOMENTS: [(f64, Moment); 6] = [
    (0.0, Moment::RunStart),
    (14_500.0, Moment::Pause),
    (16_000.0, Moment::Resume),
    (21_100.0, Moment::GameOver),
    (23_500.0, Moment::Record),
    (26_000.0, Moment::Title),
];

const SCENE_FRAMES: usize = 28 * 60;

/// The least a host does with what the director asks for: a stereo mix, left
/// and right in turn, of the sounds over the music loop.
struct Host<'a> {
    instrument: &'a Instrument,
    /// The loop, mono, at `SAMPLE_RATE`; empty when there is none to play.
    music: &'a [f32],
    wanted: Music,
    gain: f32,
    cutoff_hz: f32,
    /// The two stages of the music's low-pass filter.
    muffled: [f32; 2],
    /// Where in the loop the music is, in samples, while it plays.
    music_at: Option<usize>,
    mix: Vec<f32>,
}

impl Host<'_> {
    fn carry_out(&mut self, request: Request, frame: usize) {
        match request {
            Request::Play { sound, gain, pan, pitch } => {
                let samples =
                    self.instrument.samples(Sound::ALL[usize::from(sound)]);
                lay(
                    &mut self.mix,
                    frame * SAMPLES_A_FRAME,
                    samples,
                    gain,
                    pan,
                    pitch,
                );
            }
            Request::Music(wanted) => {
                self.wanted = wanted;
                if wanted.playing && !self.music.is_empty() {
                    self.music_at.get_or_insert(0);
                }
            }
            _ => {}
        }
    }

    /// Adds one frame of the music, gliding towards the mix that is wanted.
    fn play_music(&mut self, frame: usize) {
        let Some(start) = self.music_at else { return };
        let glide_samples = f32::from(self.wanted.glide_ms.max(30)) / 3000.0
            * SAMPLE_RATE as f32;
        let wanted_hz =
            300.0 * (20_000.0f32 / 300.0).powf(self.wanted.brightness);
        if self.mix.len() < (frame + 1) * SAMPLES_A_FRAME * 2 {
            self.mix.resize((frame + 1) * SAMPLES_A_FRAME * 2, 0.0);
        }
        for step in 0..SAMPLES_A_FRAME {
            self.gain += (self.wanted.gain - self.gain) / glide_samples;
            self.cutoff_hz += (wanted_hz - self.cutoff_hz) / glide_samples;
            let open = 1.0
                - (-TAU * self.cutoff_hz.min(20_000.0) / SAMPLE_RATE as f32)
                    .exp();
            self.muffled[0] += (self.music[(start + step) % self.music.len()]
                - self.muffled[0])
                * open;
            self.muffled[1] += (self.muffled[0] - self.muffled[1]) * open;
            let at = (frame * SAMPLES_A_FRAME + step) * 2;
            self.mix[at] += self.muffled[1] * self.gain;
            self.mix[at + 1] += self.muffled[1] * self.gain;
        }
        let audible = self.wanted.playing || self.gain > FADED_OUT_GAIN;
        self.music_at =
            audible.then_some((start + SAMPLES_A_FRAME) % self.music.len());
    }
}

/// Directs the script as a session would and has a host carry it out.
fn scene(instrument: &Instrument, music: &[f32]) -> Vec<f32> {
    let silence =
        Music { playing: false, gain: 0.0, brightness: 1.0, glide_ms: 0 };
    let (music_at, mix) = (None, Vec::new());
    let mut host = Host {
        instrument,
        music,
        wanted: silence,
        gain: 0.0,
        cutoff_hz: 20_000.0,
        muffled: [0.0; 2],
        music_at,
        mix,
    };
    let mut director = Director::new(instrument);
    let mut state = State::new(1);
    let mut script = script().into_iter().peekable();
    let mut moments = MOMENTS.into_iter().peekable();
    for frame in 0..SCENE_FRAMES {
        let now_ms =
            (frame * SAMPLES_A_FRAME) as f64 * 1000.0 / f64::from(SAMPLE_RATE);
        director.clock(now_ms);
        if let Some(at) = host.music_at {
            director.music_at(at as f64 * 1000.0 / f64::from(SAMPLE_RATE));
        }
        while let Some((_, moment)) =
            moments.next_if(|(at_ms, _)| *at_ms <= now_ms)
        {
            director.moment(moment);
        }
        while let Some((_, event, x_px)) =
            script.next_if(|(at_ms, ..)| *at_ms <= now_ms)
        {
            state.player.body.x = x_px * 256;
            // The fallen rider stays down in this scene until the run is over.
            state.player.invulnerable =
                if matches!(event, Event::PlayerDeath { .. }) {
                    i64::MAX
                } else {
                    0
                };
            director.hear(&[event], &state);
        }
        for request in director.requests() {
            host.carry_out(request, frame);
        }
        host.play_music(frame);
    }
    let peak =
        host.mix.iter().fold(0f32, |peak, sample| peak.max(sample.abs()));
    host.mix.iter().map(|sample| sample * SCENE_PEAK / peak).collect()
}

/// Adds one playing of a sound to a stereo mix, starting at frame `start`.
fn lay(
    mix: &mut Vec<f32>,
    start: usize,
    samples: &[f32],
    gain: f32,
    pan: f32,
    pitch: f32,
) {
    let angle = (pan + 1.0) * FRAC_PI_4;
    let (left, right) = (gain * angle.cos(), gain * angle.sin());
    let frames = (samples.len() as f32 / pitch) as usize;
    if mix.len() < (start + frames) * 2 {
        mix.resize((start + frames) * 2, 0.0);
    }
    for frame in 0..frames {
        let place = frame as f32 * pitch;
        let (before, between) = (place as usize, place.fract());
        let after = samples.get(before + 1).copied().unwrap_or(0.0);
        let sample = samples[before] * (1.0 - between) + after * between;
        mix[(start + frame) * 2] += sample * left;
        mix[(start + frame) * 2 + 1] += sample * right;
    }
}

/// Reads the music loop as raw mono 32-bit floats at `SAMPLE_RATE`.
fn read_music(path: &str) -> std::io::Result<Vec<f32>> {
    let bytes = std::fs::read(path)?;
    Ok(bytes
        .as_chunks::<4>()
        .0
        .iter()
        .map(|sample| f32::from_le_bytes(*sample))
        .collect())
}

/// Writes samples as a sixteen-bit WAV; with two channels they are left and
/// right in turn.
fn write_wav(
    path: &Path,
    samples: &[f32],
    channels: u16,
) -> std::io::Result<()> {
    const BYTES_A_SAMPLE: u16 = 2;
    let data_bytes = samples.len() as u32 * u32::from(BYTES_A_SAMPLE);
    let mut file = Vec::with_capacity(44 + data_bytes as usize);
    file.extend_from_slice(b"RIFF");
    file.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    file.extend_from_slice(b"WAVEfmt ");
    file.extend_from_slice(&16u32.to_le_bytes());
    file.extend_from_slice(&1u16.to_le_bytes());
    file.extend_from_slice(&channels.to_le_bytes());
    file.extend_from_slice(&SAMPLE_RATE.to_le_bytes());
    file.extend_from_slice(
        &(SAMPLE_RATE * u32::from(channels * BYTES_A_SAMPLE)).to_le_bytes(),
    );
    file.extend_from_slice(&(channels * BYTES_A_SAMPLE).to_le_bytes());
    file.extend_from_slice(&(BYTES_A_SAMPLE * 8).to_le_bytes());
    file.extend_from_slice(b"data");
    file.extend_from_slice(&data_bytes.to_le_bytes());
    for sample in samples {
        file.extend_from_slice(
            &((sample.clamp(-1.0, 1.0) * f32::from(i16::MAX)).round() as i16)
                .to_le_bytes(),
        );
    }
    std::fs::write(path, file)
}
