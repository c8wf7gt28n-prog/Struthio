//! Drawing: everything the game uses to put pixels on a `Surface`.
//!
//! There is no graphics card behind any of it. A frame is a `Surface` in
//! memory, and the game composes it with these few tools: `stamp` lays one
//! picture on another (a sprite, a layer, a light), `lay` does the same
//! faster for a picture that knows its outline, `fill` and `shade` paint
//! rectangles, `glow` and its like add light, and `write` sets text in the
//! lettering of the game's box.
//!
//! ```
//! use struthio::gfx::colour::{BLACK, WHITE, rgb};
//! use struthio::gfx::{Rect, Stamp, Surface, Typeface};
//!
//! let mut frame = Surface::filled(96, 48, BLACK);
//! let badge = Surface::filled(8, 8, rgb(0xFFC040));
//! // Half of it is off the frame, and is not drawn.
//! frame.stamp(&badge, (-4, 20), Stamp::OVER);
//! frame.fill(Rect::new(0, 44, 96, 4), rgb(0x40D6E8));
//! frame.write("11/11", (48, 8), Typeface::light(14).centred(WHITE));
//! assert_eq!(frame.at(0, 24), rgb(0xFFC040));
//! ```

// What a picture is.
pub mod colour;
mod rect;
mod surface;

// One picture laid on another.
mod cutout;
mod stamp;

// Shapes and lights that are painted where they are wanted.
mod brush;
mod lamp;
mod light;
pub(crate) mod plane;
mod shape;

// Words.
mod alphabet;
mod pen;
mod text;

// A map on a ball.
mod globe;

// A picture made larger, moved or turned, or put in a file.
mod affine;
mod nudge;
pub mod png;
mod resize;

// A soft slope, and numbers that look thrown.
mod chance;
mod ease;

pub use affine::Affine;
pub use brush::covered;
pub use chance::chance;
pub use colour::Pixel;
pub use cutout::Cutout;
pub use ease::ease;
pub use globe::Globe;
pub use lamp::{glint, soft_light};
pub use light::Hoop;
pub use pen::EDGE_INK;
pub use plane::Point;
pub use rect::Rect;
pub(crate) use resize::{Share, shares};
pub use stamp::Stamp;
pub use surface::Surface;
pub use text::{Lettering, Typeface, grouped};
