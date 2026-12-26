//! The paint the small things are made of: a canvas that takes colour a
//! layer at a time, and a pen that fills smooth-edged shapes on it.
//!
//! The old game painted its eggs and rings this way when it loaded, and the
//! pictures are loved as they are, so the arithmetic here is the old game's,
//! rounding and all: a canvas holds colour that is not yet multiplied by its
//! alpha, in bytes, and becomes a `Surface` only when the picture is finished.
use crate::gfx::Surface;
use std::f64::consts::TAU;

/// Red, green and blue, each 0 to 255.
pub type Colour = [f64; 3];

/// The colour `0xRRGGBB`.
pub const fn colour(hex: u32) -> Colour {
    [(hex >> 16 & 0xFF) as f64, (hex >> 8 & 0xFF) as f64, (hex & 0xFF) as f64]
}

/// A colour between two: `from` at 0, `to` at 1.
pub fn mix(from: Colour, to: Colour, along: f64) -> Colour {
    std::array::from_fn(|channel| from[channel] + (to[channel] - from[channel]) * along)
}

/// 0 below `from`, 1 beyond `to`, and an eased slope between; `from` may be
/// the larger, for an edge that falls.
pub fn smooth(from: f64, to: f64, x: f64) -> f64 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// The game's palette, as far as the small things use it.
pub const INK: Colour = colour(0x090A0B);
pub const VOID_DEEP: Colour = colour(0x020406);
pub const WHITE: Colour = colour(0xFFFDF3);
pub const CHROME_LIGHT: Colour = colour(0xF3F4EC);
pub const IVORY: Colour = colour(0xDED2B4);
pub const IVORY_DARK: Colour = colour(0xAC9F84);
pub const IVORY_LIGHT: Colour = colour(0xF6ECD4);
pub const CYAN: Colour = colour(0x20C4D7);
pub const CYAN_LIGHT: Colour = colour(0x7BEFFF);
pub const CYAN_DARK: Colour = colour(0x0D6875);
pub const CYAN_DEEP: Colour = colour(0x083A44);
pub const GOLD: Colour = colour(0xE2A93F);
pub const GOLD_LIGHT: Colour = colour(0xFFD56A);
pub const GOLD_DEEP: Colour = colour(0x4A2E08);
pub const OCHRE: Colour = colour(0xD69543);

/// Paint thinner than this leaves no mark.
const FAINTEST: f64 = 0.004;

/// A picture being painted.
pub struct Canvas {
    width: usize,
    height: usize,
    /// Red, green, blue and alpha for each pixel, the colour not yet multiplied by the alpha.
    rgba: Vec<u8>,
}

impl Canvas {
    /// A clear canvas.
    pub fn new(width: usize, height: usize) -> Canvas {
        Canvas { width, height, rgba: vec![0; width * height * 4] }
    }

    /// A clear square canvas, and the middle of it.
    pub fn square(across: usize) -> (Canvas, f64) {
        (Canvas::new(across, across), across as f64 / 2.0)
    }

    /// The centre of every pixel, row after row.
    pub fn pixel_centres(&self) -> impl Iterator<Item = (usize, usize, f64, f64)> + use<> {
        let (width, height) = (self.width, self.height);
        (0..height).flat_map(move |y| (0..width).map(move |x| (x, y, x as f64 + 0.5, y as f64 + 0.5)))
    }

    /// Lays a colour over one pixel, as opaque as `opacity` says: 0 to 1.
    pub fn lay(&mut self, x: usize, y: usize, colour: Colour, opacity: f64) {
        if opacity <= FAINTEST {
            return;
        }
        let at = (y * self.width + x) * 4;
        let pixel = &mut self.rgba[at..at + 4];
        let (beneath, paint) = (f64::from(pixel[3]) / 255.0, opacity.min(1.0));
        let alpha = paint + beneath * (1.0 - paint);
        for channel in 0..3 {
            let blended = colour[channel] * paint + f64::from(pixel[channel]) * beneath * (1.0 - paint);
            pixel[channel] = byte(blended / alpha.max(1e-6));
        }
        pixel[3] = byte(alpha * 255.0);
    }

    /// The finished picture.
    pub fn into_surface(self) -> Surface {
        Surface::from_rgba(self.width, self.height, &self.rgba)
    }
}

/// The nearest byte, halves rounding up as the old painters rounded them.
fn byte(value: f64) -> u8 {
    (value + 0.5).floor() as u8
}

/// Each pixel is sampled this many times across and down, for a smooth edge.
const SAMPLES: usize = 4;

/// Draws shapes given in the old game's pixels, `scale` canvas pixels to
/// each, turned by `turn` radians about `pivot`.
pub struct Pen {
    scale: f64,
    cos: f64,
    sin: f64,
    pivot: [f64; 2],
}

impl Pen {
    /// A pen that draws upright.
    pub fn upright(scale: f64) -> Pen {
        Pen::turned(scale, 0.0, [0.0, 0.0])
    }

    pub fn turned(scale: f64, turn: f64, pivot: [f64; 2]) -> Pen {
        Pen { scale, cos: turn.cos(), sin: turn.sin(), pivot }
    }

    /// Where a point of the old game's pixels falls on the canvas.
    pub fn on_canvas(&self, [x, y]: [f64; 2]) -> [f64; 2] {
        let [pivot_x, pivot_y] = self.pivot;
        let (dx, dy) = (x - pivot_x, y - pivot_y);
        [(pivot_x + dx * self.cos - dy * self.sin) * self.scale, (pivot_y + dx * self.sin + dy * self.cos) * self.scale]
    }

    /// Fills a polygon. Where its outline crosses itself, the overlap is left clear.
    pub fn polygon(&self, canvas: &mut Canvas, points: &[[f64; 2]], colour: Colour, opacity: f64) {
        let points: Vec<[f64; 2]> = points.iter().map(|&point| self.on_canvas(point)).collect();
        let reach = |axis: usize, limit: usize| {
            let low = points.iter().map(|point| point[axis]).fold(f64::INFINITY, f64::min);
            let high = points.iter().map(|point| point[axis]).fold(f64::NEG_INFINITY, f64::max);
            (low.floor().max(0.0) as usize)..(high.ceil().clamp(0.0, limit as f64) as usize)
        };
        let columns = reach(0, canvas.width);
        for y in reach(1, canvas.height) {
            let crossings: [Vec<f64>; SAMPLES] =
                std::array::from_fn(|sample| crossings(&points, y as f64 + (sample as f64 + 0.5) / SAMPLES as f64));
            for x in columns.clone() {
                let covered: usize = crossings.iter().map(|row| samples_inside(row, x as f64)).sum();
                if covered > 0 {
                    canvas.lay(x, y, colour, opacity * covered as f64 / (SAMPLES * SAMPLES) as f64);
                }
            }
        }
    }

    pub fn ellipse(&self, canvas: &mut Canvas, centre: [f64; 2], radii: [f64; 2], colour: Colour, opacity: f64) {
        /// An ellipse is a polygon of this many corners.
        const CORNERS: usize = 28;
        let points: Vec<[f64; 2]> = (0..CORNERS)
            .map(|corner| corner as f64 / CORNERS as f64 * TAU)
            .map(|angle| [centre[0] + angle.cos() * radii[0], centre[1] + angle.sin() * radii[1]])
            .collect();
        self.polygon(canvas, &points, colour, opacity);
    }

    /// A straight stroke `width` thick, cut square at both ends.
    pub fn line(&self, canvas: &mut Canvas, from: [f64; 2], to: [f64; 2], width: f64, colour: Colour, opacity: f64) {
        let (dx, dy) = (to[0] - from[0], to[1] - from[1]);
        let length = match dx.hypot(dy) {
            0.0 => 1.0,
            length => length,
        };
        let (nx, ny) = (-dy / length * width / 2.0, dx / length * width / 2.0);
        let corners = [
            [from[0] + nx, from[1] + ny],
            [to[0] + nx, to[1] + ny],
            [to[0] - nx, to[1] - ny],
            [from[0] - nx, from[1] - ny],
        ];
        self.polygon(canvas, &corners, colour, opacity);
    }
}

/// Where a polygon's outline crosses the height `y`, from left to right.
fn crossings(points: &[[f64; 2]], y: f64) -> Vec<f64> {
    let ends = points.iter().zip(points.iter().cycle().skip(points.len() - 1));
    let mut crossings: Vec<f64> = ends
        .filter(|(a, b)| (a[1] > y) != (b[1] > y))
        .map(|(a, b)| a[0] + (y - a[1]) * (b[0] - a[0]) / (b[1] - a[1]))
        .collect();
    crossings.sort_by(f64::total_cmp);
    crossings
}

/// How many of a pixel's samples along one row of them lie inside the polygon.
fn samples_inside(crossings: &[f64], x: f64) -> usize {
    (0..SAMPLES)
        .map(|sample| x + (sample as f64 + 0.5) / SAMPLES as f64)
        .filter(|&at| crossings.as_chunks().0.iter().any(|&[enters, leaves]| at >= enters && at < leaves))
        .count()
}
