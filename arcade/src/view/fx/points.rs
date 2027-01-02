//! The points that rise from where they were won.
use super::air::{Passing, Sight};
use super::law::way;
use crate::gfx::colour::{of_255, scaled};
use crate::gfx::{Pixel, Point, Typeface, grouped};

/// What points are written in, and those worth shouting about.
pub static FIGURES: Typeface = Typeface::heavy(24);
pub static GREAT_FIGURES: Typeface = Typeface::heavy(40);

/// Points leap up this many frame pixels, by this share of what is left of it
/// in a tick, and then rise slowly.
const LEAP: f32 = 28.0;
const LEAP_SHARE: f32 = 0.2;
const RISE: f32 = 0.45;
/// They fade over their last ticks.
const FADE_TICKS: f32 = 14.0;
/// Frame pixels that are left clear between points, across and down.
const APART: [f32; 2] = [13.0, 11.0];

/// Points just won.
pub struct Points {
    words: String,
    ink: Pixel,
    figures: &'static Typeface,
    /// The middle of their foot, where they were won.
    at: Point,
}

impl Points {
    /// So many points, won at a place of the tower.
    pub fn won(
        amount: i64,
        ink: Pixel,
        figures: &'static Typeface,
        at: Point,
    ) -> Points {
        Points { words: grouped(amount), ink, figures, at }
    }

    fn width(&self) -> i32 {
        self.figures.width(&self.words)
    }

    fn height(&self) -> i32 {
        self.figures.height()
    }

    /// Goes up over all the `others` that are in the way of these, each given
    /// with its age.
    pub fn above(mut self, mut others: Vec<(&Points, f32)>) -> Points {
        while let Some(next) =
            others.iter().position(|(other, age)| self.meets(other, *age))
        {
            // These now stand over those and only ever go higher, so those are
            // not asked again. (Nor must they be: where the sum is rounded,
            // points right above others may still seem to be in their way, and
            // would be lifted to the same place for ever.)
            let (other, age) = others.remove(next);
            self.at[1] = other.top(age) - APART[1];
        }
        self
    }

    /// Whether these would cover others that are so old, or come too near them.
    fn meets(&self, other: &Points, age: f32) -> bool {
        let widths = (self.width() + other.width()) as f32;
        let beside = way(self.at, other.at)[0].abs() > widths / 2.0 + APART[0];
        let over = self.foot(0.0) + APART[1] <= other.top(age);
        let under = self.top(0.0) - APART[1] >= other.foot(age);
        !(beside || over || under)
    }

    /// The height of their foot at an age, but for the leap they begin with.
    /// From then on all points rise alike, so those that are clear of each
    /// other remain so.
    fn foot(&self, age: f32) -> f32 {
        self.at[1] - RISE * age
    }

    fn top(&self, age: f32) -> f32 {
        self.foot(age) - self.height() as f32
    }
}

impl Passing for Points {
    fn draw(&self, age: f32, ticks: f32, sight: &mut Sight) {
        let leapt = LEAP * (1.0 - (-LEAP_SHARE * age).exp());
        let risen = leapt + RISE * age;
        let foot = [self.at[0], self.at[1] - risen];
        let Some([x, y]) = sight.spots(foot, 1.0).next() else { return };
        // They are never cut off at an edge, nor lost among the figures of the
        // HUD.
        let half = self.width() / 2;
        let x = (x as i32).clamp(half, sight.frame.width() as i32 - half);
        let highest = sight.clear_from + APART[1] as i32;
        let y = (y as i32 - self.height()).max(highest);
        if y + self.height() < sight.frame.height() as i32 {
            let opacity = of_255((ticks - age) / FADE_TICKS);
            let lettering = self.figures.centred(scaled(self.ink, opacity));
            sight.frame.write(&self.words, (x, y), lettering);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::WHITE;

    /// Points won at places one after another, `apart` ticks between them:
    /// where the foot of each now stands, and how high it is.
    fn stand(places: &[Point], apart: f32) -> Vec<(f32, f32)> {
        let mut won: Vec<(Points, f32)> = Vec::new();
        for (n, at) in places.iter().enumerate() {
            won.iter_mut().for_each(|(_, age)| *age += apart);
            let figures = [&FIGURES, &GREAT_FIGURES][n % 2];
            let points = Points::won(1500, WHITE, figures, *at);
            let points = points.above(
                won.iter().map(|(points, age)| (points, *age)).collect(),
            );
            won.push((points, 0.0));
        }
        won.iter()
            .map(|(points, age)| {
                (points.at[1] - RISE * age, points.height() as f32)
            })
            .collect()
    }

    fn clear_of_each_other(lines: &[(f32, f32)]) -> bool {
        let clear = |a: &(f32, f32), b: &(f32, f32)| {
            a.0 <= b.0 - b.1 || b.0 <= a.0 - a.1
        };
        lines
            .iter()
            .enumerate()
            .all(|(n, a)| lines[..n].iter().all(|b| clear(a, b)))
    }

    #[test]
    fn points_never_cover_each_other() {
        for apart in [0.0, 3.0, 20.0] {
            for climb in [-9.0, 0.0, 14.0] {
                let places: Vec<Point> = (0..7)
                    .map(|n| [300.0 + n as f32, 500.0 - climb * n as f32])
                    .collect();
                let lines = stand(&places, apart);
                assert!(
                    clear_of_each_other(&lines),
                    "{apart} ticks and {climb} rows apart: {lines:?}"
                );
            }
        }
    }

    /// Sums of large numbers are rounded, and a place for points has to be
    /// found in spite of it. (In three ticks points rise by 1.35 frame pixels,
    /// which is such a sum; in twenty they would rise by 9.)
    #[test]
    fn points_find_their_place_at_every_height_of_the_tower() {
        for subpixel in (-1176 * 256..336 * 256).step_by(7) {
            let at = [300.0, (subpixel * 6) as f32 / 256.0];
            let lines = stand(&[at, at, at], 3.0);
            let gaps = lines.windows(2).map(|pair| pair[0].0 - pair[1].0);
            assert!(
                gaps.into_iter().all(|gap| gap > 30.0),
                "{at:?}: {lines:?}"
            );
        }
    }

    #[test]
    fn points_won_far_from_each_other_stay_where_they_were_won() {
        let feet: Vec<f32> =
            stand(&[[100.0, 500.0], [400.0, 500.0], [650.0, 510.0]], 0.0)
                .iter()
                .map(|l| l.0)
                .collect();
        assert_eq!(feet, [500.0, 500.0, 510.0]);
    }

    #[test]
    fn points_on_either_side_of_the_seam_are_near_each_other() {
        let feet: Vec<f32> = stand(&[[760.0, 500.0], [8.0, 500.0]], 0.0)
            .iter()
            .map(|line| line.0)
            .collect();
        assert!(feet[1] < feet[0]);
    }
}
