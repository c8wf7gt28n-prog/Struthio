//! The browser as a platform. The page tells the game where the notch and the
//! home bar are, and keeps the two generations of the save in its own storage.
use std::path::PathBuf;

mod page {
    #[link(wasm_import_module = "env")]
    extern "C" {
        /// Physical pixels of the canvas hidden behind the top or bottom of the screen.
        pub fn pidgins_inset(bottom: bool) -> f32;
        /// The length in bytes of a kept save, or zero when there is none.
        pub fn pidgins_kept_size(generation: u32) -> usize;
        pub fn pidgins_kept_read(generation: u32, into: *mut u8);
        pub fn pidgins_keep(generation: u32, from: *const u8, size: usize) -> bool;
    }
}

/// Saves have no folder in a browser. The page files them by generation.
pub fn save_dir() -> PathBuf {
    PathBuf::new()
}
pub fn insets() -> (f32, f32) {
    unsafe { (page::pidgins_inset(false), page::pidgins_inset(true)) }
}
/// A hidden tab reaches the game as a minimized window, which already pauses it.
pub fn paused() -> bool {
    false
}

pub fn kept(generation: u32) -> Option<Vec<u8>> {
    let size = unsafe { page::pidgins_kept_size(generation) };
    (size > 0).then(|| {
        let mut bytes = vec![0; size];
        unsafe { page::pidgins_kept_read(generation, bytes.as_mut_ptr()) };
        bytes
    })
}
pub fn keep(generation: u32, bytes: &[u8]) -> bool {
    unsafe { page::pidgins_keep(generation, bytes.as_ptr(), bytes.len()) }
}

/// The page checks this against its own copy of the functions above.
#[no_mangle]
pub extern "C" fn pidgins_crate_version() -> u32 {
    1
}
