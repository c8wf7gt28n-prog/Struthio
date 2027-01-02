//! The riders: the player and three classes of rival, pose by pose.
//!
//! They are all the bird from the box of the game. Its painting was cut into a
//! few `pieces`, each with a joint. They are dyed in a `livery`, hung on one
//! another as a `puppet`, turned about their joints as some `posture` says, and
//! laid one over another, small, in a `collage`. That is a picture. It is made
//! the first time it is wanted and then kept, so that drawing it again is
//! copying.
//!
//! What a bird does is a `dance`, and every step of it a `pose`. A `gait`
//! watches the game, one `glimpse` of every rider at a time, and says tick by
//! tick which pose each of them shows; `places` says where on the playfield it
//! goes.
//!
//! ```
//! use struthio::art::riders::{Gait, Livery, Riders, places};
//! use struthio::gfx::{Stamp, Surface};
//! use struthio::sim::state::{PLAYER, Side};
//! use struthio::sim::{Input, State, step};
//! use struthio::view::camera::View;
//! use struthio::view::steady;
//!
//! let mut playfield = Surface::new(768, 1152);
//! let riders = Riders::load();
//! let mut gait = Gait::default();
//! let mut state = State::new(7);
//! step(&mut state, &Input::default());
//!
//! // Once for each frame: look, then draw whoever is in sight.
//! gait.watch(&state, false);
//! let view = View::centred_on(&state);
//! if let Some(pose) = gait.pose(PLAYER) {
//!     let facing = Side::of(state.player.facing);
//!     let picture = riders.picture(Livery::Player, pose);
//!     for place in places(steady::player(&state), view) {
//!         let feet = place.standing();
//!         picture.draw(&mut playfield, feet, facing, Stamp::OVER);
//!     }
//! }
//! ```
//!
//! Rivals are drawn the same way while they are `Life::Mounted`, in
//! `Livery::of(rival.class)` and the pose `gait.pose(rival.id)`.

// How a picture of a bird is made.
mod collage;
mod livery;
mod pieces;
mod posture;
mod puppet;

// Which of them it shows.
mod dance;
mod gait;
mod glimpse;
mod pose;

pub use gait::Gait;
pub use livery::{Feathers, Livery, PLAYERS_OWN};
pub use pose::{Action, Pose};

use crate::gfx::{Cutout, Stamp, Surface};
use crate::sim::rules::{BIRD, PIXEL, WORLD_WIDTH};
use crate::sim::state::Side;
use crate::view::camera::{ACROSS, View, column};
use crate::view::steady::Position;
use pieces::{Pieces, Sheet};
use std::cell::OnceCell;

/// One pixel of the painting is this much of the frame's where the riders play:
/// a bird that stands is as tall as it was in the first arcade, which is also
/// as tall as the body the rules give it.
const SCALE: f32 = 0.17;
/// No bird reaches further than this from the middle of its feet, in pixels of
/// the painting: to either side, up, and down.
const REACH: [f32; 3] = [370.0, 590.0, 48.0];

/// A bird and its rider, in one livery and at one size.
pub struct Rider {
    pieces: Pieces,
    /// One pixel of the painting is this much of the picture's.
    scale: f32,
    /// The pictures made of it so far, by their action and step.
    pictures: [Vec<OnceCell<Picture>>; Action::ALL.len()],
}

impl Rider {
    /// The player's bird in these feathers, at `share` of the size it plays at.
    pub fn of_the_player(feathers: &Feathers, share: f32) -> Rider {
        Rider::new(&Sheet::read(), Livery::Player, feathers, share)
    }

    fn new(
        sheet: &Sheet,
        livery: Livery,
        feathers: &Feathers,
        share: f32,
    ) -> Rider {
        Rider {
            pieces: livery::dressed(sheet, livery, feathers),
            scale: SCALE * share,
            pictures: Action::ALL.map(|action| {
                (0..action.poses()).map(|_| OnceCell::new()).collect()
            }),
        }
    }

    pub fn picture(&self, pose: Pose) -> &Picture {
        let picture = &self.pictures[pose.action as usize][pose.step as usize];
        picture.get_or_init(|| {
            puppet::strike(&self.pieces, &dance::posture(pose), self.scale)
        })
    }
}

/// Every rider in the tower, ready to draw.
pub struct Riders {
    sheet: Sheet,
    /// In the order of `Livery::ALL`.
    riders: [Rider; Livery::ALL.len()],
    /// What the player's bird is feathered in.
    worn: Feathers,
}

impl Riders {
    /// Reads the painting built into the game and dyes it in every livery.
    pub fn load() -> Riders {
        let sheet = Sheet::read();
        let riders = Livery::ALL
            .map(|livery| Rider::new(&sheet, livery, &livery.feathers(), 1.0));
        Riders { sheet, riders, worn: Livery::Player.feathers() }
    }

    /// Dyes the player's bird in other feathers, from their lights to their
    /// shadows, if it does not wear them already.
    pub fn dress_player(&mut self, feathers: &Feathers) {
        if *feathers != self.worn {
            self.worn = *feathers;
            self.riders[Livery::Player as usize] =
                Rider::new(&self.sheet, Livery::Player, feathers, 1.0);
        }
    }

    /// One pose in one livery.
    pub fn picture(&self, livery: Livery, pose: Pose) -> &Picture {
        self.riders[livery as usize].picture(pose)
    }
}

/// One pose of one rider, facing right.
pub struct Picture {
    pub cutout: Cutout,
    /// Where in it the middle of a standing bird's feet is: as far from its left
    /// edge as from its right.
    feet: (i32, i32),
}

impl Picture {
    /// Draws a rider that faces this way, and would have the middle of its feet
    /// at (`x`, `y`) if it stood there.
    pub fn draw(
        &self,
        frame: &mut Surface,
        (x, y): (i32, i32),
        facing: Side,
        ink: Stamp,
    ) {
        let how = match facing {
            Side::Right => ink,
            Side::Left => ink.mirrored(),
        };
        frame.lay(&self.cutout, (x - self.feet.0, y - self.feet.1), how);
    }
}

/// The side of a rider's cell, in pixels: 32 of the world's, three to each. A
/// bird stands in the middle of it, and its feathers and its lance may reach
/// past its edges.
pub const CELL: i32 = 96;
/// Where the corner of a body is in its cell, in pixels of the world.
const BODY_AT: [i64; 2] = [1, 4];
/// How far below the top of its cell a rider's feet are, in pixels: the tower is
/// drawn twice as tall as the rules measure it, but a bird keeps its shape.
const FEET_AT: i32 = ((BODY_AT[1] + BIRD.bottom) * ACROSS) as i32;
/// The world is this many frame pixels round, and so is the playfield across.
const AROUND: i32 = (WORLD_WIDTH * ACROSS) as i32;

/// Where a rider's cell goes, in frame pixels from the top-left corner of
/// the playfield. It may lie partly, or wholly, off the playfield.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Place {
    pub left: i32,
    pub top: i32,
}

impl Place {
    /// The middle of the cell.
    pub fn middle(self) -> (i32, i32) {
        (self.left + CELL / 2, self.top + CELL / 2)
    }

    /// Where the middle of a rider's feet is, if it stands.
    pub fn standing(self) -> (i32, i32) {
        (self.left + CELL / 2, self.top + FEET_AT)
    }
}

/// Where to draw a rider at `spot`, seen from `view`.
///
/// The world wraps, so a rider near either edge is in two places at once:
/// draw it at each.
pub fn places([x, y]: Position, view: View) -> impl Iterator<Item = Place> {
    let left = (column(x) - BODY_AT[0] * ACROSS) as i32;
    let top = view.row(y + BIRD.bottom * PIXEL) as i32 - FEET_AT;
    let reach = (REACH[0] * SCALE) as i32;
    [left, left - AROUND, left + AROUND]
        .map(|left| Place { left, top })
        .into_iter()
        .filter(move |place| {
            (1 - reach..AROUND + reach).contains(&place.middle().0)
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::Pixel;
    use crate::gfx::colour::{CLEAR, rgb};
    use crate::sim::State;
    use crate::sim::tower::GROUND_Y;

    const JADE: Feathers =
        [rgb(0xDFFFEC), rgb(0x86F2BE), rgb(0x34CC90), rgb(0x12865F)];

    /// The paint of a picture, and where it is from the middle of the feet of a
    /// standing bird.
    fn painted(picture: &Picture) -> impl Iterator<Item = (i32, i32, Pixel)> {
        let surface = picture.cutout.picture();
        let across = surface.width() as i32;
        let place = move |at: usize| {
            (
                at as i32 % across - picture.feet.0,
                at as i32 / across - picture.feet.1,
            )
        };
        let pixels = surface
            .pixels()
            .to_vec()
            .into_iter()
            .enumerate()
            .filter(|(_, pixel)| *pixel != CLEAR);
        pixels.map(move |(at, pixel)| (place(at).0, place(at).1, pixel))
    }

    #[test]
    fn every_pose_is_a_whole_bird_and_none_of_them_is_cut_off() {
        assert_eq!(
            Livery::ALL.map(|livery| livery as usize),
            [0, 1, 2, 3],
            "the liveries are kept in this order"
        );
        let riders = Riders::load();
        let [side, up, down] = REACH.map(|far| (far * SCALE) as i32);
        for pose in Pose::all() {
            let picture = riders.picture(Livery::Player, pose);
            assert!(
                painted(picture).count() > 1800,
                "{pose:?} is a whole bird"
            );
            let far = |of: fn((i32, i32)) -> i32| {
                painted(picture).map(|(x, y, _)| of((x, y))).max().unwrap()
            };
            let far =
                [far(|(x, _)| x.abs()), far(|(_, y)| -y), far(|(_, y)| y)];
            assert!(
                far[0] < side && far[1] < up && far[2] < down,
                "{pose:?} reaches {far:?} of {:?}",
                [side, up, down]
            );
        }
    }

    #[test]
    fn whoever_stands_or_runs_has_a_foot_on_the_ground() {
        let riders = Riders::load();
        for pose in Pose::all().filter(|pose| {
            matches!(pose.action, Action::Rest | Action::Run | Action::Turn)
        }) {
            let lowest = painted(riders.picture(Livery::Player, pose))
                .map(|(_, y, _)| y)
                .max();
            assert!(
                (-6..=1).contains(&lowest.unwrap()),
                "the lowest of {pose:?} is {lowest:?}"
            );
        }
    }

    #[test]
    fn a_picture_is_made_once_and_kept() {
        let riders = Riders::load();
        let picture = || riders.picture(Livery::Hunter, Pose::IDLE);
        assert!(std::ptr::eq(picture(), picture()));
    }

    #[test]
    fn a_rider_that_faces_left_is_the_mirror_of_one_that_faces_right() {
        let riders = Riders::load();
        for action in [Action::Rest, Action::Dive, Action::Reel] {
            let picture = riders.picture(Livery::Player, action.at(1, 2));
            let [right, left] = [Side::Right, Side::Left].map(|facing| {
                let mut page = Surface::new(400, 400);
                picture.draw(&mut page, (200, 300), facing, Stamp::OVER);
                page
            });
            assert!(
                right
                    .rows()
                    .zip(left.rows())
                    .all(|(right, left)| right.iter().eq(left.iter().rev())),
                "as far to one side as to the other"
            );
        }
    }

    #[test]
    fn a_small_rider_is_the_same_bird() {
        let [large, small] =
            [1.0, 0.5].map(|share| Rider::of_the_player(&JADE, share));
        for pose in [Pose::IDLE, Action::Upstroke.at(1, 2)] {
            let [paint, half] = [&large, &small]
                .map(|rider| painted(rider.picture(pose)).count());
            assert!(
                (paint / 4..paint / 3).contains(&half),
                "{half} of {paint}"
            );
        }
    }

    #[test]
    fn the_player_is_dressed_in_the_feathers_chosen_and_nobody_else_is() {
        let (hatched, mut dressed) = (Riders::load(), Riders::load());
        let as_before = |riders: &Riders| {
            Livery::ALL.map(|livery| {
                riders.picture(livery, Pose::IDLE).cutout
                    == hatched.picture(livery, Pose::IDLE).cutout
            })
        };
        dressed.dress_player(&JADE);
        assert_eq!(as_before(&dressed), [false, true, true, true]);
        let jade = Rider::of_the_player(&JADE, 1.0);
        assert!(
            jade.picture(Pose::IDLE).cutout
                == dressed.picture(Livery::Player, Pose::IDLE).cutout
        );
        dressed.dress_player(&PLAYERS_OWN);
        assert_eq!(as_before(&dressed), [true; 4], "and can change back");
    }

    #[test]
    fn the_rivals_share_a_shape_and_differ_in_colour_and_the_player_has_a_rider_of_its_own()
     {
        let riders = Riders::load();
        for pose in [
            Pose::IDLE,
            Action::Glide.coming_round(0),
            Action::Dive.coming_round(0),
        ] {
            let [player, bounder, hunter, shadow] =
                Livery::ALL.map(|livery| riders.picture(livery, pose));
            let shape = |picture: &Picture| {
                painted(picture)
                    .map(|(x, y, pixel)| (x, y, pixel >> 24))
                    .collect::<Vec<_>>()
            };
            assert!(
                shape(bounder) == shape(hunter)
                    && shape(hunter) == shape(shadow),
                "one knight, one silhouette"
            );
            assert!(
                shape(player) != shape(bounder),
                "{pose:?}: she is not the knight"
            );
            for (one, other) in
                [(bounder, hunter), (hunter, shadow), (shadow, bounder)]
            {
                let pairs = painted(one).zip(painted(other));
                let differing = pairs
                    .filter(|((.., one), (.., other))| one != other)
                    .count();
                let total = painted(one).count();
                assert!(
                    differing * 2 > total && differing < total,
                    "other feathers and the same steel: {differing}"
                );
            }
        }
    }

    #[test]
    fn a_rider_stands_with_its_feet_where_the_tower_puts_them() {
        let state = State::new(1);
        let view = View::centred_on(&state);
        let places: Vec<Place> =
            places([state.player.body.x, state.player.body.y], view).collect();
        let [place] = places[..] else {
            panic!("in the middle of the world it is drawn once: {places:?}")
        };
        assert_eq!(i64::from(place.left), (state.player.body.x / 256 - 1) * 3);
        let (x, y) = place.standing();
        assert_eq!(i64::from(y), view.row(GROUND_Y * 256), "on the grid floor");
        assert_eq!((x, y - 39), place.middle());
    }

    #[test]
    fn a_rider_at_the_edge_of_the_world_is_drawn_on_both_sides() {
        let lefts = |x: i64| {
            places([x, 0], View { top: 0 })
                .map(|place| place.left)
                .collect::<Vec<_>>()
        };
        assert_eq!(lefts(100 * 256), [297]);
        assert_eq!(
            lefts(240 * 256),
            [717, -51],
            "leaving on the right, arriving on the left"
        );
        assert_eq!(lefts(0), [-3, 765], "its lance still shows on the right");
        assert_eq!(lefts(16 * 256), [45], "and then it does not");
        assert_eq!(
            lefts(100 * 256 + 86),
            [298],
            "it moves by single pixels of the frame"
        );
    }

    #[test]
    fn a_bird_keeps_its_shape_while_the_tower_is_stretched() {
        let top_at = |y: i64| {
            places([0, y], View { top: 0 }).next().map(|place| place.top)
        };
        assert_eq!(
            top_at(0),
            Some(25 * 6 - 29 * 3),
            "its feet are stretched to, not its height"
        );
        assert_eq!(
            top_at(11 * 256).zip(top_at(10 * 256)).map(|(down, up)| down - up),
            Some(6)
        );
        assert_eq!(
            top_at(43).zip(top_at(0)).map(|(down, up)| down - up),
            Some(1),
            "a frame row is the least it moves"
        );
    }
}
