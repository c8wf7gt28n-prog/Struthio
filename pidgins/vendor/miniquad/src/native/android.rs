//! PIDGINS adaptation of Miniquad 0.4.11. The UI thread receives window and
//! input callbacks from NativeActivity. A single render thread owns EGL.
//! No managed application host is required.
use crate::{
    event::{EventHandler, KeyCode, KeyMods, TouchPhase},
    native::{
        egl::{self, LibEgl},
        NativeDisplayData,
    },
};

use std::{cell::RefCell, sync::mpsc, thread, time::Duration};

pub use crate::native::gl::{self, *};

mod keycodes;

pub use ndk_sys;

/// One additional NDK reference is held from enqueue until after EGL releases
/// the window. Android permits ANativeWindow handles to cross threads.
struct Window(*mut ndk_sys::ANativeWindow);
unsafe impl Send for Window {}
impl Drop for Window {
    fn drop(&mut self) {
        unsafe { ndk_sys::ANativeWindow_release(self.0) }
    }
}

enum Message {
    Created(Window, i32, i32),
    Resized(i32, i32),
    Destroyed(mpsc::SyncSender<()>),
    Touch(TouchPhase, u64, f32, f32),
    KeyDown(KeyCode),
    KeyUp(KeyCode),
    Pause,
    Resume,
    Destroy,
    Request(crate::native::Request),
}

struct Host {
    tx: mpsc::Sender<Message>,
    renderer: thread::JoinHandle<()>,
}
struct Renderer {
    commands: mpsc::Sender<Message>,
    rx: mpsc::Receiver<Message>,
}
thread_local! {
    static HOST: RefCell<Option<Host>> = const { RefCell::new(None) };
    static RENDERER: RefCell<Option<Renderer>> = const { RefCell::new(None) };
}

/// Install the event sender on Android's UI thread. Only a Send factory
/// crosses threads. Both the game future and its non-Send graphics state
/// are constructed, used and dropped on the renderer.
pub fn launch(start: impl FnOnce() + Send + 'static) {
    let (tx, rx) = mpsc::channel();
    let commands = tx.clone();
    let renderer = thread::spawn(move || {
        RENDERER.with(|slot| *slot.borrow_mut() = Some(Renderer { commands, rx }));
        start();
    });
    HOST.with(|slot| *slot.borrow_mut() = Some(Host { tx, renderer }));
}

fn send(message: Message) {
    HOST.with(|slot| {
        if let Some(host) = slot.borrow().as_ref() {
            let _ = host.tx.send(message);
        }
    });
}

/// Notify on the same thread that called run.
///
/// # Safety
/// The window must be valid during this call, with a positive size.
pub unsafe fn surface_created(window: *mut ndk_sys::ANativeWindow, w: i32, h: i32) {
    ndk_sys::ANativeWindow_acquire(window);
    send(Message::Created(Window(window), w, h));
}

pub fn surface_resized(w: i32, h: i32) {
    send(Message::Resized(w, h));
}

/// NativeActivity requires that no renderer is still using the window when
/// onNativeWindowDestroyed returns. Acknowledgement comes after eglDestroySurface
/// and ANativeWindow_release. A disconnected channel means no owner remains.
pub fn surface_destroyed() {
    let (tx, rx) = mpsc::sync_channel(0);
    send(Message::Destroyed(tx));
    let _ = rx.recv();
}

pub fn resumed() {
    send(Message::Resume)
}
pub fn paused() {
    send(Message::Pause)
}

pub fn shutdown() {
    if let Some(host) = HOST.with(|slot| slot.borrow_mut().take()) {
        let _ = host.tx.send(Message::Destroy);
        let _ = host.renderer.join();
    }
}

pub fn key(code: u32, down: bool) {
    let key = keycodes::translate_keycode(code as _);
    send(if down {
        Message::KeyDown(key)
    } else {
        Message::KeyUp(key)
    })
}

pub fn touch(id: u64, phase: TouchPhase, x: f32, y: f32) {
    send(Message::Touch(phase, id, x, y))
}

pub unsafe fn console_debug(msg: *const ::core::ffi::c_char) {
    ndk_sys::__android_log_write(
        ndk_sys::android_LogPriority_ANDROID_LOG_DEBUG as _,
        b"SAPP\0".as_ptr() as _,
        msg,
    );
}

pub unsafe fn console_info(msg: *const ::core::ffi::c_char) {
    ndk_sys::__android_log_write(
        ndk_sys::android_LogPriority_ANDROID_LOG_INFO as _,
        b"SAPP\0".as_ptr() as _,
        msg,
    );
}

pub unsafe fn console_warn(msg: *const ::core::ffi::c_char) {
    ndk_sys::__android_log_write(
        ndk_sys::android_LogPriority_ANDROID_LOG_WARN as _,
        b"SAPP\0".as_ptr() as _,
        msg,
    );
}

pub unsafe fn console_error(msg: *const ::core::ffi::c_char) {
    ndk_sys::__android_log_write(
        ndk_sys::android_LogPriority_ANDROID_LOG_ERROR as _,
        b"SAPP\0".as_ptr() as _,
        msg,
    );
}

struct MainThreadState {
    libegl: LibEgl,
    egl_display: egl::EGLDisplay,
    egl_config: egl::EGLConfig,
    egl_context: egl::EGLContext,
    surface: egl::EGLSurface,
    window: Option<Window>,
    event_handler: Box<dyn EventHandler>,
    quit: bool,
    paused: bool,
    update_requested: bool,
    keymods: KeyMods,
}

impl MainThreadState {
    unsafe fn destroy_surface(&mut self) {
        if !self.surface.is_null() {
            (self.libegl.eglMakeCurrent)(
                self.egl_display,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            );
            (self.libegl.eglDestroySurface)(self.egl_display, self.surface);
            self.surface = std::ptr::null_mut();
        }
        self.window = None;
    }

    unsafe fn update_surface(&mut self, window: Window) {
        self.destroy_surface();
        self.surface = (self.libegl.eglCreateWindowSurface)(
            self.egl_display,
            self.egl_config,
            window.0 as _,
            std::ptr::null_mut(),
        );

        assert!(!self.surface.is_null());

        let res = (self.libegl.eglMakeCurrent)(
            self.egl_display,
            self.surface,
            self.surface,
            self.egl_context,
        );

        assert!(res != 0);
        self.window = Some(window);
    }

    fn resize(&mut self, width: i32, height: i32) {
        {
            let mut d = crate::native_display().lock().unwrap();
            d.screen_width = width;
            d.screen_height = height;
        }
        self.event_handler.resize_event(width as _, height as _);
        self.update_requested = true;
    }

    fn process_message(&mut self, msg: Message) {
        match msg {
            Message::Created(window, w, h) => {
                unsafe { self.update_surface(window) }
                self.resize(w, h);
            }
            Message::Resized(w, h) => self.resize(w, h),
            Message::Destroyed(done) => {
                unsafe { self.destroy_surface() }
                let _ = done.send(());
            }
            Message::Touch(phase, id, x, y) => self.event_handler.touch_event(phase, id, x, y),
            Message::KeyDown(keycode) => {
                match keycode {
                    KeyCode::LeftShift | KeyCode::RightShift => self.keymods.shift = true,
                    KeyCode::LeftControl | KeyCode::RightControl => self.keymods.ctrl = true,
                    KeyCode::LeftAlt | KeyCode::RightAlt => self.keymods.alt = true,
                    KeyCode::LeftSuper | KeyCode::RightSuper => self.keymods.logo = true,
                    _ => {}
                }
                self.event_handler
                    .key_down_event(keycode, self.keymods, false);
            }
            Message::KeyUp(keycode) => {
                match keycode {
                    KeyCode::LeftShift | KeyCode::RightShift => self.keymods.shift = false,
                    KeyCode::LeftControl | KeyCode::RightControl => self.keymods.ctrl = false,
                    KeyCode::LeftAlt | KeyCode::RightAlt => self.keymods.alt = false,
                    KeyCode::LeftSuper | KeyCode::RightSuper => self.keymods.logo = false,
                    _ => {}
                }
                self.event_handler.key_up_event(keycode, self.keymods);
            }

            Message::Pause => {
                self.event_handler.window_minimized_event();
                // Let the game's pause handler save a checkpoint before EGL
                // goes away, even if pause and surface loss arrived together.
                if !self.paused && !self.surface.is_null() {
                    self.frame();
                }
                self.paused = true;
            }
            Message::Resume => {
                self.paused = false;
                self.update_requested = true;
                self.event_handler.window_restored_event()
            }
            Message::Destroy => {
                self.quit = true;
                self.event_handler.quit_requested_event()
            }
            Message::Request(crate::native::Request::ScheduleUpdate) => {
                self.update_requested = true
            }
            // The host owns full screen. This game has no text editor or IME.
            Message::Request(_) => {}
        }
    }

    fn frame(&mut self) {
        self.event_handler.update();

        if self.surface.is_null() == false {
            self.update_requested = false;
            self.event_handler.draw();

            unsafe {
                (self.libegl.eglSwapBuffers)(self.egl_display, self.surface);
            }
        }
    }
}

// No system clipboard access is required for the game.
#[derive(Default)]
struct AndroidClipboard(Option<String>);
impl crate::native::Clipboard for AndroidClipboard {
    fn get(&mut self) -> Option<String> {
        self.0.clone()
    }
    fn set(&mut self, data: &str) {
        self.0 = Some(data.to_owned());
    }
}

pub unsafe fn run<F>(conf: crate::conf::Conf, f: F)
where
    F: 'static + FnOnce() -> Box<dyn EventHandler>,
{
    if conf.platform.android_panic_hook {
        use std::ffi::CString;
        use std::panic;

        panic::set_hook(Box::new(|info| {
            let msg = CString::new(format!("{info}")).unwrap_or_else(|_| {
                CString::new(format!("MALFORMED ERROR MESSAGE {:?}", info.location())).unwrap()
            });
            console_error(msg.as_ptr());
        }));
    }

    let Renderer { commands, rx } = RENDERER.with(|slot| {
        slot.borrow_mut()
            .take()
            .expect("start the Android renderer via native::android::launch")
    });
    // No GL context can be created until a valid native window exists.
    let mut paused = false;
    let (window, screen_width, screen_height) = loop {
        match rx.recv() {
            Ok(Message::Created(window, w, h)) => break (window, w, h),
            Ok(Message::Pause) => paused = true,
            Ok(Message::Resume) => paused = false,
            Ok(Message::Destroy) | Err(_) => return,
            _ => {}
        }
    };
    let mut libegl = LibEgl::try_load().expect("Cant load LibEGL");
    let (egl_context, egl_config, egl_display) = crate::native::egl::create_egl_context(
        &mut libegl,
        std::ptr::null_mut(), /* EGL_DEFAULT_DISPLAY */
        conf.platform.framebuffer_alpha,
        // EGL_SAMPLES is a minimum. A single sample means no MSAA.
        if conf.sample_count > 1 {
            conf.sample_count
        } else {
            0
        },
    )
    .expect("Cant create EGL context");

    assert!(!egl_display.is_null());
    assert!(!egl_config.is_null());

    let surface = (libegl.eglCreateWindowSurface)(
        egl_display,
        egl_config,
        window.0 as _,
        std::ptr::null_mut(),
    );

    if surface.is_null() || (libegl.eglMakeCurrent)(egl_display, surface, surface, egl_context) == 0
    {
        panic!();
    }

    crate::native::gl::load_gl_funcs(|proc| {
        let name = std::ffi::CString::new(proc).unwrap();
        (libegl.eglGetProcAddress)(name.as_ptr() as _)
    });

    let clipboard = Box::new(AndroidClipboard::default());
    let tx_fn = Box::new(move |req| {
        let _ = commands.send(Message::Request(req));
    });
    crate::set_or_replace_display(NativeDisplayData {
        high_dpi: conf.high_dpi,
        blocking_event_loop: conf.platform.blocking_event_loop,
        ..NativeDisplayData::new(screen_width as _, screen_height as _, tx_fn, clipboard)
    });

    let event_handler = f();
    let mut s = MainThreadState {
        libegl,
        egl_display,
        egl_config,
        egl_context,
        surface,
        window: Some(window),
        event_handler,
        quit: false,
        paused,
        update_requested: true,
        keymods: KeyMods {
            shift: false,
            ctrl: false,
            alt: false,
            logo: false,
        },
    };

    let rx_timeout = conf
        .platform
        .sleep_interval_ms
        .map(|sleep| Duration::from_millis(sleep as u64));

    while !s.quit {
        let suspended = s.paused || s.surface.is_null();
        if suspended || (conf.platform.blocking_event_loop && !s.update_requested) {
            // Block indefinitely when hidden, even if a frame was requested.
            match rx_recv(&rx, if suspended { None } else { rx_timeout }) {
                Ok(msg) => s.process_message(msg),
                Err(mpsc::RecvTimeoutError::Timeout) => s.update_requested = true,
                Err(mpsc::RecvTimeoutError::Disconnected) => break,
            }
        }
        while let Ok(msg) = rx.try_recv() {
            s.process_message(msg);
        }
        if !s.quit
            && !s.paused
            && !s.surface.is_null()
            && (!conf.platform.blocking_event_loop || s.update_requested)
        {
            s.frame();
        }
    }
    s.destroy_surface();
    (s.libegl.eglDestroyContext)(s.egl_display, s.egl_context);
    (s.libegl.eglTerminate)(s.egl_display);
}

/// Adds a call to Receiver as if there was a `.recv_timeout_opt(timeout)`
/// where the `timeout` arg is optional.
fn rx_recv<T>(
    rx: &mpsc::Receiver<T>,
    timeout: Option<Duration>,
) -> Result<T, mpsc::RecvTimeoutError> {
    match timeout {
        Some(timeout) => rx.recv_timeout(timeout),
        // No timeout specified so just do a normal blocking recv()
        None => rx.recv().map_err(|_| mpsc::RecvTimeoutError::Disconnected),
    }
}

// Android's manager is borrowed only from onCreate until shutdown joins the
// render thread. A mutex prevents an asset request racing unregistration.
static ASSETS: std::sync::Mutex<Option<Manager>> = std::sync::Mutex::new(None);
struct Manager(*mut ndk_sys::AAssetManager);
// Android documents the manager as thread-safe. AAsset instances are private.
unsafe impl Send for Manager {}

/// # Safety
/// Pass the NativeActivity's asset manager on creation, then null on destruction.
pub unsafe fn set_asset_manager(pointer: *mut ndk_sys::AAssetManager) {
    *ASSETS.lock().unwrap() = if pointer.is_null() {
        None
    } else {
        Some(Manager(pointer))
    };
}

pub(crate) fn load_asset(path: &str) -> Option<Vec<u8>> {
    let file = std::ffi::CString::new(path).ok()?;
    let guard = ASSETS.lock().unwrap();
    let manager = guard.as_ref()?;
    unsafe {
        let asset =
            ndk_sys::AAssetManager_open(manager.0, file.as_ptr(), ndk_sys::AASSET_MODE_BUFFER as _);
        if asset.is_null() {
            return None;
        }
        let len = ndk_sys::AAsset_getLength64(asset);
        let buf = ndk_sys::AAsset_getBuffer(asset);
        let data = if len == 0 {
            Some(Vec::new())
        } else if len > 0 && !buf.is_null() {
            Some(std::slice::from_raw_parts(buf.cast::<u8>(), len as usize).to_vec())
        } else {
            None
        };
        ndk_sys::AAsset_close(asset);
        data
    }
}
