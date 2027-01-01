//! STRUTHIO as an app of its own. There is no browser in it and no graphics
//! API: the game draws every pixel, and the app shows the picture, plays the
//! sounds and keeps the saves with what the phone itself offers.
//!
//! | module    | what it is                                                                        |
//! |-----------|-----------------------------------------------------------------------------------|
//! | `host`    | the game running in an app: what happened goes in, what it asks for is carried out |
//! | `shelf`   | what the game remembers, in files                                                  |
//! | `calendar`| the date where the player is                                                       |
//! | `sound`   | the mixer that every sound and the music go through                                |
//! | `room`    | where its picture goes on the screen                                               |
//! | `sky`     | what is above the picture, where the camera is                                     |
//! | `buttons` | those of a game controller                                                         |
//! | `pace`    | how often the game is drawn                                                        |
//! | `speaker` | the phone's loudspeaker, which plays what the mixer mixes                          |
//! | `play`    | the host with a loudspeaker, at a pace that the phone can keep                     |
//! | `iphone`  | the app as iOS runs it                                                             |
//! | `android` | the app as Android runs it                                                         |
//!
//! All but the last four are plain Rust, the same on every phone, and tested
//! without one.
#[cfg(target_os = "android")]
pub mod android;
pub mod buttons;
pub mod calendar;
pub mod host;
#[cfg(target_os = "ios")]
pub mod iphone;
pub mod pace;
#[cfg(any(target_os = "ios", target_os = "android"))]
pub mod play;
pub mod room;
pub mod shelf;
pub mod sky;
pub mod sound;
#[cfg(any(target_os = "ios", target_os = "android"))]
pub mod speaker;
