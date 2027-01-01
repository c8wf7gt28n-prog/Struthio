//! A picture in memory: a grid of pixels, row after row from the top, in the
//! byte order a browser canvas reads, so a finished frame reaches the screen
//! untouched.
use super::colour::{CLEAR, opaque, premultiply, straight};
use super::{Pixel, Point, Rect};
use std::fmt;

/// A rectangle of pixels.
#[derive(Clone, PartialEq, Eq)]
pub struct Surface {
    width: usize,
    height: usize,
    pixels: Vec<Pixel>,
}

impl Surface {
    /// A transparent surface.
    pub fn new(width: usize, height: usize) -> Surface {
        Surface::filled(width, height, CLEAR)
    }

    /// A surface of one pixel throughout.
    pub fn filled(width: usize, height: usize, pixel: Pixel) -> Surface {
        Surface { width, height, pixels: vec![pixel; width * height] }
    }

    /// A surface whose every pixel is what `paint` says there is at its middle.
    pub fn painted(
        width: usize,
        height: usize,
        paint: impl Fn(Point) -> Pixel,
    ) -> Surface {
        let mut surface = Surface::new(width, height);
        surface.for_each_within(surface.bounds(), |at, pixel| {
            *pixel = paint(at);
        });
        surface
    }

    /// A square surface, `side` pixels across, for something round: `paint` is
    /// told how far to the right of the middle of it all a pixel is, and how
    /// far below.
    pub fn painted_from_the_middle(
        side: usize,
        paint: impl Fn(Point) -> Pixel,
    ) -> Surface {
        let half = side as f32 / 2.0;
        Surface::painted(side, side, |at| paint(at.map(|at| at - half)))
    }

    /// A surface from the bytes an image file holds: red, green, blue, alpha,
    /// the colour not yet multiplied by the alpha. Panics if there are not four
    /// for each pixel.
    pub fn from_rgba(width: usize, height: usize, rgba: &[u8]) -> Surface {
        Surface::from_bytes(width, height, rgba, |[red, green, blue, alpha]| {
            premultiply(red, green, blue, alpha)
        })
    }

    /// A solid surface from red, green, blue bytes. Panics if there are not
    /// three for each pixel.
    pub fn from_rgb(width: usize, height: usize, rgb: &[u8]) -> Surface {
        Surface::from_bytes(width, height, rgb, |[red, green, blue]| {
            opaque(red, green, blue)
        })
    }

    /// A surface whose every pixel is made from the next `EACH` bytes.
    fn from_bytes<const EACH: usize>(
        width: usize,
        height: usize,
        bytes: &[u8],
        pixel: impl Fn([u8; EACH]) -> Pixel,
    ) -> Surface {
        let long = width * height * EACH;
        assert_eq!(
            bytes.len(),
            long,
            "a {width} by {height} picture is {long} bytes"
        );
        let (each, _) = bytes.as_chunks();
        let pixels = each.iter().map(|bytes| pixel(*bytes)).collect();
        Surface { width, height, pixels }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// The whole of it, as a rectangle with its top-left corner at (0, 0).
    pub fn bounds(&self) -> Rect {
        Rect::new(0, 0, self.width as i32, self.height as i32)
    }

    pub fn at(&self, x: usize, y: usize) -> Pixel {
        self.pixels[y * self.width + x]
    }

    /// Every pixel, row after row.
    pub fn pixels(&self) -> &[Pixel] {
        &self.pixels
    }

    pub fn pixels_mut(&mut self) -> &mut [Pixel] {
        &mut self.pixels
    }

    pub fn row(&self, y: usize) -> &[Pixel] {
        &self.pixels[y * self.width..(y + 1) * self.width]
    }

    pub fn row_mut(&mut self, y: usize) -> &mut [Pixel] {
        &mut self.pixels[y * self.width..(y + 1) * self.width]
    }

    /// The rows from the top down. A surface of no width has none, and
    /// `chunks_exact` cannot cut rows of nothing.
    pub fn rows(&self) -> impl ExactSizeIterator<Item = &[Pixel]> {
        self.pixels.chunks_exact(self.width.max(1))
    }

    pub fn rows_mut(&mut self) -> impl ExactSizeIterator<Item = &mut [Pixel]> {
        self.pixels.chunks_exact_mut(self.width.max(1))
    }

    /// The part of each row that lies inside `area`, and the place where it
    /// begins. This is where shapes, stamps and cutouts are cut off at the
    /// edges.
    pub(super) fn runs_within(
        &mut self,
        area: Rect,
    ) -> impl Iterator<Item = ((i32, i32), &mut [Pixel])> {
        let seen = area.intersection(self.bounds());
        // Of an area beside the surface no row may be asked: it would begin
        // beyond the end of it.
        let rows = if seen.is_empty() { 0..0 } else { seen.y..seen.bottom() };
        self.rows_mut().skip(seen.y as usize).zip(rows).map(move |(row, y)| {
            let columns = seen.x as usize..seen.right() as usize;
            ((seen.x, y), &mut row[columns])
        })
    }

    /// Visits every pixel that lies inside `area`, and says where its middle
    /// is.
    pub(super) fn for_each_within(
        &mut self,
        area: Rect,
        mut visit: impl FnMut(Point, &mut Pixel),
    ) {
        for ((left, y), run) in self.runs_within(area) {
            for (x, pixel) in (left..).zip(run) {
                visit([x as f32 + 0.5, y as f32 + 0.5], pixel);
            }
        }
    }

    /// The bytes an image file holds: red, green, blue, alpha, the colour
    /// divided back out of the alpha.
    pub fn to_rgba(&self) -> Vec<u8> {
        self.pixels.iter().flat_map(|&pixel| straight(pixel)).collect()
    }
}

impl fmt::Debug for Surface {
    fn fmt(&self, out: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(out, "Surface({} by {})", self.width, self.height)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn file_bytes_survive_the_round_trip() {
        let rgba =
            [255, 128, 0, 255, 10, 20, 30, 0, 200, 100, 50, 128, 0, 0, 0, 255];
        let surface = Surface::from_rgba(2, 2, &rgba);
        assert_eq!(surface.at(0, 0), opaque(255, 128, 0));
        assert_eq!(surface.at(1, 0), CLEAR, "colour under no alpha is dropped");
        let back = surface.to_rgba();
        assert_eq!(&back[..4], &rgba[..4]);
        assert_eq!(
            &back[8..12],
            &[199, 100, 50, 128],
            "half-seen colour comes back within one step"
        );
    }

    #[test]
    fn rows_are_as_wide_as_the_surface() {
        let mut surface = Surface::new(3, 2);
        surface.row_mut(1)[2] = opaque(1, 2, 3);
        assert_eq!(surface.rows().len(), 2);
        assert_eq!(
            surface.rows().last().unwrap(),
            &[CLEAR, CLEAR, opaque(1, 2, 3)]
        );
    }
}
