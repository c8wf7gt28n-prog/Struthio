//! Which tower a run climbs, and the seed it grows from.
use crate::sim::rng;

/// Which tower a run climbs.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tower {
    /// One nobody has seen.
    Fresh,
    /// Today's: the same for everyone, all day.
    Daily,
}

/// Where the towers of new runs come from.
pub struct Seeds {
    /// Randomness from the host, stirred for every run.
    pub entropy: u32,
    /// A seed asked for by whoever launched the game.
    pub asked: Option<u32>,
    /// Today's date, as the host wrote it.
    pub today: String,
}

impl Seeds {
    /// A tower nobody has flown.
    pub fn fresh(&mut self) -> u32 {
        let unseen = rng::next(&mut self.entropy);
        self.asked.unwrap_or(unseen)
    }

    /// Today's tower: the same for everyone, all day.
    pub fn daily(&self) -> u32 {
        // FNV-1a over the date.
        self.today.bytes().fold(0x811C_9DC5_u32, |hash, byte| {
            (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_fresh_tower_is_another_unless_one_was_asked_for() {
        let mut seeds =
            Seeds { entropy: 99, asked: None, today: String::new() };
        let (first, second) = (seeds.fresh(), seeds.fresh());
        assert_ne!(first, second);
        seeds.asked = Some(11);
        assert_eq!([seeds.fresh(), seeds.fresh()], [11, 11]);
    }

    #[test]
    fn the_daily_tower_changes_with_the_date_and_only_with_it() {
        let on = |date: &str| {
            Seeds { entropy: 5, asked: Some(3), today: date.into() }.daily()
        };
        assert_eq!(on("2026-12-25"), on("2026-12-25"));
        assert_ne!(on("2026-12-25"), on("2026-12-26"));
    }
}
