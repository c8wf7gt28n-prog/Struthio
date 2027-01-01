//! The music: where its loop is, for all that keeps time with it, and how loud
//! and how open it should be. It opens with a run, goes next door while the game
//! is paused and under water while the rider is down, and dips under the big
//! moments.
use super::call::PLAYER;
use crate::host::{Music, Request};
use crate::save::Volume;
use crate::sim::event::Event;
use crate::sim::state::State;

/// The music loop, as the director knows it.
pub(super) struct MusicLoop {
    /// Where it was last said to be.
    heard: Option<Heard>,
    pub volume: Volume,
    pub occasion: Occasion,
    pub paused: bool,
    /// From the rider's death until the next one is there.
    fallen: bool,
    dip: Option<Dip>,
    /// What the host was last asked for.
    asked: Music,
}

/// Where the loop was said to be, in milliseconds from its start, and when.
struct Heard {
    loop_ms: f64,
    at_ms: f64,
}

/// What the session is showing, as far as the music cares.
#[derive(Clone, Copy, PartialEq)]
pub(super) enum Occasion {
    Title,
    Run,
    Replay,
    Over,
}

/// The loop is at 120 beats a minute.
pub(super) const BEAT_MS: f64 = 500.0;
/// Its first beat lands this far into the file, measured from its hi-hats.
const FIRST_BEAT_MS: f64 = 148.0;
/// The loop is 160 seconds long; its last beat runs over the join into the
/// first.
const LOOP_MS: f64 = 160_000.0;
/// How quickly the flash of a beat dies away: the old game's own figure.
const BEAT_DECAY: f64 = 9.2;
/// A step counts from this long before it lands: a sound held for it is then
/// let go when it is nearer than half a frame, not only after it.
const LEAD_MS: f64 = 8.0;
/// With no word of the music for this long, it is taken to have stopped.
const LOST_MS: f64 = 250.0;

/// `Music`'s gain at the loudest volume. At the usual volume it is the old
/// game's 0.56.
const MUSIC_FULL_GAIN: f32 = 0.875;
/// How long the music takes to open again when the rider is back.
const RISE_GLIDE_MS: u16 = 900;

impl MusicLoop {
    /// Silent, as at the title, until it is asked for.
    pub fn new() -> MusicLoop {
        MusicLoop {
            heard: None,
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

    /// The host says that the loop is `loop_ms` from its start.
    pub fn heard_at(&mut self, loop_ms: f64, now_ms: f64) {
        self.heard = Some(Heard { loop_ms, at_ms: now_ms });
    }

    /// Where the loop is, in milliseconds from its start, if it is playing.
    fn place(&self, now_ms: f64) -> Option<f64> {
        let heard = self.heard.as_ref()?;
        (now_ms - heard.at_ms < LOST_MS).then_some(heard.loop_ms)
    }

    /// Which step of the loop has begun, if it is playing, when each is
    /// `step_ms` long.
    pub fn step(&self, step_ms: f64, now_ms: f64) -> Option<i64> {
        let into_the_beats = self.place(now_ms)? + LEAD_MS - FIRST_BEAT_MS;
        let step = (into_the_beats / step_ms).floor() as i64;
        Some(step.rem_euclid((LOOP_MS / step_ms) as i64))
    }

    /// 1 as a beat lands, dying away before the next, and 0 while no music
    /// plays.
    pub fn beat(&self, now_ms: f64) -> f32 {
        let Some(loop_ms) = self.place(now_ms) else { return 0.0 };
        let into_the_beat =
            ((loop_ms - FIRST_BEAT_MS) / BEAT_MS).rem_euclid(1.0);
        (-into_the_beat * BEAT_DECAY).exp() as f32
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
        if events.iter().any(|event| matches!(event, Event::PlayerDeath(_))) {
            self.fallen = true;
        } else if self.fallen && state.player.active() {
            self.fallen = false;
            glide_ms.get_or_insert(RISE_GLIDE_MS);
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

/// A volume as a gain: squared, so that each step sounds as big as the last.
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

/// The dip an event calls for, if any, as the old game made them. Its curve went
/// down to `depth`, and the music followed it half the way.
fn dip_under(event: &Event, now_ms: f64) -> Option<Dip> {
    let (depth, attack_ms, hold_ms, release_ms) = match *event {
        Event::Ring { .. } | Event::GoldRing => (0.82, 6, 12, 110),
        Event::JoustClash { a: PLAYER, .. } => (0.68, 4, 18, 140),
        Event::JoustWin { .. } => (0.42, 4, 35, 240),
        Event::PlayerDeath(_) => (0.3, 6, 60, 380),
        Event::RoundClear { .. } => (0.35, 4, 80, 500),
        _ => return None,
    };
    let until_ms = now_ms + f64::from(attack_ms + hold_ms);
    Some(Dip { gain: (1.0 + depth) / 2.0, until_ms, attack_ms, release_ms })
}
