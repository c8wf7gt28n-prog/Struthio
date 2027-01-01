//! STRUTHIO on an Android phone, straight on what the system offers. There is
//! no line of Java in the app; where Android only understands Java, it is asked
//! from here.
//!
//! | module      | what it is                                                                      |
//! |-------------|---------------------------------------------------------------------------------|
//! | `stage`     | the app's loop: fingers and keys go in, and with every beat a picture comes out |
//! | `metronome` | the beat of the screen                                                          |
//! | `window`    | the window, and the game's picture in it                                        |
//! | `keys`      | the keys of the phone, and of a keyboard                                        |
//! | `gamepads`  | game controllers                                                                |
//! | `handset`   | what the phone says of itself and does for the game: a shake, a word, a file    |
//! | `keepsake`  | a file for the player to keep                                                   |
//! | `java`      | the part of Android that only speaks Java                                       |
#![allow(unsafe_code)] // Android is spoken to in C and in Java.
mod gamepads;
mod handset;
mod java;
mod keepsake;
mod keys;
mod metronome;
mod stage;
mod window;

use android_activity::AndroidApp;

/// Android calls this, on a thread made for it, whenever the player opens the
/// app.
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    stage::Stage::new(app).run();
}
