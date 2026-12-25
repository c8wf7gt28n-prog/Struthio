//! The cabinet the game is played on: its controls, its memory, where the
//! picture goes, and the slot its requests to the host leave by.
use crate::host::Request;
use crate::input::{Controls, Device};
use crate::save::Memory;
use crate::ui::Layout;

pub struct Cabinet {
    pub controls: Controls,
    pub memory: Memory,
    pub layout: Layout,
    pub seeds: Seeds,
    /// The player asked the device for less motion.
    pub calm: bool,
    pub requests: Vec<Request>,
}

impl Cabinet {
    pub fn new() -> Cabinet {
        Cabinet {
            controls: Controls::new(Device::Keys),
            memory: Memory::default(),
            layout: Layout::default(),
            seeds: Seeds { entropy: 1, asked: None, today: String::new() },
            calm: false,
            requests: Vec::new(),
        }
    }

    /// A finger plays, rather than keys or a pad.
    pub fn touched(&self) -> bool {
        self.controls.device() == Device::Touch
    }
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
        // One step of xorshift: every run of a visit gets a tower of its own.
        self.entropy ^= self.entropy << 13;
        self.entropy ^= self.entropy >> 17;
        self.entropy ^= self.entropy << 5;
        self.asked.unwrap_or(self.entropy)
    }

    /// Today's tower: the same for everyone, all day.
    pub fn daily(&self) -> u32 {
        // FNV-1a over the date.
        self.today.bytes().fold(0x811C_9DC5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_fresh_tower_is_another_unless_one_was_asked_for() {
        let mut seeds = Seeds { entropy: 99, asked: None, today: String::new() };
        let (first, second) = (seeds.fresh(), seeds.fresh());
        assert_ne!(first, second);
        seeds.asked = Some(11);
        assert_eq!([seeds.fresh(), seeds.fresh()], [11, 11]);
    }

    #[test]
    fn the_daily_tower_changes_with_the_date_and_only_with_it() {
        let on = |date: &str| Seeds { entropy: 5, asked: Some(3), today: date.into() }.daily();
        assert_eq!(on("2026-12-25"), on("2026-12-25"));
        assert_ne!(on("2026-12-25"), on("2026-12-26"));
    }
}
