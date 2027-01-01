//! The riders: the player and three classes of rival, pose by pose.
//!
//! They are all the bird from the box of the game, cut out of its painting and
//! put on joints. The rivals ride it as the knight of the box, and the player's
//! bird carries a rider of its own: see `puppet`. `dance` says how they hold
//! themselves in each pose, and a `Rider` is one of them in its livery and at
//! the size it is drawn: the first time a pose of it is wanted its picture is
//! made and kept, and from then on drawing it is copying a small picture. A
//! `Gait` watches the game and says which pose each rider shows; `places` says
//! where on the playfield it goes.
//!
//! A picture faces right. For a rider that faces left it is laid down mirrored:
//!
//! ```
//! use struthio::art::riders::{Gait, Livery, Riders, places};
//! use struthio::sim::state::Side;
//! use struthio::sim::{Input, State, step};
//! use struthio::view::camera::View;
//! use struthio::view::steady;
//!
//! let riders = Riders::load();
//! let mut gait = Gait::new();
//! let mut state = State::new(7);
//! step(&mut state, &Input::default());
//!
//! // Once for each frame: look, then draw whoever is in sight.
//! gait.watch(&state, false);
//! let view = View::centred_on(&state);
//! if let Some(pose) = gait.player() {
//!     let facing = Side::of(state.player.facing);
//!     let picture = riders.picture(Livery::Player, pose);
//!     for place in places(steady::player(&state), view) {
//!         let (left, top) = picture.corner(place.standing(), facing);
//!         // ...lay `picture.cutout()` at (left, top), mirrored when `facing` is `Side::Left`.
//!     }
//! }
//! ```
//!
//! Rivals are drawn the same way while they are `Life::Mounted`, in
//! `Livery::of(rival.class)` and the pose `gait.rival(rival.id)`.
mod dance;
mod gait;
mod livery;
mod pose;
mod posture;
mod puppet;

pub use gait::Gait;
pub use livery::{Feathers, Livery, PLAYERS_OWN};
pub use pose::{Move, Pose};

use crate::gfx::Cutout;
use crate::sim::rules::BIRD;
use crate::sim::state::Side;
use crate::view::camera::{ACROSS, View, column};
use crate::view::steady::Spot;
use livery::Dress;
use puppet::{Puppet, Sheet};
use std::array;
use std::cell::OnceCell;

/// The side of a rider's cell, in pixels: 32 of the world's, three to each. A
/// bird stands in the middle of it, and its feathers and its lance may reach
/// past its edges.
pub const CELL: usize = 96;

/// One pixel of the painting is this much of the frame's where the riders play:
/// a bird that stands is as tall as it was in the first arcade, which is also
/// as tall as the body the rules give it.
const SCALE: f32 = 0.17;
/// No bird reaches further than this from the middle of its feet, in pixels of
/// the painting: to either side, up, and down.
const REACH: [f32; 3] = [370.0, 590.0, 48.0];

/// A bird and its rider, in one livery and at one size.
pub struct Rider {
    puppet: Puppet,
    /// One pixel of the painting is this much of the picture's.
    scale: f32,
    /// The pictures made of it so far, by their pose.
    pictures: [OnceCell<Picture>; Pose::COUNT],
}

impl Rider {
    /// The player's bird in these feathers, at `share` of the size it plays at.
    pub fn of_the_player(feathers: &Feathers, share: f32) -> Rider {
        Rider::dressed(
            &Sheet::read(),
            &Dress::new(Livery::Player, feathers),
            SCALE * share,
        )
    }

    fn dressed(sheet: &Sheet, dress: &Dress, scale: f32) -> Rider {
        Rider {
            puppet: Puppet::dressed(sheet, dress),
            scale,
            pictures: array::from_fn(|_| OnceCell::new()),
        }
    }

    pub fn picture(&self, pose: Pose) -> &Picture {
        self.pictures[pose.number()].get_or_init(|| self.struck(pose))
    }

    fn struck(&self, pose: Pose) -> Picture {
        let [side, up, down] = REACH.map(|far| (far * self.scale).ceil());
        let size = [2 * side as usize, (up + down) as usize];
        let (picture, [left, top]) = self.puppet.strike(
            &dance::posture(pose),
            self.scale,
            [side, up],
            size,
        );
        Picture {
            cutout: Cutout::of(&picture),
            left: left - side as i32,
            top: top - up as i32,
        }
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
        let riders = Livery::ALL.map(|livery| {
            Rider::dressed(
                &sheet,
                &Dress::new(livery, &livery.feathers()),
                SCALE,
            )
        });
        Riders { sheet, riders, worn: Livery::Player.feathers() }
    }

    /// Dyes the player's bird in other feathers, from their lights to their
    /// shadows, if it does not wear them already.
    pub fn dress_player(&mut self, feathers: &Feathers) {
        if *feathers != self.worn {
            let dress = Dress::new(Livery::Player, feathers);
            self.riders[Livery::Player as usize] =
                Rider::dressed(&self.sheet, &dress, SCALE);
            self.worn = *feathers;
        }
    }

    /// One pose in one livery.
    pub fn picture(&self, livery: Livery, pose: Pose) -> &Picture {
        self.riders[livery as usize].picture(pose)
    }
}

/// One pose of one rider: the picture, and where its corner is from the middle
/// of the feet of a standing bird.
pub struct Picture {
    cutout: Cutout,
    left: i32,
    top: i32,
}

impl Picture {
    /// The picture, facing right. For a rider facing left it is laid down
    /// mirrored.
    pub fn cutout(&self) -> &Cutout {
        &self.cutout
    }

    /// Where to lay the picture of a rider that faces this way, for one that
    /// would have the middle of its feet at `standing` if it stood there.
    pub fn corner(&self, (x, y): (i32, i32), facing: Side) -> (i32, i32) {
        let left = match facing {
            Side::Right => self.left,
            Side::Left => -self.left - self.cutout.width() as i32,
        };
        (x + left, y + self.top)
    }
}

/// The world is this many frame pixels round, and so is the playfield across.
const AROUND: i64 = 256 * ACROSS;
/// How far right of the corner of its cell a body's corner is painted, and how
/// far below it its feet, in frame pixels. The tower is drawn twice as tall as
/// the rules measure it, but a bird keeps its shape.
const PAINTED_AT: i64 = ACROSS;
const FEET_AT: i64 = (4 + BIRD.bottom) * ACROSS;

/// Where a rider's cell goes, in frame pixels from the top-left corner of
/// the playfield. It may lie partly, or wholly, off the playfield.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Place {
    pub left: i64,
    pub top: i64,
}

impl Place {
    /// Where the middle of a rider's feet is, if it stands.
    pub fn standing(self) -> (i32, i32) {
        ((self.left + CELL as i64 / 2) as i32, (self.top + FEET_AT) as i32)
    }

    /// The middle of the cell.
    pub fn middle(self) -> (i32, i32) {
        (
            (self.left + CELL as i64 / 2) as i32,
            (self.top + CELL as i64 / 2) as i32,
        )
    }
}

/// Where to draw a rider at `spot`, seen from `view`.
///
/// The world wraps, so a rider near either edge is in two places at once:
/// draw it at each.
pub fn places([x, y]: Spot, view: View) -> impl Iterator<Item = Place> {
    let left = column(x) - PAINTED_AT;
    let top = view.row(y + BIRD.bottom * 256) - FEET_AT;
    let past = (REACH[0] * SCALE) as i64 - CELL as i64 / 2;
    [0, -AROUND, AROUND]
        .into_iter()
        .map(move |turn| left + turn)
        .filter(move |left| {
            (1 - CELL as i64 - past..AROUND + past).contains(left)
        })
        .map(move |left| Place { left, top })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::Pixel;
    use crate::gfx::colour::rgb;
    use crate::gfx::surface::CLEAR;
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
                picture.left + at as i32 % across,
                picture.top + at as i32 / across,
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
            matches!(Move::of(*pose), Move::Neutral | Move::Run | Move::Turn)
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
        for one in [Move::Neutral, Move::Dart, Move::Hit] {
            let picture = riders.picture(Livery::Player, one.at(0.5));
            let width = picture.cutout.width() as i32;
            let [(right, top), (left, same)] = [Side::Right, Side::Left]
                .map(|facing| picture.corner((200, 300), facing));
            assert_eq!(
                (left + width - 200, same),
                (200 - right, top),
                "as far to one side as to the other"
            );
        }
    }

    #[test]
    fn a_small_rider_is_the_same_bird() {
        let [large, small] =
            [1.0, 0.5].map(|share| Rider::of_the_player(&JADE, share));
        for pose in [Pose::IDLE, Move::Flap.at(0.5)] {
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
        for pose in [Pose::IDLE, Move::Glide.at(0.0), Move::Dart.at(0.0)] {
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
        assert_eq!(place.left, (state.player.body.x / 256 - 1) * 3);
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
