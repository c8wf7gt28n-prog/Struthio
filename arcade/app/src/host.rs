//! The game running in an app. The phone's own part of the app tells the host
//! what happened and when to draw; the host passes it on to the game and
//! carries out what the game asks for.
use crate::calendar::today;
use crate::shelf::Shelf;
use crate::sound::{Jukebox, Mixer};
use std::hash::{BuildHasher, RandomState};
use std::path::Path;
use struthio::game::Struthio;
use struthio::gfx::Surface;
use struthio::host::{Extra, Frame, Game, Request, Signal};

/// What `Extra::Licences` says: no copy of the game goes without it.
pub const LICENCES: &str = include_str!("../../licences.txt");

/// What the player finds it under once it is theirs.
pub fn file_name(extra: Extra) -> &'static str {
    match extra {
        Extra::Book => "STRUTHIO The Source Code.pdf",
        Extra::Stencil => "STRUTHIO Make your own stencil.zip",
        Extra::Licences => "STRUTHIO Licences.txt",
    }
}

/// What a phone can do for the game beyond showing its pictures and playing its
/// sounds.
pub trait Phone {
    /// How its game controllers stand, if it only says so when it is asked.
    fn gamepads(&mut self) -> Vec<Signal> {
        Vec::new()
    }

    /// Shakes itself in the player's hand.
    fn shake(&self, shake: Shake);

    /// Says these words to a player who cannot see the picture.
    fn announce(&self, words: &str);

    /// Offers the player a picture, to keep or to send to somebody.
    fn offer(&self, name: &str, picture: &Surface);

    /// Whether it can give the player this. Every app has the licences.
    fn has(&self, extra: Extra) -> bool {
        extra == Extra::Licences
    }

    /// Gives the player something that it has, to keep.
    fn hand_over(&self, extra: Extra);

    /// Lets the player out of the game, if that is up to the game here.
    fn leave(&self);
}

/// How a shake feels in the hand. Of what the game asks for, a landing and a
/// ring are light, a clash and a joust won are firm, a round cleared and a
/// death are long.
#[derive(Clone, Copy, Debug)]
pub enum Shake {
    Light,
    Firm,
    Long { ms: u16 },
}

impl Shake {
    fn of(ms: u16) -> Shake {
        match ms {
            0..=10 => Shake::Light,
            11..=30 => Shake::Firm,
            _ => Shake::Long { ms },
        }
    }
}

pub struct Host<P> {
    game: Struthio,
    /// None if the phone gives the app no room to remember anything.
    shelf: Option<Shelf>,
    sound: Jukebox,
    phone: P,
    /// The last picture the game made for the player, and its name.
    picture: Option<(String, Surface)>,
}

impl<P: Phone> Host<P> {
    /// The game as it starts, with what it remembers from the last time in
    /// `folder`, and the mixer for the loudspeaker. `calm` is for a player who
    /// asked the phone for less motion.
    pub fn open(folder: &Path, calm: bool, phone: P) -> (Host<P>, Mixer) {
        let shelf = Shelf::open(folder)
            .inspect_err(|error| {
                eprintln!("nothing can be remembered: {error}")
            })
            .ok();
        let (sound, mixer) = Jukebox::new();
        let game = Struthio::new();
        let mut host = Host { game, shelf, sound, phone, picture: None };
        host.tell_the_start(calm);
        (host, mixer)
    }

    pub fn tell(&mut self, signal: Signal) {
        self.game.signal(signal);
    }

    fn tell_the_start(&mut self, calm: bool) {
        self.tell_the_day();
        self.tell(flag("touch", "1"));
        if calm {
            self.tell(flag("calm", "1"));
        }
        self.tell_what_is_stored();
        // Rust's library has no dice, but it seeds its hashing by chance.
        self.tell(Signal::Entropy(RandomState::new().hash_one(0) as u32));
        self.tell(Signal::KeepsPictures(true));
        for extra in Extra::ALL {
            if self.phone.has(extra) {
                self.tell(Signal::HasExtra(extra));
            }
        }
    }

    fn tell_the_day(&mut self) {
        self.tell(flag("date", &today()));
    }

    fn tell_what_is_stored(&mut self) {
        let Some(shelf) = &self.shelf else {
            return self.tell(Signal::Forgetful);
        };
        for (key, value) in shelf.everything() {
            self.tell(Signal::Stored { key, value });
        }
    }

    /// One turn of the app's loop, at `now_ms` on any steady clock. If there is
    /// a new picture, `show` gets it.
    pub fn turn(&mut self, now_ms: f64, show: impl FnOnce(Frame<'_>)) {
        for signal in self.phone.gamepads() {
            self.tell(signal);
        }
        if let Some(at_ms) = self.sound.music_at() {
            self.tell(Signal::MusicAt(at_ms));
        }
        if let Some(frame) = self.game.frame(now_ms) {
            show(frame);
        }
        self.obey();
    }

    /// Whether the player listens to music of their own.
    pub fn give_way(&mut self, to_their_music: bool) {
        self.sound.give_way(to_their_music);
    }

    /// The player is back, perhaps on another day.
    pub fn look_back(&mut self) {
        self.tell_the_day();
        self.tell(Signal::Focus(true));
    }

    /// The player is looking elsewhere, and the phone may close the app without
    /// another word: the run is saved now.
    pub fn look_away(&mut self) {
        self.tell(Signal::Focus(false));
        self.obey();
    }

    fn obey(&mut self) {
        for request in self.game.requests() {
            self.carry_out(request);
        }
    }

    fn carry_out(&mut self, request: Request) {
        match request {
            Request::Learn { sound, rate, samples } => {
                self.sound.learn(sound, rate, samples);
            }
            Request::Play { sound, gain, pan, pitch } => {
                self.sound.play(sound, gain, pan, pitch);
            }
            Request::Music(music) => self.sound.music(music),
            Request::Store { key, value } => self.store(key, &value),
            Request::Forget { key } => self.forget(&key),
            Request::Buzz { ms } => self.phone.shake(Shake::of(ms)),
            Request::Announce(words) => self.phone.announce(&words),
            Request::Picture { name, picture } => {
                self.picture = Some((name, picture));
            }
            Request::KeepPicture => self.offer_the_picture(),
            Request::HandOver(extra) => self.phone.hand_over(extra),
            Request::Leave => self.phone.leave(),
        }
    }

    /// The game is told when there was no room, so that it can tell the player.
    fn store(&mut self, key: String, value: &str) {
        let Some(shelf) = &self.shelf else { return };
        if let Err(error) = shelf.store(&key, value) {
            eprintln!("{key} could not be kept: {error}");
            self.tell(Signal::NotStored { key });
        }
    }

    fn forget(&self, key: &str) {
        let Some(shelf) = &self.shelf else { return };
        if let Err(error) = shelf.forget(key) {
            eprintln!("{key} is still there: {error}");
        }
    }

    fn offer_the_picture(&self) {
        if let Some((name, picture)) = &self.picture {
            self.phone.offer(name, picture);
        }
    }
}

fn flag(name: &str, value: &str) -> Signal {
    Signal::Flag { name: name.to_string(), value: value.to_string() }
}
