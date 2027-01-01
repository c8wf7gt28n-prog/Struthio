//! A picture made larger or smaller: for fitting art to the frame once, when it
//! is loaded. Sprites are never resized as they are drawn.
use super::colour::{pack, unpack};
use super::{Pixel, Surface};

/// What an old pixel gives to a new one.
struct Share {
    /// Where the old one stands in its row, or its row in the picture.
    from: usize,
    /// How much of the new one it fills. The shares in a new pixel add up to 1.
    part: f32,
}

/// Red, green, blue and alpha, on their way to being blended.
type Channels = [f32; 4];

impl Surface {
    /// The same picture `width` by `height`: each new pixel is the average of
    /// the part of the old picture it covers.
    pub fn resized(&self, width: usize, height: usize) -> Surface {
        let mut resized = Surface::new(width, height);
        if self.pixels().is_empty() {
            return resized;
        }
        // Squeeze each row sideways, then blend the squeezed rows downwards.
        let across = shares(self.width(), width);
        let squeezed: Vec<Vec<Channels>> =
            self.rows().map(|row| squeeze(row, &across)).collect();
        let down = shares(self.height(), height);
        let mut blended = vec![[0.0; 4]; width];
        for (row, shares) in resized.rows_mut().zip(down) {
            blended.fill([0.0; 4]);
            for Share { from, part } in shares {
                for (sum, channels) in blended.iter_mut().zip(&squeezed[from]) {
                    add(sum, channels, part);
                }
            }
            for (pixel, sum) in row.iter_mut().zip(&blended) {
                let [red, green, blue, alpha] =
                    sum.map(|channel| (channel + 0.5) as u8);
                *pixel = pack(red, green, blue, alpha);
            }
        }
        resized
    }
}

/// For each of `to` new pixels, laid along a line of `from` old ones, the
/// shares of those it covers.
fn shares(from: usize, to: usize) -> Vec<Vec<Share>> {
    // So many old pixels go to a new one.
    let step = from as f32 / to as f32;
    let shares_of = |new: usize| {
        let (start, end) = (new as f32 * step, (new + 1) as f32 * step);
        let first = start as usize;
        let last = (end.ceil() as usize).max(first + 1).min(from);
        let share = |old: usize| {
            let covered = ((old + 1) as f32).min(end) - (old as f32).max(start);
            Share { from: old, part: covered / step }
        };
        (first..last).map(share).collect()
    };
    (0..to).map(shares_of).collect()
}

/// A row of new pixels, each blended of the old ones that it covers.
fn squeeze(row: &[Pixel], across: &[Vec<Share>]) -> Vec<Channels> {
    let blend = |shares: &Vec<Share>| {
        let mut sum = [0.0; 4];
        for Share { from, part } in shares {
            add(&mut sum, &unpack(row[*from]).map(f32::from), *part);
        }
        sum
    };
    across.iter().map(blend).collect()
}

fn add(sum: &mut Channels, channels: &Channels, part: f32) {
    for (sum, channel) in sum.iter_mut().zip(channels) {
        *sum += channel * part;
    }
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
