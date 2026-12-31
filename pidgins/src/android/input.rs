//! Android's native input queue is consumed on the same looper as window
//! changes. Forward every pointer on a move or cancellation, but only the
//! affected pointer on a press or release.
use super::{backend, ndk::*, BACKGROUND};
use macroquad::miniquad::TouchPhase;
use std::{ffi::c_void, ptr, sync::atomic::Ordering};

pub(super) unsafe extern "C" fn attach(_: *mut ANativeActivity, queue: *mut AInputQueue) {
    AInputQueue_attachLooper(
        queue,
        ALooper_forThread(),
        ALOOPER_POLL_CALLBACK,
        Some(drain),
        queue.cast(),
    );
}

pub(super) unsafe extern "C" fn detach(_: *mut ANativeActivity, queue: *mut AInputQueue) {
    AInputQueue_detachLooper(queue);
}

unsafe extern "C" fn drain(_: i32, _: i32, data: *mut c_void) -> i32 {
    let queue = data.cast::<AInputQueue>();
    let mut event = ptr::null_mut();
    while AInputQueue_getEvent(queue, &mut event) >= 0 {
        if AInputQueue_preDispatchEvent(queue, event) != 0 {
            continue;
        }
        let handled = !BACKGROUND.load(Ordering::Acquire)
            && match AInputEvent_getType(event) as u32 {
                AINPUT_EVENT_TYPE_MOTION => motion(event),
                AINPUT_EVENT_TYPE_KEY => key(event),
                _ => false,
            };
        AInputQueue_finishEvent(queue, event, i32::from(handled));
    }
    1
}

fn route(raw: u32, count: usize) -> Option<(TouchPhase, std::ops::Range<usize>)> {
    let index = ((raw & AMOTION_EVENT_ACTION_POINTER_INDEX_MASK) >> 8) as usize;
    match raw & AMOTION_EVENT_ACTION_MASK {
        AMOTION_EVENT_ACTION_DOWN | AMOTION_EVENT_ACTION_POINTER_DOWN if index < count => {
            Some((TouchPhase::Started, index..index + 1))
        }
        AMOTION_EVENT_ACTION_UP | AMOTION_EVENT_ACTION_POINTER_UP if index < count => {
            Some((TouchPhase::Ended, index..index + 1))
        }
        AMOTION_EVENT_ACTION_MOVE => Some((TouchPhase::Moved, 0..count)),
        AMOTION_EVENT_ACTION_CANCEL => Some((TouchPhase::Cancelled, 0..count)),
        _ => None,
    }
}

unsafe fn motion(event: *const AInputEvent) -> bool {
    let Some((phase, indices)) = route(
        AMotionEvent_getAction(event) as u32,
        AMotionEvent_getPointerCount(event) as usize,
    ) else {
        return false;
    };
    for index in indices {
        let i = index as size_t;
        backend::touch(
            AMotionEvent_getPointerId(event, i) as u64,
            phase,
            AMotionEvent_getX(event, i),
            AMotionEvent_getY(event, i),
        );
    }
    true
}

unsafe fn key(event: *const AInputEvent) -> bool {
    // Back and Escape both open the game's pause/return action. Let Android
    // handle unrelated keys such as volume, home and media controls.
    let code = match AKeyEvent_getKeyCode(event) as u32 {
        AKEYCODE_BACK => AKEYCODE_ESCAPE,
        k @ (AKEYCODE_A | AKEYCODE_D | AKEYCODE_W | AKEYCODE_ENTER | AKEYCODE_SPACE
        | AKEYCODE_ESCAPE | AKEYCODE_DPAD_LEFT | AKEYCODE_DPAD_RIGHT | AKEYCODE_DPAD_UP
        | AKEYCODE_DPAD_DOWN) => k,
        _ => return false,
    };
    match AKeyEvent_getAction(event) as u32 {
        AKEY_EVENT_ACTION_DOWN if AKeyEvent_getRepeatCount(event) == 0 => backend::key(code, true),
        AKEY_EVENT_ACTION_UP => backend::key(code, false),
        _ => {}
    }
    true
}
