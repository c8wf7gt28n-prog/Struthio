//! The world drawn: what a moment of the game looks like.
//!
//! The rules move the world sixty times a second, and by whole pixels. The
//! picture glides from one of their steps to the next.

// Where everything is, which part of the tower is on screen, and where on the
// frame that goes.
pub mod camera;
pub mod places;
pub mod shot;
pub mod steady;

// The layers, from the night at the back to the riders at the front...
pub mod backdrop;
pub mod world;

// ...and what is in the air before them for a moment.
pub mod fx;
