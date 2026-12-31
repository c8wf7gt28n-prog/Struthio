//! Wake the UI looper only when the renderer asks for feedback or sharing.
//! A nonblocking, unnamed local socket pair never needs network permissions.
use super::{ndk, services, ANativeActivity, BACKGROUND};
use std::{
    cell::Cell,
    ffi::c_void,
    os::{fd::AsRawFd, unix::net::UnixDatagram},
    ptr,
    sync::{
        atomic::{AtomicI64, Ordering},
        OnceLock,
    },
};

thread_local! {
    static ACTIVITY: Cell<*mut ANativeActivity> = const { Cell::new(ptr::null_mut()) };
}
static SIGNAL: OnceLock<(UnixDatagram, UnixDatagram)> = OnceLock::new();
const IDLE: i64 = -3;
const LIGHT: i64 = -2;
const STRONG: i64 = -1;
static PENDING: AtomicI64 = AtomicI64::new(IDLE);

pub fn haptic(strong: bool) {
    request(if strong { STRONG } else { LIGHT });
}

pub fn share(score: i64) {
    request(score.max(0));
}

fn request(value: i64) {
    if BACKGROUND.load(Ordering::Acquire) {
        return;
    }
    let Some((tx, _)) = SIGNAL.get() else { return };
    // Share beats feedback. A queued request already has a wake-up pending.
    if PENDING.fetch_max(value, Ordering::AcqRel) == IDLE && tx.send(&[1]).is_err() {
        cancel();
    }
}

pub(super) fn cancel() {
    PENDING.store(IDLE, Ordering::Release);
}

pub(super) unsafe fn register(a: *mut ANativeActivity) {
    if SIGNAL.get().is_none() {
        let Ok((tx, rx)) = UnixDatagram::pair() else {
            return;
        };
        if tx.set_nonblocking(true).is_err() || rx.set_nonblocking(true).is_err() {
            return;
        }
        let _ = SIGNAL.set((tx, rx));
    }
    let (_, rx) = SIGNAL.get().unwrap();
    cancel();
    if ndk::ALooper_addFd(
        ndk::ALooper_forThread(),
        rx.as_raw_fd(),
        ndk::ALOOPER_POLL_CALLBACK,
        ndk::ALOOPER_EVENT_INPUT as i32,
        Some(dispatch),
        ptr::null_mut(),
    ) == 1
    {
        ACTIVITY.set(a);
    }
}

pub(super) unsafe fn unregister() {
    ACTIVITY.set(ptr::null_mut());
    cancel();
    if let Some((_, rx)) = SIGNAL.get() {
        ndk::ALooper_removeFd(ndk::ALooper_forThread(), rx.as_raw_fd());
    }
}

unsafe extern "C" fn dispatch(_: i32, _: i32, _: *mut c_void) -> i32 {
    let (_, rx) = SIGNAL.get().unwrap();
    while rx.recv(&mut [0; 1]).is_ok() {}
    let value = PENDING.swap(IDLE, Ordering::AcqRel);
    let a = ACTIVITY.get();
    if !a.is_null() && !BACKGROUND.load(Ordering::Acquire) {
        match value {
            STRONG | LIGHT => services::feedback(a, value == STRONG),
            score if score >= 0 => services::share(a, score),
            _ => {}
        }
    }
    1
}
