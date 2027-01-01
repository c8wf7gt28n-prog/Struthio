//! The phone's loudspeaker, or whatever the player listens with.
use crate::sound::Mixer;
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{
    BufferSize, Error, ErrorKind, OutputCallbackInfo, Stream, StreamConfig,
};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use struthio::audio::SAMPLE_RATE;

pub struct Speaker {
    mixer: Arc<Mutex<Mixer>>,
    stream: Option<Stream>,
    /// Set by the stream when it can go on no longer, because the player
    /// changed to headphones for instance.
    broken: Arc<AtomicBool>,
    on: bool,
    /// When it was last told to play, if it has been since it was turned on.
    tried: Option<Instant>,
}

/// Between one attempt to start the loudspeaker and the next.
const BETWEEN_TRIES: Duration = Duration::from_secs(1);
/// Samples that an iPhone asks for at once, of each side: about five
/// thousandths of a second, so that a wing is heard when it beats.
const AT_ONCE: u32 = 256;

impl Speaker {
    /// Silent until it is turned on.
    pub fn new(mixer: Mixer) -> Speaker {
        Speaker {
            mixer: Arc::new(Mutex::new(mixer)),
            stream: None,
            broken: Arc::new(AtomicBool::new(false)),
            on: false,
            tried: None,
        }
    }

    pub fn turn_on(&mut self) {
        self.on = true;
        self.tried = None;
        self.tend();
    }

    pub fn turn_off(&mut self) {
        self.on = false;
        if let Some(stream) = &self.stream
            && let Err(error) = stream.pause()
        {
            eprintln!("the sound does not stop: {error}");
        }
    }

    /// To be called every frame: starts the sound anew if it should be on and
    /// has stopped.
    pub fn tend(&mut self) {
        if self.broken.swap(false, Ordering::Relaxed) {
            self.stream = None;
        }
        if !self.on || self.is_playing() || self.was_just_tried() {
            return;
        }
        self.tried = Some(Instant::now());
        match self.started() {
            Ok(stream) => self.stream = Some(stream),
            Err(error) => eprintln!("there is no sound: {error}"),
        }
    }

    /// A stream that was paused is still there, but it has to be told to play
    /// again.
    fn is_playing(&self) -> bool {
        self.stream.is_some() && self.tried.is_some()
    }

    fn was_just_tried(&self) -> bool {
        self.tried.is_some_and(|tried| tried.elapsed() < BETWEEN_TRIES)
    }

    /// The stream, playing: the one there is, or a new one.
    fn started(&mut self) -> Result<Stream, Error> {
        let stream = match self.stream.take() {
            Some(stream) => stream,
            None => self.open()?,
        };
        stream.play()?;
        Ok(stream)
    }

    fn open(&self) -> Result<Stream, Error> {
        let device = cpal::default_host()
            .default_output_device()
            .ok_or(ErrorKind::DeviceNotAvailable)?;
        let buffer_size = if cfg!(target_os = "ios") {
            BufferSize::Fixed(AT_ONCE)
        } else {
            BufferSize::Default
        };
        let config =
            StreamConfig { channels: 2, sample_rate: SAMPLE_RATE, buffer_size };
        let mixer = self.mixer.clone();
        let play = move |samples: &mut [f32], _: &OutputCallbackInfo| {
            // The lock is only ever held by a stream that is just being
            // replaced. Left alone, the samples are silent.
            if let Ok(mut mixer) = mixer.try_lock() {
                mixer.fill(samples);
            }
        };
        let broken = self.broken.clone();
        let complain = move |error: Error| match error.kind() {
            ErrorKind::DeviceChanged
            | ErrorKind::RealtimeDenied
            | ErrorKind::Xrun => {}
            _ => {
                eprintln!("the sound has stopped: {error}");
                broken.store(true, Ordering::Relaxed);
            }
        };
        device.build_output_stream(config, play, complain, None)
    }
}
