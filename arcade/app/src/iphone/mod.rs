//! STRUTHIO on an iPhone or an iPad, straight on Apple's own frameworks.
//!
//! | module     | what it is                                                               |
//! |------------|--------------------------------------------------------------------------|
//! | `theatre`  | the app and its window: how iOS starts it, hides it and shows it again   |
//! | `stage`    | the view it is played on: fingers and keys go in, pictures come out      |
//! | `printer`  | the game's pictures, in a form that the screen takes                     |
//! | `keys`     | the keys of a keyboard                                                   |
//! | `gamepads` | game controllers                                                         |
//! | `handset`  | what the phone does for the game: a shake, a word, a picture to keep     |
//! | `session`  | how iOS shares out the loudspeaker                                       |
#![allow(unsafe_code)] // iOS is spoken to, and answers, in Objective-C.
mod gamepads;
mod handset;
mod keys;
mod printer;
mod session;
mod stage;
mod theatre;

pub use theatre::run;
