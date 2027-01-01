//! The game as it is played on a phone: aloud, and no faster than the phone can
//! draw.
use crate::host::{Host, Phone};
use crate::pace::Pace;
use crate::speaker::Speaker;
use std::path::Path;
use std::time::Instant;
use struthio::host::{Frame, Signal};

pub struct Play<P> {
    host: Host<P>,
    speaker: Speaker,
    pace: Pace,
}

impl<P: Phone> Play<P> {
    /// See `Host::open`. It is silent until the player looks at it.
    pub fn open(folder: &Path, calm: bool, phone: P) -> Play<P> {
        let (host, mixer) = Host::open(folder, calm, phone);
        Play { host, speaker: Speaker::new(mixer), pace: Pace::default() }
    }

    pub fn tell(&mut self, signal: Signal) {
        self.host.tell(signal);
    }

    /// Plays on to `now_ms`, on any steady clock. If there is a new picture,
    /// `show` gets it. If from now on there should be fewer, says how many a
    /// second.
    pub fn turn(
        &mut self,
        now_ms: f64,
        show: impl FnOnce(Frame<'_>),
    ) -> Option<u32> {
        let began = Instant::now();
        self.speaker.tend();
        self.host.turn(now_ms, show);
        self.pace.after(began.elapsed())
    }

    /// Whether the player listens to music of their own.
    pub fn give_way(&mut self, to_their_music: bool) {
        self.host.give_way(to_their_music);
    }

    /// The player is there.
    pub fn look_back(&mut self) {
        self.host.look_back();
        self.speaker.turn_on();
    }

    /// The player is looking elsewhere: at a call, a message, another app.
    pub fn look_away(&mut self) {
        self.host.look_away();
        self.speaker.turn_off();
    }
}
