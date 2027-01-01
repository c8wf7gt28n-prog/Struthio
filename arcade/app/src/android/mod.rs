//! STRUTHIO on an Android phone, straight on what the system offers. There is
//! no line of Java in the app; where Android only understands Java, it is asked
//! from here.
//!
//! | module   | what it is                                                                  |
//! |----------|-----------------------------------------------------------------------------|
//! | `stage`  | the app's loop: fingers and keys go in, and with every beat a picture comes out |
//! | `beat`   | the beat of the screen                                                      |
//! | `window` | the window, and the game's picture in it                                    |
//! | `keys`   | the keys of the phone, and of a keyboard                                    |
//! | `pads`   | game controllers                                                            |
//! | `device` | what the phone does for the game: a shake, a word, a picture to keep        |
//! | `java`   | the part of Android that only speaks Java                                   |
#![allow(unsafe_code)] // Android is spoken to in C and in Java.
mod beat;
mod device;
mod java;
mod keys;
mod pads;
mod stage;
mod window;

use android_activity::AndroidApp;

/// Android calls this, on a thread made for it, whenever the player opens the
/// app.
#[unsafe(no_mangle)]
fn android_main(app: AndroidApp) {
    stage::Stage::new(app).play();
}
