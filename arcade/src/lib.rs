//! STRUTHIO: joust your way up a tower of floating islands to the moon.
//!
//! The whole game is this crate. It draws every pixel itself, so it needs no
//! graphics API: a host hands it time and input, and gets back a finished
//! picture, sounds to play and things to remember.
//!
//! | module   | what it is                                                         |
//! |----------|--------------------------------------------------------------------|
//! | `sim`    | the rules: one state, one input, one tick, in integers             |
//! | `pilot`  | a bird that flies itself: the attract mode and the long test flights |
//! | `flight` | flights on record: the replay of the last, the ghost of the best   |
//! | `gfx`    | pixels: the surface everything is drawn on, and the ways of drawing |
//! | `art`    | the pictures: the islands and the riders, ready to draw            |
//! | `view`   | the world drawn: what a moment of the game looks like              |
//! | `photo`  | the photograph of a run: the whole flight in one long exposure     |
//! | `ui`     | the HUD, the deck and the words drawn around and over the world    |
//! | `audio`  | the sounds, synthesised, and when to play them                     |
//! | `input`  | fingers, keys and pads turned into wing beats                      |
//! | `save`   | what outlives the tab: records, settings and the run in progress   |
//! | `game`   | the game as a player meets it: screens, runs, sixty ticks a second |
//! | `host`   | the boundary: what a host tells the game and what the game asks    |
//! | `web`    | the one host there is today: a browser page                        |
//!
//! Nothing below `host` knows a browser exists, and `sim` knows nothing but
//! itself: the same inputs always fly the same flight.
pub mod art;
pub mod audio;
pub mod flight;
pub mod game;
pub mod gfx;
pub mod host;
pub mod input;
pub mod photo;
pub mod pilot;
pub mod save;
pub mod sim;
pub mod ui;
pub mod view;
pub mod web;
