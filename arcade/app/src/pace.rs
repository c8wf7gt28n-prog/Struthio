//! How often the game is drawn: as often as the screen can show it, as long as
//! the phone does that with ease.
use std::time::Duration;

/// A phone that needs longer than this for a picture has little left of the
/// time between two on a fast screen.
const WITH_EASE: Duration = Duration::from_millis(5);

/// So many more slow pictures than quick ones, and the phone is not up to it.
/// It takes so many because all are slow while the game loads.
const TOO_MANY: u32 = 360;

/// Pictures a second.
pub const FULL: u32 = 120;
pub const EASY: u32 = 60;

#[derive(Default)]
pub struct Pace {
    /// How many more pictures were slow than quick, lately.
    strain: u32,
    /// Set once and for all: a phone that has become slow is hot, or old, and
    /// changing back would be seen.
    easy: bool,
}

impl Pace {
    /// A picture took so long to make. If from now on there should be fewer,
    /// says so.
    pub fn after(&mut self, took: Duration) -> Option<u32> {
        if self.easy {
            return None;
        }
        self.strain = if took > WITH_EASE {
            self.strain + 1
        } else {
            self.strain.saturating_sub(1)
        };
        self.easy = self.strain == TOO_MANY;
        self.easy.then_some(EASY)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pictures(pace: &mut Pace, count: usize, ms: u64) -> Vec<u32> {
        (0..count)
            .filter_map(|_| pace.after(Duration::from_millis(ms)))
            .collect()
    }

    #[test]
    fn a_quick_phone_is_asked_for_all_it_can_do() {
        let mut pace = Pace::default();
        assert_eq!(pictures(&mut pace, 100, 40), [], "it was loading");
        for _ in 0..100 {
            assert_eq!(pictures(&mut pace, 10, 3), []);
            assert_eq!(
                pictures(&mut pace, 5, 12),
                [],
                "a hitch now and then is no matter"
            );
        }
    }

    #[test]
    fn a_slow_phone_is_spared_and_told_once() {
        let mut pace = Pace::default();
        assert_eq!(pictures(&mut pace, 1000, 7), [EASY]);
        assert_eq!(pictures(&mut pace, 1000, 2), []);
        assert_eq!(pictures(&mut pace, 1000, 7), []);
    }
}
