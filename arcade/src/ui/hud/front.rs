//! The front of the HUD, everything on it that never changes: an island as one sees it hanging overhead, towers and
//! red mountains on a lip of gold, and before them the plates, each a window of dark glass in a frame of gold.
use super::pictures::{GOLDS, SCALE};
use crate::gfx::colour::{mix, rgb, rgba};
use crate::gfx::{Pixel, Rect, Stamp, Surface};
use crate::host::FRAME_WIDTH;
use crate::ui::layout::HUD_ROWS;
use crate::ui::masonry::Masonry;
use crate::ui::palette::{INK, NIGHT};
use crate::ui::pixel_art::painted;
use crate::ui::theme::Theme;

/// The row of the strip where the lip begins. The towers stand on it, and the eaves hang from it.
pub const LIP: i32 = 106;
/// How much of the scenery behind it the glass of a plate lets through, of 255.
const SEEN_THROUGH: u8 = 92;
/// The corners of a plate are cut this deep, in pixels of the art, and its frame is this thick.
const CUT: i32 = 3;
const FRAME: i32 = 4;
pub const FRAME_COLUMNS: i32 = FRAME * SCALE;

/// The jewel that hangs from a plate: a stone in the colours of the plumage, held in gold.
const JEWEL: [&str; 8] = [
    "kkkkkkkkkkk",
    "kYGGYYYGGgk",
    " kGkWWAkgk ",
    "  kWWABBk  ",
    "  kGABBgk  ",
    "   kBCgk   ",
    "    kgk    ",
    "     k     ",
];
/// It covers so many rows of its plate.
const JEWEL_SET_IN: i32 = 9;

/// Paints the front with these plates in it, set with jewels of a plumage.
pub fn front(masonry: &Masonry, theme: &Theme, plates: &[Rect]) -> Surface {
    let mut front = Surface::filled(FRAME_WIDTH, HUD_ROWS as usize, NIGHT);
    front.shade(Rect::of(&front), rgb(0x03050E), rgb(0x1A2850));
    let towers = masonry.towers();
    front.stamp(towers, 0, LIP - towers.height() as i32, Stamp::OVER);
    let jewel = painted(&JEWEL, SCALE, |ink| match ink {
        b'Y' => GOLDS[0],
        b'G' => GOLDS[1],
        b'g' => GOLDS[3],
        b'W' => theme.feathers[0],
        b'A' => theme.feathers[1],
        b'B' => theme.feathers[2],
        b'C' => theme.feathers[3],
        _ => INK,
    });
    for plate in plates {
        set_in(&mut front, *plate, towers);
        let left = plate.x + (plate.w - jewel.width() as i32) / 2;
        front.stamp(&jewel, left, plate.bottom() - JEWEL_SET_IN, Stamp::OVER);
    }
    front
}

/// Sets a plate into the front, with the towers seen dimly through its glass.
fn set_in(front: &mut Surface, spot: Rect, towers: &Surface) {
    let mut glass = Surface::filled(spot.w as usize, spot.h as usize, INK);
    glass.shade(Rect::of(&glass), rgb(0x16244A), rgb(0x050816));
    glass.stamp(towers, -spot.x, LIP - towers.height() as i32 - spot.y, Stamp::OVER.faded(SEEN_THROUGH));
    let (across, down) = (spot.w / SCALE, spot.h / SCALE);
    for y in 0..down {
        for x in 0..across {
            let block = Rect::new(spot.x + x * SCALE, spot.y + y * SCALE, SCALE, SCALE);
            match edge(x, y, across, down) {
                None => {}
                Some((depth, side)) if depth < FRAME => front.fill(block, frame_tone(depth, side)),
                // Two streaks of light lean across the glass.
                Some(_) => {
                    front.stamp_part(&glass, block.moved(-spot.x, -spot.y), block.x, block.y, Stamp::REPLACE);
                    if matches!((x + y).rem_euclid(across.max(1)), 9..14 | 16..18) {
                        front.fill(block, rgba(0xBFD8FF, 16));
                    }
                }
            }
        }
    }
}

/// The outer gold of a plate's frame, pixel by pixel of the art: once round it clockwise, from its upper left corner.
pub fn gold_round(plate: Rect) -> Vec<(i32, i32)> {
    let (right, foot) = (plate.w / SCALE - 1, plate.h / SCALE - 1);
    let corner = (1..=CUT).map(|x| (x, CUT + 1 - x));
    let top = (CUT + 1..right - CUT).map(|x| (x, 1));
    let next_corner = corner.clone().rev().map(|(x, y)| (right - x, y));
    let side = (CUT + 1..foot - CUT).map(|y| (right - 1, y));
    // The other half of the way round is the same again, turned about.
    let half = corner.chain(top).chain(next_corner).chain(side);
    half.clone().chain(half.map(|(x, y)| (right - x, foot - y))).collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Edge {
    Top,
    Left,
    Right,
    Foot,
}

/// How far inside a plate with cut corners a pixel of its art lies, and which edge is the nearest; none if it is
/// outside.
fn edge(x: i32, y: i32, across: i32, down: i32) -> Option<(i32, Edge)> {
    let (right, foot) = (across - 1 - x, down - 1 - y);
    let corner = x.min(right) + y.min(foot) - CUT;
    let (near, side) = [(y, Edge::Top), (x, Edge::Left), (right, Edge::Right), (foot, Edge::Foot)]
        .into_iter()
        .min_by_key(|(distance, _)| *distance)?;
    let depth = near.min(corner);
    (depth >= 0).then_some((depth, side))
}

/// The frame of a plate from its outside in: ink, two rows of gold that catch the light from above, and ink.
fn frame_tone(depth: i32, side: Edge) -> Pixel {
    let [brightest, bright, gold, deep, deepest] = GOLDS;
    match (depth, side) {
        (1, Edge::Top) => brightest,
        (1, Edge::Left) => bright,
        (1, Edge::Right) => gold,
        (1, Edge::Foot) => deep,
        (2, Edge::Top) => gold,
        (2, Edge::Left) => gold,
        (2, Edge::Right) => deep,
        (2, Edge::Foot) => mix(deepest, deep, 60),
        _ => INK,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_way_round_a_frame_misses_none_of_its_gold() {
        let plate = Rect::new(6, 6, 297, 72);
        let (across, down) = (plate.w / SCALE, plate.h / SCALE);
        let round = gold_round(plate);
        let near = |(a, b): ((i32, i32), (i32, i32))| (a.0 - b.0).abs() <= 1 && (a.1 - b.1).abs() <= 1;
        assert!(round.iter().copied().zip(round.iter().copied().cycle().skip(1)).all(near), "one step at a time");
        let gold = |(x, y): &(i32, i32)| matches!(edge(*x, *y, across, down), Some((1, _)));
        let mut all: Vec<_> = (0..across).flat_map(|x| (0..down).map(move |y| (x, y))).filter(gold).collect();
        let mut passed = round;
        all.sort();
        passed.sort();
        assert_eq!(passed, all);
    }
}
