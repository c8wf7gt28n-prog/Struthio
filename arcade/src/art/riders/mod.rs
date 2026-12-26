//! The riders: the player and three classes of rival, pose by pose.
//!
//! One bird and its rider were painted in 192 poses. `Riders::load` dyes
//! that sheet once in each of four liveries (the player's, and one for each
//! class of rival), so that drawing a rider is copying a small picture. As the
//! game shows them the birds are also outlined, lit, and feathered as the
//! player likes: see `Riders::load_in` and `Riders::dress_player`. A `Gait`
//! watches the game and says which pose each rider shows; `places` says where
//! on the playfield its cell goes.
//!
//! A picture is trimmed to its ink and painted facing right. To draw a
//! rider, put the picture at its place in the cell, mirrored if the rider
//! faces left:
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
//!     for cell in places(steady::player(&state), view) {
//!         let (left, top) = (cell.left + picture.left(facing), cell.top + picture.top());
//!         // ...lay `picture.cutout()` at (left, top), mirrored when `facing` is `Side::Left`.
//!         assert!(left >= cell.left && top >= cell.top);
//!     }
//! }
//! ```
//!
//! Rivals are drawn the same way while they are `Life::Mounted`, in
//! `Livery::of(rival.class)` and the pose `gait.rival(rival.id)`.
mod gait;
mod light;
mod livery;
mod pose;
mod sheet;

pub use gait::Gait;
pub use livery::{Feathers, Livery, PLAYERS_OWN};
pub use pose::{Move, Pose};
pub use sheet::CELL;

use crate::art::look::Look;
use crate::gfx::surface::CLEAR;
use crate::gfx::{Cutout, Surface};
use crate::sim::rules::BIRD;
use crate::sim::state::Side;
use crate::view::camera::{ACROSS, View, column};
use crate::view::steady::Spot;
use sheet::{Cut, Patch, Sheet};
use std::collections::BTreeMap;

/// Every pose of every livery, ready to draw.
pub struct Riders {
    look: Look,
    sheet: Sheet,
    /// The pictures of each livery, in the order of `Livery::ALL`.
    liveries: [Vec<Picture>; Livery::ALL.len()],
    /// What the player's bird is feathered in.
    worn: Feathers,
}

impl Riders {
    /// Reads the sheet built into the game and dyes it in every livery, in the
    /// colours the old game painted them. This
    /// is the slow part (a few tens of milliseconds): do it once.
    pub fn load() -> Riders {
        Riders::load_in(Look::Painted)
    }

    /// The same, in a look: `Look::Shown` is what the game draws.
    pub fn load_in(look: Look) -> Riders {
        let sheet = Sheet::read(look);
        let liveries = Livery::ALL.map(|livery| pictures(&sheet, livery, &livery.feathers(), look));
        Riders { look, sheet, liveries, worn: Livery::Player.feathers() }
    }

    /// Dyes the player's bird in other feathers, from their lights to their shadows, if it does not wear them
    /// already. The old game's look has no choice of them.
    pub fn dress_player(&mut self, feathers: &Feathers) {
        if *feathers != self.worn {
            self.liveries[Livery::Player as usize] = pictures(&self.sheet, Livery::Player, feathers, self.look);
            self.worn = *feathers;
        }
    }

    /// One pose in one livery.
    pub fn picture(&self, livery: Livery, pose: Pose) -> &Picture {
        &self.liveries[livery as usize][usize::from(self.sheet.cut_of[pose.number()])]
    }
}

/// Every cut of the sheet in one livery.
fn pictures(sheet: &Sheet, livery: Livery, feathers: &Feathers, look: Look) -> Vec<Picture> {
    // The painter used a handful of colours, so each is dyed once, and most pixels have the colour of the last.
    let mut dyes = BTreeMap::new();
    let mut last = (Patch::Clear, CLEAR);
    let mut dye = |patch: Patch| {
        if patch != last.0 {
            let dyed = dyes.entry(patch).or_insert_with(|| match look {
                Look::Painted => livery.dye(patch),
                Look::Shown => livery.show(patch, feathers),
            });
            last = (patch, *dyed);
        }
        last.1
    };
    let picture = |cut: &Cut| {
        let mut bird = Surface::new(cut.width, cut.height);
        for (pixel, patch) in bird.pixels_mut().iter_mut().zip(&cut.patches) {
            *pixel = dye(*patch);
        }
        if look == Look::Shown {
            light::fall_on(&mut bird, cut);
        }
        Picture { cutout: Cutout::of(bird), left: cut.left, top: cut.top }
    };
    sheet.cuts.iter().map(picture).collect()
}

/// One pose in one livery: the picture, trimmed to what is inked, and where
/// it sits inside its `CELL`.
pub struct Picture {
    cutout: Cutout,
    left: usize,
    top: usize,
}

impl Picture {
    /// The picture, painted facing right. For a rider facing left the caller
    /// mirrors it, left to right.
    pub fn cutout(&self) -> &Cutout {
        &self.cutout
    }

    /// The picture's pixels.
    pub fn surface(&self) -> &Surface {
        self.cutout.picture()
    }

    /// Pixels from the left edge of the cell to the left edge of the picture,
    /// as it lies once drawn for a rider facing this way.
    pub fn left(&self, facing: Side) -> i64 {
        let left = match facing {
            Side::Right => self.left,
            Side::Left => CELL - self.left - self.surface().width(),
        };
        left as i64
    }

    /// Pixels from the top edge of the cell to the top edge of the picture.
    pub fn top(&self) -> i64 {
        self.top as i64
    }
}

/// The world is this many frame pixels round, and so is the playfield across.
const AROUND: i64 = 256 * ACROSS;
/// How far right of the corner of its cell a body's corner is painted, and how far below it its feet, in
/// frame pixels. The tower is drawn twice as tall as the rules measure it, but a bird keeps its shape.
const PAINTED_AT: i64 = ACROSS;
const FEET_AT: i64 = (4 + BIRD.bottom) * ACROSS;

/// Where a rider's cell goes, in frame pixels from the top-left corner of
/// the playfield. It may lie partly, or wholly, off the playfield.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Place {
    pub left: i64,
    pub top: i64,
}

/// Where to draw the cell of a rider at `spot`, seen from `view`.
///
/// The world wraps, so a rider near either edge is in two places at once:
/// draw it at each.
pub fn places([x, y]: Spot, view: View) -> impl Iterator<Item = Place> {
    let left = column(x) - PAINTED_AT;
    let top = view.row(y + BIRD.bottom * 256) - FEET_AT;
    [0, -AROUND, AROUND]
        .into_iter()
        .map(move |turn| left + turn)
        .filter(|left| (1 - CELL as i64..AROUND).contains(left))
        .map(move |left| Place { left, top })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::rgb;
    use crate::gfx::surface::unpack;
    use crate::sim::State;
    use crate::sim::digest::sha256_hex;
    use crate::sim::tower::GROUND_Y;
    use std::collections::BTreeSet;

    /// Every livery's pictures may take this much memory between them.
    const MEMORY_BUDGET_BYTES: usize = 12 << 20;

    fn inked(picture: &Picture) -> usize {
        picture.surface().pixels().iter().filter(|&&pixel| pixel != CLEAR).count()
    }

    #[test]
    fn every_pose_of_every_livery_is_inked_and_lies_inside_its_cell() {
        assert_eq!(Livery::ALL.map(|livery| livery as usize), [0, 1, 2, 3], "the liveries are kept in this order");
        let both = [Riders::load(), Riders::load_in(Look::Shown)];
        for (riders, livery) in both.iter().flat_map(|riders| Livery::ALL.map(|livery| (riders, livery))) {
            for pose in Pose::all() {
                let picture = riders.picture(livery, pose);
                let (width, height) = (picture.surface().width() as i64, picture.surface().height() as i64);
                assert!(inked(picture) > 900, "{livery:?} {pose:?} is a whole bird");
                for facing in [Side::Left, Side::Right] {
                    assert!(picture.left(facing) >= 0 && picture.left(facing) + width <= CELL as i64);
                }
                assert!(picture.top() >= 0 && picture.top() + height <= CELL as i64);
                assert_eq!(picture.left(Side::Left) + width, CELL as i64 - picture.left(Side::Right), "mirrored");
            }
        }
    }

    #[test]
    fn a_picture_has_no_empty_edge_and_no_pixel_half_there() {
        let riders = Riders::load();
        let any = |mut pixels: Box<dyn Iterator<Item = u32> + '_>| pixels.any(|pixel| pixel != CLEAR);
        for picture in riders.liveries.iter().flatten() {
            let surface = picture.surface();
            let (bottom, right) = (surface.height() - 1, surface.width() - 1);
            assert!(any(Box::new(surface.row(0).iter().copied())), "the top row");
            assert!(any(Box::new(surface.row(bottom).iter().copied())), "the bottom row");
            assert!(any(Box::new(surface.rows().map(|row| row[0]))), "the left column");
            assert!(any(Box::new(surface.rows().map(|row| row[right]))), "the right column");
            assert!(surface.pixels().iter().all(|&pixel| matches!(unpack(pixel)[3], 0 | 255)));
        }
    }

    #[test]
    fn the_liveries_share_a_shape_and_differ_in_colour() {
        let riders = Riders::load();
        for pose in Pose::all() {
            let player = riders.picture(Livery::Player, pose);
            for (index, livery) in Livery::ALL.into_iter().enumerate() {
                let picture = riders.picture(livery, pose);
                assert_eq!((picture.left, picture.top), (player.left, player.top));
                let pairs = || picture.surface().pixels().iter().zip(player.surface().pixels());
                assert!(pairs().all(|(one, other)| (*one == CLEAR) == (*other == CLEAR)), "the same silhouette");
                for other in &Livery::ALL[..index] {
                    let other_picture = riders.picture(*other, pose);
                    let pairs = picture.surface().pixels().iter().zip(other_picture.surface().pixels());
                    let (differing, total) = (pairs.filter(|(one, other)| one != other).count(), inked(picture));
                    assert!(differing * 2 > total, "{livery:?} and {other:?} differ over most of {pose:?}");
                    assert!(differing < total, "{livery:?} and {other:?} carry the same steel in {pose:?}");
                }
            }
        }
    }

    #[test]
    fn each_livery_wears_plumage_of_its_own_colour() {
        let (sheet, riders) = (Sheet::read(Look::Painted), Riders::load());
        for pose in Pose::all() {
            let cut = &sheet.cuts[usize::from(sheet.cut_of[pose.number()])];
            let plumage = |livery| {
                let pixels = riders.picture(livery, pose).surface().pixels().iter().zip(&cut.patches);
                pixels.filter(|(_, patch)| matches!(patch, Patch::Plumage { .. })).map(|(pixel, _)| unpack(*pixel))
            };
            assert!(plumage(Livery::Player).all(|[red, green, blue, _]| blue > green && green > red), "blue");
            assert!(plumage(Livery::Bounder).all(|[red, green, blue, _]| red > green && green > blue), "brown");
            assert!(plumage(Livery::Hunter).all(|[red, green, blue, _]| red > 3 * green && red > 3 * blue), "red");
            assert!(plumage(Livery::Shadow).all(|[red, green, blue, _]| blue > red && red > green), "violet");
        }
    }

    /// Fingerprints of every pose of each livery, taken when the pictures
    /// agreed, pixel for pixel, with those of the old game.
    const AS_THE_OLD_GAME_DYED_THEM: [(Livery, &str); 4] = [
        (Livery::Player, "03eb6fcd95597342"),
        (Livery::Bounder, "008f8a00acbb323b"),
        (Livery::Hunter, "f0cc2e9a2cf9fc99"),
        (Livery::Shadow, "8e8a0d5753e42639"),
    ];

    #[test]
    fn the_liveries_are_the_colours_the_old_game_drew() {
        let riders = Riders::load();
        for (livery, recorded) in AS_THE_OLD_GAME_DYED_THEM {
            let mut seen = Vec::new();
            for pose in Pose::all() {
                let picture = riders.picture(livery, pose);
                seen.extend([picture.left as u8, picture.top as u8, picture.surface().width() as u8]);
                seen.extend(picture.surface().to_rgba());
            }
            assert_eq!(&sha256_hex(&seen)[..16], recorded, "{livery:?}");
        }
    }

    #[test]
    fn as_the_game_shows_them_the_birds_are_outlined_and_lit() {
        let (sheet, riders) = (Sheet::read(Look::Shown), Riders::load_in(Look::Shown));
        for (cut, picture) in sheet.cuts.iter().zip(&riders.liveries[Livery::Player as usize]) {
            let pixels = || picture.surface().pixels().iter().zip(&cut.patches);
            let shades = |wanted: fn(&Patch) -> bool| -> BTreeSet<u32> {
                pixels().filter(|(_, patch)| wanted(patch)).map(|(pixel, _)| *pixel).collect()
            };
            assert_eq!(shades(|patch| *patch == Patch::Ink).len(), 1, "one ink");
            assert!(shades(|patch| matches!(patch, Patch::Plumage { .. })).len() > 40, "and feathers of many shades");
            assert!(pixels().all(|(pixel, patch)| (*pixel == CLEAR) == (*patch == Patch::Clear)));
        }
    }

    #[test]
    fn the_player_is_dressed_in_the_feathers_chosen_and_nobody_else_is() {
        let jade = [0xDFFFEC, 0x86F2BE, 0x34CC90, 0x12865F].map(rgb);
        let (blue, mut dressed) = (Riders::load_in(Look::Shown), Riders::load_in(Look::Shown));
        dressed.dress_player(&jade);
        let as_before = |riders: &Riders| {
            Livery::ALL.map(|livery| {
                riders.picture(livery, Pose::IDLE).surface() == blue.picture(livery, Pose::IDLE).surface()
            })
        };
        assert_eq!(as_before(&dressed), [false, true, true, true]);
        dressed.dress_player(&PLAYERS_OWN);
        assert_eq!(as_before(&dressed), [true; 4], "and can change back");
    }

    #[test]
    fn all_the_liveries_fit_in_twelve_megabytes() {
        let riders = Riders::load_in(Look::Shown);
        let bytes: usize =
            riders.liveries.iter().flatten().map(|picture| size_of_val(picture.surface().pixels())).sum();
        assert!(bytes < MEMORY_BUDGET_BYTES, "{bytes} bytes");
    }

    #[test]
    fn a_rider_stands_with_its_feet_where_the_tower_puts_them() {
        let state = State::new(1);
        let view = View::centred_on(&state);
        let cells: Vec<Place> = places([state.player.body.x, state.player.body.y], view).collect();
        assert_eq!(cells.len(), 1, "in the middle of the world it is drawn once");
        assert_eq!(cells[0].top + FEET_AT, view.row(GROUND_Y * 256), "on the grid floor");
        assert_eq!(cells[0].left, (state.player.body.x / 256 - 1) * 3);
    }

    #[test]
    fn a_rider_at_the_edge_of_the_world_is_drawn_on_both_sides() {
        let lefts = |x: i64| places([x, 0], View { top: 0 }).map(|place| place.left).collect::<Vec<_>>();
        assert_eq!(lefts(100 * 256), [297]);
        assert_eq!(lefts(240 * 256), [717, -51], "leaving on the right, arriving on the left");
        assert_eq!(lefts(0), [-3, 765], "its last empty columns still show on the right");
        assert_eq!(lefts(256), [0]);
        assert_eq!(lefts(100 * 256 + 86), [298], "it moves by single pixels of the frame");
    }

    #[test]
    fn a_bird_keeps_its_shape_while_the_tower_is_stretched() {
        let top_at = |y: i64| places([0, y], View { top: 0 }).next().map(|place| place.top);
        assert_eq!(top_at(0), Some(25 * 6 - 29 * 3), "its feet are stretched to, not its height");
        assert_eq!(top_at(11 * 256).zip(top_at(10 * 256)).map(|(down, up)| down - up), Some(6));
        assert_eq!(top_at(43).zip(top_at(0)).map(|(down, up)| down - up), Some(1), "a frame row is the least it moves");
    }
}
