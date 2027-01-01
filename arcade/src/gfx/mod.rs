//! Drawing: everything the game uses to put pixels on a `Surface`.
//!
//! There is no graphics card behind any of it. A frame is a `Surface` in
//! memory, and the game composes it with these few tools: `stamp` lays one
//! picture on another (a sprite, a layer, a light), `lay` does the same
//! faster for a picture that knows its outline, `fill` and `shade` paint
//! rectangles, and `write` sets text in the lettering of the game's box.
//!
//! ```
//! use struthio::gfx::colour::{BLACK, rgb};
//! use struthio::gfx::{Rect, Stamp, Surface, Typeface};
//!
//! let mut frame = Surface::filled(96, 48, BLACK);
//! let badge = Surface::filled(8, 8, rgb(0xFFC040));
//! frame.stamp(&badge, -4, 20, Stamp::OVER); // half of it is off the frame: it is simply not drawn
//! frame.fill(Rect::new(0, 44, 96, 4), rgb(0x40D6E8));
//! frame.write("11/11", 48, 8, Typeface::light(14).centred(rgb(0xFFFFFF)));
//! assert_eq!(frame.at(0, 24), rgb(0xFFC040));
//! ```
pub mod affine;
pub mod alphabet;
pub mod brush;
pub mod chance;
pub mod colour;
pub mod cutout;
pub mod ease;
pub mod globe;
pub mod lamp;
pub mod light;
pub mod nudge;
pub mod pen;
pub mod plane;
pub mod png;
pub mod rect;
pub mod resize;
pub mod shape;
pub mod stamp;
pub mod surface;
pub mod text;

pub use affine::Affine;
pub use colour::Pixel;
pub use cutout::Cutout;
pub use ease::ease;
pub use globe::Globe;
pub use lamp::{glint, soft_light};
pub use plane::Point;
pub use rect::Rect;
pub use stamp::Stamp;
pub use surface::Surface;
pub use text::{Lettering, Typeface};
