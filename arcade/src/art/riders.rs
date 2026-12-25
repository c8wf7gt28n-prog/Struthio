//! The riders: the player and three classes of rival, pose by pose.
//!
//! One bird and its rider were painted in 192 poses. `Riders::load` dyes
//! that sheet once in each of four liveries (the player's, and one for each
//! class of rival), so that drawing a rider is copying a small picture. A
//! `Gait` watches the game and says which pose each rider shows; `places`
//! says where on the playfield its cell goes.
//!
//! A picture is trimmed to its ink and painted facing right. To draw a
//! rider, put the picture at its place in the cell, mirrored if the rider
//! faces left:
//!
//! ```
//! use struthio::art::riders::{Gait, Livery, Riders, places};
//! use struthio::sim::state::Side;
//! use struthio::sim::{Input, State, step};
//!
//! let riders = Riders::load();
//! let mut gait = Gait::new();
//! let mut state = State::new(7);
//! step(&mut state, &Input::default());
//!
//! // Once for each frame: look, then draw whoever is in sight.
//! gait.watch(&state, false);
//! let camera_top = 336; // `view::camera::View::top`
//! if let Some(pose) = gait.player() {
//!     let (body, facing) = (state.player.body, Side::of(state.player.facing));
//!     let picture = riders.picture(Livery::Player, pose);
//!     for cell in places(body.x, body.y, camera_top) {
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
mod livery;
mod pose;
mod sheet;

pub use gait::Gait;
pub use livery::Livery;
pub use pose::{Move, Pose};
pub use sheet::CELL;

use crate::art::look::Look;
use crate::gfx::{Cutout, Pixel, Surface};
use crate::sim::rules::BIRD;
use crate::sim::state::Side;
use sheet::{Cut, Patch, Sheet};
use std::collections::BTreeMap;

/// Every pose of every livery, ready to draw.
pub struct Riders {
    /// The pictures of each livery, in the order of `Livery::ALL`.
    liveries: Vec<Vec<Picture>>,
    /// Which picture of its livery each pose is: the sheet repeats itself.
    picture_of: [u8; Pose::COUNT],
}

impl Riders {
    /// Reads the sheet built into the game and dyes it in every livery, in the
    /// colours the old game painted them. This
    /// is the slow part (a few tens of milliseconds): do it once.
    pub fn load() -> Riders {
        Riders::load_in(Look::Painted)
    }

    /// The same, in the colours of a look: `Look::Shown` is what the game draws.
    pub fn load_in(look: Look) -> Riders {
        let sheet = Sheet::read();
        let dyed = |livery: Livery| {
            // The painter used a handful of colours, so each is dyed once.
            let mut dyes = BTreeMap::new();
            let mut dye = |patch: Patch| *dyes.entry(patch).or_insert_with(|| look.of_pixel(livery.dye(patch)));
            sheet.cuts.iter().map(|cut| Picture::dyed(cut, &mut dye)).collect()
        };
        Riders { liveries: Livery::ALL.into_iter().map(dyed).collect(), picture_of: sheet.cut_of }
    }

    /// One pose in one livery.
    pub fn picture(&self, livery: Livery, pose: Pose) -> &Picture {
        &self.liveries[livery as usize][usize::from(self.picture_of[pose.number()])]
    }
}

/// One pose in one livery: the picture, trimmed to what is inked, and where
/// it sits inside its `CELL`.
pub struct Picture {
    cutout: Cutout,
    left: usize,
    top: usize,
}

impl Picture {
    fn dyed(cut: &Cut, dye: &mut impl FnMut(Patch) -> Pixel) -> Picture {
        let mut surface = Surface::new(cut.width, cut.height);
        for (pixel, patch) in surface.pixels_mut().iter_mut().zip(&cut.patches) {
            *pixel = dye(*patch);
        }
        Picture { cutout: Cutout::of(surface), left: cut.left, top: cut.top }
    }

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

/// Frame pixels to each pixel of the world.
const SCALE: i64 = 3;
/// The world is this many pixels round, and so is the playfield across.
const WORLD_PX: i64 = 256;
/// A cell is this many world pixels square.
const CELL_PX: i64 = CELL as i64 / SCALE;
/// The tower is drawn two lines to each pixel of the rules, but a bird keeps
/// its shape: only where its feet stand is stretched.
const LINES_PER_PIXEL: i64 = 2;
/// A body's corner, which is where the rules say it is, lies this far right
/// of and below the corner of its cell, in world pixels.
const PAINTED_AT: [i64; 2] = [1, 4];

/// Where a rider's cell goes, in frame pixels from the top-left corner of
/// the playfield. It may lie partly, or wholly, off the playfield.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Place {
    pub left: i64,
    pub top: i64,
}

/// Where to draw the cell of a rider whose body is at (`x`, `y`), in the
/// rules' subpixels, when the line `camera_top` of the tower is at the top
/// of the playfield (`view::camera::View::top`).
///
/// The world wraps, so a rider near either edge is in two places at once:
/// draw it at each.
pub fn places(x: i64, y: i64, camera_top: i64) -> impl Iterator<Item = Place> {
    let feet = y.div_euclid(256) + BIRD.bottom;
    let top = feet * LINES_PER_PIXEL - camera_top - BIRD.bottom - PAINTED_AT[1];
    let left = x.div_euclid(256) - PAINTED_AT[0];
    [0, -WORLD_PX, WORLD_PX]
        .into_iter()
        .map(move |turn| left + turn)
        .filter(|left| (-CELL_PX + 1..WORLD_PX).contains(left))
        .map(move |left| Place { left: left * SCALE, top: top * SCALE })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::surface::{CLEAR, unpack};
    use crate::sim::State;
    use crate::sim::digest::sha256_hex;
    use crate::sim::tower::GROUND_Y;

    /// Every livery's pictures may take this much memory between them.
    const MEMORY_BUDGET_BYTES: usize = 12 << 20;

    fn inked(picture: &Picture) -> usize {
        picture.surface().pixels().iter().filter(|&&pixel| pixel != CLEAR).count()
    }

    #[test]
    fn every_pose_of_every_livery_is_inked_and_lies_inside_its_cell() {
        let riders = Riders::load();
        assert_eq!(riders.liveries.len(), Livery::ALL.len());
        assert_eq!(Livery::ALL.map(|livery| livery as usize), [0, 1, 2, 3], "the liveries are kept in this order");
        for livery in Livery::ALL {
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
        let (sheet, riders) = (Sheet::read(), Riders::load());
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
    /// agreed, pixel for pixel, with a second reading of the old game's
    /// shader (`birdInk` in `render/bird-inks.mjs`) and of `markJousterRims`.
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
    fn all_the_liveries_fit_in_twelve_megabytes() {
        let riders = Riders::load();
        let bytes: usize =
            riders.liveries.iter().flatten().map(|picture| size_of_val(picture.surface().pixels())).sum();
        assert!(bytes < MEMORY_BUDGET_BYTES, "{bytes} bytes");
    }

    #[test]
    fn a_rider_stands_with_its_feet_where_the_tower_puts_them() {
        let state = State::new(1);
        let body = state.player.body;
        let camera_top = 336;
        let cells: Vec<Place> = places(body.x, body.y, camera_top).collect();
        assert_eq!(cells.len(), 1, "in the middle of the world it is drawn once");
        let feet_row = cells[0].top / SCALE + PAINTED_AT[1] + BIRD.bottom;
        assert_eq!(feet_row, GROUND_Y * LINES_PER_PIXEL - camera_top, "on the line of the grid floor");
        assert_eq!(cells[0].left, (body.x / 256 - 1) * 3);
    }

    #[test]
    fn a_rider_at_the_edge_of_the_world_is_drawn_on_both_sides() {
        let lefts = |x_px: i64| places(x_px * 256, 0, 0).map(|place| place.left / SCALE).collect::<Vec<_>>();
        assert_eq!(lefts(100), [99]);
        assert_eq!(lefts(240), [239, -17], "leaving on the right, arriving on the left");
        assert_eq!(lefts(225), [224]);
        assert_eq!(lefts(226), [225, -31]);
        assert_eq!(lefts(0), [-1, 255], "its last empty column still shows on the right");
        assert_eq!(lefts(1), [0]);
    }

    #[test]
    fn a_bird_keeps_its_shape_while_the_tower_is_stretched() {
        let top_at = |y_px: i64, camera_top: i64| places(0, y_px * 256, camera_top).next().map(|place| place.top);
        assert_eq!(top_at(311, 336), Some((336 * 2 - 336 - 25 - 4) * 3));
        assert_eq!(top_at(-500, -1000), Some(((-500 + 25) * 2 + 1000 - 25 - 4) * 3));
        assert_eq!(
            top_at(10, 0).zip(top_at(11, 0)).map(|(up, down)| down - up),
            Some(6),
            "a pixel of the rules is two lines"
        );
    }
}
