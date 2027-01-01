//! The game running in an app. The phone's own part of the app tells the shell
//! what happened and when to draw; the shell passes it on to the game and
//! carries out what the game asks for.
use crate::calendar::today;
use crate::shelf::Shelf;
use crate::sound::{Jukebox, Mixer};
use std::hash::{BuildHasher, RandomState};
use std::path::Path;
use struthio::game::Struthio;
use struthio::gfx::Surface;
use struthio::host::{Extra, Frame, Game, Request, Signal};

/// What a phone can do for the game beyond showing its pictures and playing its
/// sounds.
pub trait Phone {
    /// Shakes itself in the player's hand, for about so long.
    fn buzz(&self, ms: u16);

    /// Says these words to a player who cannot see the picture.
    fn announce(&self, words: &str);

    /// Offers the player a picture, to keep or to send to somebody.
    fn offer(&self, name: &str, picture: &Surface);

    /// Whether the app was packed with what comes with the game.
    fn has_extras(&self) -> bool {
        false
    }

    /// Gives the player one of them to keep.
    fn hand_over(&self, _extra: Extra) {}

    /// Lets the player out of the game, if that is up to the game here.
    fn leave(&self);
}

pub struct Shell<P> {
    game: Struthio,
    /// None if the phone gives the app no room to remember anything.
    shelf: Option<Shelf>,
    sound: Jukebox,
    phone: P,
    /// The last picture the game made for the player, and its name.
    picture: Option<(String, Surface)>,
}

impl<P: Phone> Shell<P> {
    /// The game as it starts, with what it remembers from the last time in
    /// `folder`, and the mixer for the loudspeaker. `calm` is for a player who
    /// asked the phone for less motion.
    pub fn open(folder: &Path, calm: bool, phone: P) -> (Shell<P>, Mixer) {
        let shelf = Shelf::open(folder)
            .inspect_err(|error| {
                eprintln!("nothing can be remembered: {error}")
            })
            .ok();
        let (sound, mixer) = Jukebox::new();
        let mut shell =
            Shell { game: Struthio::new(), shelf, sound, phone, picture: None };
        shell.tell_the_start(calm);
        (shell, mixer)
    }

    fn tell_the_start(&mut self, calm: bool) {
        self.tell(flag("date", &today()));
        self.tell(flag("touch", "1"));
        if calm {
            self.tell(flag("calm", "1"));
        }
        match self.shelf.as_ref().map(Shelf::everything) {
            Some(kept) => kept.into_iter().for_each(|(key, value)| {
                self.tell(Signal::Stored { key, value })
            }),
            None => self.tell(Signal::Forgetful),
        }
        self.tell(Signal::Entropy(RandomState::new().hash_one(0) as u32));
        self.tell(Signal::KeepsPictures(true));
        if self.phone.has_extras() {
            self.tell(Signal::HasExtras);
        }
    }

    pub fn tell(&mut self, signal: Signal) {
        self.game.signal(signal);
    }

    /// One turn of the app's loop, at `now_ms` on any steady clock. If there is
    /// a new picture, `show` gets it.
    pub fn turn(&mut self, now_ms: f64, show: impl FnOnce(Frame<'_>)) {
        if let Some(at) = self.sound.music_at() {
            self.tell(Signal::MusicAt(at));
        }
        if let Some(frame) = self.game.frame(now_ms) {
            show(frame);
        }
        self.obey();
    }

    /// The player is looking elsewhere, and the phone may close the app without
    /// another word: the run is saved now.
    pub fn look_away(&mut self) {
        self.tell(Signal::Focus(false));
        self.obey();
    }

    /// The player is back, perhaps on another day.
    pub fn look_back(&mut self) {
        self.tell(flag("date", &today()));
        self.tell(Signal::Focus(true));
    }

    /// Whether the player listens to music of their own.
    pub fn give_way(&mut self, to_their_music: bool) {
        self.sound.give_way(to_their_music);
    }

    fn obey(&mut self) {
        for request in self.game.requests() {
            match request {
                Request::Learn { sound, rate, samples } => {
                    self.sound.learn(sound, rate, samples)
                }
                Request::Play { sound, gain, pan, pitch } => {
                    self.sound.play(sound, gain, pan, pitch)
                }
                Request::Music(music) => self.sound.music(music),
                Request::Store { key, value } => self.store(key, &value),
                Request::Forget { key } => {
                    if let Some(Err(error)) =
                        self.shelf.as_ref().map(|shelf| shelf.forget(&key))
                    {
                        eprintln!("{key} is still there: {error}");
                    }
                }
                Request::Buzz { ms } => self.phone.buzz(ms),
                Request::Announce(words) => self.phone.announce(&words),
                Request::Picture { name, picture } => {
                    self.picture = Some((name, picture))
                }
                Request::KeepPicture => {
                    if let Some((name, picture)) = &self.picture {
                        self.phone.offer(name, picture);
                    }
                }
                Request::HandOver(extra) => self.phone.hand_over(extra),
                Request::Leave => self.phone.leave(),
            }
        }
    }

    /// The game is told if there was no room, so that it can tell the player.
    fn store(&mut self, key: String, value: &str) {
        let Some(shelf) = &self.shelf else { return };
        if let Err(error) = shelf.store(&key, value) {
            eprintln!("{key} could not be kept: {error}");
            self.tell(Signal::NotStored { key });
        }
    }
}

fn flag(name: &str, value: &str) -> Signal {
    Signal::Flag { name: name.to_string(), value: value.to_string() }
}
