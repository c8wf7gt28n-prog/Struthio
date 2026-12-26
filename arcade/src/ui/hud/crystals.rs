//! The strength of the player's wings, as the crystal that hangs from the HUD: it is lit from the wings of the
//! medallion outwards as far as their strength goes, and dark beyond.
//!
//! It is never quite still. It brightens as a beat lands, a flap sends a light along it to the side of the wing that
//! beat, and now and then it glints.
use std::ops::Range;

use super::front::LIP;
use super::pictures::SCALE;
use crate::gfx::chance::chance;
use crate::gfx::colour::rgb;
use crate::gfx::surface::unpack;
use crate::gfx::{Cutout, Rect, Stamp, Surface};
use crate::host::FRAME_WIDTH;
use crate::ui::Masonry;
use crate::ui::masonry::{Crystal, EAVES_ROWS, LIP_ROWS};
use crate::ui::pixel_art::painted;
use crate::ui::theme::Theme;

const MIDDLE: i32 = FRAME_WIDTH as i32 / 2;
/// From the middle of the strip to where the light begins to go out: the wings of the medallion reach so far.
const ROOT: i32 = 136;
/// The light ends softly, in so many steps each so many pixels wide.
const STEPS: i32 = 6;
const STEP: i32 = 5;
/// The beat shows in this many steps, and brightens the crystal by as much as this, of 255.
const BEAT_STEPS: usize = 5;
const BEAT_LIGHT: usize = 52;
/// How bright the strength just spent still glows, of 255.
const SPENT_LIGHT: u32 = 210;
/// The light of a flap: how far it runs in a tick, and how bright it is from its tail to its head, each so many
/// pixels wide.
const FLAP_SPEED: i32 = 15;
const FLAP_LIGHTS: [u8; 4] = [50, 110, 190, 120];
const FLAP_COLUMNS: i32 = 12;
/// Crystal with no light in it, and crystal that burns out.
const DARK: Crystal = [rgb(0x03050C), rgb(0x101830), rgb(0x22305A), rgb(0x3E5284)];
const BURNING: Crystal = [rgb(0x180206), rgb(0x8E1016), rgb(0xFF3A22), rgb(0xFFC4AC)];

/// A glint grows and goes again: its pictures, and the tick at which each of them ends.
const GLINT: [&[&str]; 3] = [&["W"], &[" A ", "AWA", " A "], &["  A  ", "  W  ", "AWWWA", "  W  ", "  A  "]];
const GLINT_ENDS: [(u32, usize); 5] = [(3, 0), (6, 1), (13, 2), (17, 1), (21, 0)];
/// There is room for this many at once, a new one comes in the place of each after so many ticks, and it can be
/// at any of so many places on a side.
const GLINTS: u32 = 3;
const GLINT_TICKS: u32 = 84;
const GLINT_PLACES: usize = 7;
/// No place is nearer to another than this.
const GLINTS_APART: i32 = 16;

pub struct Crystals {
    /// Lit, at every step of the beat, and burning, as it does when the wings are tired.
    lit: [Cutout; BEAT_STEPS],
    burning: [Cutout; BEAT_STEPS],
    dark: Cutout,
    glints: [Surface; 3],
    /// Where it can glint: columns from the middle, and rows below the lip's first.
    places: [(i32, i32); GLINT_PLACES],
}

/// How the player's wings are.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Strength {
    /// What is left of their strength, 0 to 1, and what was spent a moment ago.
    pub left: f32,
    pub spent: f32,
    pub tired: bool,
}

/// What moves the crystal.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pulse {
    /// The music's beat, 1 as it lands.
    pub beat: f32,
    /// Ticks since the left wing beat, and the right.
    pub flaps: [u32; 2],
    /// Ticks since the HUD came up; none if nothing is to move but for a reason.
    pub age: Option<u32>,
}

impl Crystals {
    pub fn new(masonry: &Masonry, theme: &Theme) -> Crystals {
        let lit = masonry.eaves(&theme.crystal());
        Crystals {
            places: facets(&lit),
            lit: brightened(&lit),
            burning: brightened(&masonry.eaves(&BURNING)),
            dark: Cutout::of(masonry.eaves(&DARK)),
            glints: GLINT
                .map(|art| painted(art, SCALE, |ink| if ink == b'W' { rgb(0xFFFFFF) } else { theme.feathers[0] })),
        }
    }

    /// Draws the lip and its crystal below a strip whose top-left corner is at (`left`, `top`).
    pub fn draw(&self, frame: &mut Surface, (left, top): (i32, i32), strength: &Strength, pulse: &Pulse) {
        let step = (pulse.beat.clamp(0.0, 1.0) * (BEAT_STEPS - 1) as f32).round() as usize;
        let lit = &if strength.tired { &self.burning } else { &self.lit }[step];
        let (reach, glowing) = (reach(strength.left), reach(strength.left + strength.spent));
        for (side, since) in pulse.flaps.into_iter().enumerate() {
            // Lays what hangs between two distances from the middle.
            let mut hang = |crystal: &Cutout, from: Range<i32>, how: Stamp| {
                let first = if side == 0 { MIDDLE - from.end } else { MIDDLE + from.start };
                let within = Rect::new(left + first, top + LIP, from.end - from.start, EAVES_ROWS);
                frame.lay(crystal, left, top + LIP, how, within);
            };
            hang(&self.dark, reach..MIDDLE, Stamp::OVER);
            hang(lit, 0..reach, Stamp::OVER);
            for (from, light) in fading(reach) {
                hang(lit, from..from + STEP, Stamp::OVER.faded(light));
            }
            if glowing > reach {
                hang(lit, reach..glowing, Stamp::LIGHT.faded(SPENT_LIGHT as u8));
                for (from, light) in fading(glowing) {
                    hang(lit, from..from + STEP, Stamp::LIGHT.faded((u32::from(light) * SPENT_LIGHT / 255) as u8));
                }
            }
            let tail = ROOT + since.min(FRAME_WIDTH as u32) as i32 * FLAP_SPEED;
            for (from, light) in (tail..reach).step_by(FLAP_COLUMNS as usize).zip(FLAP_LIGHTS) {
                hang(lit, from..(from + FLAP_COLUMNS).min(reach), Stamp::LIGHT.faded(light));
            }
        }
        if let Some(age) = pulse.age {
            self.draw_glints(frame, (left + MIDDLE, top + LIP), reach, age);
        }
    }

    /// Draws the glints on whatever is lit, `reach` pixels to either side of the middle.
    fn draw_glints(&self, frame: &mut Surface, (middle, lip): (i32, i32), reach: i32, age: u32) {
        for glint in 0..GLINTS {
            let age = age + glint * GLINT_TICKS / GLINTS;
            let (turn, tick) = (age / GLINT_TICKS, age % GLINT_TICKS);
            let Some((_, picture)) = GLINT_ENDS.into_iter().find(|(end, _)| tick < *end) else { continue };
            let place = (chance(turn, glint) * 2.0 * GLINT_PLACES as f32) as usize;
            let (aside, down) = self.places[place / 2 % GLINT_PLACES];
            if aside < reach {
                let (picture, x) =
                    (&self.glints[picture], if place.is_multiple_of(2) { middle - 1 - aside } else { middle + aside });
                let half = picture.width() as i32 / 2;
                frame.stamp(picture, x - half, lip + down - half, Stamp::OVER);
            }
        }
    }
}

/// How far from the middle crystal is lit for so much strength.
fn reach(strength: f32) -> i32 {
    if strength <= 0.0 { 0 } else { ROOT + ((MIDDLE - ROOT) as f32 * strength.min(1.0)) as i32 }
}

/// The steps in which light goes out beyond `reach`: where each begins, and how bright it is, of 255.
fn fading(reach: i32) -> impl Iterator<Item = (i32, u8)> {
    (0..STEPS).map(move |step| (reach + step * STEP, (255 * (STEPS - step) / (STEPS + 1)) as u8))
}

/// The eaves as bright as they are at every step of the beat.
fn brightened(eaves: &Surface) -> [Cutout; BEAT_STEPS] {
    std::array::from_fn(|step| {
        let mut bright = eaves.clone();
        bright.stamp(eaves, 0, 0, Stamp::LIGHT.faded((step * BEAT_LIGHT / (BEAT_STEPS - 1)) as u8));
        Cutout::of(bright)
    })
}

/// The brightest facets of the crystal beyond the wings of the medallion, each at some distance from the others.
fn facets(eaves: &Surface) -> [(i32, i32); GLINT_PLACES] {
    let light = |&(x, y): &(i32, i32)| {
        let [red, green, blue, _] = unpack(eaves.at((MIDDLE + x) as usize, y as usize)).map(u32::from);
        red + green + blue
    };
    let mut points: Vec<_> = (ROOT..MIDDLE).flat_map(|x| (LIP_ROWS + 4..EAVES_ROWS).map(move |y| (x, y))).collect();
    std::array::from_fn(|_| {
        let facet = points.iter().copied().max_by_key(light).unwrap_or((ROOT, LIP_ROWS));
        points.retain(|(x, _)| (x - facet.0).abs() > GLINTS_APART);
        facet
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;
    use crate::save::Plumage;

    const FRESH: Strength = Strength { left: 1.0, spent: 0.0, tired: false };
    const STILL: Pulse = Pulse { beat: 0.0, flaps: [999; 2], age: None };

    fn drawn(strength: &Strength, pulse: &Pulse) -> Surface {
        let mut frame = Surface::filled(FRAME_WIDTH, (LIP + EAVES_ROWS) as usize, BLACK);
        Crystals::new(&Masonry::plain(), &Theme::of(Plumage::Blue)).draw(&mut frame, (0, 0), strength, pulse);
        frame
    }

    /// The columns, counted from the middle, in which two pictures of a side differ.
    fn changed(a: &Surface, b: &Surface, side: i32) -> Vec<i32> {
        let column = |x: i32| (if side == 0 { MIDDLE - 1 - x } else { MIDDLE + x }) as usize;
        (0..MIDDLE).filter(|x| (0..a.height()).any(|y| a.at(column(*x), y) != b.at(column(*x), y))).collect()
    }

    #[test]
    fn a_flap_sends_a_light_outwards_on_its_own_side() {
        let still = drawn(&FRESH, &STILL);
        let lit = |since| drawn(&FRESH, &Pulse { flaps: [since, 999], ..STILL });
        let (early, later) = (changed(&still, &lit(1), 0), changed(&still, &lit(9), 0));
        assert!(early[0] >= ROOT && early[early.len() - 1] < later[0]);
        assert!(changed(&still, &lit(1), 1).is_empty(), "the other wing is still");
        assert_eq!(lit(30), still, "and it runs out");
    }

    #[test]
    fn no_light_runs_where_there_is_no_strength() {
        let half = Strength { left: 0.5, ..FRESH };
        let still = drawn(&half, &STILL);
        for since in 0..30 {
            let lit = changed(&still, &drawn(&half, &Pulse { flaps: [since; 2], ..STILL }), 1);
            assert!(lit.iter().all(|column| *column < reach(0.5)));
        }
    }

    #[test]
    fn it_glints_now_and_then_where_it_is_lit() {
        let glints = |strength: &Strength| {
            let still = drawn(strength, &STILL);
            let shown = (0..6 * GLINT_TICKS).step_by(4).filter(|age| {
                let glinting = drawn(strength, &Pulse { age: Some(*age), ..STILL });
                (0..2).any(|side| !changed(&still, &glinting, side).is_empty())
            });
            shown.count()
        };
        assert!(glints(&FRESH) > 20);
        assert_eq!(glints(&Strength { left: 0.0, ..FRESH }), 0);
    }
}
