//! A picture made larger or smaller: for fitting art to the frame once, when it
//! is loaded. Sprites are never resized as they are drawn.
use super::surface::{pack, unpack};
use super::{Pixel, Surface};

/// Red, green, blue and alpha, on their way to being blended.
type Lights = [f32; 4];

impl Surface {
    /// The same picture `width` by `height`: each new pixel is the average of
    /// the part of the old picture it covers.
    pub fn resized(&self, width: usize, height: usize) -> Surface {
        if width == 0 || height == 0 || self.width() == 0 || self.height() == 0
        {
            return Surface::new(width, height);
        }
        let across = covers(self.width(), width);
        let down = covers(self.height(), height);
        // Squeeze each row sideways, then blend the squeezed rows downwards.
        let squeezed: Vec<Vec<Lights>> =
            self.rows().map(|row| squeeze(row, &across)).collect();
        let mut resized = Surface::new(width, height);
        let mut blended = vec![[0.0; 4]; width];
        for (row, cover) in resized.rows_mut().zip(&down) {
            blended.fill([0.0; 4]);
            for &(y, share) in cover {
                blended
                    .iter_mut()
                    .zip(&squeezed[y])
                    .for_each(|(sum, lights)| add(sum, lights, share));
            }
            for (pixel, sum) in row.iter_mut().zip(&blended) {
                let [r, g, b, a] = sum.map(|light| (light + 0.5) as u8);
                *pixel = pack(r, g, b, a);
            }
        }
        resized
    }
}

/// For each of `to` new pixels along a line of `from` old ones: the old
/// pixels it covers and how much of it each one fills. The shares of a new
/// pixel add up to one.
fn covers(from: usize, to: usize) -> Vec<Vec<(usize, f32)>> {
    let step = from as f32 / to as f32;
    (0..to)
        .map(|new| {
            let (start, end) = (new as f32 * step, (new + 1) as f32 * step);
            let last =
                ((end.ceil() as usize).max(start as usize + 1)).min(from);
            (start as usize..last)
                .map(|old| {
                    (old, ((old + 1) as f32).min(end) - (old as f32).max(start))
                })
                .map(|(old, part)| (old, part / step))
                .collect()
        })
        .collect()
}

/// A row of new pixels, each blended of the old ones that it covers.
fn squeeze(row: &[Pixel], covers: &[Vec<(usize, f32)>]) -> Vec<Lights> {
    let blended = |cover: &Vec<(usize, f32)>| {
        let mut sum = [0.0; 4];
        cover.iter().for_each(|&(x, share)| {
            add(&mut sum, &unpack(row[x]).map(f32::from), share)
        });
        sum
    };
    covers.iter().map(blended).collect()
}

fn add(sum: &mut Lights, lights: &Lights, share: f32) {
    for (channel, light) in sum.iter_mut().zip(lights) {
        *channel += light * share;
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
