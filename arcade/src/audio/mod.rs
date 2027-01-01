//! The sounds, synthesised, and when to play them.
//!
//! There are two halves. The `Instrument` makes every `Sound` of the game
//! once, at start-up, in the manner of the old game's synthesiser, and teaches
//! them to the host. The `Director` then decides what is heard: it listens to
//! each tick of the rules and to the `Moment`s the session tells it about, and
//! leaves `Request::Play` and `Request::Music` for the host. It pans a sound
//! from where it happened, raises each egg of a chain and each ring of a
//! round, holds the fanfares for the music's next beat, dips the music under
//! the big moments and muffles it while the game is paused or the rider is
//! down. It also keeps the two volumes the player sets.
//!
//! | file       | what it is                                                  |
//! |------------|-------------------------------------------------------------|
//! | `voice`    | the ten voices, as a table                                  |
//! | `note`     | one note on a voice, sample by sample                       |
//! | `sound`    | the notes of each sound, and the instrument that plays them |
//! | `tempo`    | the beat of the music, for all that keeps time with it      |
//! | `cue`      | how each sound stands beside the others                     |
//! | `call`     | which sound an event calls for, from where and how high     |
//! | `music`    | how loud and how open the music should be                   |
//! | `director` | what is heard of all that, and when                         |
//!
//! A session uses it like this:
//!
//! ```
//! use struthio::audio::{Director, Instrument, Moment};
//! use struthio::host::Request;
//! use struthio::save::Volume;
//! use struthio::sim::{Input, State, step};
//!
//! // Once, before the first frame.
//! let instrument = Instrument::build();
//! let mut director = Director::new(&instrument);
//! let mut requests: Vec<Request> = instrument.lessons();
//!
//! // When the player starts a run.
//! let mut state = State::new(7);
//! director.moment(Moment::RunStart);
//!
//! // Every frame: where the music is, if it plays, then the time, then each
//! // tick.
//! director.music_at(5.0);
//! director.clock(16.7);
//! let events = step(&mut state, &Input::default());
//! director.hear(&events, &state);
//! requests.extend(director.requests());
//!
//! // The player turns the music down in the settings.
//! director.set_music_volume(Volume::new(3));
//! requests.extend(director.requests());
//! let Some(Request::Music(music)) = requests.last() else { panic!() };
//! assert!(music.playing);
//! ```
mod call;
mod cue;
mod director;
mod music;
mod note;
mod sound;
mod tempo;
mod voice;

pub use director::{Director, Moment};
pub use note::SAMPLE_RATE;
pub use sound::{Instrument, Sound};
