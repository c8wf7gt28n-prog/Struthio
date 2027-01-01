//! The phone's loudspeaker, or whatever the player listens with.
use crate::sound::{Mixer, RATE};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{BufferSize, Error, ErrorKind, Stream, StreamConfig};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Samples the phone asks for at once, of each side: about five thousandths of
/// a second, so that a wing is heard when it beats.
const AT_ONCE: u32 = 256;

/// Between one attempt to start the loudspeaker and the next.
const PATIENCE: Duration = Duration::from_secs(1);

pub struct Speaker {
    mixer: Arc<Mutex<Mixer>>,
    stream: Option<Stream>,
    /// Set by the stream when it can go on no longer, because the player
    /// changed to headphones for instance.
    broken: Arc<AtomicBool>,
    on: bool,
    tried: Option<Instant>,
}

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
        let playing = self.stream.is_some() && self.tried.is_some();
        if !self.on
            || playing
            || self.tried.is_some_and(|tried| tried.elapsed() < PATIENCE)
        {
            return;
        }
        self.tried = Some(Instant::now());
        match self.started() {
            Ok(stream) => self.stream = Some(stream),
            Err(error) => {
                self.stream = None;
                eprintln!("there is no sound: {error}");
            }
        }
    }

    /// The stream, playing: the one there is, or a new one.
    fn started(&mut self) -> Result<Stream, Error> {
        let stream = self.stream.take().map_or_else(|| self.open(), Ok)?;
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
            StreamConfig { channels: 2, sample_rate: RATE, buffer_size };
        let mixer = self.mixer.clone();
        let broken = self.broken.clone();
        device.build_output_stream(
            config,
            // The lock is only ever held by a stream that is just being
            // replaced.
            move |samples: &mut [f32], _: &_| match mixer.try_lock() {
                Ok(mut mixer) => mixer.fill(samples),
                Err(_) => samples.fill(0.0),
            },
            move |error| match error.kind() {
                ErrorKind::DeviceChanged
                | ErrorKind::RealtimeDenied
                | ErrorKind::Xrun => {}
                _ => {
                    eprintln!("the sound has stopped: {error}");
                    broken.store(true, Ordering::Relaxed);
                }
            },
            None,
        )
    }
}
