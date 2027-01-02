//! The bytes that cross between the game and the page. Every signal and every
//! request begins with one byte that says which it is; what belongs to it
//! follows, in the order in which it is read and written here. Numbers are
//! little-endian; text is its length in bytes as a `u32`, then UTF-8.
//!
//! `struthio.js` has the same two tables from the other side.
use crate::gfx::Surface;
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
                axes: self.sticks()?,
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
    fn sticks(&mut self) -> Option<Vec<f32>> {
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

/// What the page is to read, written from the front. Every word of it hands the
/// outbox on, so that a request is written in one breath.
#[derive(Default)]
struct Outbox {
    written: Vec<u8>,
}

impl Outbox {
    fn request(&mut self, request: Request) -> &mut Outbox {
        match request {
            Request::Learn { sound, rate, samples } => {
                self.u8(0).u16(sound).u32(rate).samples(&samples)
            }
            Request::Play { sound, gain, pan, pitch } => {
                self.u8(1).u16(sound).f32(gain).f32(pan).f32(pitch)
            }
            Request::Music(Music { playing, gain, brightness, glide_ms }) => {
                self.u8(2).bool(playing).f32(gain).f32(brightness).u16(glide_ms)
            }
            Request::Store { key, value } => self.u8(3).text(&key).text(&value),
            Request::Forget { key } => self.u8(4).text(&key),
            Request::Buzz { ms } => self.u8(5).u16(ms),
            Request::Announce(words) => self.u8(6).text(&words),
            Request::Picture { name, picture } => {
                self.u8(7).text(&name).picture(&picture)
            }
            Request::KeepPicture => self.u8(8),
            // A page is left with the browser's own button, and has no extras.
            Request::Leave | Request::HandOver(_) => self,
        }
    }

    fn samples(&mut self, samples: &[f32]) -> &mut Outbox {
        self.u32(samples.len() as u32).each(samples, f32::to_le_bytes)
    }

    fn picture(&mut self, picture: &Surface) -> &mut Outbox {
        self.u32(picture.width() as u32)
            .u32(picture.height() as u32)
            .each(picture.pixels(), u32::to_le_bytes)
    }

    fn text(&mut self, text: &str) -> &mut Outbox {
        self.u32(text.len() as u32).put(text.as_bytes())
    }

    fn bool(&mut self, yes: bool) -> &mut Outbox {
        self.u8(yes.into())
    }

    fn u8(&mut self, number: u8) -> &mut Outbox {
        self.put(&number.to_le_bytes())
    }

    fn u16(&mut self, number: u16) -> &mut Outbox {
        self.put(&number.to_le_bytes())
    }

    fn u32(&mut self, number: u32) -> &mut Outbox {
        self.put(&number.to_le_bytes())
    }

    fn f32(&mut self, number: f32) -> &mut Outbox {
        self.put(&number.to_le_bytes())
    }

    fn put(&mut self, bytes: &[u8]) -> &mut Outbox {
        self.written.extend_from_slice(bytes);
        self
    }

    /// Many numbers, one after another. There can be millions, and one `put`
    /// for each would take three times as long.
    fn each<T: Copy>(
        &mut self,
        numbers: &[T],
        in_bytes: impl Fn(T) -> [u8; 4],
    ) -> &mut Outbox {
        self.written
            .extend(numbers.iter().flat_map(|number| in_bytes(*number)));
        self
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::iter;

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

    /// The other side of the door.
    const PAGE: &str = include_str!("../../struthio.js");

    /// What the page calls a signal or a request, and its bytes.
    type Message = (&'static str, Vec<u8>);

    /// Every signal, as the page's table says that it is written.
    fn signals_of_the_page() -> Vec<Message> {
        between("const tell = {\n", "\n};")
            .split("),\n")
            .map(|entry| {
                let (name, call) = entry.split_once(": ").unwrap();
                let (_, parts) = call.split_once("write(").unwrap();
                // By turns a kind and what is written so; first the number.
                let parts: Vec<&str> = words(parts).collect();
                let kinds = parts.iter().step_by(2).skip(1).copied();
                (name.trim(), message(parts[1].parse().unwrap(), kinds))
            })
            .collect()
    }

    /// Every request, as the page's table says that it is read.
    fn requests_of_the_page() -> Vec<Message> {
        (0..)
            .zip(between("const REQUESTS = [\n", "\n];").lines())
            .map(|(number, entry)| {
                let mut words = words(entry);
                (words.next().unwrap(), message(number, words))
            })
            .collect()
    }

    fn between(begin: &str, end: &str) -> &'static str {
        let (_, rest) = PAGE.split_once(begin).unwrap();
        rest.split_once(end).unwrap().0
    }

    fn words(code: &str) -> impl Iterator<Item = &str> {
        code.split(|letter: char| !letter.is_alphanumeric())
            .filter(|word| !word.is_empty())
    }

    /// A message with its number first, and then a value of every kind: a 0, a
    /// 1, a 2 and so on.
    fn message<'a>(
        number: u8,
        kinds: impl Iterator<Item = &'a str>,
    ) -> Vec<u8> {
        let values = (0..).zip(kinds).map(|(count, kind)| value(count, kind));
        iter::once(vec![number]).chain(values).flatten().collect()
    }

    /// A number as a value of a kind, by the page's word for the kind.
    fn value(number: u8, kind: &str) -> Vec<u8> {
        let one = 1u32.to_le_bytes();
        let whole = u32::from(number).to_le_bytes();
        let real = f32::from(number).to_le_bytes();
        match kind {
            "u8" | "bool" => vec![number],
            "u16" => u16::from(number).to_le_bytes().into(),
            "u32" => whole.into(),
            "f32" => real.into(),
            "f64" => f64::from(number).to_le_bytes().into(),
            "text" => text(&number.to_string()),
            "sticks" => [&[1], real.as_slice()].concat(),
            "samples" => [one, real].concat(),
            "picture" => [one, one, whole].concat(),
            _ => panic!("the game knows no {kind}"),
        }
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
    fn the_game_reads_every_signal_as_the_page_writes_it() {
        let (phase, tool) = (Phase::Move, Tool::Mouse);
        let meant = [
            ("flag", Signal::Flag { name: "0".into(), value: "1".into() }),
            ("stored", Signal::Stored { key: "0".into(), value: "1".into() }),
            ("forgetful", Signal::Forgetful),
            ("entropy", Signal::Entropy(0)),
            ("room", Signal::Room { width: 0.0, height: 1.0 }),
            ("pointer", Signal::Pointer { id: 0, phase, tool, x: 3.0, y: 4.0 }),
            (
                "key",
                Signal::Key { down: false, repeat: true, code: "2".into() },
            ),
            (
                "pad",
                Signal::Pad {
                    index: 0,
                    standard: true,
                    buttons: 2,
                    axes: vec![3.0],
                },
            ),
            ("padGone", Signal::PadGone { index: 0 }),
            ("focus", Signal::Focus(false)),
            ("musicAt", Signal::MusicAt(0.0)),
            ("keepsPictures", Signal::KeepsPictures(false)),
            ("notStored", Signal::NotStored { key: "0".into() }),
        ];
        let read = signals_of_the_page().into_iter().map(|(name, bytes)| {
            let mut inbox = Inbox { unread: &bytes };
            (name, inbox.signal(), inbox.unread.len())
        });
        assert_eq!(
            read.collect::<Vec<_>>(),
            meant.map(|(name, signal)| (name, Some(signal), 0)),
            "what it is called, what it means, and nothing of it is left"
        );
    }

    #[test]
    fn the_page_reads_every_request_as_the_game_writes_it() {
        let meant = [
            ("learn", Request::Learn { sound: 0, rate: 1, samples: vec![2.0] }),
            (
                "play",
                Request::Play { sound: 0, gain: 1.0, pan: 2.0, pitch: 3.0 },
            ),
            (
                "setMusic",
                Request::Music(Music {
                    playing: false,
                    gain: 1.0,
                    brightness: 2.0,
                    glide_ms: 3,
                }),
            ),
            ("store", Request::Store { key: "0".into(), value: "1".into() }),
            ("forget", Request::Forget { key: "0".into() }),
            ("buzz", Request::Buzz { ms: 0 }),
            ("announce", Request::Announce("0".into())),
            (
                "develop",
                Request::Picture {
                    name: "0".into(),
                    picture: Surface::filled(1, 1, 1),
                },
            ),
            ("keepThePicture", Request::KeepPicture),
        ];
        assert_eq!(
            requests_of_the_page(),
            meant.map(|(name, request)| (name, bytes(vec![request])))
        );
    }

    #[test]
    fn the_page_numbers_phases_and_tools_as_the_game_does() {
        assert_eq!(
            PHASES,
            [Phase::Down, Phase::Move, Phase::Up, Phase::Cancel]
        );
        assert_eq!(
            between("const PHASES = ", ";\n"),
            "['pointerdown', 'pointermove', 'pointerup', 'pointercancel']"
        );
        assert_eq!(TOOLS, [Tool::Finger, Tool::Pen, Tool::Mouse]);
        assert_eq!(
            between("const TOOLS = ", ";\n"),
            "{ touch: 0, pen: 1, mouse: 2 }"
        );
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
