//! The middle of the HUD: the moon that every round is a climb to, which turns with the one in the sky, and the six
//! rings of the round on either side of it, which light up as they are taken. Once the gold ring is out it hangs
//! around the moon here, as it does there.
use std::f32::consts::{PI, TAU};

use super::{WORDS, fresh};
use crate::art::rings::{BAND_STEPS, RingKind, RingPicture, Rings};
use crate::gfx::chance::chance;
use crate::gfx::colour::{mix, rgb, rgba, scaled};
use crate::gfx::shape::glow;
use crate::gfx::{Align, Globe, Pixel, Rect, Stamp, Surface};
use crate::sim::state::Climb;
use crate::ui::palette::{CREAM, GOLD, WHITE};
use crate::ui::trim;

pub const RINGS_IN_A_ROUND: usize = 6;

/// The moon's map, once round it and from pole to pole: `#` is land. Its largest lies where the moon in the sky has
/// its gold, so that both show it at once.
const LAND: [&str; 20] = [
    "................................................",
    "............................####................",
    "..........................########..............",
    ".........................####.#####.............",
    "...............#........#####...####............",
    "..............###.......######.#####............",
    "...............##........##########.............",
    "..........................#########.............",
    "...##......................###.####.............",
    "..#####....................##...###.............",
    "..######...................#....###.............",
    "...######.................##...####.............",
    "....####..................#########.............",
    ".....###...................#######..............",
    "......#.....................####................",
    "................##..........###.................",
    "...............###..............................",
    "................................................",
    "................................................",
    "................................................",
];
/// Columns and rows of the map as it is wrapped round the moon to each of `LAND`.
const FINE: usize = 5;
/// How sharply land ends in the sea, and the width of the wires on it in frame pixels.
const COAST: f32 = 3.0;
const WIRE: f32 = 1.3;
/// From one wire to the next.
const WIRES_APART: f32 = TAU / 12.0;
const SEA: Pixel = rgb(0x030A1E);
const WIRES: Pixel = rgb(0x35D0FF);
const GOLDEN: Pixel = rgb(0xFFC844);
/// What the wires are on land, and the specks in it: so much of it is specks.
const CRACKS: Pixel = rgb(0x0C3F86);
const SPECKS: f32 = 0.14;

const RADIUS: f32 = 28.0;
/// The bright line around the moon in frame pixels, and how dark the moon gets towards its lower right, of 255.
const EDGE: f32 = 1.6;
const DUSK: f32 = 120.0;
/// The light around the moon, at rest and for as much more as a beat gives it, and around it as the gold ring opens.
const HALO: usize = 72;
const MOONLIGHT: u32 = 0x1C6CE0;
const MOONSHINE: [f32; 2] = [105.0, 75.0];
const GOLDLIGHT: u32 = 0xF08018;

/// A ring of the round is so large, the first are so far from the middle of the moon, and the others so far apart.
const RING: usize = 28;
const FIRST_RING: i32 = 55;
const RINGS_APART: i32 = 33;
/// From the middle of the moon to the far side of the last ring.
pub const REACH: i32 = FIRST_RING + 2 * RINGS_APART + RING as i32 / 2;
/// The light of a ring that is lit, and as much more as one just taken has, of 255.
const RING_LIGHT: u32 = 60;
const TAKEN_LIGHT: u32 = 195;
/// Ticks for which a change is seen: a ring taken, a round begun.
pub const RING_TICKS: u32 = 40;
const ROUND_TICKS: u32 = 60;
/// The gold ring turns by a step every so many ticks.
const BAND_TICKS: u32 = 5;

/// From the middle of the moon down to the number of the round, and to the rules on either side of it: how far those
/// are from the words, how long, how thick, and how bright, of 255.
const WORDS_AT: i32 = 37;
const RULES_AT: i32 = WORDS_AT + 8;
const RULE_GAP: i32 = 12;
const RULE: [i32; 2] = [22, 2];
const RULE_LIGHT: u32 = 120;

pub struct Round {
    moon: Globe,
    /// The night side of the moon, and its edge.
    shadow: Surface,
    halo: Surface,
    /// A ring still to take, and one that is lit.
    rings: [Surface; 2],
    ring_light: Surface,
    /// The gold ring at every step of its turn.
    gold: [Surface; BAND_STEPS],
}

/// What moves in the middle of the HUD.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Motion<'a> {
    /// How far the moon in the sky has turned, in turns.
    pub moon_turn: f32,
    /// The music's beat, 1 as it lands.
    pub beat: f32,
    /// Ticks the gold ring has turned for.
    pub age: u32,
    /// Ticks since the round began, and since each ring was taken.
    pub begun: u32,
    pub taken: &'a [u32; RINGS_IN_A_ROUND],
}

impl Round {
    /// Makes the pictures out of the tower's own `rings`.
    pub fn new(rings: &Rings) -> Round {
        let small = |picture| rings.picture(RingKind::Cyan, picture).resized(RING, RING);
        Round {
            moon: Globe::new(map(), RADIUS),
            shadow: shadow(),
            halo: glow(HALO),
            rings: [small(RingPicture::Locked), small(RingPicture::Band { step: 0 })],
            ring_light: glow(RING),
            gold: std::array::from_fn(|step| rings.picture(RingKind::Gold, RingPicture::Band { step }).clone()),
        }
    }

    /// Draws it around the middle of the moon, which is at (`x`, `y`).
    pub fn draw(&self, frame: &mut Surface, (x, y): (i32, i32), climb: &Climb, motion: &Motion) {
        let open = climb.gold_open();
        let beat = motion.beat.clamp(0.0, 1.0);
        let shine = (MOONSHINE[0] + MOONSHINE[1] * beat) as u8;
        centred(frame, &self.halo, (x, y), Stamp::LIGHT.tinted(if open { GOLDLIGHT } else { MOONLIGHT }, shine));
        let (width, corner) = (frame.width(), RADIUS as i32);
        self.moon.draw(frame.pixels_mut(), width, ((x - corner) as usize, y - corner), motion.moon_turn);
        centred(frame, &self.shadow, (x, y), Stamp::OVER);
        if open {
            centred(frame, &self.gold[(motion.age / BAND_TICKS) as usize % BAND_STEPS], (x, y), Stamp::OVER);
        }

        for (ring, since) in motion.taken.iter().enumerate() {
            let place = (ring_from_the_middle(ring) + x, y);
            let taken = climb.ring_mask >> ring & 1 == 1;
            if taken {
                let light = RING_LIGHT + TAKEN_LIGHT * fresh(*since, RING_TICKS) / 255;
                centred(frame, &self.ring_light, place, Stamp::LIGHT.tinted(MOONLIGHT, light as u8));
            }
            centred(frame, &self.rings[usize::from(taken)], place, Stamp::OVER);
        }

        let ink = mix(if open { GOLD } else { CREAM }, WHITE, fresh(motion.begun, ROUND_TICKS));
        let words = format!("ROUND {}", climb.round);
        frame.write(&words, x, y + WORDS_AT, Align::Centre, &WORDS, ink);
        let (across, [length, thick]) = (WORDS.width(&words), RULE);
        let column =
            Rect::new(x - across / 2 - RULE_GAP - length, y + RULES_AT, across + 2 * (RULE_GAP + length), thick);
        trim::draw_rules(frame, column, across, RULE_GAP, scaled(ink, RULE_LIGHT));
    }
}

/// How far to the right of the moon a ring of the round has its place: three are on either side.
fn ring_from_the_middle(ring: usize) -> i32 {
    let (half, ring) = (RINGS_IN_A_ROUND as i32 / 2, ring as i32);
    if ring < half { (ring + 1 - half) * RINGS_APART - FIRST_RING } else { (ring - half) * RINGS_APART + FIRST_RING }
}

fn centred(frame: &mut Surface, picture: &Surface, (x, y): (i32, i32), how: Stamp) {
    frame.stamp(picture, x - picture.width() as i32 / 2, y - picture.height() as i32 / 2, how);
}

/// The map of the moon: a dark sea, with a bright wire for every thirty degrees, and gold land.
fn map() -> Surface {
    let (columns, rows) = (LAND[0].len(), LAND.len());
    let mut map = Surface::new(columns * FINE, rows * FINE);
    for (down, row) in map.rows_mut().enumerate() {
        let latitude = ((down as f32 + 0.5) / (rows * FINE) as f32 - 0.5) * PI;
        for (along, pixel) in row.iter_mut().enumerate() {
            let longitude = (along as f32 + 0.5) / (columns * FINE) as f32 * TAU;
            let aside = [longitude * latitude.cos().max(0.01), latitude + PI];
            let spread = [WIRES_APART * latitude.cos().max(0.01), WIRES_APART];
            // How near the nearest wire is, in frame pixels where the moon faces the viewer.
            let near = [0, 1].map(|way| {
                let past = aside[way].rem_euclid(spread[way]);
                past.min(spread[way] - past) * RADIUS
            });
            let wire = near.map(|away| (WIRE / 2.0 + 0.5 - away).clamp(0.0, 1.0)).into_iter().fold(0.0, f32::max);
            let land = ((land_at(along, down) - 0.5) * COAST + 0.5).clamp(0.0, 1.0);
            let speck = chance((down / 2 * columns * FINE + along / 2) as u32, 0) < SPECKS;
            let gold = mix(GOLDEN, CRACKS, share(if speck { 0.8 } else { wire }));
            *pixel = mix(mix(SEA, WIRES, share(wire)), gold, share(land));
        }
    }
    map
}

/// How much of what lies around a pixel of the map is land, from 0 to 1.
fn land_at(along: usize, down: usize) -> f32 {
    let cell = |at: usize| (at as f32 + 0.5) / FINE as f32 - 0.5;
    let (across, down) = (cell(along), cell(down));
    let is_land = |column: f32, row: f32| {
        let row = LAND[(row.max(0.0) as usize).min(LAND.len() - 1)].as_bytes();
        f32::from(u8::from(row[column.rem_euclid(row.len() as f32) as usize % row.len()] == b'#'))
    };
    let (left, above) = (across.floor(), down.floor());
    let (right_share, below_share) = (across - left, down - above);
    let blend = |row| is_land(left, row) * (1.0 - right_share) + is_land(left + 1.0, row) * right_share;
    blend(above) * (1.0 - below_share) + blend(above + 1.0) * below_share
}

/// What lies over the globe to make a ball of it: dusk on its far side, and a bright line around it.
fn shadow() -> Surface {
    let across = 2 * RADIUS as usize + 4;
    let mut shadow = Surface::new(across, across);
    for (y, row) in shadow.rows_mut().enumerate() {
        for (x, pixel) in row.iter_mut().enumerate() {
            let [right, down] = [x, y].map(|at| at as f32 + 0.5 - across as f32 / 2.0);
            let away = right.hypot(down);
            let line = ((EDGE + 1.0) / 2.0 - (away - RADIUS).abs()).clamp(0.0, 1.0);
            let dusk = if away < RADIUS { ((right + down) / (2.0 * RADIUS)).max(0.0) * DUSK } else { 0.0 };
            *pixel = mix(rgba(0x01030C, dusk as u8), WIRES, share(line));
        }
    }
    shadow
}

fn share(part: f32) -> u32 {
    (part * 255.0) as u32
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;

    const STILL: Motion<'static> = Motion { moon_turn: 0.0, beat: 0.0, age: 0, begun: 999, taken: &[999; 6] };
    const MIDDLE: (i32, i32) = (200, 50);

    fn drawn(climb: &Climb, motion: &Motion) -> Surface {
        let mut frame = Surface::filled(400, 120, BLACK);
        Round::new(&Rings::load()).draw(&mut frame, MIDDLE, climb, motion);
        frame
    }

    fn climbing(ring_mask: i64) -> Climb {
        Climb { ring_mask, ..crate::sim::State::new(7).climb }
    }

    /// The columns in which two pictures differ.
    fn changed(a: &Surface, b: &Surface) -> Vec<i32> {
        (0..400).filter(|x| (0..120).any(|y| a.at(*x, y) != b.at(*x, y))).map(|x| x as i32).collect()
    }

    #[test]
    fn a_ring_taken_lights_up_in_its_own_place() {
        let none = drawn(&climbing(0), &STILL);
        for ring in 0..RINGS_IN_A_ROUND {
            let columns = changed(&none, &drawn(&climbing(1 << ring), &STILL));
            let place = MIDDLE.0 + ring_from_the_middle(ring);
            let (first, last) = (columns[0], columns[columns.len() - 1]);
            assert!(((first + last) / 2 - place).abs() <= 2, "ring {ring}: {first} to {last}, not around {place}");
        }
    }

    #[test]
    fn the_gold_ring_comes_out_around_the_moon_once_all_six_are_taken() {
        let (five, six) = (drawn(&climbing(0b01_1111), &STILL), drawn(&climbing(0b11_1111), &STILL));
        let top = MIDDLE.1 as usize - 32;
        assert_ne!(five.at(200, top), six.at(200, top));
    }

    #[test]
    fn the_moon_always_shows_some_gold_and_never_only_gold() {
        let round = Round::new(&Rings::load());
        for step in 0..24 {
            let mut disc = Surface::new(52, 52);
            round.moon.draw(disc.pixels_mut(), 52, (0, 0), step as f32 / 24.0);
            let gold = disc.pixels().iter().filter(|pixel| **pixel == GOLDEN).count();
            assert!((40..1400).contains(&gold), "{gold} pixels of gold at step {step}");
        }
    }

    #[test]
    fn there_is_land_all_round_the_map_as_it_is_written() {
        let width = LAND[0].len();
        assert!(LAND.iter().all(|row| row.len() == width));
    }
}
