//! The small things a joust leaves behind: the egg of an unseated rival,
//! whole, cracking, open and rocking, and the shimmer a rider arrives in.
//!
//! `Props::load` paints their pictures, each at the size it is shown: an egg
//! is 36 frame pixels square, a shimmer 96. `Props::shown_for` then says which
//! of them an actor is, and where it goes beside the cell its rider would fill:
//!
//! ```
//! use struthio::art::props::{EggFrame, Props};
//! use struthio::gfx::Surface;
//! use struthio::gfx::colour::BLACK;
//! use struthio::sim::State;
//!
//! let props = Props::load();
//! let state = State::new(1);
//! let mut frame = Surface::filled(768, 1152, BLACK);
//! for actor in &state.actors {
//!     // Where the world view puts the rider's cell: here, simply a corner of the frame.
//!     let cell = (0, 0);
//!     for placed in props.shown_for(actor, cell, state.tick) {
//!         placed.draw(&mut frame);
//!     }
//! }
//! assert_eq!(props.egg(EggFrame::Whole).width(), 36);
//! ```
//!
//! What is shown, where and when is what the old game showed. The pictures
//! are new, and an egg about to hatch keeps its cracks while it rocks.
//!
//! An egg is drawn in front of the rings and behind every rider; a fallen
//! rider and a shimmer are drawn among the riders.
use super::{Placed, in_turn};
use crate::gfx::colour::rgb;
use crate::gfx::plane::length_of;
use crate::gfx::{Pixel, Point, Surface, glint};
use crate::sim::state::{Actor, Life};

mod egg;
mod shimmer;

/// Every picture of the small things, painted once.
pub struct Props {
    eggs: [Surface; 8],
    /// The shimmer at each of its flickers, 96 pixels square.
    pub shimmers: [Surface; SHIMMER_FLICKERS],
    /// The glint of whatever is about to climb out of an open egg.
    pub glint: Surface,
}

/// One picture of the egg.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum EggFrame {
    /// As it was laid.
    Whole,
    /// A crack runs down from its top.
    FirstCrack,
    /// The crack has branched, and light shows through it.
    SecondCrack,
    /// The cap is off, and light stands out of it.
    Open,
    /// Whole, tilted to the left: half of a fallen rider's rocking.
    TiltLeft,
    /// Whole, tilted to the right.
    TiltRight,
    /// Twice cracked and tilted to the left: half of the rocking of an egg
    /// about to hatch.
    RockLeft,
    /// Twice cracked and tilted to the right.
    RockRight,
}

impl EggFrame {
    pub const ALL: [EggFrame; 8] = [
        EggFrame::Whole,
        EggFrame::FirstCrack,
        EggFrame::SecondCrack,
        EggFrame::Open,
        EggFrame::TiltLeft,
        EggFrame::TiltRight,
        EggFrame::RockLeft,
        EggFrame::RockRight,
    ];
}

/// The shimmer flickers through this many pictures.
const SHIMMER_FLICKERS: usize = 4;
/// How far the rays of the glint reach, and the colour of its light.
const GLINT_REACH: f32 = 9.0;
const GLINT_LIGHT: Pixel = rgb(0x4CD4FF);

impl Props {
    /// Paints every picture. It takes a few milliseconds.
    pub fn load() -> Props {
        Props {
            eggs: EggFrame::ALL.map(egg::paint),
            shimmers: std::array::from_fn(shimmer::paint),
            glint: glint(GLINT_REACH, GLINT_LIGHT),
        }
    }

    /// An egg, 36 pixels square.
    pub fn egg(&self, frame: EggFrame) -> &Surface {
        &self.eggs[frame as usize]
    }
}

// Where each thing goes, in frame pixels from the top-left corner of the
// rider's cell.
/// An egg rests at the rider's feet.
const EGG_AT: (i32, i32) = (28, 52);
/// A fallen rider on foot is an egg that rocks, a pixel of the old screen
/// higher.
const ON_FOOT_AT: (i32, i32) = (28, 49);
/// A shimmer fills the rider's cell, one pixel of the old screen to the right.
const SHIMMER_AT: (i32, i32) = (3, 0);
/// The glint in an open egg rises to here, which brings its middle to (45, 55).
const GLINT_AT: (i32, i32) = (35, 45);

/// An egg shows its first crack once it has this many ticks left,
const FIRST_CRACK_TICKS: i64 = 240;
/// its second at this many,
const SECOND_CRACK_TICKS: i64 = 120;
/// and from this many it rocks.
const ROCKING_TICKS: i64 = 60;
/// A shimmer with this many ticks left, or fewer, blinks.
const SHIMMER_BLINK_TICKS: i64 = 8;
/// The glint shows in a hatching egg with fewer than this many ticks left,
const GLINT_TICKS: i64 = 33;
/// and rises a frame pixel in each of this many ticks.
const GLINT_RISE_TICKS: i64 = 10;
/// Whatever moves holds each of its pictures for this many ticks.
const HELD: i64 = 4;
/// An egg about to hatch rocks, and is still for one beat in four.
const ROCKING: [EggFrame; 4] = [
    EggFrame::SecondCrack,
    EggFrame::RockRight,
    EggFrame::RockLeft,
    EggFrame::RockLeft,
];
/// A fallen rider on foot is never still.
const ON_FOOT: [EggFrame; 2] = [EggFrame::TiltRight, EggFrame::TiltLeft];

impl Props {
    /// What is drawn for an actor that is not a mounted rival, first to
    /// last: its egg, its fallen rider, or the shimmer it arrives or remounts
    /// in. A mounted rival is its rider's own picture, so nothing is given.
    ///
    /// (`left`, `top`) is the corner of the rider's cell on the frame, and
    /// `tick` is the clock the pictures move to: every flicker, rock and blink
    /// is told from it and from the actor's own timer.
    pub fn shown_for(
        &self,
        actor: &Actor,
        (left, top): (i32, i32),
        tick: i64,
    ) -> Vec<Placed<'_>> {
        let put = |picture, (x, y): (i32, i32)| {
            Placed::at(picture, (left + x, top + y))
        };
        // An actor does not rock or flicker in step with the next.
        let own_tick = tick + actor.id * HELD;
        // What blinks is dark for two ticks and lit for two.
        let lit = *in_turn(&[false, true], 2, tick);
        match actor.life {
            Life::Mounted => vec![],
            Life::Egg => {
                vec![put(self.egg(resting_egg(actor.timer, tick)), EGG_AT)]
            }
            Life::Dismounted => {
                let egg = in_turn(&ON_FOOT, HELD, own_tick);
                vec![put(self.egg(*egg), ON_FOOT_AT)]
            }
            Life::Hatching => {
                let mut drawn = vec![put(self.egg(EggFrame::Open), EGG_AT)];
                if actor.timer < GLINT_TICKS && lit {
                    // Rounded up: it has arrived when the time is over.
                    let to_rise =
                        (actor.timer + GLINT_RISE_TICKS - 1) / GLINT_RISE_TICKS;
                    let (x, y) = GLINT_AT;
                    drawn.push(put(&self.glint, (x, y + to_rise as i32)));
                }
                drawn
            }
            Life::Spawning | Life::Remounting => {
                if actor.timer <= SHIMMER_BLINK_TICKS && !lit {
                    return vec![];
                }
                let shimmer = in_turn(&self.shimmers, HELD, own_tick);
                vec![put(shimmer, SHIMMER_AT)]
            }
        }
    }
}

/// The picture of an egg with `timer` ticks left before it hatches: it
/// cracks twice as its time runs down, and rocks through the last of it.
fn resting_egg(timer: i64, tick: i64) -> EggFrame {
    if timer <= ROCKING_TICKS {
        *in_turn(&ROCKING, HELD, tick)
    } else if timer <= SECOND_CRACK_TICKS {
        EggFrame::SecondCrack
    } else if timer <= FIRST_CRACK_TICKS {
        EggFrame::FirstCrack
    } else {
        EggFrame::Whole
    }
}

/// How far a point is outside an ellipse, seen from its middle, that reaches so
/// far across and down; less than nothing if it is inside.
fn outside_an_ellipse([x, y]: Point, [across, down]: [f32; 2]) -> f32 {
    let [x, y] = [x / across, y / down];
    let away = length_of([x, y]).max(0.01);
    // So much farther out is a pixel than the one before it, with the whole
    // reach for 1.
    let slope = length_of([x / across, y / down]) / away;
    (away - 1.0) / slope.max(0.01)
}
