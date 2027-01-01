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
//! | `struthio_signals()`        | reads the signals written there (see `wire`)              |
//! | `struthio_frame(now_ms)`    | advances, and says whether there is a new picture         |
//! | `struthio_picture()`        | says where the picture's pixels are: RGBA, row by row     |
//! | `struthio_width()`, `_height()` | says how large the picture is                         |
//! | `struthio_fresh_rows()`     | says how many of its rows, from the top, may have changed |
//! | `struthio_requests()`       | writes its requests to the outbox and says how many bytes |
//! | `struthio_outbox()`         | says where the outbox is                                  |
//! | `struthio_trouble()`, `_trouble_len()` | says, after a trap, what went wrong            |
// Only for `#[unsafe(no_mangle)]`: the page finds these functions by name.
#![allow(unsafe_code)]

mod wire;

use crate::game::Struthio;
use crate::host::{Frame, Game};
use std::cell::RefCell;

/// Everything the page talks to.
#[derive(Default)]
struct Page {
    game: Struthio,
    inbox: Vec<u8>,
    outbox: Vec<u8>,
    shown: Shown,
}

/// The last picture: where its pixels are in memory, how large it is, and how
/// much of it is new.
#[derive(Default)]
struct Shown {
    address: usize,
    width: usize,
    height: usize,
    fresh_rows: usize,
}

thread_local! {
    static PAGE: RefCell<Page> = RefCell::default();
    /// Apart from the page, which is still held by whatever went wrong.
    static TROUBLE: RefCell<String> = RefCell::default();
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_start() {
    std::panic::set_hook(Box::new(|panic| TROUBLE.set(panic.to_string())));
    PAGE.set(Page::default());
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_inbox(len: usize) -> *mut u8 {
    PAGE.with_borrow_mut(|page| {
        page.inbox = vec![0; len];
        page.inbox.as_mut_ptr()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_signals() {
    PAGE.with_borrow_mut(|page| {
        for signal in wire::signals(&page.inbox) {
            page.game.signal(signal);
        }
    });
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_frame(now_ms: f64) -> bool {
    PAGE.with_borrow_mut(|page| {
        let frame = page.game.frame(now_ms);
        if let Some(Frame { picture, fresh_rows }) = frame {
            page.shown = Shown {
                address: picture.pixels().as_ptr().addr(),
                width: picture.width(),
                height: picture.height(),
                fresh_rows,
            };
        }
        frame.is_some()
    })
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_picture() -> usize {
    PAGE.with_borrow(|page| page.shown.address)
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_width() -> usize {
    PAGE.with_borrow(|page| page.shown.width)
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_height() -> usize {
    PAGE.with_borrow(|page| page.shown.height)
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_fresh_rows() -> usize {
    PAGE.with_borrow(|page| page.shown.fresh_rows)
}

#[unsafe(no_mangle)]
pub extern "C" fn struthio_requests() -> usize {
    PAGE.with_borrow_mut(|page| {
        page.outbox = wire::bytes(page.game.requests());
        page.outbox.len()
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
pub extern "C" fn struthio_trouble_len() -> usize {
    TROUBLE.with_borrow(|trouble| trouble.len())
}
