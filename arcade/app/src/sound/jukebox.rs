//! The game's end: it learns the sounds, passes on what is to be played, and
//! knows where the music is.
use super::mixer::{Command, Mixer, Playing};
use super::stopwatch::Stopwatch;
use std::collections::HashMap;
use std::sync::Arc;
use std::sync::mpsc::{SyncSender, sync_channel};
use std::time::Instant;
use struthio::audio::SAMPLE_RATE;
use struthio::host::Music;

pub struct Jukebox {
    learnt: HashMap<u16, Learnt>,
    commands: SyncSender<Command>,
    stopwatch: Arc<Stopwatch>,
    /// How the game last asked for its music.
    music: Option<Music>,
    /// The player listens to music of their own, and the game's is silent.
    gives_way: bool,
}

/// A sound the game has taught it.
struct Learnt {
    /// Samples a second.
    rate: u32,
    samples: Arc<[f32]>,
}

/// Commands that can wait for the loudspeaker: as many as two minutes of play
/// give. Were there ever more, the latest would go unheard.
const MOST_COMMANDS: usize = 1024;

impl Jukebox {
    /// Both ends.
    pub fn new() -> (Jukebox, Mixer) {
        let (commands, received) = sync_channel(MOST_COMMANDS);
        let stopwatch = Arc::new(Stopwatch::new());
        let mixer = Mixer::new(received, stopwatch.clone());
        let jukebox = Jukebox {
            learnt: HashMap::new(),
            commands,
            stopwatch,
            music: None,
            gives_way: false,
        };
        (jukebox, mixer)
    }

    /// Keeps a sound, `rate` samples a second, for `play`.
    pub fn learn(&mut self, id: u16, rate: u32, samples: Vec<f32>) {
        self.learnt.insert(id, Learnt { rate, samples: samples.into() });
    }

    /// Plays a sound that it has learnt.
    pub fn play(&self, id: u16, gain: f32, pan: f32, pitch: f32) {
        let Some(Learnt { rate, samples }) = self.learnt.get(&id) else {
            return;
        };
        let speed =
            f64::from(pitch) * f64::from(*rate) / f64::from(SAMPLE_RATE);
        let playing = Playing::new(samples.clone(), speed, gain, pan);
        self.send(Command::Play(playing, Instant::now()));
    }

    /// How the music is to sound from now on.
    pub fn music(&mut self, wanted: Music) {
        self.music = Some(wanted);
        let playing = wanted.playing && !self.gives_way;
        self.send(Command::Music(Music { playing, ..wanted }));
    }

    /// Whether the player listens to music of their own. The game's is not
    /// played over it.
    pub fn give_way(&mut self, to_their_music: bool) {
        self.gives_way = to_their_music;
        if let Some(wanted) = self.music {
            self.music(wanted);
        }
    }

    /// Milliseconds from the start of the music to where it is now, while it
    /// plays.
    pub fn music_at(&self) -> Option<f64> {
        self.stopwatch.milliseconds()
    }

    fn send(&self, command: Command) {
        // The loudspeaker may be gone or far behind: the game goes on without
        // it.
        let _ = self.commands.try_send(command);
    }
}
