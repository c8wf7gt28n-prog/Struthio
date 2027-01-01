//! STRUTHIO as an app of its own. There is no browser in it and no graphics
//! API: the game draws every pixel, and the app shows the picture, plays the
//! sounds and keeps the saves with what the phone itself offers.
//!
//! | module    | what it is                                                                        |
//! |-----------|-----------------------------------------------------------------------------------|
//! | `shell`   | the game running in an app: what happened goes in, what it asks for is carried out |
//! | `sound`   | the mixer that every sound and the music go through                                |
//! | `shelf`   | what the game remembers, in files                                                  |
//! | `calendar`| the date where the player is                                                       |
//! | `pace`    | how often the game is drawn                                                        |
//! | `room`    | where its picture goes on the screen                                               |
//! | `sky`     | what is above the picture, where the camera is                                     |
//! | `speaker` | the phone's loudspeaker, which plays what the mixer mixes                          |
//! | `iphone`  | the app as iOS runs it                                                             |
//! | `android` | the app as Android runs it                                                         |
//!
//! All but the last three are plain Rust, the same on every phone, and tested
//! without one.
#[cfg(target_os = "android")]
pub mod android;
pub mod calendar;
#[cfg(target_os = "ios")]
pub mod iphone;
pub mod pace;
pub mod room;
pub mod shelf;
pub mod shell;
pub mod sky;
pub mod sound;
#[cfg(any(target_os = "ios", target_os = "android"))]
pub mod speaker;
