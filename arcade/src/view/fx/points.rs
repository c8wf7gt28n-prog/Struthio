//! The points that rise from where they were won.
use super::air::{Passing, Sight, way};
use crate::gfx::colour::{rgba, scaled};
use crate::gfx::text::grouped;
use crate::gfx::{Align, Point, Typeface};

/// What points are written in, and those worth shouting about.
static FIGURES: [Typeface; 2] = [Typeface::heavy(24), Typeface::heavy(40)];

/// Points leap up this many frame pixels, by this share of what is left of it
/// in a tick, and then rise slowly.
const LEAP: f32 = 28.0;
const LEAP_SHARE: f32 = 0.2;
const RISE: f32 = 0.45;
const TICKS: f32 = 58.0;
/// They fade over their last ticks.
const FADE_TICKS: f32 = 14.0;
/// Frame pixels that are left clear between points, across and down.
const APART: [f32; 2] = [13.0, 11.0];

/// Points just won.
pub struct Points {
    words: String,
    colour: u32,
    pub big: bool,
    /// The middle of their foot, where they were won.
    at: Point,
}

impl Points {
    /// So many points, won at a place of the tower.
    pub fn won(amount: i64, colour: u32, big: bool, at: Point) -> Points {
        Points { words: grouped(amount), colour, big, at }
    }

    fn figures(&self) -> &'static Typeface {
        &FIGURES[usize::from(self.big)]
    }

    /// Goes up over all the `others` that are in the way of these, each given
    /// with its age.
    pub fn above<'a>(
        mut self,
        others: impl Iterator<Item = (&'a Points, f32)> + Clone,
    ) -> Points {
        let size = |points: &Points| {
            let figures = points.figures();
            [figures.width(&points.words) as f32, figures.height() as f32]
        };
        let [broad, high] = size(&self);
        // All points rise alike once they have leapt, so those that are clear
        // of each other now remain so.
        let in_the_way = |foot: f32| {
            others.clone().find_map(|(other, age)| {
                let ([other_broad, other_high], other_foot) =
                    (size(other), other.at[1] - RISE * age);
                let beside = way(self.at, other.at)[0].abs()
                    > (broad + other_broad) / 2.0 + APART[0];
                let clear = foot + APART[1] <= other_foot - other_high
                    || foot - high - APART[1] >= other_foot;
                (!beside && !clear)
                    .then_some(other_foot - other_high - APART[1])
            })
        };
        let mut foot = self.at[1];
        while let Some(higher) = in_the_way(foot) {
            foot = higher;
        }
        self.at[1] = foot;
        self
    }
}

impl Passing for Points {
    fn ticks(&self) -> f32 {
        TICKS
    }

    fn draw(&self, age: f32, sight: &mut Sight) {
        let figures = self.figures();
        let half = figures.width(&self.words) / 2;
        let risen = LEAP * (1.0 - (-LEAP_SHARE * age).exp()) + RISE * age;
        let opacity = ((TICKS - age) / FADE_TICKS).min(1.0) * 255.0;
        let ink = scaled(rgba(self.colour, 255), opacity as u32);
        let place = sight.spots([self.at[0], self.at[1] - risen], 1.0).next();
        if let Some([x, y]) = place {
            // They are never cut off at an edge, nor lost among the figures of
            // the HUD.
            let x = (x as i32 - half).clamp(
                sight.field.x,
                (sight.field.right() - 2 * half).max(sight.field.x),
            );
            let y = (y as i32 - figures.height())
                .max(sight.clear_from + APART[1] as i32);
            if y + figures.height() < sight.field.bottom() {
                sight.frame.write(&self.words, x, y, Align::Left, figures, ink);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Points won at places one after another, `apart` ticks between them:
    /// where the foot of each now stands, and how high it is.
    fn stand(places: &[Point], apart: f32) -> Vec<(f32, f32)> {
        let mut won: Vec<(Points, f32)> = Vec::new();
        for (n, at) in places.iter().enumerate() {
            won.iter_mut().for_each(|(_, age)| *age += apart);
            let points = Points::won(1500, 0xFFFFFF, n % 2 == 1, *at);
            let points =
                points.above(won.iter().map(|(points, age)| (points, *age)));
            won.push((points, 0.0));
        }
        won.iter()
            .map(|(points, age)| {
                (points.at[1] - RISE * age, points.figures().height() as f32)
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
