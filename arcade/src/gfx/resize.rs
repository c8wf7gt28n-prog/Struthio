//! A picture made larger or smaller: for fitting art to the frame once, when it
//! is loaded. Sprites are never resized as they are drawn.
use super::Surface;
use super::colour::{pack, unpack};

/// What an old pixel, or a row of them, gives to a new one.
pub(crate) struct Share {
    /// Where the old one stands in its line.
    from: usize,
    /// How much of the new one it fills.
    part: f32,
}

/// Red, green, blue and alpha, on their way to being blended.
type Channels = [f32; 4];

impl Surface {
    /// The same picture `width` by `height`: each new pixel is the average of
    /// the part of the old picture it covers.
    pub fn resized(&self, width: usize, height: usize) -> Surface {
        let [across, down] = [(self.width(), width), (self.height(), height)]
            .map(|(old, new)| shares(0.0, old as f64 / new as f64, new, old));
        self.fitted(&across, &down)
    }

    /// A picture that has these shares of the old one's columns in each of its
    /// own, and these of its rows.
    pub(crate) fn fitted(
        &self,
        across: &[Vec<Share>],
        down: &[Vec<Share>],
    ) -> Surface {
        let mut fitted = Surface::new(across.len(), down.len());
        for (row, rows) in fitted.rows_mut().zip(down) {
            for (pixel, columns) in row.iter_mut().zip(across) {
                let blended = blend(rows, |y| {
                    let old = self.row(y);
                    blend(columns, |x| unpack(old[x]).map(f32::from))
                });
                let [red, green, blue, alpha] =
                    blended.map(|channel| (channel + 0.5) as u8);
                *pixel = pack(red, green, blue, alpha);
            }
        }
        fitted
    }
}

/// What lies under each of `count` new pixels in a line, the first starting at
/// `start` and each `step` long, on a line of old ones that ends at `end`.
/// Whatever part of a new one lies off that line has nothing under it.
pub(crate) fn shares(
    start: f64,
    step: f64,
    count: usize,
    end: usize,
) -> Vec<Vec<Share>> {
    let under = |pixel: usize| {
        let first = (start + pixel as f64 * step).max(0.0);
        let last = (start + (pixel + 1) as f64 * step).min(end as f64);
        let share = |from: usize| {
            let covered = last.min((from + 1) as f64) - first.max(from as f64);
            Share { from, part: (covered / step) as f32 }
        };
        (first as usize..last.ceil() as usize).map(share).collect()
    };
    (0..count).map(under).collect()
}

/// What some shares come to, of old ones that have these `channels`.
fn blend(shares: &[Share], channels: impl Fn(usize) -> Channels) -> Channels {
    let mut blended = [0.0; 4];
    for Share { from, part } in shares {
        for (sum, channel) in blended.iter_mut().zip(channels(*from)) {
            *sum += channel * part;
        }
    }
    blended
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::{BLACK, WHITE, rgb};

    #[test]
    fn a_picture_halved_averages_its_pixels() {
        let mut board = Surface::filled(4, 2, BLACK);
        board.row_mut(0).copy_from_slice(&[WHITE, BLACK, WHITE, WHITE]);
        board.row_mut(1).copy_from_slice(&[BLACK, WHITE, WHITE, WHITE]);
        let half = board.resized(2, 1);
        assert_eq!([half.at(0, 0), half.at(1, 0)], [rgb(0x808080), WHITE]);
    }

    #[test]
    fn a_plain_picture_stays_plain_at_any_size() {
        let plain = Surface::filled(7, 5, rgb(0x336699));
        for (width, height) in [(3, 2), (7, 5), (20, 11), (1, 1)] {
            assert_eq!(
                plain.resized(width, height),
                Surface::filled(width, height, rgb(0x336699)),
                "{width} by {height}"
            );
        }
    }

    #[test]
    fn a_picture_of_no_size_is_empty_not_fatal() {
        assert_eq!(Surface::filled(4, 4, WHITE).resized(0, 3).width(), 0);
        assert_eq!(Surface::new(0, 0).resized(2, 2), Surface::new(2, 2));
    }
}
