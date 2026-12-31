//! Audio Queue Services, stereo 32-bit float LPCM. Only the worker decodes.
//! The audio callback returns each consumed buffer to the worker.
use super::{FRAMES, RATE};
use std::{
    ffi::c_void,
    sync::mpsc::{sync_channel, Receiver, SyncSender},
    time::Duration,
};
type Queue = *mut c_void;
#[repr(C)]
struct Format {
    rate: f64,
    id: u32,
    flags: u32,
    packet_bytes: u32,
    packet_frames: u32,
    frame_bytes: u32,
    channels: u32,
    bits: u32,
    reserved: u32,
}
// Only this prefix of Apple's AudioQueueBuffer is accessed.
#[repr(C)]
struct Buffer {
    capacity: u32,
    data: *mut u8,
    size: u32,
}
const COUNT: usize = 4;
const BYTES: u32 = (FRAMES * 8) as u32;
#[link(name = "AudioToolbox", kind = "framework")]
extern "C" {
    fn AudioQueueNewOutput(
        format: *const Format,
        callback: extern "C" fn(*mut c_void, Queue, *mut Buffer),
        userdata: *mut c_void,
        runloop: *const c_void,
        mode: *const c_void,
        flags: u32,
        out: *mut Queue,
    ) -> i32;
    fn AudioQueueAllocateBuffer(queue: Queue, bytes: u32, out: *mut *mut Buffer) -> i32;
    fn AudioQueueEnqueueBuffer(
        queue: Queue,
        buf: *mut Buffer,
        packets: u32,
        desc: *const c_void,
    ) -> i32;
    fn AudioQueueStart(queue: Queue, time: *const c_void) -> i32;
    fn AudioQueueDispose(queue: Queue, immediate: u8) -> i32;
}
extern "C" fn returned(userdata: *mut c_void, _queue: Queue, buffer: *mut Buffer) {
    let tx = unsafe { &*userdata.cast::<SyncSender<usize>>() };
    let _ = tx.try_send(buffer as usize);
}
pub struct Device {
    queue: Queue,
    // Heap storage gives the callback a stable address until synchronous disposal.
    _tx: Box<SyncSender<usize>>,
    rx: Receiver<usize>,
    primed: usize,
}
impl Device {
    pub fn open() -> Option<Self> {
        let format = Format {
            rate: RATE as f64,
            id: u32::from_be_bytes(*b"lpcm"),
            flags: 1 | 8,
            packet_bytes: 8,
            packet_frames: 1,
            frame_bytes: 8,
            channels: 2,
            bits: 32,
            reserved: 0,
        };
        let mut queue = std::ptr::null_mut();
        let (tx, rx) = sync_channel(COUNT);
        let mut tx = Box::new(tx);
        unsafe {
            let userdata = std::ptr::from_mut(tx.as_mut()).cast();
            if AudioQueueNewOutput(
                &format,
                returned,
                userdata,
                std::ptr::null(),
                std::ptr::null(),
                0,
                &mut queue,
            ) != 0
            {
                return None;
            }
            let device = Self {
                queue,
                _tx: tx,
                rx,
                primed: 0,
            };
            for _ in 0..COUNT {
                let mut b = std::ptr::null_mut();
                if AudioQueueAllocateBuffer(queue, BYTES, &mut b) != 0 {
                    return None;
                }
                device._tx.try_send(b as usize).ok()?;
            }
            Some(device)
        }
    }
    pub fn write(&mut self, samples: &[f32]) -> bool {
        let Ok(id) = self.rx.recv_timeout(Duration::from_millis(210)) else {
            return false;
        };
        let b = id as *mut Buffer;
        let bytes = std::mem::size_of_val(samples);
        unsafe {
            if bytes > (*b).capacity as usize {
                return false;
            }
            std::ptr::copy_nonoverlapping(samples.as_ptr().cast(), (*b).data, bytes);
            (*b).size = bytes as u32;
            if AudioQueueEnqueueBuffer(self.queue, b, 0, std::ptr::null()) != 0 {
                return false;
            }
            if self.primed < COUNT {
                self.primed += 1;
                if self.primed == COUNT && AudioQueueStart(self.queue, std::ptr::null()) != 0 {
                    return false;
                }
            }
        }
        true
    }
}
impl Drop for Device {
    fn drop(&mut self) {
        unsafe {
            AudioQueueDispose(self.queue, 1);
        }
    }
}
