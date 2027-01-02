//! The music: how loud and how open it should be. It opens with a run, goes
//! next door while the game is paused and under water while the rider is down,
//! and dips under the big moments.
use crate::host::{Music, Request};
use crate::save::Volume;
use crate::sim::event::Event;
use crate::sim::state::{PLAYER, State};

/// The music loop, as the director wants it.
pub(super) struct MusicLoop {
    pub volume: Volume,
    pub occasion: Occasion,
    pub paused: bool,
    /// From the rider's death until the next one is there.
    fallen: bool,
    dip: Option<Dip>,
    /// What the host was last asked for.
    asked: Music,
}

/// What the arcade is showing, as far as the music cares.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Occasion {
    Title,
    Run,
    Replay,
    Over,
}

/// `Music`'s gain at the loudest volume. At the usual volume it is the old
/// game's 0.56.
const MUSIC_FULL_GAIN: f32 = 0.875;
/// How long the music takes to open again when the rider is back.
const RISE_GLIDE_MS: u16 = 900;

impl MusicLoop {
    /// Silent, as at the title, until it is asked for.
    pub fn new() -> MusicLoop {
        MusicLoop {
            volume: Volume::USUAL,
            occasion: Occasion::Title,
            paused: false,
            fallen: false,
            dip: None,
            asked: Music {
                playing: false,
                gain: 0.0,
                brightness: 1.0,
                glide_ms: 0,
            },
        }
    }

    /// Starts an occasion afresh.
    pub fn enter(&mut self, occasion: Occasion) {
        self.occasion = occasion;
        self.paused = false;
        self.fallen = false;
        self.dip = None;
    }

    /// Follows a tick of the run: dips under its big moments, and is muffled
    /// from a death until the rider is back.
    pub fn follow(
        &mut self,
        events: &[Event],
        state: &State,
        now_ms: f64,
    ) -> Option<Request> {
        let dips: Vec<Dip> = events
            .iter()
            .filter_map(|event| dip_under(event, now_ms))
            .collect();
        let mut glide_ms = dips.iter().map(|dip| dip.attack_ms).min();
        for dip in dips {
            // A deeper one that is under way goes on.
            if self.dip.as_ref().is_none_or(|old| dip.gain <= old.gain) {
                self.dip = Some(dip);
            }
        }

        if events.iter().any(|event| matches!(event, Event::PlayerDeath { .. }))
        {
            self.fallen = true;
        } else if self.fallen && state.player.active() {
            self.fallen = false;
            glide_ms = glide_ms.or(Some(RISE_GLIDE_MS));
        }

        self.retuned(glide_ms?)
    }

    /// Comes back out of a dip that is over.
    pub fn settle(&mut self, now_ms: f64) -> Option<Request> {
        let dip = self.dip.take_if(|dip| now_ms >= dip.until_ms)?;
        self.retuned(dip.release_ms)
    }

    /// Asks the host for the music as it should be now, unless that is how it
    /// is.
    pub fn retuned(&mut self, glide_ms: u16) -> Option<Request> {
        let mix = self.mix();
        let dip = self.dip.as_ref().map_or(1.0, |dip| dip.gain);
        let gain = MUSIC_FULL_GAIN * taper(self.volume) * mix.gain * dip;
        let wanted = Music {
            playing: gain > 0.0,
            gain,
            brightness: mix.brightness,
            glide_ms,
        };
        if wanted == (Music { glide_ms, ..self.asked }) {
            return None;
        }
        self.asked = wanted;
        Some(Request::Music(wanted))
    }

    fn mix(&self) -> Mix {
        match self.occasion {
            Occasion::Title => Mix { gain: 0.0, brightness: 1.0 },
            // The music from the next room.
            _ if self.paused => Mix { gain: 0.55, brightness: 0.22 },
            Occasion::Over => Mix { gain: 0.6, brightness: 0.3 },
            // The music half remembered.
            Occasion::Replay => Mix { gain: 0.6, brightness: 0.6 },
            // The world heard from under water.
            Occasion::Run if self.fallen => Mix { gain: 0.8, brightness: 0.45 },
            Occasion::Run => Mix { gain: 1.0, brightness: 1.0 },
        }
    }
}

/// How the music sounds in one situation: its gain beside full, and how open it
/// is.
struct Mix {
    gain: f32,
    brightness: f32,
}

/// A volume as a gain: squared, so that each step sounds about as big as the
/// last.
pub(super) fn taper(volume: Volume) -> f32 {
    (f32::from(volume.level()) / f32::from(Volume::LOUDEST)).powi(2)
}

/// A dip in the music under a big moment.
struct Dip {
    /// The music's gain while the dip lasts, beside 1 without it.
    gain: f32,
    until_ms: f64,
    attack_ms: u16,
    release_ms: u16,
}

/// The dip an event calls for, if any. The numbers are the old game's: it
/// named a `depth`, and its music went half the way down to it.
fn dip_under(event: &Event, now_ms: f64) -> Option<Dip> {
    let (depth, attack_ms, hold_ms, release_ms) = match *event {
        Event::Ring { .. } | Event::GoldRing => (0.82, 6, 12, 110),
        Event::JoustClash { a: PLAYER, .. } => (0.68, 4, 18, 140),
        Event::JoustWin { .. } => (0.42, 4, 35, 240),
        Event::PlayerDeath { .. } => (0.3, 6, 60, 380),
        Event::RoundClear { .. } => (0.35, 4, 80, 500),
        _ => return None,
    };
    let until_ms = now_ms + f64::from(attack_ms + hold_ms);
    Some(Dip { gain: (1.0 + depth) / 2.0, until_ms, attack_ms, release_ms })
}
