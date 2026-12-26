//! A picture made larger or smaller: for fitting art to the frame once, when it is loaded. Sprites are never resized
//! as they are drawn.
use super::surface::{pack, unpack};
use super::{Pixel, Surface};

impl Surface {
    /// The same picture `width` by `height`: each new pixel is the average of
    /// the part of the old picture it covers.
    pub fn resized(&self, width: usize, height: usize) -> Surface {
        if width == 0 || height == 0 || self.width() == 0 || self.height() == 0 {
            return Surface::new(width, height);
        }
        let across = covers(self.width(), width);
        let down = covers(self.height(), height);
        // Squeeze each row sideways, then blend the squeezed rows downwards.
        let squeezed: Vec<Vec<[f32; 4]>> =
            self.rows().map(|row| across.iter().map(|cover| blend(cover, |x| lights(row[x]))).collect()).collect();
        let mut resized = Surface::new(width, height);
        for (row, cover) in resized.rows_mut().zip(&down) {
            for (x, pixel) in row.iter_mut().enumerate() {
                let [r, g, b, a] = blend(cover, |y| squeezed[y][x]).map(|light| (light + 0.5) as u8);
                *pixel = pack(r, g, b, a);
            }
        }
        resized
    }

    /// The same picture twice as large, with its corners rounded as pixel art is enlarged: each pixel becomes four,
    /// and one of the four on a corner takes the colour of the neighbours that meet there.
    pub fn doubled(&self) -> Surface {
        let (width, height) = (self.width(), self.height());
        let mut doubled = Surface::new(2 * width, 2 * height);
        for (x, y) in (0..height).flat_map(|y| (0..width).map(move |x| (x, y))) {
            let own = self.at(x, y);
            let (left, above) = (self.at(x.saturating_sub(1), y), self.at(x, y.saturating_sub(1)));
            let (right, below) = (self.at((x + 1).min(width - 1), y), self.at(x, (y + 1).min(height - 1)));
            let corner = |beside, next, opposite, across| {
                if beside == next && beside != opposite && next != across { beside } else { own }
            };
            let four = [
                [corner(above, left, below, right), corner(above, right, below, left)],
                [corner(below, left, above, right), corner(below, right, above, left)],
            ];
            for (row, pair) in four.iter().enumerate() {
                doubled.row_mut(2 * y + row)[2 * x..][..2].copy_from_slice(pair);
            }
        }
        doubled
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
            let last = ((end.ceil() as usize).max(start as usize + 1)).min(from);
            (start as usize..last)
                .map(|old| (old, ((old + 1) as f32).min(end) - (old as f32).max(start)))
                .map(|(old, part)| (old, part / step))
                .collect()
        })
        .collect()
}

fn blend(cover: &[(usize, f32)], light_at: impl Fn(usize) -> [f32; 4]) -> [f32; 4] {
    cover.iter().fold([0.0; 4], |sum, &(at, share)| {
        let light = light_at(at);
        [0, 1, 2, 3].map(|channel| sum[channel] + light[channel] * share)
    })
}

fn lights(pixel: Pixel) -> [f32; 4] {
    unpack(pixel).map(f32::from)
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
    fn a_picture_doubled_has_its_corners_rounded_and_its_edges_straight() {
        let mut block = Surface::filled(6, 6, BLACK);
        (1..5).for_each(|y| block.row_mut(y)[1..5].fill(WHITE));
        let doubled = block.doubled();
        let row = |y: usize| doubled.row(y).iter().filter(|pixel| **pixel == WHITE).count();
        assert_eq!([row(1), row(2), row(3), row(8), row(9), row(10)], [0, 6, 8, 8, 6, 0]);
        assert_eq!(Surface::filled(3, 2, WHITE).doubled(), Surface::filled(6, 4, WHITE));
    }

    #[test]
    fn a_picture_of_no_size_is_empty_not_fatal() {
        assert_eq!(Surface::filled(4, 4, WHITE).resized(0, 3).width(), 0);
        assert_eq!(Surface::new(0, 0).resized(2, 2), Surface::new(2, 2));
    }
}
