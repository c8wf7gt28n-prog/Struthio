//! A browser gives the mixer no thread of its own. The page's audio clock
//! asks for each block instead, and the mixer renders it there and then.
use super::{
    mixer::{Cue, Mixer},
    IN_BACKGROUND,
};
use std::{
    cell::RefCell,
    sync::{
        atomic::{AtomicBool, Ordering},
        mpsc::Receiver,
        Arc,
    },
};

struct Source {
    mixer: Mixer,
    cues: Receiver<Cue>,
    running: Arc<AtomicBool>,
    block: Vec<f32>,
}
thread_local! {
    static SOURCE: RefCell<Option<Source>> = const { RefCell::new(None) };
}

/// Take the place of the device worker: the cues wait here for the page.
pub fn listen(cues: Receiver<Cue>, running: Arc<AtomicBool>) {
    let source = Source {
        mixer: Mixer::new(),
        cues,
        running,
        block: Vec::new(),
    };
    SOURCE.with(|kept| *kept.borrow_mut() = Some(source));
}

/// The next `frames` of the stereo mix, left and right interleaved. The page
/// copies them out before it asks again, so one block is all that is kept.
#[no_mangle]
pub extern "C" fn pidgins_sound(frames: usize) -> *const f32 {
    SOURCE.with(|kept| {
        let mut kept = kept.borrow_mut();
        let Some(source) = kept.as_mut() else {
            return std::ptr::null();
        };
        source.block.clear();
        source.block.resize(frames * 2, 0.);
        let live = source.running.load(Ordering::Acquire) && !IN_BACKGROUND.load(Ordering::Acquire);
        if live {
            for cue in source.cues.try_iter() {
                source.mixer.play(cue);
            }
            source.mixer.render(&mut source.block);
        } else {
            source.cues.try_iter().for_each(drop);
            source.mixer.quiet();
        }
        source.block.as_ptr()
    })
}
