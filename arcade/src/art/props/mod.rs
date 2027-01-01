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
//!         frame.stamp(placed.picture, placed.onto.x, placed.onto.y, placed.how);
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
use crate::gfx::colour::rgb;
use crate::gfx::{Pixel, Rect, Stamp, Surface, glint};
use crate::sim::state::{Actor, Life};

mod egg;
mod shimmer;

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
pub const SHIMMER_FLICKERS: usize = 4;

/// One picture and where it goes on the frame.
#[derive(Clone, Copy, Debug)]
pub struct Placed<'a> {
    pub picture: &'a Surface,
    /// The frame pixels it fills. Where this is not the size of the picture,
    /// the picture is stretched to fit.
    pub onto: Rect,
    /// How it meets what is beneath it, and how opaque it is.
    pub how: Stamp,
}

impl<'a> Placed<'a> {
    /// A picture at its own size, its top-left corner at (`x`, `y`).
    fn at(picture: &'a Surface, x: i32, y: i32) -> Placed<'a> {
        Placed {
            picture,
            onto: Rect::new(
                x,
                y,
                picture.width() as i32,
                picture.height() as i32,
            ),
            how: Stamp::OVER,
        }
    }

    /// Whether the picture must be stretched to fill `onto`.
    pub fn is_stretched(&self) -> bool {
        (self.onto.w, self.onto.h)
            != (self.picture.width() as i32, self.picture.height() as i32)
    }

    /// Draws as much of it as falls `within`.
    pub fn draw(&self, frame: &mut Surface, within: Rect) {
        if self.is_stretched() {
            return frame.stamp_stretched(
                self.picture,
                self.onto,
                self.how,
                within,
            );
        }
        let seen = self.onto.intersection(within);
        frame.stamp_part(
            self.picture,
            seen.moved(-self.onto.x, -self.onto.y),
            seen.x,
            seen.y,
            self.how,
        );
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
/// The middle of the glint in an open egg rises to here.
const GLINT_AT: (i32, i32) = (45, 55);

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
/// How far the rays of the glint reach, and the colour of its light.
const GLINT_REACH: f32 = 9.0;
const GLINT_LIGHT: Pixel = rgb(0x4CD4FF);

/// Every picture of the small things, painted once.
pub struct Props {
    eggs: [Surface; 8],
    shimmers: [Surface; SHIMMER_FLICKERS],
    glint: Surface,
}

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

    /// The shimmer at one of its flickers, 96 pixels square. They come round
    /// again after `SHIMMER_FLICKERS`.
    pub fn shimmer(&self, flicker: usize) -> &Surface {
        &self.shimmers[flicker % SHIMMER_FLICKERS]
    }

    /// The glint of whatever is about to climb out of an open egg.
    pub fn glint(&self) -> &Surface {
        &self.glint
    }

    /// What is drawn for an actor that is not a mounted rival, first to
    /// last: its egg, its fallen rider, or the shimmer it arrives or remounts
    /// in. A mounted rival is its rider's own picture, so nothing is given.
    ///
    /// `cell` is the top-left corner of the rider's cell on the frame, and
    /// `picture_tick` is the clock the pictures move to: every flicker, rock
    /// and blink is told from it and from the actor's own timer.
    pub fn shown_for(
        &self,
        actor: &Actor,
        cell: (i32, i32),
        picture_tick: i64,
    ) -> Vec<Placed<'_>> {
        let place = |picture, (x, y): (i32, i32)| {
            Placed::at(picture, cell.0 + x, cell.1 + y)
        };
        match actor.life {
            Life::Mounted => vec![],
            Life::Egg => vec![place(
                self.egg(resting_egg(actor.timer, picture_tick)),
                EGG_AT,
            )],
            Life::Dismounted => vec![place(
                self.egg(on_foot(actor.id, picture_tick)),
                ON_FOOT_AT,
            )],
            Life::Hatching => {
                let egg = place(self.egg(EggFrame::Open), EGG_AT);
                match glint_to_rise(actor.timer, picture_tick) {
                    Some(to_rise) => {
                        let half = self.glint.width() as i32 / 2;
                        vec![
                            egg,
                            place(
                                &self.glint,
                                (
                                    GLINT_AT.0 - half,
                                    GLINT_AT.1 - half + to_rise,
                                ),
                            ),
                        ]
                    }
                    None => vec![egg],
                }
            }
            Life::Spawning | Life::Remounting => {
                let steady =
                    actor.timer > SHIMMER_BLINK_TICKS || picture_tick & 2 != 0;
                let flicker = (picture_tick >> 2)
                    .wrapping_add(actor.id)
                    .rem_euclid(SHIMMER_FLICKERS as i64)
                    as usize;
                if steady {
                    vec![place(self.shimmer(flicker), SHIMMER_AT)]
                } else {
                    vec![]
                }
            }
        }
    }
}

/// The picture of an egg with `timer` ticks left before it hatches: it
/// cracks twice as its time runs down, and rocks through the last of it,
/// still for one beat in four.
fn resting_egg(timer: i64, picture_tick: i64) -> EggFrame {
    let rocks = timer <= ROCKING_TICKS && (picture_tick >> 2) & 3 != 0;
    match timer {
        _ if rocks => [EggFrame::RockRight, EggFrame::RockLeft]
            [(picture_tick >> 3 & 1) as usize],
        timer if timer > FIRST_CRACK_TICKS => EggFrame::Whole,
        timer if timer > SECOND_CRACK_TICKS => EggFrame::FirstCrack,
        _ => EggFrame::SecondCrack,
    }
}

/// The picture of a fallen rider on foot: an egg that rocks, each rider to its
/// own beat.
fn on_foot(id: i64, picture_tick: i64) -> EggFrame {
    [EggFrame::TiltRight, EggFrame::TiltLeft]
        [((picture_tick >> 2).wrapping_add(id) & 1) as usize]
}

/// How far the glint has still to rise, in frame pixels, if it shows: it
/// blinks, two ticks lit and two dark, through the later part of the hatching.
fn glint_to_rise(timer: i64, picture_tick: i64) -> Option<i32> {
    let showing = timer < GLINT_TICKS && (picture_tick >> 1) & 1 == 1;
    showing.then(|| {
        (timer.max(0) + GLINT_RISE_TICKS - 1).div_euclid(GLINT_RISE_TICKS)
            as i32
    })
}
