//! The cabinet the game is played on: its controls, its memory, where the
//! picture goes, and the slot its requests to the host leave by.
use super::seeds::Seeds;
use crate::gfx::{Rect, Surface};
use crate::host::{Extra, FRAME_WIDTH, Request, Signal, Tool};
use crate::input::{Controls, DART_TRAVEL, Device, Mode, WingPads};
use crate::save::{Memory, Seat};
use crate::ui::Layout;
use crate::ui::palette::NIGHT;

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
    /// What the host can hand over.
    pub extras: Vec<Extra>,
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
            extras: Vec::new(),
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
            Signal::Room { width, height } => self.room = (*width, *height),
            Signal::Pointer { tool, .. } => self.mouse = *tool == Tool::Mouse,
            Signal::KeepsPictures(keeps) => self.keeps_pictures = *keeps,
            Signal::HasExtra(extra) => self.extras.push(*extra),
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

    /// Lays out the frame anew for the room and for the hands that play in it,
    /// and puts the wings under them. True if the frame had to change for it.
    pub fn lay_out(&mut self, frame: &mut Surface) -> bool {
        self.fit();
        self.place_wing_pads();
        let another_size = frame.height() != self.layout.height;
        if another_size {
            *frame = Surface::filled(FRAME_WIDTH, self.layout.height, NIGHT);
        }
        another_size
    }

    /// Thumbs get a deck.
    fn fit(&mut self) {
        let (width, height) = self.room;
        self.layout = Layout::fit(width, height, self.touched() && !self.mouse);
    }

    /// The wing pads are under the thumbs in flight and out of reach on a menu.
    fn place_wing_pads(&mut self) {
        let place = |spot: Rect| {
            [spot.x, spot.y, spot.w, spot.h].map(|side| side as f32)
        };
        self.controls.set_wing_pads(match self.controls.mode() {
            Mode::Flying => WingPads {
                left: place(self.layout.wings()[0]),
                right: place(self.layout.wings()[1]),
                both: place(self.layout.both()),
                dart_travel: Some(DART_TRAVEL),
            },
            Mode::Menu => WingPads::OUT_OF_REACH,
        });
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
            cabinet.controls.hear(&signal, 0.0);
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
        assert!(!hear(Signal::Room { width: 393.0, height: 659.0 }));
        assert!(hear(press(Tool::Finger)));
        assert!(!hear(press(Tool::Mouse)));
        assert!(hear(press(Tool::Finger)));
        assert!(!hear(Signal::Key {
            code: "ArrowUp".into(),
            down: true,
            repeat: false
        }));
    }
}
