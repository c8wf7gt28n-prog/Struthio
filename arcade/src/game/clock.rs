//! The host's clock turned into whole ticks of the rules.

/// The rules count time in ticks, sixty to the second.
const TICK_MS: f64 = 1000.0 / 60.0;
/// A late frame catches up by this many ticks at most; time beyond that is let go.
const MOST_TICKS_A_FRAME: u32 = 5;
/// A gap longer than this was a hidden tab, not a slow frame.
const LONGEST_GAP_MS: f64 = 250.0;

/// Remembers when the last frame was and what time is still owed.
#[derive(Default)]
pub struct Clock {
    last_ms: Option<f64>,
    owed_ms: f64,
}

impl Clock {
    /// The ticks that fell due by `now_ms`, on the host's steady clock.
    pub fn ticks_due(&mut self, now_ms: f64) -> u32 {
        let passed = self.last_ms.map_or(0.0, |last| (now_ms - last).clamp(0.0, LONGEST_GAP_MS));
        self.last_ms = Some(now_ms);
        self.owed_ms += if passed.is_finite() { passed } else { 0.0 };
        let due = ((self.owed_ms / TICK_MS) as u32).min(MOST_TICKS_A_FRAME);
        self.owed_ms = if due == MOST_TICKS_A_FRAME { 0.0 } else { self.owed_ms - f64::from(due) * TICK_MS };
        due
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_second_of_steady_frames_is_sixty_ticks() {
        let mut clock = Clock::default();
        let ticks: u32 = (0..=60).map(|frame| clock.ticks_due(1000.0 + f64::from(frame) * TICK_MS)).sum();
        assert!((59..=60).contains(&ticks), "{ticks}");
    }

    #[test]
    fn a_fast_screen_gets_a_tick_every_other_frame() {
        let mut clock = Clock::default();
        let ticks: Vec<u32> = (0..9).map(|frame| clock.ticks_due(f64::from(frame) * TICK_MS / 2.0)).collect();
        assert_eq!(ticks.iter().sum::<u32>(), 4);
        assert!(ticks.iter().all(|due| *due <= 1));
    }

    #[test]
    fn a_long_gap_is_let_go_rather_than_flown_in_a_rush() {
        let mut clock = Clock::default();
        clock.ticks_due(0.0);
        assert_eq!(clock.ticks_due(60_000.0), MOST_TICKS_A_FRAME);
        assert_eq!(clock.ticks_due(60_000.0 + TICK_MS * 1.5), 1, "and nothing is still owed afterwards");
    }

    #[test]
    fn a_clock_that_runs_backwards_or_is_not_a_number_owes_nothing() {
        let mut clock = Clock::default();
        clock.ticks_due(500.0);
        assert_eq!(clock.ticks_due(100.0), 0);
        assert_eq!(clock.ticks_due(f64::NAN), 0);
    }
}
