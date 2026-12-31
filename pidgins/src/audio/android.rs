//! AAudio shared output. The worker recycles the stream after a route change.
use std::ffi::c_void;
type Handle = *mut c_void;
#[link(name = "aaudio")]
extern "C" {
    fn AAudio_createStreamBuilder(b: *mut Handle) -> i32;
    fn AAudioStreamBuilder_setSampleRate(b: Handle, rate: i32);
    fn AAudioStreamBuilder_setChannelCount(b: Handle, channels: i32);
    fn AAudioStreamBuilder_setFormat(b: Handle, format: i32);
    fn AAudioStreamBuilder_setPerformanceMode(b: Handle, mode: i32);
    fn AAudioStreamBuilder_setUsage(b: Handle, usage: i32);
    fn AAudioStreamBuilder_openStream(b: Handle, stream: *mut Handle) -> i32;
    fn AAudioStreamBuilder_delete(b: Handle) -> i32;
    fn AAudioStream_getFramesPerBurst(stream: Handle) -> i32;
    fn AAudioStream_setBufferSizeInFrames(stream: Handle, n: i32) -> i32;
    fn AAudioStream_requestStart(stream: Handle) -> i32;
    fn AAudioStream_write(stream: Handle, data: *const f32, frames: i32, timeout_ns: i64) -> i32;
    fn AAudioStream_close(stream: Handle) -> i32;
}
pub struct Device(Handle);
impl Device {
    pub fn open() -> Option<Self> {
        // Android API 28+. AAudio owns the stream, which is only accessed by
        // this thread. Builder options are copied when opening.
        unsafe {
            let mut b = std::ptr::null_mut();
            if AAudio_createStreamBuilder(&mut b) != 0 {
                return None;
            }
            AAudioStreamBuilder_setSampleRate(b, super::RATE as i32);
            AAudioStreamBuilder_setChannelCount(b, 2);
            AAudioStreamBuilder_setFormat(b, 2); // PCM_FLOAT
            AAudioStreamBuilder_setPerformanceMode(b, 12); // LOW_LATENCY
            AAudioStreamBuilder_setUsage(b, 14); // GAME
            let mut stream = std::ptr::null_mut();
            let code = AAudioStreamBuilder_openStream(b, &mut stream);
            AAudioStreamBuilder_delete(b);
            if code != 0 {
                return None;
            }
            let device = Self(stream);
            let burst = AAudioStream_getFramesPerBurst(stream);
            AAudioStream_setBufferSizeInFrames(stream, (3 * burst).max(512));
            if AAudioStream_requestStart(stream) != 0 {
                return None;
            }
            Some(device)
        }
    }
    pub fn write(&mut self, samples: &[f32]) -> bool {
        let mut src = samples;
        while !src.is_empty() {
            let n = unsafe {
                AAudioStream_write(self.0, src.as_ptr(), (src.len() / 2) as i32, 130_000_000)
            };
            if n <= 0 {
                return false;
            }
            src = &src[n as usize * 2..];
        }
        true
    }
}
impl Drop for Device {
    fn drop(&mut self) {
        unsafe {
            AAudioStream_close(self.0);
        }
    }
}
