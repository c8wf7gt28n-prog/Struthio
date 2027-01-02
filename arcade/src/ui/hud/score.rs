//! The score, on the left of the HUD: large figures the colour of cream, and gold
//! once it is the best on record. They flash as points are won, and count up to
//! what they are.
use super::{FIGURES, FIGURES_AT, MARGIN, MOON, Since, round};
use crate::gfx::colour::mix;
use crate::gfx::{Surface, Typeface, grouped};
use crate::ui::palette::{CREAM, GOLD, STARLIGHT};

/// The figures keep this clear of the rings of the round.
const CLEAR_OF_RINGS: i32 = 5;
/// Ticks for which points just won are seen.
const POINTS_TICKS: u32 = 24;
/// With every tick the figures go an eighth of what is left of their way.
const COUNTING: i64 = 8;

pub struct Score {
    points: i64,
    /// As far as they have been counted up.
    counted: i64,
    won: Since,
}

impl Score {
    /// A run begins with so many points, and they are no news.
    pub fn new(points: i64) -> Score {
        Score { points, counted: points, won: Since::LONG_AGO }
    }

    pub fn tick(&mut self, points: i64) {
        self.won.tick(points != self.points);
        self.points = points;
        let left = points - self.counted;
        self.counted += (left + COUNTING - 1) / COUNTING;
    }

    /// Draws it. `to_beat` is the best on record, nought for none, if this one
    /// may go on record too.
    pub fn draw(&self, frame: &mut Surface, to_beat: Option<i64>) {
        let score = grouped(self.counted);
        let room = MOON.0 - round::REACH - MARGIN - CLEAR_OF_RINGS;
        let figures = Typeface::that_fits(&FIGURES, &score, room);
        // Large or small, they stand on one line.
        let top = FIGURES_AT + FIGURES[0].height() - figures.height();
        let is_the_best =
            to_beat.is_some_and(|best| best > 0 && self.points >= best);
        let resting = if is_the_best { GOLD } else { CREAM };
        let ink = mix(resting, STARLIGHT, self.won.fresh(POINTS_TICKS));
        frame.write(&score, (MARGIN, top), figures.left(ink));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_score_counts_up_to_what_was_won_and_does_not_overshoot() {
        let mut score = Score::new(0);
        let counts: Vec<i64> = std::iter::repeat_with(|| {
            score.tick(1750);
            score.counted
        })
        .take(60)
        .collect();
        assert!(counts[0] > 0 && counts[0] < 1750 && counts.is_sorted());
        assert_eq!(counts[59], 1750, "within a second");
        assert_eq!(
            Score::new(1755).counted,
            1755,
            "a run that is taken up again begins with what it has"
        );
    }
}
