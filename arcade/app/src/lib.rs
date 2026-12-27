//! STRUTHIO as an app of its own. There is no browser in it and no graphics API: the game draws every pixel, and the
//! app shows the picture, plays the sounds and keeps the saves with what the phone itself offers.
//!
//! | module    | what it is                                                                        |
//! |-----------|-----------------------------------------------------------------------------------|
//! | `shell`   | the game running in an app: what happened goes in, what it asks for is carried out |
//! | `sound`   | the mixer that every sound and the music go through                                |
//! | `shelf`   | what the game remembers, in files                                                  |
//! | `calendar`| the date where the player is                                                       |
//!
//! These are plain Rust and the same on every phone.
pub mod calendar;
pub mod shelf;
pub mod shell;
pub mod sound;
