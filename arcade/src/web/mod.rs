//! The game's side of a web page. The page (`struthio.js`) is the host: it
//! writes what happened into the inbox, asks for a frame, copies the picture
//! to a canvas, and reads what the game asks of it from the outbox.
//!
//! The module imports nothing, so it starts with an empty import object, and
//! there is no graphics card anywhere on the path: a frame is bytes in memory.
//!
//! | The page calls              | and the game                                              |
//! |-----------------------------|-----------------------------------------------------------|
//! | `struthio_start()`          | comes to life                                             |
//! | `struthio_inbox(len)`       | makes room for `len` bytes and says where                 |
//! | `struthio_signals(len)`     | reads the signals written there (see `wire`)              |
//! | `struthio_frame(now_ms)`    | advances, and answers 1 if there is a new picture         |
//! | `struthio_picture()`        | says where the picture's pixels are: RGBA, row by row     |
//! | `struthio_width()`, `_height()` | says how large the picture is                         |
//! | `struthio_fresh_rows()`     | says how many of its rows, from the top, may have changed |
//! | `struthio_requests()`       | writes its requests to the outbox and says how many bytes |
//! | `struthio_outbox()`         | says where the outbox is                                  |
//! | `struthio_trouble()`, `_trouble_len()` | says, after a trap, what went wrong            |
#![allow(unsafe_code)] // Only for `#[unsafe(no_mangle)]`: the page finds these functions by name.

pub mod wire;

use crate::game::Struthio;
use crate::host::{Frame, Game};
use std::cell::RefCell;

/// Everything the page talks to.
#[derive(Default)]
struct Page {
    game: Option<Struthio>,
    inbox: Vec<u8>,
    outbox: Vec<u8>,
    picture: Picture,
}

/// Where the last picture is in memory, how large it is, and how much of it is
/// new.
#[derive(Clone, Copy, Default)]
struct Picture {
    at: usize,
    width: usize,
    height: usize,
    fresh_rows: usize,
}

thread_local! {
    static PAGE: RefCell<Page> = RefCell::default();
    static TROUBLE: RefCell<String> = RefCell::default();
}

fn with_game<T: Default>(act: impl FnOnce(&mut Page, &mut Struthio) -> T) -> T {
    PAGE.with_borrow_mut(|page| match page.game.take() {
        Some(mut game) => {
            let answer = act(page, &mut game);
            page.game = Some(game);
            answer
        }
        None => T::default(),
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_start() {
    std::panic::set_hook(Box::new(|panic| {
        TROUBLE.with_borrow_mut(|trouble| *trouble = panic.to_string())
    }));
    PAGE.with_borrow_mut(|page| page.game = Some(Struthio::new()));
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_inbox(len: u32) -> *mut u8 {
    PAGE.with_borrow_mut(|page| {
        page.inbox.clear();
        page.inbox.resize(len as usize, 0);
        page.inbox.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_signals(len: u32) {
    with_game(|page, game| {
        let written = &page.inbox[..page.inbox.len().min(len as usize)];
        wire::signals(written)
            .into_iter()
            .for_each(|signal| game.signal(signal));
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_frame(now_ms: f64) -> u32 {
    with_game(|page, game| match game.frame(now_ms) {
        Some(Frame { picture, fresh_rows }) => {
            let at = picture.pixels().as_ptr() as usize;
            page.picture = Picture {
                at,
                width: picture.width(),
                height: picture.height(),
                fresh_rows,
            };
            1
        }
        None => 0,
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_picture() -> usize {
    PAGE.with_borrow(|page| page.picture.at)
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_width() -> u32 {
    PAGE.with_borrow(|page| page.picture.width as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_height() -> u32 {
    PAGE.with_borrow(|page| page.picture.height as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_fresh_rows() -> u32 {
    PAGE.with_borrow(|page| page.picture.fresh_rows as u32)
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_requests() -> u32 {
    with_game(|page, game| {
        page.outbox.clear();
        wire::write(game.requests(), &mut page.outbox);
        page.outbox.len() as u32
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_outbox() -> *const u8 {
    PAGE.with_borrow(|page| page.outbox.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_trouble() -> *const u8 {
    TROUBLE.with_borrow(|trouble| trouble.as_ptr())
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_trouble_len() -> u32 {
    TROUBLE.with_borrow(|trouble| trouble.len() as u32)
}
