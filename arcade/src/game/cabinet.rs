//! The cabinet the game is played on: its controls, its memory, where the
//! picture goes, and the slot its requests to the host leave by.
use crate::host::{Request, Signal, Tool};
use crate::input::{Controls, Device};
use crate::save::{Memory, Seat};
use crate::ui::Layout;

pub struct Cabinet {
    pub controls: Controls,
    pub memory: Memory,
    pub layout: Layout,
    /// The room the picture is shown in, width by height.
    room: (f32, f32),
    /// The player points with a mouse, not a finger.
    mouse: bool,
    pub seeds: Seeds,
    /// The player asked the device for less motion.
    pub calm: bool,
    /// The host can keep a picture for the player.
    pub keeps_pictures: bool,
    /// The host has what comes with the game.
    pub has_extras: bool,
    pub requests: Vec<Request>,
}

impl Cabinet {
    pub fn new() -> Cabinet {
        Cabinet {
            controls: Controls::new(Device::Keys),
            memory: Memory::default(),
            layout: Layout::default(),
            room: (0.0, 0.0),
            mouse: false,
            seeds: Seeds { entropy: 1, asked: None, today: String::new() },
            calm: false,
            keeps_pictures: false,
            has_extras: false,
            requests: Vec::new(),
        }
    }

    /// Takes note of what the host says of the room, of the player, and of
    /// earlier visits.
    pub fn hear(&mut self, signal: &Signal) {
        self.memory.hear(signal);
        match signal {
            Signal::Flag { name, value } => self.flag(name, value),
            Signal::Entropy(entropy) => self.seeds.entropy = (*entropy).max(1),
            Signal::Viewport { width, height } => self.room = (*width, *height),
            Signal::Pointer { tool, .. } => self.mouse = *tool == Tool::Mouse,
            Signal::KeepsPictures(keeps) => self.keeps_pictures = *keeps,
            Signal::HasExtras => self.has_extras = true,
            _ => {}
        }
    }

    /// How whoever launched the game wants it.
    fn flag(&mut self, name: &str, value: &str) {
        match name {
            "desk" => self.sit(Seat::from_flag(value)),
            "touch" if !self.at_desk() => {
                self.controls = Controls::new(Device::Touch)
            }
            "calm" => self.calm = true,
            "seed" => self.seeds.asked = value.parse().ok(),
            "date" => self.seeds.today = value.to_string(),
            _ => {}
        }
    }

    /// Sits down at the desk, where nothing is touched, or in front of the
    /// cabinet.
    fn sit(&mut self, seat: Seat) {
        self.memory.sit(seat);
        if self.at_desk() {
            self.controls = Controls::new(Device::Keys);
        }
    }

    pub fn at_desk(&self) -> bool {
        self.memory.seat() == Seat::Desk
    }

    /// The room is taller than it is wide.
    pub fn upright(&self) -> bool {
        self.room.1 > self.room.0
    }

    /// A finger or a mouse plays, rather than keys or a pad.
    pub fn touched(&self) -> bool {
        self.controls.device() == Device::Touch
    }

    /// Lays out the frame for the room and for the hands that play in it:
    /// thumbs get a deck.
    pub fn fit(&mut self) {
        let (width, height) = self.room;
        self.layout = Layout::fit(width, height, self.touched() && !self.mouse);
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
        self.today.bytes().fold(0x811C_9DC5_u32, |hash, byte| {
            (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::host::Phase;

    #[test]
    fn a_finger_gets_a_deck_and_a_mouse_or_a_key_does_not() {
        let mut cabinet = Cabinet::new();
        let mut hear = |signal: Signal| {
            cabinet.hear(&signal);
            cabinet.controls.signal(&signal, 0.0);
            cabinet.fit();
            cabinet.layout.has_deck()
        };
        let press = |tool| Signal::Pointer {
            id: 1,
            phase: Phase::Down,
            tool,
            x: 100.0,
            y: 700.0,
        };
        assert!(!hear(Signal::Viewport { width: 393.0, height: 659.0 }));
        assert!(hear(press(Tool::Finger)));
        assert!(!hear(press(Tool::Mouse)));
        assert!(hear(press(Tool::Finger)));
        assert!(!hear(Signal::Key {
            code: "ArrowUp".into(),
            down: true,
            repeat: false
        }));
    }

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
