//! STRUTHIO as an app of its own. There is no browser in it and no graphics API: the game draws every pixel, and the
//! app shows the picture, plays the sounds and keeps the saves with what the phone itself offers.
//!
//! | module    | what it is                                                                        |
//! |-----------|-----------------------------------------------------------------------------------|
//! | `shell`   | the game running in an app: what happened goes in, what it asks for is carried out |
//! | `sound`   | the mixer that every sound and the music go through                                |
//! | `shelf`   | what the game remembers, in files                                                  |
//! | `calendar`| the date where the player is                                                       |
//! | `pace`    | how often the game is drawn                                                        |
//! | `speaker` | the phone's loudspeaker, which plays what the mixer mixes                          |
//! | `iphone`  | the app as iOS runs it                                                             |
//!
//! All but the last two are plain Rust, the same on every phone, and tested without one.
pub mod calendar;
#[cfg(target_os = "ios")]
pub mod iphone;
pub mod pace;
pub mod shelf;
pub mod shell;
pub mod sound;
#[cfg(any(target_os = "ios", target_os = "android"))]
pub mod speaker;
