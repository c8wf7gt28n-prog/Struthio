//! iOS host. UIKit and its objects live on the main thread. The rendering
//! backend owns UIApplicationMain. We subscribe before it starts and install
//! a transparent multi-touch view when the game window becomes active.
use super::{
    contacts::{Contacts, Phase},
    pidgins_active, pidgins_safe_area, pidgins_touch,
};
use macroquad::miniquad::native::apple::frameworks::{
    class, msg_send, nil, sel, sel_impl, Class, ClassDecl, NSPoint, NSRect, ObjcId, Object,
    RcObjcId, Sel, BOOL, NO, YES,
};
use std::{
    cell::{OnceCell, RefCell},
    ffi::{c_char, c_void, CString},
    ptr::{addr_of, null_mut, NonNull},
};

#[link(name = "UIKit", kind = "framework")]
extern "C" {
    static UIApplicationWillResignActiveNotification: ObjcId;
    static UIApplicationDidBecomeActiveNotification: ObjcId;
}
#[link(name = "AVFAudio", kind = "framework")]
extern "C" {
    static AVAudioSessionCategoryAmbient: ObjcId;
}
#[link(name = "objc")]
extern "C" {
    fn objc_autoreleasePoolPush() -> *mut c_void;
    fn objc_autoreleasePoolPop(pool: *mut c_void);
}
type Work = extern "C" fn(*mut c_void);
#[link(name = "System")]
extern "C" {
    // The public libdispatch dispatch_get_main_queue() inline function returns
    // the address of this opaque queue. Never dereference it from Rust.
    static _dispatch_main_q: u8;
    fn dispatch_async_f(queue: *const c_void, context: *mut c_void, task: Work);
    fn dispatch_after_f(deadline: u64, queue: *const c_void, context: *mut c_void, task: Work);
    fn dispatch_time(when: u64, delta_ns: i64) -> u64;
}

// UIEdgeInsets uses four CGFloat values on every supported iOS ABI.
#[repr(C)]
struct Insets {
    top: f64,
    left: f64,
    bottom: f64,
    right: f64,
}
thread_local! {
    static CONTACTS: RefCell<Contacts> = RefCell::new(Contacts::default());
    static LIGHT: OnceCell<Option<RcObjcId>> = const { OnceCell::new() };
    static HEAVY: OnceCell<Option<RcObjcId>> = const { OnceCell::new() };
}

unsafe fn scale(view: &Object) -> Option<f64> {
    let window: ObjcId = msg_send![view, window];
    let screen: ObjcId = msg_send![window.as_ref()?, screen];
    Some(msg_send![screen.as_ref()?, scale])
}
fn update_insets(view: &Object) {
    // SAFETY: Called by our UIView subclass with a live view on the main thread.
    unsafe {
        if let Some(scale) = scale(view) {
            let area: Insets = msg_send![view, safeAreaInsets];
            pidgins_safe_area((area.top * scale) as f32, (area.bottom * scale) as f32);
        }
    }
}
extern "C" fn moved_to_window(view: &Object, _: Sel) {
    unsafe {
        let _: () = msg_send![super(view, class!(UIView)), didMoveToWindow];
    }
    update_insets(view);
}
extern "C" fn area_changed(view: &Object, _: Sel) {
    unsafe {
        let _: () = msg_send![super(view, class!(UIView)), safeAreaInsetsDidChange];
    }
    update_insets(view);
}

fn touches(view: &Object, changed: ObjcId, phase: Phase) {
    // SAFETY: UIKit keeps the changed set and UITouch objects alive throughout
    // the callback. Copy values only. Never send a UIKit pointer to the game.
    unsafe {
        let Some(scale) = scale(view) else { return };
        let enumerator: ObjcId = msg_send![changed, objectEnumerator];
        loop {
            let touch: ObjcId = msg_send![enumerator, nextObject];
            if touch.is_null() {
                break;
            }
            let id = CONTACTS.with_borrow_mut(|contacts| contacts.changed(touch as usize, phase));
            if let Some(id) = id {
                let point: NSPoint = msg_send![touch, locationInView: view];
                pidgins_touch(
                    id,
                    phase as i32,
                    (point.x * scale) as f32,
                    (point.y * scale) as f32,
                );
            }
        }
    }
}
extern "C" fn began(view: &Object, _: Sel, set: ObjcId, _: ObjcId) {
    touches(view, set, Phase::Began);
}
extern "C" fn moved(view: &Object, _: Sel, set: ObjcId, _: ObjcId) {
    touches(view, set, Phase::Moved);
}
extern "C" fn ended(view: &Object, _: Sel, set: ObjcId, _: ObjcId) {
    touches(view, set, Phase::Ended);
}
extern "C" fn cancelled(view: &Object, _: Sel, set: ObjcId, _: ObjcId) {
    touches(view, set, Phase::Cancelled);
}
fn touch_view_class() -> &'static Class {
    if let Some(class) = Class::get("PidginsTouchView") {
        return class;
    }
    let mut class = ClassDecl::new("PidginsTouchView", class!(UIView)).unwrap();
    type Layout = extern "C" fn(&Object, Sel);
    type Touch = extern "C" fn(&Object, Sel, ObjcId, ObjcId);
    // SAFETY: The selectors match UIView's void no-argument methods and
    // UIResponder's void methods taking NSSet<UITouch *> * and UIEvent *.
    unsafe {
        class.add_method(sel!(didMoveToWindow), moved_to_window as Layout);
        class.add_method(sel!(safeAreaInsetsDidChange), area_changed as Layout);
        class.add_method(sel!(touchesBegan:withEvent:), began as Touch);
        class.add_method(sel!(touchesMoved:withEvent:), moved as Touch);
        class.add_method(sel!(touchesEnded:withEvent:), ended as Touch);
        class.add_method(sel!(touchesCancelled:withEvent:), cancelled as Touch);
    }
    class.register()
}

// Miniquad 0.4.11 uses one UIApplicationDelegate, one game window and a
// UIViewController with a QuadView. Ignore system and keyboard windows.
unsafe fn game_view() -> Option<(ObjcId, ObjcId)> {
    let quad = Class::get("QuadView")?;
    let app: ObjcId = msg_send![class!(UIApplication), sharedApplication];
    let windows: ObjcId = msg_send![app, windows];
    let count: usize = msg_send![windows, count];
    for i in 0..count {
        let window: ObjcId = msg_send![windows, objectAtIndex: i];
        let controller: ObjcId = msg_send![window, rootViewController];
        if controller.is_null() {
            continue;
        }
        let view: ObjcId = msg_send![controller, viewIfLoaded];
        if !view.is_null() {
            let matches: BOOL = msg_send![view, isKindOfClass: quad];
            if matches == YES {
                return Some((controller, view));
            }
        }
    }
    None
}

unsafe fn install_touch_view() {
    let Some((_, game)) = game_view() else { return };
    let class = touch_view_class();
    // Look up the overlay each time so a replaced game window can't leave a
    // dangling pointer. Never install multiple receivers on one QuadView.
    let children: ObjcId = msg_send![game, subviews];
    let count: usize = msg_send![children, count];
    for i in 0..count {
        let child: ObjcId = msg_send![children, objectAtIndex: i];
        let existing: BOOL = msg_send![child, isKindOfClass: class];
        if existing == YES {
            update_insets(&*child);
            return;
        }
    }
    let bounds: NSRect = msg_send![game, bounds];
    let view: ObjcId = msg_send![class, alloc];
    let view: ObjcId = msg_send![view, initWithFrame: bounds];
    if view.is_null() {
        return;
    }
    let _: () = msg_send![view, setMultipleTouchEnabled: YES];
    let _: () = msg_send![view, setOpaque: NO];
    let clear: ObjcId = msg_send![class!(UIColor), clearColor];
    let _: () = msg_send![view, setBackgroundColor: clear];
    const FLEXIBLE_WIDTH_AND_HEIGHT: usize = (1 << 1) | (1 << 4);
    let _: () = msg_send![view, setAutoresizingMask: FLEXIBLE_WIDTH_AND_HEIGHT];
    let _: () = msg_send![game, addSubview: view];
    update_insets(&*view);
    let _: () = msg_send![view, release]; // addSubview: owns the remaining retain
}

// Dispatch only values. Main-queue execution keeps the modal sheet outside a
// GL draw callback. A double impulse preserves the feel of a duel collision.
enum Request {
    Light,
    Impact,
    FollowThrough,
    Score(i64),
}
pub(super) fn haptic(strong: bool) {
    enqueue(if strong {
        Request::Impact
    } else {
        Request::Light
    });
}
pub(super) fn share(score: i64) {
    enqueue(Request::Score(score));
}
fn enqueue(request: Request) {
    let delayed = matches!(request, Request::FollowThrough);
    let raw = Box::into_raw(Box::new(request)).cast();
    // SAFETY: The queue invokes run_request exactly once, taking ownership of
    // this allocation. The queue pointer is the libdispatch singleton.
    unsafe {
        let main = addr_of!(_dispatch_main_q).cast();
        if delayed {
            dispatch_after_f(dispatch_time(0, 40_000_000), main, raw, run_request);
        } else {
            dispatch_async_f(main, raw, run_request);
        }
    }
}
extern "C" fn run_request(raw: *mut c_void) {
    // SAFETY: Only libdispatch calls this with a Box<Request> on the main queue.
    unsafe {
        let request = *Box::from_raw(raw.cast::<Request>());
        let app: ObjcId = msg_send![class!(UIApplication), sharedApplication];
        let state: isize = msg_send![app, applicationState];
        if state != 0 {
            return;
        } // UIApplicationStateActive
        match request {
            Request::Light => impact(false, 0.48),
            Request::Impact => {
                impact(true, 0.68);
                enqueue(Request::FollowThrough);
            }
            Request::FollowThrough => impact(true, 1.0),
            Request::Score(score) => present_score(score),
        }
    }
}
unsafe fn impact(heavy: bool, intensity: f64) {
    let generator = if heavy { &HEAVY } else { &LIGHT };
    generator.with(|slot| {
        let Some(generator) = slot.get_or_init(|| {
            let style: isize = if heavy { 2 } else { 0 };
            let alloc: ObjcId = msg_send![class!(UIImpactFeedbackGenerator), alloc];
            let obj: ObjcId = msg_send![alloc, initWithStyle: style];
            NonNull::new(obj).map(RcObjcId::from_owned)
        }) else {
            return;
        };
        let _: () = msg_send![generator.as_id(), impactOccurredWithIntensity: intensity];
        let _: () = msg_send![generator.as_id(), prepare];
    });
}
unsafe fn present_score(score: i64) {
    let Some((host, view)) = game_view() else {
        return;
    };
    let presented: ObjcId = msg_send![host, presentedViewController];
    if !presented.is_null() {
        return;
    }
    let text = CString::new(format!(
        "PIDGINS • My best score is {score}. Can you beat it?"
    ))
    .unwrap();
    let value: ObjcId = msg_send![class!(NSString), stringWithUTF8String: text.as_ptr()];
    let items: ObjcId = msg_send![class!(NSArray), arrayWithObject: value];
    let sheet: ObjcId = msg_send![class!(UIActivityViewController), alloc];
    let sheet: ObjcId = msg_send![sheet, initWithActivityItems: items applicationActivities: nil];
    if sheet.is_null() {
        return;
    }
    let popover: ObjcId = msg_send![sheet, popoverPresentationController];
    if !popover.is_null() {
        let bounds: NSRect = msg_send![view, bounds];
        let _: () = msg_send![popover, setSourceView: view];
        let _: () = msg_send![popover, setSourceRect: bounds];
    }
    let _: () = msg_send![host, presentViewController: sheet animated: YES completion: nil];
    let _: () = msg_send![sheet, release];
}

extern "C" fn resigned(_: &Object, _: Sel, _: ObjcId) {
    CONTACTS.with_borrow_mut(Contacts::reset);
    pidgins_active(0);
}
extern "C" fn activated(_: &Object, _: Sel, _: ObjcId) {
    // SAFETY: UIKit posts the active-state notification on the main thread.
    unsafe {
        install_touch_view();
        let audio: ObjcId = msg_send![class!(AVAudioSession), sharedInstance];
        let error = null_mut::<ObjcId>();
        let _: BOOL = msg_send![audio, setCategory: AVAudioSessionCategoryAmbient error: error];
        let _: BOOL = msg_send![audio, setActive: YES error: error];
    }
    pidgins_active(1);
}

// The Xcode application target links this entry point from libpidgins.a.
// UIApplicationMain is invoked by the Rust display backend in pidgins_start.
#[unsafe(export_name = "main")]
pub extern "C" fn entry(_argc: i32, _argv: *mut *mut c_char) -> i32 {
    // SAFETY: The iOS loader calls this once on the process's main thread.
    // The observer stays alive throughout the application event loop.
    unsafe {
        let pool = objc_autoreleasePoolPush();
        let mut observer = ClassDecl::new("PidginsLifecycle", class!(NSObject)).unwrap();
        type Notification = extern "C" fn(&Object, Sel, ObjcId);
        observer.add_method(sel!(didActivate:), activated as Notification);
        observer.add_method(sel!(willResign:), resigned as Notification);
        let observer: ObjcId = msg_send![observer.register(), new];
        let center: ObjcId = msg_send![class!(NSNotificationCenter), defaultCenter];
        let _: () = msg_send![center, addObserver: observer selector: sel!(willResign:)
                             name: UIApplicationWillResignActiveNotification object: nil];
        let _: () = msg_send![center, addObserver: observer selector: sel!(didActivate:)
                             name: UIApplicationDidBecomeActiveNotification object: nil];
        crate::pidgins_start();
        let _: () = msg_send![center, removeObserver: observer];
        let _: () = msg_send![observer, release];
        objc_autoreleasePoolPop(pool);
    }
    0
}
