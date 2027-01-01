//! The bytes that cross between the game and the page. Every signal and every
//! request begins with one byte that says which it is; what belongs to it
//! follows, in the order in which it is read and written here. Numbers are
//! little-endian; text is its length in bytes as a `u32`, then UTF-8.
//!
//! `struthio.js` has the same two tables from the other side.
use crate::host::{Music, Phase, Request, Signal, Tool};

/// The page names a phase and a tool by their places in these.
const PHASES: [Phase; 4] = [Phase::Down, Phase::Move, Phase::Up, Phase::Cancel];
const TOOLS: [Tool; 3] = [Tool::Finger, Tool::Pen, Tool::Mouse];

/// The signals that the page wrote, as far as they are whole. One that is cut
/// short, or of a kind this build does not know, ends the reading.
pub fn signals(bytes: &[u8]) -> Vec<Signal> {
    let mut inbox = Inbox { unread: bytes };
    std::iter::from_fn(|| inbox.signal()).collect()
}

/// What the page wrote, read from the front.
struct Inbox<'a> {
    unread: &'a [u8],
}

impl Inbox<'_> {
    fn signal(&mut self) -> Option<Signal> {
        Some(match self.u8()? {
            0 => Signal::Flag { name: self.text()?, value: self.text()? },
            1 => Signal::Stored { key: self.text()?, value: self.text()? },
            2 => Signal::Forgetful,
            3 => Signal::Entropy(self.u32()?),
            4 => Signal::Room { width: self.f32()?, height: self.f32()? },
            5 => Signal::Pointer {
                id: self.u32()?,
                phase: self.one_of(&PHASES)?,
                tool: self.one_of(&TOOLS)?,
                x: self.f32()?,
                y: self.f32()?,
            },
            6 => Signal::Key {
                down: self.bool()?,
                repeat: self.bool()?,
                code: self.text()?,
            },
            7 => Signal::Pad {
                index: self.u8()?,
                standard: self.bool()?,
                buttons: self.u32()?,
                axes: self.axes()?,
            },
            8 => Signal::PadGone { index: self.u8()? },
            9 => Signal::Focus(self.bool()?),
            10 => Signal::MusicAt(self.f64()?),
            11 => Signal::KeepsPictures(self.bool()?),
            12 => Signal::NotStored { key: self.text()? },
            _ => return None,
        })
    }

    fn one_of<T: Copy>(&mut self, all: &[T]) -> Option<T> {
        all.get(usize::from(self.u8()?)).copied()
    }

    /// A controller's sticks: how many, then each.
    fn axes(&mut self) -> Option<Vec<f32>> {
        (0..self.u8()?).map(|_| self.f32()).collect()
    }

    fn text(&mut self) -> Option<String> {
        let length = self.u32()? as usize;
        let (text, rest) = self.unread.split_at_checked(length)?;
        self.unread = rest;
        Some(String::from_utf8_lossy(text).into_owned())
    }

    fn bool(&mut self) -> Option<bool> {
        self.u8().map(|byte| byte != 0)
    }

    fn u8(&mut self) -> Option<u8> {
        self.take().map(u8::from_le_bytes)
    }

    fn u32(&mut self) -> Option<u32> {
        self.take().map(u32::from_le_bytes)
    }

    fn f32(&mut self) -> Option<f32> {
        self.take().map(f32::from_le_bytes)
    }

    fn f64(&mut self) -> Option<f64> {
        self.take().map(f64::from_le_bytes)
    }

    /// The next bytes, as many as it takes to make what is wanted.
    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.unread.split_first_chunk()?;
        self.unread = rest;
        Some(*head)
    }
}

/// Requests as the page reads them, one after another.
pub fn bytes(requests: Vec<Request>) -> Vec<u8> {
    let mut outbox = Outbox::default();
    for request in requests {
        outbox.request(request);
    }
    outbox.written
}

/// What the page is to read, written from the front.
#[derive(Default)]
struct Outbox {
    written: Vec<u8>,
}

impl Outbox {
    fn request(&mut self, request: Request) {
        match request {
            Request::Learn { sound, rate, samples } => {
                self.u8(0);
                self.u16(sound);
                self.u32(rate);
                self.u32(samples.len() as u32);
                self.each(&samples, f32::to_le_bytes);
            }
            Request::Play { sound, gain, pan, pitch } => {
                self.u8(1);
                self.u16(sound);
                self.f32(gain);
                self.f32(pan);
                self.f32(pitch);
            }
            Request::Music(Music { playing, gain, brightness, glide_ms }) => {
                self.u8(2);
                self.bool(playing);
                self.f32(gain);
                self.f32(brightness);
                self.u16(glide_ms);
            }
            Request::Store { key, value } => {
                self.u8(3);
                self.text(&key);
                self.text(&value);
            }
            Request::Forget { key } => {
                self.u8(4);
                self.text(&key);
            }
            Request::Buzz { ms } => {
                self.u8(5);
                self.u16(ms);
            }
            Request::Announce(words) => {
                self.u8(6);
                self.text(&words);
            }
            Request::Picture { name, picture } => {
                self.u8(7);
                self.text(&name);
                self.u32(picture.width() as u32);
                self.u32(picture.height() as u32);
                self.each(picture.pixels(), u32::to_le_bytes);
            }
            Request::KeepPicture => self.u8(8),
            // A page is left with the browser's own button, and has no extras.
            Request::Leave | Request::HandOver(_) => {}
        }
    }

    fn text(&mut self, text: &str) {
        self.u32(text.len() as u32);
        self.put(text.as_bytes());
    }

    fn bool(&mut self, yes: bool) {
        self.u8(yes.into());
    }

    fn u8(&mut self, number: u8) {
        self.put(&number.to_le_bytes());
    }

    fn u16(&mut self, number: u16) {
        self.put(&number.to_le_bytes());
    }

    fn u32(&mut self, number: u32) {
        self.put(&number.to_le_bytes());
    }

    fn f32(&mut self, number: f32) {
        self.put(&number.to_le_bytes());
    }

    fn put(&mut self, bytes: &[u8]) {
        self.written.extend_from_slice(bytes);
    }

    /// Many numbers, one after another. There can be millions, and one
    /// `put` for each would take three times as long.
    fn each<T: Copy>(&mut self, numbers: &[T], bytes: impl Fn(T) -> [u8; 4]) {
        self.written.extend(numbers.iter().flat_map(|number| bytes(*number)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::Surface;

    /// A text as it is written.
    fn text(words: &str) -> Vec<u8> {
        let mut outbox = Outbox::default();
        outbox.text(words);
        outbox.written
    }

    fn worded(tag: u8, words: &[&str]) -> Vec<u8> {
        let mut bytes = vec![tag];
        words.iter().for_each(|word| bytes.extend(text(word)));
        bytes
    }

    #[test]
    fn signals_are_read_one_after_another() {
        let mut bytes = worded(0, &["seed", "7"]);
        bytes.extend([2, 3, 9, 0, 0, 0, 9, 1, 11, 1]);
        bytes.extend([5, 4, 0, 0, 0, 2, 0]);
        bytes.extend(
            [1.5f32, -2.0].iter().flat_map(|number| number.to_le_bytes()),
        );
        bytes.extend([6, 1, 0]);
        bytes.extend(text("KeyA"));
        assert_eq!(
            signals(&bytes),
            [
                Signal::Flag { name: "seed".into(), value: "7".into() },
                Signal::Forgetful,
                Signal::Entropy(9),
                Signal::Focus(true),
                Signal::KeepsPictures(true),
                Signal::Pointer {
                    id: 4,
                    phase: Phase::Up,
                    tool: Tool::Finger,
                    x: 1.5,
                    y: -2.0
                },
                Signal::Key { code: "KeyA".into(), down: true, repeat: false },
            ]
        );
    }

    #[test]
    fn a_pad_carries_its_buttons_and_its_sticks() {
        let mut bytes = vec![7, 1, 1, 0b101, 0, 0, 0, 2];
        bytes.extend(
            [0.25f32, -1.0].iter().flat_map(|number| number.to_le_bytes()),
        );
        assert_eq!(
            signals(&bytes),
            [Signal::Pad {
                index: 1,
                standard: true,
                buttons: 5,
                axes: vec![0.25, -1.0]
            }]
        );
    }

    #[test]
    fn damaged_bytes_end_the_reading_without_a_panic() {
        let whole = worded(1, &["struthio.key", "value"]);
        for length in 0..whole.len() {
            assert_eq!(signals(&whole[..length]), [], "cut to {length} bytes");
        }
        assert_eq!(
            signals(&[2, 99, 2]),
            [Signal::Forgetful],
            "an unknown kind ends it"
        );
        assert_eq!(
            signals(&[5, 0, 0, 0, 0, 9, 0, 0, 0, 0, 0, 0, 0, 0, 0]),
            [],
            "a phase that does not exist"
        );
    }

    #[test]
    fn requests_are_written_in_order_with_their_kind_first() {
        let out = bytes(vec![
            Request::Buzz { ms: 300 },
            Request::Forget { key: "k".into() },
            Request::KeepPicture,
        ]);
        assert_eq!(out, [5, 44, 1, 4, 1, 0, 0, 0, b'k', 8]);
        let out = bytes(vec![Request::Learn {
            sound: 2,
            rate: 48_000,
            samples: vec![0.5],
        }]);
        assert_eq!(out, [0, 2, 0, 0x80, 0xBB, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0x3F]);
    }

    #[test]
    fn a_picture_is_its_name_its_size_and_its_pixels_row_by_row() {
        let picture = Surface::filled(2, 1, crate::gfx::colour::rgb(0x102030));
        let out = bytes(vec![Request::Picture { name: "p".into(), picture }]);
        assert_eq!(out[..6], [7, 1, 0, 0, 0, b'p']);
        assert_eq!(out[6..14], [2, 0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(out[14..], [0x10, 0x20, 0x30, 0xFF, 0x10, 0x20, 0x30, 0xFF]);
    }
}
