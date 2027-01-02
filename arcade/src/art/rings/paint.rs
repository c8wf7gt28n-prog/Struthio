//! The paint the rings are made of, and how it goes on: a pixel at a time, and
//! on each pixel a layer at a time.
//!
//! The old game painted its rings this way when it loaded, and the arithmetic
//! here is the old game's, rounding and all: between two layers a pixel is in
//! bytes, and its colour is not yet multiplied by its alpha.
use super::between;
use crate::gfx::Surface;
use crate::gfx::colour::premultiply;

/// Red, green and blue, each 0 to 255.
pub type Paint = [f64; 3];

/// The paint of the colour `0xRRGGBB`.
pub const fn paint(hex: u32) -> Paint {
    [(hex >> 16 & 0xFF) as f64, (hex >> 8 & 0xFF) as f64, (hex & 0xFF) as f64]
}

/// The paint between two: `from` at 0, `to` at 1.
pub fn blended(from: Paint, to: Paint, along: f64) -> Paint {
    [0, 1, 2].map(|channel| between(from[channel], to[channel], along))
}

/// A square picture, `across` pixels wide and high. `paint_on` is told how far
/// to the right of the middle a pixel is, and how far below it, and lays its
/// layers on it.
pub fn painted(
    across: usize,
    paint_on: impl Fn([f64; 2], &mut Layers),
) -> Surface {
    Surface::painted_from_the_middle(across, |at| {
        let mut pixel = Layers::default();
        paint_on(at.map(f64::from), &mut pixel);
        let [red, green, blue] = pixel.colour;
        premultiply(red, green, blue, pixel.alpha)
    })
}

/// A pixel that is being painted.
#[derive(Default)]
pub struct Layers {
    colour: [u8; 3],
    alpha: u8,
}

/// Paint thinner than this leaves no mark.
const THINNEST: f64 = 0.004;

impl Layers {
    /// Lays paint over what is there, as opaque as `opacity` says: 0 to 1.
    pub fn lay(&mut self, paint: Paint, opacity: f64) {
        if opacity <= THINNEST {
            return;
        }
        let beneath = f64::from(self.alpha) / 255.0 * (1.0 - opacity);
        let alpha = opacity + beneath;
        for (colour, paint) in self.colour.iter_mut().zip(paint) {
            let both = paint * opacity + f64::from(*colour) * beneath;
            *colour = byte(both / alpha);
        }
        self.alpha = byte(alpha * 255.0);
    }
}

/// The nearest byte, halves rounding up as the old painters rounded them.
fn byte(value: f64) -> u8 {
    (value + 0.5) as u8
}

/// `gfx::ease` in the old game's numbers: 0 below `from`, 1 beyond `to`, and a
/// soft slope between. `from` may be the larger, for an edge that falls.
pub fn ease(from: f64, to: f64, x: f64) -> f64 {
    let along = ((x - from) / (to - from)).clamp(0.0, 1.0);
    along * along * (3.0 - 2.0 * along)
}

/// 1 at `middle`, falling away to either side of it.
pub fn bell(x: f64, middle: f64, width: f64) -> f64 {
    (-((x - middle) / width).powi(2)).exp()
}
