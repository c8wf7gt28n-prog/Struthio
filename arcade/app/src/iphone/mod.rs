//! STRUTHIO on an iPhone or an iPad, straight on Apple's own frameworks.
//!
//! | module    | what it is                                                           |
//! |-----------|----------------------------------------------------------------------|
//! | `scene`   | the app and its window: how iOS starts it, hides it and shows it again |
//! | `stage`   | the view it is played on: fingers and keys go in, pictures come out  |
//! | `picture` | the game's picture, in a form that the screen takes                  |
//! | `keys`    | the keys of a keyboard                                               |
//! | `pads`    | game controllers                                                     |
//! | `device`  | what the device does for the game: a shake, a word, a picture to keep |
#![allow(unsafe_code)] // iOS is spoken to, and answers, in Objective-C.
mod device;
mod keys;
mod pads;
mod picture;
mod scene;
mod stage;

pub use scene::run;
