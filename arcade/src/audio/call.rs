//! What the rules sound like: which sound each event calls for, from where on
//! the stage, and how high.
use super::sound::Sound;
use crate::sim::event::Event;
use crate::sim::physics::WRAP;
use crate::sim::state::{Class, State};

/// A sound, placed and tuned for one playing.
#[derive(Clone, Copy)]
pub(super) struct Call {
    pub sound: Sound,
    /// Where on the stage it is heard: -1 is the left, 1 the right.
    pub pan: f32,
    /// How far it is raised above its own pitch.
    pub semitones: i32,
}

/// A sound from the middle of the stage at its own pitch.
pub(super) fn call(sound: Sound) -> Call {
    Call { sound, pan: 0.0, semitones: 0 }
}

impl Call {
    fn at(self, pan: f32) -> Call {
        Call { pan, ..self }
    }

    fn raised(self, semitones: i32) -> Call {
        Call { semitones, ..self }
    }
}

/// The player among the riders, as events number them: the lowest number, and
/// so the first of two that clash.
pub(super) const PLAYER: i64 = 0;

/// What an event sounds like. Most are not heard.
pub(super) fn calls_for(event: &Event, state: &State) -> Vec<Call> {
    let there = |sound, rider| call(sound).at(rider_pan(state, rider));
    let here = |sound| there(sound, PLAYER);
    match *event {
        Event::Flap(_) => vec![here(Sound::Flap)],
        Event::EggTaken { chain, .. } => {
            vec![here(Sound::Egg).raised(rung(&EGG_CHAIN_SEMITONES, chain))]
        }
        Event::Ring { count, .. } => {
            vec![here(Sound::Ring).raised(rung(&RING_SEMITONES, count))]
        }
        Event::GoldRing => vec![here(Sound::GoldRing)],
        Event::Hatch { actor } => vec![there(Sound::Hatch, actor)],
        Event::JoustClash { a, .. } => vec![there(Sound::Clash, a)],
        Event::JoustWin { class, .. } => vec![
            here(Sound::Win).raised(class_semitones(class)),
            here(Sound::Thud),
        ],
        Event::PlayerDeath(_) => vec![call(Sound::Death)],
        Event::GoldRingOpen { .. } | Event::RoundStart { .. } => {
            vec![call(Sound::Sting)]
        }
        Event::RoundClear { .. } => vec![call(Sound::RoundClear)],
        _ => vec![],
    }
}

/// How far each egg of a chain is raised: up a pentatonic scale.
const EGG_CHAIN_SEMITONES: [i32; 6] = [0, 2, 4, 7, 9, 12];
/// How far each ring of a round is raised: the first six steps of a major
/// scale. The gold ring sounds its keynote and the octave.
const RING_SEMITONES: [i32; 6] = [0, 2, 4, 5, 7, 9];

/// The `nth` step of a rising scale, the first being 1. Its top note is held
/// for anything past the end.
fn rung(scale: &[i32], nth: i64) -> i32 {
    scale[scale.len().min(nth as usize) - 1]
}

/// The bigger the rival, the brighter the win.
fn class_semitones(class: Class) -> i32 {
    match class {
        Class::Bounder => 0,
        Class::Hunter => 2,
        Class::Shadow => 4,
    }
}

/// How far a chime is raised or lowered, by how high in the tower its ring
/// hung: two octaves of the pentatonic scale of the music's own key.
const CHIME_SEMITONES: [i32; 11] = [-12, -9, -7, -5, -2, 0, 3, 5, 7, 10, 12];

/// The chime of a ring that comes into the photograph of a run, so far `across`
/// it and so `high` in the tower, 0 to 1: the higher the brighter.
pub(super) fn chime([across, high]: [f32; 2]) -> Call {
    let highest = CHIME_SEMITONES.len() - 1;
    let step = (high * highest as f32).round() as usize;
    call(Sound::Chime).at(pan(across)).raised(CHIME_SEMITONES[step])
}

/// How far to either side a sound at the edge of the screen is placed: less
/// than all the way, so that nothing is ever in one ear alone.
const STAGE_WIDTH: f32 = 0.7;

/// Where on the stage something is heard that is so far `across` the screen, 0
/// to 1.
fn pan(across: f32) -> f32 {
    (across * 2.0 - 1.0) * STAGE_WIDTH
}

/// Where a rider is heard. One that has left is in the middle.
fn rider_pan(state: &State, rider: i64) -> f32 {
    if rider == PLAYER {
        return body_pan(state.player.body.x);
    }
    let actor = state.actors.iter().find(|actor| actor.id == rider);
    actor.map_or(0.0, |actor| body_pan(actor.body.x))
}

/// The world is this many pixels round.
const WORLD_WIDTH_PX: i64 = 256;
/// A rider's middle is this far right of where its body is counted from.
const RIDER_MIDDLE_PX: i64 = 14;

/// Where a body at `x` is heard.
fn body_pan(x: i64) -> f32 {
    let subpixels_a_pixel = WRAP / WORLD_WIDTH_PX;
    let middle_px = (x / subpixels_a_pixel + RIDER_MIDDLE_PX) % WORLD_WIDTH_PX;
    pan(middle_px as f32 / WORLD_WIDTH_PX as f32)
}
