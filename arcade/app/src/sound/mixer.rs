//! The loudspeaker's end: every sound that is playing, and the music, added up.
use super::compressor::Compressor;
use super::music::MusicPlayer;
use super::stopwatch::Stopwatch;
use std::f32::consts::FRAC_PI_2;
use std::sync::Arc;
use std::sync::mpsc::Receiver;
use struthio::host::Music;

/// The game's sounds go through the compressor; the music does not. Nothing
/// here waits, and nothing asks for memory or gives it back once it plays: the
/// thread that calls `fill` has a few thousandths of a second.
pub struct Mixer {
    commands: Receiver<Command>,
    /// The oldest first.
    playing: Vec<Playing>,
    compressor: Compressor,
    music: MusicPlayer,
    stopwatch: Arc<Stopwatch>,
}

/// What the game's end tells this one.
pub(super) enum Command {
    Play(Playing),
    Music(Music),
}

/// Sounds that can play at once. One more cuts off the oldest.
const MOST_PLAYING: usize = 32;

impl Mixer {
    pub(super) fn new(
        commands: Receiver<Command>,
        stopwatch: Arc<Stopwatch>,
    ) -> Mixer {
        Mixer {
            commands,
            playing: Vec::with_capacity(MOST_PLAYING),
            compressor: Compressor::new(),
            music: MusicPlayer::new(),
            stopwatch,
        }
    }

    /// The next samples, `SAMPLE_RATE` a second: left, right, left, right.
    pub fn fill(&mut self, samples: &mut [f32]) {
        while let Ok(command) = self.commands.try_recv() {
            self.obey(command);
        }
        self.stopwatch.set(self.music.place());
        for both in samples.as_chunks_mut::<2>().0 {
            *both = self.next();
        }
    }

    fn obey(&mut self, command: Command) {
        match command {
            Command::Music(music) => self.music.set(music),
            Command::Play(sound) => {
                if self.playing.len() == MOST_PLAYING {
                    self.playing.remove(0);
                }
                self.playing.push(sound);
            }
        }
    }

    /// The next sample of both sides.
    fn next(&mut self) -> [f32; 2] {
        let mut sounds = [0.0; 2];
        self.playing.retain_mut(|sound| {
            let Some([left, right]) = sound.next() else { return false };
            sounds[0] += left;
            sounds[1] += right;
            true
        });
        let sounds = self.compressor.next(sounds);
        let music = self.music.next();
        [0, 1].map(|side| (sounds[side] + music[side]).clamp(-1.0, 1.0))
    }
}

/// A sound that is playing.
pub(super) struct Playing {
    samples: Arc<[f32]>,
    /// How many of its samples are played, and how many more are with each one
    /// that the loudspeaker is given.
    place: f64,
    speed: f64,
    /// How loud it is on the left and on the right.
    sides: [f32; 2],
}

impl Playing {
    /// A sound at its start, as far to one side as `pan`: -1 is the left, 1 the
    /// right.
    pub fn new(
        samples: Arc<[f32]>,
        speed: f64,
        gain: f32,
        pan: f32,
    ) -> Playing {
        // As loud in the middle as at either side.
        let (right, left) = ((pan + 1.0) / 2.0 * FRAC_PI_2).sin_cos();
        let sides = [left * gain, right * gain];
        Playing { samples, place: 0.0, speed, sides }
    }

    /// Its next sample on both sides, on the straight line between two of its
    /// own; none once it is over.
    fn next(&mut self) -> Option<[f32; 2]> {
        let whole = self.place as usize;
        let before = *self.samples.get(whole)?;
        let after = self.samples.get(whole + 1).copied().unwrap_or(0.0);
        let sample = before + (after - before) * self.place.fract() as f32;
        self.place += self.speed;
        Some(self.sides.map(|side| side * sample))
    }
}
