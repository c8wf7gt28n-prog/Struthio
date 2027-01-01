//! The beat of the screen: it strikes once for every picture that the screen
//! can show.
// It is const: clippy does not see that in the form this has on Android.
#![allow(clippy::missing_const_for_thread_local)]
use ndk_sys::{
    AChoreographer, AChoreographer_getInstance,
    AChoreographer_postFrameCallback64,
};
use std::cell::Cell;
use std::ffi::c_void;
use std::ptr;

thread_local! {
    /// When it struck, in nanoseconds of the phone's steady clock, until
    /// somebody asks.
    static STRUCK: Cell<Option<i64>> = const { Cell::new(None) };
}

/// Strikes on the thread that made it, while that waits for the app's events.
pub struct Metronome {
    choreographer: *mut AChoreographer,
    /// It was told to strike, and has not yet.
    awaited: bool,
}

impl Metronome {
    pub fn new() -> Metronome {
        // SAFETY: the app's thread waits for its events in the way that this
        // needs.
        let choreographer = unsafe { AChoreographer_getInstance() };
        Metronome { choreographer, awaited: false }
    }

    /// Has it strike once more.
    pub fn go_on(&mut self) {
        if self.awaited {
            return;
        }
        self.awaited = true;
        // SAFETY: `strike` needs nothing that could be gone by then.
        unsafe {
            AChoreographer_postFrameCallback64(
                self.choreographer,
                Some(strike),
                ptr::null_mut(),
            )
        };
    }

    /// If it has struck since this was last asked: when, in nanoseconds.
    pub fn struck(&mut self) -> Option<i64> {
        let struck = STRUCK.take();
        if struck.is_some() {
            self.awaited = false;
        }
        struck
    }
}

unsafe extern "C" fn strike(nanos: i64, _nothing: *mut c_void) {
    STRUCK.set(Some(nanos));
}

/// The time by the clock that the metronome goes by, in nanoseconds.
pub fn now() -> i64 {
    let mut now = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    // SAFETY: the time is written to where there is room for it.
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut now) };
    now.tv_sec * 1_000_000_000 + now.tv_nsec
}
