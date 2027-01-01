//! The strength of the player's wings: the four stripes of the box, spread like
//! a pair of wings to either side of the moon, which stands over their middle.
//! They are lit from the middle outwards as far as the strength goes, and dark
//! beyond.
//!
//! They are never quite still. They brighten as a beat lands, a flap sends a
//! light along them on the side of the wing that beat, and strength that was
//! just spent glows for a moment before it is gone.
use crate::gfx::colour::{mix, over, rgb, scaled};
use crate::gfx::{Pixel, Surface, ease};
use crate::ui::palette::{LAVA, WHITE};
use crate::ui::theme::Theme;
use crate::ui::trim::Stripes;

const STRIPES: Stripes = Stripes { rows: 4, gap: 2 };
/// From the middle of the frame, where the stripes begin, to the tip of the
/// first, which is the longest.
const TIP: i32 = 368;
/// Every stripe ends so much sooner than the one above it, and every row of it
/// a column sooner than the last.
const FOLD: i32 = 38;

/// The light goes out softly at its end, over so many columns.
const SOFT: f32 = 22.0;
/// Where a stripe is dark it is as blue as the night, and covers the sky no
/// more than this, of 255.
const DARK: Pixel = rgb(0x1B3350);
const COVERS: u32 = 170;
/// How much whiter than its colour a stripe is, of 1, as the beat lands, where
/// strength was just spent, and where the light of a flap is.
const BEAT_WHITE: f32 = 0.22;
const SPENT_WHITE: f32 = 0.55;
const FLAP_WHITE: f32 = 0.85;
/// The light of a flap runs so many columns in a tick, and is so long.
const FLAP_SPEED: f32 = 20.0;
const FLAP_COLUMNS: f32 = 56.0;

/// How the player's wings are.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Strength {
    /// What is left of their strength, 0 to 1, and what was spent a moment ago.
    pub left: f32,
    pub spent: f32,
    pub tired: bool,
}

/// What moves the light.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pulse {
    /// The music's beat, 1 as it lands.
    pub beat: f32,
    /// Ticks since the left wing beat, and the right.
    pub flaps: [u32; 2],
}

/// The light on one column of the stripes: how far it is lit, and how much of
/// that is white, of 255.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Shine {
    lit: u32,
    white: u32,
}

/// Draws the stripes to either side of a place on the frame.
pub fn draw(
    frame: &mut Surface,
    theme: &Theme,
    (middle, level): (i32, i32),
    strength: &Strength,
    pulse: &Pulse,
) {
    let top = level - STRIPES.height() / 2;
    let colours = if strength.tired { [LAVA; 4] } else { theme.stripes };
    for (side, since) in pulse.flaps.into_iter().enumerate() {
        let shine: Vec<Shine> = (0..TIP)
            .map(|along| shine(along as f32, strength, pulse.beat, since))
            .collect();
        for (stripe, colour) in (0..).zip(colours) {
            for row in 0..STRIPES.rows {
                let down = stripe * (STRIPES.rows + STRIPES.gap) + row;
                let columns = (0..tip(stripe, down)).zip(&shine);
                let line = frame.row_mut((top + down) as usize);
                for (along, Shine { lit, white }) in columns {
                    let column = if side == 0 {
                        middle - 1 - along
                    } else {
                        middle + along
                    };
                    let ink = mix(DARK, mix(colour, WHITE, *white), *lit);
                    let pixel = &mut line[column as usize];
                    *pixel = over(
                        *pixel,
                        scaled(ink, COVERS + (255 - COVERS) * lit / 255),
                    );
                }
            }
        }
    }
}

/// Where a stripe ends on a row so far below the first, from the middle of the
/// frame.
fn tip(stripe: i32, down: i32) -> i32 {
    TIP - stripe * FOLD - down
}

/// The light so far from the middle of the frame, `since` ticks after the wing
/// on that side beat.
fn shine(along: f32, strength: &Strength, beat: f32, since: u32) -> Shine {
    let lit_to = |strength: f32| 1.0 - ease(0.0, SOFT, along - reach(strength));
    let (left, glowing) =
        (lit_to(strength.left), lit_to(strength.left + strength.spent));
    let head = since as f32 * FLAP_SPEED;
    let flap =
        (1.0 - (along - head).abs() / FLAP_COLUMNS).max(0.0) * FLAP_WHITE;
    let white = (beat.clamp(0.0, 1.0) * BEAT_WHITE + flap).min(1.0) * left
        + (glowing - left) * SPENT_WHITE;
    Shine { lit: (glowing * 255.0) as u32, white: (white * 255.0) as u32 }
}

/// How far from the middle of the frame the stripes are lit for so much
/// strength: with none they are dark.
fn reach(strength: f32) -> f32 {
    let (dark, bright) = (-SOFT, TIP as f32);
    dark + (bright - dark) * strength.clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::Pixel;
    use crate::gfx::colour::BLACK;
    use crate::gfx::surface::unpack;
    use crate::save::Plumage;

    const FRESH: Strength = Strength { left: 1.0, spent: 0.0, tired: false };
    const STILL: Pulse = Pulse { beat: 0.0, flaps: [999; 2] };

    fn drawn(strength: &Strength, pulse: &Pulse) -> Surface {
        let mut frame = Surface::filled(768, 40, BLACK);
        draw(
            &mut frame,
            &Theme::of(Plumage::Azure),
            (384, 20),
            strength,
            pulse,
        );
        frame
    }

    /// The columns, counted from the middle, in which two pictures of a side
    /// differ.
    fn changed(a: &Surface, b: &Surface, side: i32) -> Vec<i32> {
        let column =
            |x: i32| (if side == 0 { 383 - x } else { 384 + x }) as usize;
        (0..384)
            .filter(|x| {
                (0..a.height())
                    .any(|y| a.at(column(*x), y) != b.at(column(*x), y))
            })
            .collect()
    }

    #[test]
    fn the_stripes_are_spread_like_wings() {
        let frame = drawn(&FRESH, &STILL);
        assert!(
            frame
                .rows()
                .all(|row| row[..384].iter().eq(row[384..].iter().rev())),
            "one mirrors the other"
        );
        let reach =
            |row: &[Pixel]| (0..384).rev().find(|x| row[384 + x] != BLACK);
        let ends: Vec<usize> = frame.rows().filter_map(reach).collect();
        assert_eq!(ends.len(), 4 * STRIPES.rows as usize);
        assert!(
            ends[0] == TIP as usize - 1
                && ends.is_sorted_by(|above, below| above > below),
            "{ends:?}"
        );
    }

    #[test]
    fn they_are_lit_as_far_out_as_the_wings_are_strong() {
        let dark = drawn(&Strength { left: 0.0, ..FRESH }, &STILL);
        let lit = |left| {
            changed(&dark, &drawn(&Strength { left, ..FRESH }, &STILL), 1)
        };
        let ends: Vec<i32> = [0.02, 0.25, 0.5, 0.75, 1.0]
            .map(lit)
            .iter()
            .map(|columns| columns[columns.len() - 1])
            .collect();
        assert!(
            ends.is_sorted_by(|less, more| less < more) && ends[4] == TIP - 1,
            "{ends:?}"
        );
        assert!(
            [0.02, 0.5].iter().all(|left| lit(*left)[0] == 0),
            "from the middle outwards"
        );
    }

    #[test]
    fn strength_just_spent_glows_where_it_was() {
        let spent =
            drawn(&Strength { left: 0.5, spent: 0.2, tired: false }, &STILL);
        let glowing = changed(
            &drawn(&Strength { left: 0.5, ..FRESH }, &STILL),
            &spent,
            1,
        );
        assert!(
            glowing[0] as f32 >= reach(0.5)
                && glowing[glowing.len() - 1] as f32 <= reach(0.7) + SOFT
        );
    }

    #[test]
    fn a_flap_sends_a_light_outwards_on_its_own_side() {
        let still = drawn(&FRESH, &STILL);
        let lit =
            |since| drawn(&FRESH, &Pulse { flaps: [since, 999], ..STILL });
        let (early, later) =
            (changed(&still, &lit(1), 0), changed(&still, &lit(9), 0));
        assert!(early[0] == 0 && early[early.len() - 1] < later[0]);
        assert!(
            changed(&still, &lit(1), 1).is_empty(),
            "the other wing is still"
        );
        assert_eq!(lit(30), still, "and it runs out");
    }

    #[test]
    fn no_light_runs_where_there_is_no_strength() {
        let half = Strength { left: 0.5, ..FRESH };
        let still = drawn(&half, &STILL);
        for since in 0..30 {
            let lit = changed(
                &still,
                &drawn(&half, &Pulse { flaps: [since; 2], ..STILL }),
                1,
            );
            assert!(
                lit.iter().all(|column| (*column as f32) < reach(0.5) + SOFT)
            );
        }
    }

    #[test]
    fn tired_wings_are_as_red_as_lava() {
        let frame =
            drawn(&Strength { left: 0.2, spent: 0.0, tired: true }, &STILL);
        let [red, green, blue, _] =
            unpack(frame.at(384, 20 - STRIPES.height() as usize / 2));
        assert!(red > 200 && red > 2 * green && red > 2 * blue);
    }
}
