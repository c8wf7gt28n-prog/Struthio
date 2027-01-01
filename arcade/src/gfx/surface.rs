//! A picture in memory: premultiplied RGBA, row by row, in the byte order a
//! browser canvas reads, so a finished frame reaches the screen untouched.

/// One pixel: red in the low byte, then green, blue and alpha in the high
/// byte, the colour already multiplied by the alpha.
pub type Pixel = u32;

/// Nothing at all: fully transparent.
pub const CLEAR: Pixel = 0;

/// A pixel from colour that is already multiplied by its alpha.
pub const fn pack(red: u8, green: u8, blue: u8, alpha: u8) -> Pixel {
    u32::from_le_bytes([red, green, blue, alpha])
}

/// The four bytes of a pixel: red, green, blue, alpha.
pub const fn unpack(pixel: Pixel) -> [u8; 4] {
    pixel.to_le_bytes()
}

/// A solid colour.
pub const fn opaque(red: u8, green: u8, blue: u8) -> Pixel {
    pack(red, green, blue, 255)
}

/// A pixel from a colour and how much of it there is, as image files store it.
pub const fn premultiply(red: u8, green: u8, blue: u8, alpha: u8) -> Pixel {
    /// The nearest whole number to `channel * alpha / 255`, with no division in
    /// it.
    const fn scale(channel: u8, alpha: u8) -> u8 {
        let product = channel as u32 * alpha as u32 + 128;
        ((product + (product >> 8)) >> 8) as u8
    }
    pack(scale(red, alpha), scale(green, alpha), scale(blue, alpha), alpha)
}

/// A pixel as image files store it: red, green, blue, alpha, the colour divided
/// back out of the alpha.
pub fn straight(pixel: Pixel) -> [u8; 4] {
    let [red, green, blue, alpha] = unpack(pixel);
    if alpha == 0 || alpha == 255 {
        return [red, green, blue, alpha];
    }
    let divided = |channel: u8| {
        ((u32::from(channel) * 255 + u32::from(alpha) / 2) / u32::from(alpha))
            .min(255) as u8
    };
    [divided(red), divided(green), divided(blue), alpha]
}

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

    /// A surface from the bytes an image file holds: red, green, blue, alpha,
    /// the colour not yet multiplied by the alpha. Panics if there are not four
    /// for each pixel.
    pub fn from_rgba(width: usize, height: usize, rgba: &[u8]) -> Surface {
        assert_eq!(
            rgba.len(),
            width * height * 4,
            "a {width} by {height} picture is {} bytes",
            width * height * 4
        );
        let pixels = rgba
            .as_chunks::<4>()
            .0
            .iter()
            .map(|&[red, green, blue, alpha]| {
                premultiply(red, green, blue, alpha)
            })
            .collect();
        Surface { width, height, pixels }
    }

    /// A solid surface from red, green, blue bytes. Panics if there are not
    /// three for each pixel.
    pub fn from_rgb(width: usize, height: usize, rgb: &[u8]) -> Surface {
        assert_eq!(
            rgb.len(),
            width * height * 3,
            "a {width} by {height} picture is {} bytes",
            width * height * 3
        );
        let pixels = rgb
            .as_chunks::<3>()
            .0
            .iter()
            .map(|&[red, green, blue]| opaque(red, green, blue))
            .collect();
        Surface { width, height, pixels }
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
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

    /// The rows from the top down.
    pub fn rows(&self) -> impl ExactSizeIterator<Item = &[Pixel]> {
        self.pixels.chunks_exact(self.width.max(1))
    }

    pub fn rows_mut(&mut self) -> impl ExactSizeIterator<Item = &mut [Pixel]> {
        self.pixels.chunks_exact_mut(self.width.max(1))
    }

    pub fn at(&self, x: usize, y: usize) -> Pixel {
        self.pixels[y * self.width + x]
    }

    /// The bytes an image file holds: red, green, blue, alpha, the colour
    /// divided back out of the alpha.
    pub fn to_rgba(&self) -> Vec<u8> {
        self.pixels.iter().flat_map(|&pixel| straight(pixel)).collect()
    }
}

impl std::fmt::Debug for Surface {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Surface({} by {})", self.width, self.height)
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
    fn colour_is_multiplied_by_its_alpha_to_the_nearest_step() {
        for (channel, alpha) in (0..=255u8)
            .flat_map(|channel| (0..=255u8).map(move |alpha| (channel, alpha)))
        {
            let nearest =
                (f64::from(channel) * f64::from(alpha) / 255.0).round() as u8;
            assert_eq!(
                premultiply(channel, 0, 0, alpha),
                pack(nearest, 0, 0, alpha),
                "{channel} by {alpha}"
            );
        }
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
