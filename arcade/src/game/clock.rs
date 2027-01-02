//! The host's clock turned into whole ticks of the rules, and the share of a
//! tick left over.
//!
//! The picture is of a moment between the last two ticks, `share` of the way
//! from one to the other, so motion is as smooth as the screen however its
//! frames fall among the ticks. What is left over is kept as near to a whole
//! tick as the frames allow, so that what the player did is seen at once: on
//! a screen of sixty frames a second each frame shows the very tick it flew.
use crate::sim::rules::TICKS_PER_SECOND;

const TICK_MS: f64 = 1000.0 / TICKS_PER_SECOND as f64;
/// A late frame catches up by this many ticks at most; time beyond that is let
/// go, for it was a hidden tab, or a host too slow to keep up.
const MOST_TICKS_A_FRAME: u32 = 5;
/// Screens keep better time than the clocks that report on them, some of which
/// know only whole milliseconds: a frame this close to a whole number of half
/// ticks, in ticks, took exactly that.
const UNSTEADINESS: f64 = 0.045;
/// A tick is not due until this much of the next has passed too, or the last
/// frame before it would show less than the whole of it.
const PATIENCE: f64 = 0.1;

/// Remembers when the last frame was and what time is still owed.
#[derive(Default)]
pub struct Clock {
    last_ms: Option<f64>,
    /// Ticks that have passed since the one before last was flown: never more
    /// than one.
    owed: f64,
}

impl Clock {
    /// When the last frame was made, on the host's steady clock.
    pub fn now_ms(&self) -> f64 {
        self.last_ms.unwrap_or(0.0)
    }

    /// The ticks that fell due by `now_ms`, when the next frame is made.
    pub fn ticks_due(&mut self, now_ms: f64) -> u32 {
        let passed_ms = now_ms - self.last_ms.unwrap_or(now_ms);
        self.last_ms = Some(now_ms);
        // A clock that ran backwards, or is not a number, owes nothing.
        if passed_ms > 0.0 {
            self.owed += steadied(passed_ms / TICK_MS);
        }
        let due = (self.owed - PATIENCE) as u32;
        // Whatever is owed beyond a frame's fill is let go, and the picture is
        // of the very last tick.
        if due > MOST_TICKS_A_FRAME {
            self.owed = 1.0;
            return MOST_TICKS_A_FRAME;
        }
        self.owed = (self.owed - f64::from(due)).min(1.0);
        due
    }

    /// How far the moment to draw is on the way from the tick before last to
    /// the last one, 0 to 1.
    pub fn share(&self) -> f64 {
        self.owed
    }
}

fn steadied(ticks: f64) -> f64 {
    let steady = (2.0 * ticks).round() / 2.0;
    if steady > 0.0 && (ticks - steady).abs() < UNSTEADINESS {
        steady
    } else {
        ticks
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ticks due and the share shown at each of `frames` frames, `gap_ms`
    /// apart.
    fn shown(
        clock: &mut Clock,
        frames: usize,
        gap_ms: impl Fn(usize) -> f64,
    ) -> Vec<(u32, f64)> {
        let mut now_ms = clock.last_ms.unwrap_or(1000.0);
        let frame = |number| {
            now_ms += gap_ms(number);
            (clock.ticks_due(now_ms), clock.share())
        };
        (0..frames).map(frame).collect()
    }

    /// The moment each frame shows, in ticks.
    fn moments(shown: &[(u32, f64)]) -> Vec<f64> {
        let mut flown = 0;
        shown
            .iter()
            .map(|(due, share)| {
                flown += due;
                f64::from(flown) + share
            })
            .collect()
    }

    #[test]
    fn a_screen_of_sixty_frames_a_second_shows_each_tick_as_it_is_flown() {
        for hertz in [59.0, 59.94, 60.0, 60.5] {
            let mut clock = Clock::default();
            clock.ticks_due(1000.0);
            let shown = shown(&mut clock, 2000, |_| 1000.0 / hertz);
            assert!(
                shown[1..].iter().all(|frame| *frame == (1, 1.0)),
                "{hertz} Hz"
            );
        }
    }

    #[test]
    fn a_clock_that_knows_only_milliseconds_is_as_good() {
        let mut clock = Clock::default();
        clock.ticks_due(1000.0);
        let shown =
            shown(
                &mut clock,
                600,
                |frame| if frame % 3 == 0 { 16.0 } else { 17.0 },
            );
        assert!(shown[1..].iter().all(|frame| *frame == (1, 1.0)));
    }

    #[test]
    fn a_faster_screen_shows_moments_between_the_ticks_evenly_spaced() {
        for hertz in [75.0, 90.0, 120.0, 144.0, 165.0, 240.0] {
            let mut clock = Clock::default();
            clock.ticks_due(1000.0);
            let moments = moments(&shown(&mut clock, 1000, |_| 1000.0 / hertz));
            let steps = moments.windows(2).map(|pair| pair[1] - pair[0]);
            let (least, most) = steps
                .fold((f64::MAX, 0.0), |(least, most), step| {
                    (step.min(least), step.max(most))
                });
            assert!(
                most - least < 0.11,
                "{hertz} Hz: a frame moves on by {least} to {most} ticks"
            );
        }
    }

    #[test]
    fn a_dropped_frame_is_caught_up_with() {
        let mut clock = Clock::default();
        clock.ticks_due(1000.0);
        shown(&mut clock, 10, |_| TICK_MS);
        assert_eq!(
            shown(&mut clock, 2, |frame| if frame == 0 {
                3.0 * TICK_MS
            } else {
                TICK_MS
            }),
            [(3, 1.0), (1, 1.0)]
        );
    }

    #[test]
    fn a_long_gap_is_let_go_rather_than_flown_in_a_rush() {
        let mut clock = Clock::default();
        clock.ticks_due(0.0);
        assert_eq!(
            (clock.ticks_due(60_000.0), clock.share()),
            (MOST_TICKS_A_FRAME, 1.0)
        );
        assert_eq!(
            (clock.ticks_due(60_000.0 + TICK_MS), clock.share()),
            (1, 1.0),
            "nothing more is owed for it"
        );
    }

    #[test]
    fn a_clock_that_runs_backwards_or_is_not_a_number_owes_nothing() {
        let mut clock = Clock::default();
        clock.ticks_due(500.0);
        assert_eq!(clock.ticks_due(100.0), 0);
        assert_eq!(clock.ticks_due(f64::NAN), 0);
        assert_eq!(clock.ticks_due(700.0), 0);
        assert!((0.0..=1.0).contains(&clock.share()));
    }
}
