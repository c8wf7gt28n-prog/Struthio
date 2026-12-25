//! The game itself, without a picture or a sound: `step` turns a state and one
//! input into the next state, sixty times a second, always the same way.
pub mod digest;
pub mod event;
pub mod physics;
pub mod rivals;
pub mod rng;
pub mod rules;
pub mod state;
mod step;
pub mod tower;

pub use event::Event;
pub use state::{Input, State};
pub use step::{fly_player, step};
