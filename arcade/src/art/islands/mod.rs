//! The islands: the picture of each of the forty-three in the tower, the
//! ground among them, baked once at the size it is drawn, and where it goes.
//!
//! Nine island looks and the ground are painted on one sheet. Each island of
//! [`ISLANDS`] wears one of them, fitted so that the painted lip is exactly as
//! wide as the island and its top row lies on the island's walkable top: the
//! top edge of its rect in `State::platforms`. Spires and mushrooms stand
//! above that row, the body hangs below it, and a little paint overhangs the
//! lip on either side.
//!
//! [`IslandArt::places`] says where on the playfield to draw the picture of an
//! island. The world wraps, so an island near the seam is on screen twice:
//! `places` gives both.
//!
//! An island's rock is still, but its cyan cores burn with the music, and
//! heat flows through the red lava along its crests. That moving light is kept
//! apart from the picture, as a [`Glow`] each: runs of light to add over the
//! picture once it is drawn, a share of the cores' each tick ([`glow_gain`]),
//! and of the lava's as much as there is heat in each column ([`Flow`]).
//!
//! ```
//! use struthio::art::islands::{Flow, Islands, glow_gain};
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
//!     let flow = Flow::of(number, state.tick);
//!     for [left, top] in art.places(spot, view) {
//!         // Lay art.cutout over the backdrop with its corner at (left, top)
//!         // of the playfield, leaving out what falls outside. Then for every
//!         // run of art.glow add `gain` of run.light, channel by channel, to
//!         // the frame from (left + run.x, top + run.y) rightwards; and for
//!         // every run of art.lava, of each pixel as much as there is heat in
//!         // its column of the picture: flow.heat(column), of 255.
//!         drawn += 1;
//!     }
//!     assert!(flow.heat(0) > 0, "lava is never cold");
//! }
//! assert!(drawn >= 43 && gain > 0.0);
//! ```
//!
//! The tower's islands only ever stand, drift and bob: none warns, rises or
//! vanishes, so a picture and its glow are all an island ever shows.
mod bake;
mod glow;
mod sheet;

pub use glow::{Flow, Glow, GlowRun, glow_gain};

use crate::art::decode;
use crate::art::look::Look;
use crate::gfx::{Cutout, Surface};
use crate::sim::tower::{ISLAND_COUNT, ISLANDS, Island, Motion};
use crate::view::camera::{ACROSS, DOWN, View, column};
use crate::view::steady::Spot;
use bake::{Bake, Cut, bake};
use sheet::{GROUND_LOOK, MASTERS, Master};
use std::ops::Range;

/// Frame pixels to a world pixel across, and to a line down: islands are cut in
/// lines, two to a pixel of the rules, so that they are painted square.
const PIXELS: i64 = ACROSS;
const LINES_PER_PIXEL: i64 = DOWN / PIXELS;
/// The world wraps after this many of its own pixels.
const WORLD_WIDTH: i64 = 256;
/// The playfield's width in frame pixels: where a picture wraps.
const PLAYFIELD_WIDTH: i64 = WORLD_WIDTH * PIXELS;

/// How deep the ground's body is drawn, in lines.
const GROUND_DEPTH_LINES: f64 = 38.0;
/// The most lines an island's cap takes, and the most of the island's depth.
const CAP_LINES: f64 = 7.0;
const CAP_SHARE: f64 = 0.5;
/// An island's body stops this many lines short of an island that can pass
/// beneath it.
const GAP_LINES: i64 = 4;

/// Every island's art, ready to draw.
pub struct Islands {
    /// Islands that look the same share one piece of art.
    art: Vec<IslandArt>,
    worn: [usize; ISLAND_COUNT],
}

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
    /// The cores of the picture, which glow with the music.
    pub glow: Glow,
    /// Its lava at its hottest, with the light that throws on what is around
    /// it.
    pub lava: Glow,
}

impl Islands {
    /// Decodes the sheet and bakes every island, in the colours the old game
    /// painted them. Call it once: it takes a tenth of a second or so.
    pub fn load() -> Islands {
        Islands::load_in(Look::Painted)
    }

    /// The same, in the colours of a look: `Look::Shown` is what the game
    /// draws.
    pub fn load_in(look: Look) -> Islands {
        let sheet = decode(include_bytes!("../../../art/islands.webp"));
        let lips = MASTERS.each_ref().map(|master| master.lip(&sheet));
        let mut fits: Vec<Fit> = Vec::new();
        let mut art = Vec::new();
        let worn = ISLANDS.each_ref().map(|island| {
            let fit =
                Fit::of(island, &MASTERS[island.look], &lips[island.look]);
            fits.iter().position(|baked| *baked == fit).unwrap_or_else(|| {
                art.push(IslandArt::baked(
                    &sheet,
                    &fit,
                    lips[fit.look].clone(),
                    look,
                ));
                fits.push(fit);
                fits.len() - 1
            })
        });
        Islands { art, worn }
    }

    /// The art of island `number`, as [`ISLANDS`] and `State::platforms`
    /// number them: 0 is the ground.
    ///
    /// # Panics
    /// If there is no such island: there are [`ISLAND_COUNT`].
    pub fn art(&self, number: usize) -> &IslandArt {
        &self.art[self.worn[number]]
    }

    /// The bytes all the pictures and their glow take in memory.
    pub fn bytes(&self) -> usize {
        self.art
            .iter()
            .map(|art| art.cutout.bytes() + art.glow.bytes() + art.lava.bytes())
            .sum()
    }
}

impl IslandArt {
    fn baked(
        sheet: &Surface,
        fit: &Fit,
        lip: Range<usize>,
        look: Look,
    ) -> IslandArt {
        let Bake { picture, glow, lava, overhang } =
            bake(sheet, &MASTERS[fit.look], lip, fit.cut, fit.mirror, look);
        let offset = [-(overhang as i64), -(fit.cut.decoration as i64)];
        IslandArt { cutout: Cutout::of(&picture), offset, glow, lava }
    }

    /// The whole picture.
    pub fn picture(&self) -> Surface {
        self.cutout.picture()
    }

    /// Where on the playfield to draw the picture, as the frame pixel of its
    /// top-left corner, for an island whose own corner is at `spot`, seen from
    /// `view`. An island that crosses the seam of the world is given twice,
    /// once at each side; some of a picture may lie outside the playfield,
    /// above, below or to a side.
    pub fn places(
        &self,
        [x, y]: Spot,
        view: View,
    ) -> impl Iterator<Item = [i64; 2]> + use<> {
        let left = column(x).rem_euclid(PLAYFIELD_WIDTH) + self.offset[0];
        let top = view.row(y) + self.offset[1];
        let width = self.cutout.width() as i64;
        [-PLAYFIELD_WIDTH, 0, PLAYFIELD_WIDTH]
            .into_iter()
            .map(move |wrap| left + wrap)
            .filter(move |&left| left < PLAYFIELD_WIDTH && left + width > 0)
            .map(move |left| [left, top])
    }
}

/// Which master an island wears and how it is cut: islands with the same fit
/// look the same.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Fit {
    look: usize,
    mirror: bool,
    cut: Cut,
}

impl Fit {
    /// Fits a master to an island: its lip as wide as the island, everything
    /// else in proportion, and the body no deeper than the space below.
    fn of(island: &Island, master: &Master, lip: &Range<usize>) -> Fit {
        let width = island.rect[2];
        let lines_to_a_row = width as f64 / lip.len() as f64;
        let painted_depth =
            (master.height - master.cap_top) as f64 * lines_to_a_row;
        let depth = if island.look == GROUND_LOOK {
            GROUND_DEPTH_LINES
        } else {
            painted_depth.min(clear_lines_below(island) as f64)
        };
        let pixels = PIXELS as f64;
        let height = (depth * pixels).round().max(2.0);
        let cap = ((height / pixels * CAP_SHARE).min(CAP_LINES) * pixels)
            .round()
            .max(1.0);
        let decoration =
            (master.cap_top as f64 * lines_to_a_row * pixels).round().max(1.0);
        let cut = Cut {
            width: (width * PIXELS) as usize,
            decoration: decoration as usize,
            cap: cap as usize,
            body: (height - cap) as usize,
        };
        Fit { look: island.look, mirror: island.mirror, cut }
    }
}

/// The lines of clear sky under an island before the nearest island below
/// that it, or the other, can come to hang over.
fn clear_lines_below(island: &Island) -> i64 {
    ISLANDS
        .iter()
        .filter(|below| {
            below.rect[1] > island.rect[1] && can_cross(island, below)
        })
        .map(|below| {
            (below.rect[1] - island.rect[1]) * LINES_PER_PIXEL - GAP_LINES
        })
        .min()
        .map_or(i64::MAX, |lines| lines.max(0))
}

/// Whether two islands are ever one above the other, given how far each
/// drifts and that the world wraps.
fn can_cross(one: &Island, other: &Island) -> bool {
    let span = |island: &Island| {
        let drift = match island.motion {
            Motion::Drift { amplitude, .. } => amplitude,
            Motion::Still | Motion::Bob { .. } => 0,
        };
        (island.rect[0] - drift, island.rect[0] + island.rect[2] + drift)
    };
    let ((left, right), (other_left, other_right)) = (span(one), span(other));
    [-WORLD_WIDTH, 0, WORLD_WIDTH]
        .iter()
        .any(|wrap| left < other_right + wrap && right > other_left + wrap)
}

#[cfg(test)]
mod tests {
    use super::bake::LIP_GOLD;
    use super::*;
    use crate::gfx::surface::{CLEAR, unpack};

    fn flipped(picture: &Surface) -> Surface {
        let mut flipped = picture.clone();
        flipped.rows_mut().for_each(<[_]>::reverse);
        flipped
    }

    #[test]
    fn every_island_has_a_picture_of_solid_rock() {
        let islands = Islands::load();
        for number in 0..ISLAND_COUNT {
            let picture = islands.art(number).picture();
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
            let corner = [island.rect[0] * PIXELS, 7 * DOWN];
            let place = art
                .places([island.rect[0] * 256, 7 * 256], View { top: 0 })
                .find(|place| place[0] > corner[0] - PLAYFIELD_WIDTH / 2)
                .unwrap();
            let (lip_column, lip_row) = (
                (corner[0] - place[0]) as usize,
                (corner[1] - place[1]) as usize,
            );
            let width = (island.rect[2] * PIXELS) as usize;
            let picture = art.picture();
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
                art.picture(),
                flipped(&twin.picture()),
                "island {number}"
            );
            assert_ne!(art.picture(), twin.picture(), "island {number}");
            let far_overhang = twin.cutout.width() as i64 + twin.offset[0]
                - island.rect[2] * PIXELS;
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
        let bytes = Islands::load().bytes();
        assert!(bytes < 12 << 20, "{bytes} bytes");
    }

    #[test]
    fn no_body_reaches_the_island_below() {
        let islands = Islands::load();
        for (number, island) in ISLANDS.iter().enumerate().skip(1) {
            let art = islands.art(number);
            let depth = art.cutout.height() as i64 + art.offset[1];
            let clear = clear_lines_below(island).saturating_mul(PIXELS);
            assert!(
                depth <= clear,
                "island {number} hangs {depth} pixels into {clear}"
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
            let picture = art.picture();
            let lights: Vec<(usize, usize, [u8; 4])> = art
                .lava
                .runs()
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
            let picture = art.picture();
            assert!(
                art.glow.runs().len() > 100,
                "island {number} has cores that glow"
            );
            for run in art.glow.runs() {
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
