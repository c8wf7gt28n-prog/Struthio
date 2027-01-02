//! The strength of the player's wings: the four stripes of the box, spread like
//! a pair of wings to either side of the moon, which stands over their middle.
//! They are lit from the middle outwards as far as the strength goes, and dark
//! beyond.
//!
//! They are never quite still. They brighten as a beat lands, a flap sends a
//! light along them on the side of the wing that beat, and strength that was
//! just spent glows for a tick before it is gone.
use super::Since;
use crate::gfx::colour::{mix, of_255, rgb, scaled};
use crate::gfx::{Pixel, Stamp, Surface, ease};
use crate::sim::event::Event;
use crate::sim::rules::WING_MAX;
use crate::sim::state::Flap;
use crate::ui::palette::{LAVA, STARLIGHT};
use crate::ui::theme::Theme;
use crate::ui::trim::Stripes;

const STRIPES: Stripes = Stripes { rows: 4, gap: 2 };
/// From the middle of the frame, where the stripes begin, to the tip of the
/// first, which is the longest.
const TIP: i32 = 368;
/// Every stripe ends so much sooner than the one above it, and every row of it
/// a column sooner than the last.
const FOLD: i32 = 38;

/// With less than this share of its strength a wing is tired, and these stripes
/// and the gauges on the deck are the colour of lava.
pub const TIRED: f32 = 0.25;
/// Spent strength glows on for a moment: what it loses each tick, in parts of a
/// whole wing.
const SPENT_FADE: f32 = 0.012;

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

pub struct Strength {
    stripes: [Pixel; 4],
    /// What is left of it, 0 to 1, and what of it was spent a moment ago and
    /// still glows.
    left: f32,
    spent: f32,
    /// Since the left wing beat, and the right.
    beats: [Since; 2],
}

impl Strength {
    pub fn new(theme: &Theme) -> Strength {
        Strength {
            stripes: theme.stripes,
            left: 1.0,
            spent: 0.0,
            beats: [Since::LONG_AGO; 2],
        }
    }

    pub fn dress(&mut self, theme: &Theme) {
        self.stripes = theme.stripes;
    }

    pub fn begin(&mut self, wing: i64) {
        (self.left, self.spent) = (of_a_whole_wing(wing), 0.0);
        self.beats = [Since::LONG_AGO; 2];
    }

    pub fn tick(&mut self, wing: i64, events: &[Event]) {
        let others = [Flap::Right, Flap::Left];
        for (beat, other) in self.beats.iter_mut().zip(others) {
            // A wing beats with every flap but one of the other's alone.
            beat.tick(events.iter().any(|event| match event {
                Event::Flap(flap) => *flap != other,
                Event::FlapChord => true,
                _ => false,
            }));
        }
        let left = of_a_whole_wing(wing);
        let spent = (self.left - left).max(0.0);
        self.spent = (self.spent + spent - SPENT_FADE).clamp(0.0, 1.0 - left);
        self.left = left;
    }

    /// Draws the stripes to either side of a place on the frame.
    pub fn draw(
        &self,
        frame: &mut Surface,
        (middle, level): (i32, i32),
        beat: f32,
    ) {
        let top = level - STRIPES.height() / 2;
        let [left, right] = self.beats.map(|since| self.wing(beat, since));
        frame.stamp(&left, (middle - TIP, top), Stamp::OVER.mirrored());
        frame.stamp(&right, (middle, top), Stamp::OVER);
    }

    /// The stripes of one wing, spread to the right, `since` it beat.
    fn wing(&self, beat: f32, since: Since) -> Surface {
        let tired = self.left < TIRED;
        let colours = if tired { [LAVA; 4] } else { self.stripes };
        let mut wing = Surface::new(TIP as usize, STRIPES.height() as usize);
        for (stripe, colour) in (0..).zip(colours) {
            let inks: Vec<Pixel> = (0..TIP)
                .map(|along| self.ink(colour, along as f32, beat, since))
                .collect();
            for row in 0..STRIPES.rows {
                let down = stripe * (STRIPES.rows + STRIPES.gap) + row;
                let tip = (TIP - stripe * FOLD - down) as usize;
                let row = &mut wing.row_mut(down as usize)[..tip];
                row.copy_from_slice(&inks[..tip]);
            }
        }
        wing
    }

    /// What a stripe of this `colour` is painted with so far `along` a wing,
    /// `since` that beat.
    fn ink(&self, colour: Pixel, along: f32, beat: f32, since: Since) -> Pixel {
        let lit_to =
            |strength: f32| 1.0 - ease(0.0, SOFT, along - reach(strength));
        let left = lit_to(self.left);
        let glowing = lit_to(self.left + self.spent);
        let head = since.0 as f32 * FLAP_SPEED;
        let flap =
            (1.0 - (along - head).abs() / FLAP_COLUMNS).max(0.0) * FLAP_WHITE;
        let white = (beat * BEAT_WHITE + flap).min(1.0) * left
            + (glowing - left) * SPENT_WHITE;
        let lit = of_255(glowing);
        let light = mix(colour, STARLIGHT, of_255(white));
        scaled(mix(DARK, light, lit), COVERS + (255 - COVERS) * lit / 255)
    }
}

fn of_a_whole_wing(wing: i64) -> f32 {
    wing as f32 / WING_MAX as f32
}

/// How far from the middle of the frame the stripes are lit for so much
/// strength: with none they are dark.
fn reach(strength: f32) -> f32 {
    (TIP as f32 + SOFT) * strength - SOFT
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;
    use crate::save::Plumage;

    fn fresh() -> Strength {
        Strength::new(&Theme::of(Plumage::Azure))
    }

    fn drawn(strength: &Strength) -> Surface {
        let mut frame = Surface::filled(768, 40, BLACK);
        strength.draw(&mut frame, (384, 20), 0.0);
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
        let frame = drawn(&fresh());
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
        let dark = drawn(&Strength { left: 0.0, ..fresh() });
        let lit =
            |left| changed(&dark, &drawn(&Strength { left, ..fresh() }), 1);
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
        let half = Strength { left: 0.5, ..fresh() };
        let spent = Strength { spent: 0.2, ..half };
        let glowing = changed(&drawn(&half), &drawn(&spent), 1);
        assert!(
            glowing[0] as f32 >= reach(0.5)
                && glowing[glowing.len() - 1] as f32 <= reach(0.7) + SOFT
        );
    }

    #[test]
    fn a_flap_sends_a_light_outwards_on_its_own_side() {
        let still = drawn(&fresh());
        let lit = |since| {
            let beats = [Since(since), Since::LONG_AGO];
            drawn(&Strength { beats, ..fresh() })
        };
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
        let half = Strength { left: 0.5, ..fresh() };
        let still = drawn(&half);
        for since in 0..30 {
            let beating = Strength { beats: [Since(since); 2], ..half };
            let lit = changed(&still, &drawn(&beating), 1);
            assert!(
                lit.iter().all(|column| (*column as f32) < reach(0.5) + SOFT)
            );
        }
    }

    #[test]
    fn tired_wings_are_as_red_as_lava() {
        let first_stripe = |left| {
            let frame = drawn(&Strength { left, ..fresh() });
            frame.at(384, 20 - STRIPES.height() as usize / 2)
        };
        assert_eq!(first_stripe(0.99 * TIRED), LAVA);
        assert_eq!(first_stripe(TIRED), fresh().stripes[0]);
    }

    #[test]
    fn spent_strength_glows_and_goes_out() {
        let mut strength = fresh();
        strength.tick(WING_MAX / 2, &[]);
        assert!(strength.spent > 0.4);
        (0..60).for_each(|_| strength.tick(WING_MAX / 2, &[]));
        assert_eq!((strength.spent, strength.left), (0.0, 0.5));
    }
}
