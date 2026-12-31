//! PulseAudio simple playback, also supported by PipeWire's Pulse server.
use std::ffi::{c_char, c_void};
#[repr(C)]
struct Spec {
    format: i32,
    rate: u32,
    channels: u8,
}
#[repr(C)]
struct Attr {
    max_len: u32,
    target: u32,
    prebuf: u32,
    minreq: u32,
    frag: u32,
}
#[link(name = "libpulse-simple.so.0", kind = "dylib", modifiers = "+verbatim")]
extern "C" {
    fn pa_simple_new(
        server: *const c_char,
        app: *const c_char,
        dir: i32,
        dev: *const c_char,
        name: *const c_char,
        spec: *const Spec,
        channel_map: *const c_void,
        attr: *const Attr,
        error: *mut i32,
    ) -> *mut c_void;
    fn pa_simple_write(device: *mut c_void, src: *const f32, nbytes: usize, error: *mut i32)
        -> i32;
    fn pa_simple_free(device: *mut c_void);
}
pub struct Device(*mut c_void);
impl Device {
    pub fn open() -> Option<Self> {
        let spec = Spec {
            format: if cfg!(target_endian = "little") { 5 } else { 6 },
            rate: super::RATE,
            channels: 2,
        };
        let attr = Attr {
            max_len: u32::MAX,
            target: 8192,
            prebuf: u32::MAX,
            minreq: 2048,
            frag: u32::MAX,
        };
        let device = unsafe {
            pa_simple_new(
                std::ptr::null(),
                c"PIDGINS".as_ptr(),
                1,
                std::ptr::null(),
                c"Gameplay".as_ptr(),
                &spec,
                std::ptr::null(),
                &attr,
                std::ptr::null_mut(),
            )
        };
        if device.is_null() {
            None
        } else {
            Some(Self(device))
        }
    }
    pub fn write(&mut self, samples: &[f32]) -> bool {
        unsafe {
            pa_simple_write(
                self.0,
                samples.as_ptr(),
                std::mem::size_of_val(samples),
                std::ptr::null_mut(),
            ) == 0
        }
    }
}
impl Drop for Device {
    fn drop(&mut self) {
        unsafe {
            pa_simple_free(self.0);
        }
    }
}
