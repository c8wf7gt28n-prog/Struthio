//! NativeActivity owns the main Android looper. Rust routes lifecycle, surface
//! and input callbacks to Miniquad. JNI stays on this thread and is used only
//! for system UI services. Game data and the render thread need no Java host.
use macroquad::miniquad::native::android::{self as backend, ndk_sys as ndk};
use ndk::{ANativeActivity, ANativeWindow, ARect};
use std::{
    cell::Cell,
    ffi::{c_void, CStr, OsStr},
    os::unix::ffi::OsStrExt,
    path::PathBuf,
    ptr,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        OnceLock,
    },
};

mod commands;
mod input;
mod services;

pub use commands::{haptic, share};
static SAVE_DIR: OnceLock<PathBuf> = OnceLock::new();
static INSETS: AtomicU64 = AtomicU64::new(0);
static BACKGROUND: AtomicBool = AtomicBool::new(true);
static INTERRUPTED: AtomicBool = AtomicBool::new(false);

thread_local! {
    // Android can report a window with zero area before delivering its first
    // size. Publish it to EGL exactly once and only after it has a size.
    static PRESENT: Cell<bool> = const { Cell::new(false) };
}

pub fn save_dir() -> PathBuf {
    SAVE_DIR
        .get()
        .expect("NativeActivity private storage")
        .clone()
}

pub fn insets() -> (f32, f32) {
    let pair = INSETS.load(Ordering::Relaxed);
    ((pair >> 32) as f32, (pair as u32) as f32)
}

pub fn paused() -> bool {
    INTERRUPTED.swap(false, Ordering::AcqRel) || BACKGROUND.load(Ordering::Acquire)
}

pub fn launch(mut conf: macroquad::prelude::Conf) {
    // NativeActivity manages the system bars on the main thread.
    conf.fullscreen = false;
    backend::launch(move || macroquad::Window::from_config(conf, crate::game::run()));
}

/// Android supplies a live activity and callback table, on the application
/// looper. Neither the activity nor its JNIEnv is passed to the GL worker.
#[no_mangle]
unsafe extern "C" fn ANativeActivity_onCreate(
    a: *mut ANativeActivity,
    _: *mut c_void,
    _: ndk::size_t,
) {
    if (*a).internalDataPath.is_null() {
        ndk::ANativeActivity_finish(a);
        return;
    }
    let bytes = CStr::from_ptr((*a).internalDataPath).to_bytes();
    let _ = SAVE_DIR.set(PathBuf::from(OsStr::from_bytes(bytes)));
    INSETS.store(0, Ordering::Relaxed);
    INTERRUPTED.store(false, Ordering::Release);
    BACKGROUND.store(true, Ordering::Release);
    crate::audio::background(true);
    let callbacks = &mut *(*a).callbacks;
    callbacks.onResume = Some(resume);
    callbacks.onPause = Some(pause);
    callbacks.onDestroy = Some(destroy);
    callbacks.onNativeWindowCreated = Some(window);
    callbacks.onNativeWindowResized = Some(window);
    callbacks.onNativeWindowRedrawNeeded = Some(window);
    callbacks.onNativeWindowDestroyed = Some(window_gone);
    callbacks.onWindowFocusChanged = Some(focus);
    callbacks.onContentRectChanged = Some(content_rect);
    callbacks.onInputQueueCreated = Some(input::attach);
    callbacks.onInputQueueDestroyed = Some(input::detach);
    ndk::ANativeActivity_setWindowFlags(a, ndk::AWINDOW_FLAG_KEEP_SCREEN_ON, 0);
    services::configure(a);
    commands::register(a);
    backend::set_asset_manager((*a).assetManager);
    crate::main();
}

unsafe fn apply_insets(a: *mut ANativeActivity) {
    if let Some((top, bottom)) = services::safe_area(a) {
        let pair = ((top.max(0) as u64) << 32) | bottom.max(0) as u64;
        INSETS.store(pair, Ordering::Relaxed);
    }
}

unsafe extern "C" fn resume(a: *mut ANativeActivity) {
    crate::audio::background(false);
    BACKGROUND.store(false, Ordering::Release);
    services::immersive(a);
    apply_insets(a);
    backend::resumed();
}

unsafe extern "C" fn pause(_: *mut ANativeActivity) {
    BACKGROUND.store(true, Ordering::Release);
    INTERRUPTED.store(true, Ordering::Release);
    crate::audio::background(true);
    commands::cancel();
    backend::paused();
}

unsafe extern "C" fn destroy(_: *mut ANativeActivity) {
    BACKGROUND.store(true, Ordering::Release);
    crate::audio::background(true);
    commands::unregister();
    backend::shutdown();
    backend::set_asset_manager(ptr::null_mut());
    PRESENT.set(false);
}

unsafe extern "C" fn focus(a: *mut ANativeActivity, gained: i32) {
    if gained != 0 {
        services::immersive(a);
        apply_insets(a);
    }
}

unsafe extern "C" fn content_rect(a: *mut ANativeActivity, _: *const ARect) {
    apply_insets(a);
}

unsafe extern "C" fn window(a: *mut ANativeActivity, w: *mut ANativeWindow) {
    let width = ndk::ANativeWindow_getWidth(w);
    let height = ndk::ANativeWindow_getHeight(w);
    if width > 0 && height > 0 {
        apply_insets(a);
        if PRESENT.replace(true) {
            backend::surface_resized(width, height);
        } else {
            backend::surface_created(w, width, height);
        }
    }
}

unsafe extern "C" fn window_gone(_: *mut ANativeActivity, _: *mut ANativeWindow) {
    if PRESENT.replace(false) {
        backend::surface_destroyed();
    }
}
