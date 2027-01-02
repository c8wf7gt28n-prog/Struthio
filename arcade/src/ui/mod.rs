//! What is drawn over the world: the HUD at its top, the wings at its foot,
//! and the words of every screen.

// What all of it is made of: the colours, a plumage's own, the trim of the
// game's box, and the dark that words stand on.
pub mod dusk;
pub mod palette;
pub mod theme;
pub mod trim;

// Where things go on a frame.
mod layout;

// Words: what the game calls out, and cards with choices on plates.
pub mod banner;
pub mod card;
mod choice;
mod plate;

// The title: a card under the front of the box.
pub mod title;

// Small things of metal, and the instruments made of them.
pub mod climb;
pub mod deck;
mod emblem;
pub mod hud;
mod medal;
mod signs;

pub use climb::ClimbChart;
pub use deck::Deck;
pub use hud::Hud;
pub use layout::Layout;
pub use title::Title;
