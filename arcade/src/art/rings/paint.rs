//! The paint the rings are made of: a canvas that takes colour a layer at a
//! time.
//!
//! The old game painted its rings this way when it loaded, and the arithmetic
//! here is the old game's, rounding and all: a canvas holds colour that is not
//! yet multiplied by its alpha, in bytes, and becomes a `Surface` only when the
//! picture is finished.
use crate::gfx::Surface;

/// Red, green and blue, each 0 to 255.
pub type Colour = [f64; 3];

/// The colour `0xRRGGBB`.
pub const fn colour(hex: u32) -> Colour {
    [(hex >> 16 & 0xFF) as f64, (hex >> 8 & 0xFF) as f64, (hex & 0xFF) as f64]
}

/// A colour between two: `from` at 0, `to` at 1.
pub fn mix(from: Colour, to: Colour, along: f64) -> Colour {
    std::array::from_fn(|channel| {
        from[channel] + (to[channel] - from[channel]) * along
    })
}

/// 0 below `from`, 1 beyond `to`, and an eased slope between; `from` may be
/// the larger, for an edge that falls.
pub fn smooth(from: f64, to: f64, x: f64) -> f64 {
    let t = ((x - from) / (to - from)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

// The colours of the old game's rings.
pub const WHITE: Colour = colour(0xFFFDF3);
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
    /// Red, green, blue and alpha for each pixel, the colour not yet multiplied
    /// by the alpha.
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
    pub fn pixel_centres(
        &self,
    ) -> impl Iterator<Item = (usize, usize, f64, f64)> + use<> {
        let (width, height) = (self.width, self.height);
        (0..height).flat_map(move |y| {
            (0..width).map(move |x| (x, y, x as f64 + 0.5, y as f64 + 0.5))
        })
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
            let blended = colour[channel] * paint
                + f64::from(pixel[channel]) * beneath * (1.0 - paint);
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
