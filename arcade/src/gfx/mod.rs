//! Drawing: everything the game uses to put pixels on a `Surface`.
//!
//! There is no graphics card behind any of it. A frame is a `Surface` in
//! memory, and the game composes it with these few tools: `stamp` lays one
//! picture on another (a sprite, a layer, a light), `lay` does the same
//! faster for a picture that knows its outline, `fill` and `shade` paint
//! rectangles, and `write` sets text in the game's five by seven letters.
//!
//! ```
//! use struthio::gfx::colour::{BLACK, rgb};
//! use struthio::gfx::{Align, Lettering, Rect, Stamp, Surface};
//!
//! let mut frame = Surface::filled(96, 48, BLACK);
//! let badge = Surface::filled(8, 8, rgb(0xFFC040));
//! frame.stamp(&badge, -4, 20, Stamp::OVER); // half of it is off the frame: it is simply not drawn
//! frame.fill(Rect::new(0, 44, 96, 4), rgb(0x40D6E8));
//! frame.write("11/11", 48, 8, Align::Centre, &Lettering::plain(2, rgb(0xFFFFFF)));
//! assert_eq!(frame.at(0, 24), rgb(0xFFC040));
//! ```
pub mod chance;
pub mod colour;
pub mod cutout;
pub mod figures;
pub mod font;
pub mod globe;
pub mod light;
pub mod nudge;
pub mod pixel_art;
pub mod png;
pub mod rect;
pub mod resize;
pub mod shape;
pub mod stamp;
pub mod surface;
pub mod text;

pub use cutout::Cutout;
pub use globe::Globe;
pub use rect::Rect;
pub use stamp::{Blend, Stamp};
pub use surface::{Pixel, Surface};
pub use text::{Align, Ink, Lettering};
