//! The islands: the picture of each of the forty-three in the tower, the
//! ground among them, baked once at the size it is drawn, and where it goes.
//!
//! Nine island looks and the ground are painted on one sheet. Each island of
//! [`ISLANDS`] wears one of them, fitted so that the painted lip is exactly as
//! wide as the island and lies on the island's walkable top: the top edge of
//! its rect in `State::platforms`. Spires and mushrooms stand above that row,
//! the body hangs below it, and a little paint overhangs the lip on either
//! side.
//!
//! [`IslandArt::places`] says where on the playfield to draw the picture of an
//! island. The world wraps, so an island near the seam is on screen twice:
//! `places` gives both.
//!
//! An island's rock is still, but its cyan cores burn with the music, and
//! heat flows through the red lava along its crests. That moving light is kept
//! apart from the picture, as [`GlowRun`]s to add over the picture once it is
//! drawn: a share of the cores' each tick ([`glow_gain`]), and of the lava's as
//! much as there is heat in each column ([`heat`]).
//!
//! ```
//! use struthio::art::islands::{Islands, glow_gain, heat};
//! use struthio::sim::State;
//! use struthio::view::camera::View;
//! use struthio::view::steady;
//!
//! let islands = Islands::load();
//! let state = State::new(7);
//! let view = View::centred_on(&state);
//! let gain = glow_gain(state.tick, 0.0);
//! let mut drawn = 0;
//! for (number, spot) in steady::islands(&state).into_iter().enumerate() {
//!     let art = islands.art(number);
//!     let heat = heat(number, state.tick, art.cutout.width());
//!     for [left, top] in art.places(spot, view) {
//!         // Lay art.cutout over the backdrop with its corner at (left, top)
//!         // of the playfield, leaving out what falls outside. Then for every
//!         // run of art.glow add `gain` of run.light, channel by channel, to
//!         // the frame from (left + run.x, top + run.y) rightwards; and for
//!         // every run of art.lava, of each pixel as much as there is heat in
//!         // its column of the picture: heat[column], of 255.
//!         drawn += 1;
//!     }
//!     assert!(heat[0] > 0, "lava is never cold");
//! }
//! assert!(drawn >= 43 && gain > 0.0);
//! ```
mod bake;
mod colours;
mod flow;
mod glow;
mod sheet;

pub use flow::{glow_gain, heat};
pub use glow::{GlowRun, add_light};

use crate::art::decode;
use crate::gfx::Cutout;
use crate::sim::rules::WORLD_WIDTH;
use crate::sim::tower::{ISLANDS, Island};
use crate::view::camera::{ACROSS, View, column};
use crate::view::steady::Position;
use bake::bake;
use std::collections::BTreeMap;

/// Every island's art, ready to draw.
pub struct Islands {
    art: BTreeMap<Outfit, IslandArt>,
}

/// What an island wears: a look, whether it is mirrored, and how wide it is.
/// Two that wear the same are alike, and share one piece of art.
type Outfit = (usize, bool, i64);

/// One island as it is drawn.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct IslandArt {
    /// Decoration, cap and body in one piece, at frame size, mirrored already
    /// if the island is mirrored.
    pub cutout: Cutout,
    /// From the frame position of the island's top-left corner to the
    /// picture's top-left corner, across then down, in frame pixels. Neither
    /// is ever positive: decoration stands above the walkable top and paint
    /// overhangs the lip.
    pub offset: [i64; 2],
    /// The light of its cores, which glow with the music.
    pub glow: Vec<GlowRun>,
    /// That of its lava at its hottest, with the light it throws on what is
    /// around it.
    pub lava: Vec<GlowRun>,
}

impl Islands {
    /// Decodes the sheet and bakes every island. Call it once: it takes a tenth
    /// of a second or so.
    pub fn load() -> Islands {
        let sheet = decode(include_bytes!("../../../art/islands.webp"));
        let mut art = BTreeMap::new();
        for island in &ISLANDS {
            art.entry(outfit(island)).or_insert_with(|| bake(&sheet, island));
        }
        Islands { art }
    }

    /// The art of island `number`, as [`ISLANDS`] and `State::platforms`
    /// number them: 0 is the ground.
    ///
    /// # Panics
    /// If there is no such island.
    pub fn art(&self, number: usize) -> &IslandArt {
        &self.art[&outfit(&ISLANDS[number])]
    }
}

fn outfit(island: &Island) -> Outfit {
    (island.look, island.mirror, island.rect[2])
}

/// Once round the world, in frame pixels.
const AROUND: i64 = WORLD_WIDTH * ACROSS;

impl IslandArt {
    /// Where on the playfield to draw the picture, as the frame pixel of its
    /// top-left corner, for an island whose own corner is at `spot`, seen from
    /// `view`. An island that crosses the seam of the world is given twice,
    /// once at each side; some of a picture may lie outside the playfield,
    /// above, below or to a side.
    pub fn places(
        &self,
        [x, y]: Position,
        view: View,
    ) -> impl Iterator<Item = [i64; 2]> {
        let left = column(x).rem_euclid(AROUND) + self.offset[0];
        let top = view.row(y) + self.offset[1];
        let width = self.cutout.width() as i64;
        [left - AROUND, left, left + AROUND]
            .map(|left| [left, top])
            .into_iter()
            .filter(move |[left, _]| *left < AROUND && left + width > 0)
    }
}

#[cfg(test)]
mod tests {
    use super::colours::LIP_GOLD;
    use super::*;
    use crate::gfx::Surface;
    use crate::gfx::colour::{CLEAR, unpack};
    use crate::sim::rules::PIXEL;
    use crate::sim::tower::{Axis, ISLAND_COUNT, Swing};
    use crate::view::camera::DOWN;
    use std::ops::Range;

    fn flipped(picture: &Surface) -> Surface {
        let mut flipped = picture.clone();
        flipped.rows_mut().for_each(<[_]>::reverse);
        flipped
    }

    #[test]
    fn every_island_has_a_picture_of_solid_rock() {
        let islands = Islands::load();
        for number in 0..ISLAND_COUNT {
            let picture = islands.art(number).cutout.picture();
            let painted = picture
                .pixels()
                .iter()
                .filter(|&&pixel| pixel != CLEAR)
                .count();
            assert!(
                painted * 5 > picture.pixels().len(),
                "island {number} is {painted} painted pixels of {picture:?}"
            );
            let solid = picture
                .pixels()
                .iter()
                .filter(|&&pixel| unpack(pixel)[3] == 255)
                .count();
            assert!(
                solid * 2 > painted,
                "island {number} is rock, not mist: {solid} solid pixels of {painted} painted"
            );
        }
    }

    #[test]
    fn the_gold_of_the_lip_lies_on_the_walkable_top_and_spans_the_island() {
        let islands = Islands::load();
        for (number, island) in ISLANDS.iter().enumerate() {
            let art = islands.art(number);
            let corner = [island.rect[0] * ACROSS, 7 * DOWN];
            let place = art
                .places([island.rect[0] * PIXEL, 7 * PIXEL], View { top: 0 })
                .find(|place| place[0] > corner[0] - AROUND / 2)
                .unwrap();
            let (lip_column, lip_row) = (
                (corner[0] - place[0]) as usize,
                (corner[1] - place[1]) as usize,
            );
            let width = (island.rect[2] * ACROSS) as usize;
            let picture = art.cutout.picture();
            let gold = |row: usize, columns: Range<usize>| {
                picture.row(row)[columns]
                    .iter()
                    .filter(|&&pixel| pixel == LIP_GOLD)
                    .count()
            };
            assert_eq!(
                gold(lip_row, lip_column..lip_column + width),
                width,
                "island {number} has a gap in its lip"
            );
            assert_eq!(
                gold(lip_row, 0..picture.width()),
                width,
                "island {number}'s lip is wider than the island"
            );
            assert_eq!(
                gold(lip_row - 1, 0..picture.width()),
                0,
                "island {number}'s lip is above its walkable top"
            );
            assert!(
                lip_row > 0 && lip_row + 2 < picture.height(),
                "island {number} has decoration above and a body below"
            );
        }
    }

    #[test]
    fn a_mirrored_island_is_its_twin_flipped() {
        let islands = Islands::load();
        let twin_of = |mirrored: &Island| {
            ISLANDS.iter().position(|twin| {
                !twin.mirror
                    && twin.look == mirrored.look
                    && twin.rect[2] == mirrored.rect[2]
            })
        };
        let mut pairs = 0;
        for (number, island) in
            ISLANDS.iter().enumerate().filter(|(_, island)| island.mirror)
        {
            let Some(twin) = twin_of(island) else { continue };
            let (art, twin) = (islands.art(number), islands.art(twin));
            assert_eq!(
                art.cutout.picture(),
                flipped(&twin.cutout.picture()),
                "island {number}"
            );
            assert_ne!(
                art.cutout.picture(),
                twin.cutout.picture(),
                "island {number}"
            );
            let far_overhang = twin.cutout.width() as i64 + twin.offset[0]
                - island.rect[2] * ACROSS;
            assert_eq!(
                art.offset,
                [-far_overhang, twin.offset[1]],
                "island {number}"
            );
            pairs += 1;
        }
        assert!(pairs >= 8, "the tower has mirrored twins to compare: {pairs}");
    }

    #[test]
    fn loading_twice_gives_the_same_islands() {
        let (first, second) = (Islands::load(), Islands::load());
        for number in 0..ISLAND_COUNT {
            assert_eq!(
                first.art(number),
                second.art(number),
                "island {number}"
            );
        }
    }

    #[test]
    fn all_the_islands_fit_in_twelve_megabytes() {
        let light = |runs: &[GlowRun]| -> usize {
            runs.iter()
                .map(|run| size_of_val(run) + size_of_val(&*run.light))
                .sum()
        };
        let islands = Islands::load();
        let pieces = islands.art.values();
        let bytes: usize = pieces
            .map(|art| art.cutout.bytes() + light(&art.glow) + light(&art.lava))
            .sum();
        assert!(bytes < 12 << 20, "{bytes} bytes");
    }

    /// Whether two islands are ever one above the other, given how far each
    /// drifts and that the world wraps.
    fn can_cross(one: &Island, other: &Island) -> bool {
        let span = |island: &Island| {
            let drift = match island.swing {
                Some(Swing { axis: Axis::Across, reach, .. }) => reach,
                _ => 0,
            };
            (island.rect[0] - drift, island.rect[0] + island.rect[2] + drift)
        };
        let ((left, right), (other_left, other_right)) =
            (span(one), span(other));
        [-WORLD_WIDTH, 0, WORLD_WIDTH]
            .iter()
            .any(|wrap| left < other_right + wrap && right > other_left + wrap)
    }

    #[test]
    fn no_body_reaches_the_island_below() {
        /// Two lines of the old screen, which are clear between them at the
        /// least.
        const GAP: i64 = 2 * DOWN;
        let islands = Islands::load();
        for (number, island) in ISLANDS.iter().enumerate().skip(1) {
            let art = islands.art(number);
            let depth = art.cutout.height() as i64 + art.offset[1];
            let clear = ISLANDS
                .iter()
                .filter(|below| {
                    below.rect[1] > island.rect[1] && can_cross(island, below)
                })
                .map(|below| (below.rect[1] - island.rect[1]) * DOWN - GAP)
                .min();
            assert!(
                clear.is_some_and(|clear| depth <= clear),
                "island {number} hangs {depth} pixels into {clear:?}"
            );
        }
    }

    #[test]
    fn an_island_across_the_seam_is_placed_on_both_sides() {
        let islands = Islands::load();
        let art = islands.art(4);
        let width = art.cutout.width() as i64;
        let places_at = |x: i64| {
            art.places([x * 256, 5 * 256], View { top: 0 }).collect::<Vec<_>>()
        };
        let places = places_at(222);
        assert_eq!(
            places,
            [
                [666 + art.offset[0] - 768, 30 + art.offset[1]],
                [666 + art.offset[0], 30 + art.offset[1]]
            ]
        );
        assert!(places[1][0] + width > 768, "it does cross the seam");
        assert_eq!(
            places_at(222 - 256),
            places,
            "wherever the rules say it has drifted to"
        );
        assert_eq!(
            islands.art(3).places([98 * 256, 0], View { top: 0 }).count(),
            1
        );
    }

    #[test]
    fn every_island_has_lava_which_lights_what_is_around_it_and_adds_no_alpha()
    {
        let islands = Islands::load();
        for number in 0..ISLAND_COUNT {
            let art = islands.art(number);
            let picture = art.cutout.picture();
            let lights: Vec<(usize, usize, [u8; 4])> = art
                .lava
                .iter()
                .flat_map(|run| {
                    run.light.iter().enumerate().map(move |(n, light)| {
                        (run.x + n, run.y, unpack(*light))
                    })
                })
                .collect();
            assert!(
                lights.len() > 400,
                "island {number}: {} pixels of lava and its light",
                lights.len()
            );
            assert!(lights.iter().all(|(.., light)| light[3] == 0
                && light[0] >= light[1]
                && light[1] >= light[2]));
            // Where it is brightest it is the lava itself, on the island's
            // paint; and it lights the air beside it too.
            let on_the_paint = |(x, y, _): &&(usize, usize, [u8; 4])| {
                picture.at(*x, *y) != CLEAR
            };
            assert!(
                lights
                    .iter()
                    .filter(|(.., light)| light[0] > 200)
                    .all(|light| on_the_paint(&light))
            );
            assert!(
                lights.iter().any(|light| !on_the_paint(&light)),
                "island {number}"
            );
        }
    }

    #[test]
    fn the_glow_lies_on_painted_pixels_and_adds_no_alpha() {
        let islands = Islands::load();
        for number in 0..ISLAND_COUNT {
            let art = islands.art(number);
            let picture = art.cutout.picture();
            assert!(
                art.glow.len() > 100,
                "island {number} has cores that glow"
            );
            for run in &art.glow {
                let under = &picture.row(run.y)[run.x..run.x + run.light.len()];
                for (&light, &paint) in run.light.iter().zip(under) {
                    let (light, paint) = (unpack(light), unpack(paint));
                    assert_eq!(light[3], 0, "island {number}");
                    assert!(
                        (0..3).all(|channel| light[channel] <= paint[channel]),
                        "island {number}: {light:?} over {paint:?}"
                    );
                }
            }
        }
    }
}
