//! The bytes that cross between the game and the page. Numbers are
//! little-endian; text is its length in bytes as a `u32`, then UTF-8.
use crate::host::{Music, Phase, Request, Signal, Tool};

/// Reads the signals the page wrote, as far as they are whole. A signal that
/// is cut short, or of a kind this build does not know, ends the reading.
pub fn signals(bytes: &[u8]) -> Vec<Signal> {
    let mut reader = Reader { bytes };
    std::iter::from_fn(|| reader.signal()).collect()
}

struct Reader<'a> {
    bytes: &'a [u8],
}

impl Reader<'_> {
    fn signal(&mut self) -> Option<Signal> {
        Some(match self.u8()? {
            0 => Signal::Flag { name: self.text()?, value: self.text()? },
            1 => Signal::Stored { key: self.text()?, value: self.text()? },
            2 => Signal::Forgetful,
            3 => Signal::Entropy(self.u32()?),
            4 => Signal::Viewport { width: self.f32()?, height: self.f32()? },
            5 => Signal::Pointer {
                id: self.u32()?,
                phase: [Phase::Down, Phase::Move, Phase::Up, Phase::Cancel]
                    .get(self.u8()? as usize)
                    .copied()?,
                tool: [Tool::Finger, Tool::Pen, Tool::Mouse]
                    .get(self.u8()? as usize)
                    .copied()?,
                x: self.f32()?,
                y: self.f32()?,
            },
            6 => Signal::Key {
                down: self.flag()?,
                repeat: self.flag()?,
                code: self.text()?,
            },
            7 => Signal::Pad {
                index: self.u8()?,
                standard: self.flag()?,
                buttons: self.u32()?,
                axes: self.axes()?,
            },
            8 => Signal::PadGone { index: self.u8()? },
            9 => Signal::Focus(self.flag()?),
            10 => Signal::MusicAt(self.f64()?),
            11 => Signal::KeepsPictures(self.flag()?),
            12 => Signal::NotStored { key: self.text()? },
            _ => return None,
        })
    }

    fn take<const N: usize>(&mut self) -> Option<[u8; N]> {
        let (head, rest) = self.bytes.split_first_chunk::<N>()?;
        self.bytes = rest;
        Some(*head)
    }

    fn u8(&mut self) -> Option<u8> {
        self.take().map(u8::from_le_bytes)
    }

    fn flag(&mut self) -> Option<bool> {
        self.u8().map(|byte| byte != 0)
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

    fn text(&mut self) -> Option<String> {
        let length = self.u32()? as usize;
        let (text, rest) = self.bytes.split_at_checked(length)?;
        self.bytes = rest;
        Some(String::from_utf8_lossy(text).into_owned())
    }

    /// A controller's sticks: how many, then each.
    fn axes(&mut self) -> Option<Vec<f32>> {
        (0..self.u8()?).map(|_| self.f32()).collect()
    }
}

/// Writes requests for the page to read, one after another.
pub fn write(requests: Vec<Request>, out: &mut Vec<u8>) {
    for request in requests {
        match request {
            Request::Learn { sound, rate, samples } => {
                out.push(0);
                out.extend(sound.to_le_bytes());
                out.extend(rate.to_le_bytes());
                out.extend((samples.len() as u32).to_le_bytes());
                out.extend(
                    samples.iter().flat_map(|sample| sample.to_le_bytes()),
                );
            }
            Request::Play { sound, gain, pan, pitch } => {
                out.push(1);
                out.extend(sound.to_le_bytes());
                out.extend(
                    [gain, pan, pitch]
                        .iter()
                        .flat_map(|number| number.to_le_bytes()),
                );
            }
            Request::Music(Music { playing, gain, brightness, glide_ms }) => {
                out.extend([2, u8::from(playing)]);
                out.extend(
                    [gain, brightness]
                        .iter()
                        .flat_map(|number| number.to_le_bytes()),
                );
                out.extend(glide_ms.to_le_bytes());
            }
            Request::Store { key, value } => {
                out.push(3);
                text(out, &key);
                text(out, &value);
            }
            Request::Forget { key } => {
                out.push(4);
                text(out, &key);
            }
            Request::Buzz { ms } => {
                out.push(5);
                out.extend(ms.to_le_bytes());
            }
            Request::Announce(words) => {
                out.push(6);
                text(out, &words);
            }
            Request::Picture { name, picture } => {
                out.push(7);
                text(out, &name);
                out.extend(
                    [picture.width(), picture.height()]
                        .iter()
                        .flat_map(|side| (*side as u32).to_le_bytes()),
                );
                out.extend(
                    picture
                        .pixels()
                        .iter()
                        .flat_map(|pixel| pixel.to_le_bytes()),
                );
            }
            Request::KeepPicture => out.push(8),
            // A page is left with the browser's own button, and has no extras.
            Request::Leave | Request::HandOver(_) => {}
        }
    }
}

fn text(out: &mut Vec<u8>, text: &str) {
    out.extend((text.len() as u32).to_le_bytes());
    out.extend(text.as_bytes());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::Surface;

    fn worded(tag: u8, words: &[&str]) -> Vec<u8> {
        let mut bytes = vec![tag];
        words.iter().for_each(|word| text(&mut bytes, word));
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
        bytes.extend(worded(b'K', &[]).iter().skip(1));
        text(&mut bytes, "KeyA");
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
        let mut out = Vec::new();
        write(
            vec![
                Request::Buzz { ms: 300 },
                Request::Forget { key: "k".into() },
                Request::KeepPicture,
            ],
            &mut out,
        );
        assert_eq!(out, [5, 44, 1, 4, 1, 0, 0, 0, b'k', 8]);
        out.clear();
        write(
            vec![Request::Learn { sound: 2, rate: 48_000, samples: vec![0.5] }],
            &mut out,
        );
        assert_eq!(out, [0, 2, 0, 0x80, 0xBB, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0x3F]);
    }

    #[test]
    fn a_picture_is_its_name_its_size_and_its_pixels_row_by_row() {
        let mut out = Vec::new();
        let picture = Surface::filled(2, 1, crate::gfx::colour::rgb(0x102030));
        write(vec![Request::Picture { name: "p".into(), picture }], &mut out);
        assert_eq!(out[..6], [7, 1, 0, 0, 0, b'p']);
        assert_eq!(out[6..14], [2, 0, 0, 0, 1, 0, 0, 0]);
        assert_eq!(out[14..], [0x10, 0x20, 0x30, 0xFF, 0x10, 0x20, 0x30, 0xFF]);
    }
}
