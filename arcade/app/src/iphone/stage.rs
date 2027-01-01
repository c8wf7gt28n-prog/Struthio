//! The view the game is played on: fingers and keys go in, and with every beat
//! of the screen a picture comes out.
use super::handset::Handset;
use super::keys;
use super::printer::Printer;
use super::session::Session;
use crate::pace;
use crate::play::Play;
use crate::room::{Measures, Room};
use crate::sky::NIGHT;
use objc2::rc::Retained;
use objc2::runtime::NSObject;
use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel,
};
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{
    NSHomeDirectory, NSRunLoop, NSRunLoopCommonModes, NSSet, NSString,
};
use objc2_quartz_core::{CADisplayLink, CAFrameRateRange};
use objc2_ui_kit::{
    NSObjectUIAccessibility, UIAccessibilityIsReduceMotionEnabled,
    UIAccessibilityTraitAllowsDirectInteraction, UIColor, UIEvent, UIPress,
    UIPressesEvent, UIResponder, UITouch, UITouchType, UIView,
    UIViewController,
};
use std::cell::{Cell, OnceCell, RefCell};
use std::path::PathBuf;
use struthio::gfx::Surface;
use struthio::host::{FRAME_WIDTH, Phase, Signal, TALLEST_FRAME, Tool};

pub struct Parts {
    play: RefCell<Play<Handset>>,
    printer: Printer,
    /// The view that shows the picture, as large as fits and no larger.
    canvas: Retained<UIView>,
    /// Rows in the game's last picture.
    rows: Cell<usize>,
    metronome: OnceCell<Retained<CADisplayLink>>,
}

define_class!(
    // SAFETY: the methods below are there to be overridden, and this class has
    // no `Drop`.
    #[unsafe(super(UIView, UIResponder, NSObject))]
    #[thread_kind = MainThreadOnly]
    #[name = "StruthioStage"]
    #[ivars = Parts]
    pub struct Stage;

    impl Stage {
        /// Called with every beat of the screen.
        #[unsafe(method(turn:))]
        fn turn(&self, metronome: &CADisplayLink) {
            let now_ms = metronome.targetTimestamp() * 1000.0;
            let mut play = self.ivars().play.borrow_mut();
            let slower = play.turn(now_ms, |frame| self.show(frame.picture));
            if let Some(slower) = slower {
                metronome.setPreferredFrameRateRange(at_most(slower));
            }
        }

        #[unsafe(method(layoutSubviews))]
        fn is_laid_out(&self) {
            // SAFETY: that is what an override of this method begins with.
            let () = unsafe { msg_send![super(self), layoutSubviews] };
            self.tell(self.room().signal());
        }

        #[unsafe(method(safeAreaInsetsDidChange))]
        fn edges_have_moved(&self) {
            self.setNeedsLayout();
        }

        #[unsafe(method(touchesBegan:withEvent:))]
        fn fingers_down(
            &self,
            fingers: &NSSet<UITouch>,
            _event: Option<&UIEvent>,
        ) {
            self.tell_the_fingers(fingers, Phase::Down);
        }

        #[unsafe(method(touchesMoved:withEvent:))]
        fn fingers_move(
            &self,
            fingers: &NSSet<UITouch>,
            _event: Option<&UIEvent>,
        ) {
            self.tell_the_fingers(fingers, Phase::Move);
        }

        #[unsafe(method(touchesEnded:withEvent:))]
        fn fingers_up(
            &self,
            fingers: &NSSet<UITouch>,
            _event: Option<&UIEvent>,
        ) {
            self.tell_the_fingers(fingers, Phase::Up);
        }

        #[unsafe(method(touchesCancelled:withEvent:))]
        fn fingers_taken_away(
            &self,
            fingers: &NSSet<UITouch>,
            _event: Option<&UIEvent>,
        ) {
            self.tell_the_fingers(fingers, Phase::Cancel);
        }

        /// Keys are only heard by the view that is asked first.
        #[unsafe(method(canBecomeFirstResponder))]
        fn hears_keys(&self) -> bool {
            true
        }

        #[unsafe(method(pressesBegan:withEvent:))]
        fn keys_down(
            &self,
            keys: &NSSet<UIPress>,
            event: Option<&UIPressesEvent>,
        ) {
            if !self.tell_the_keys(keys, true) {
                // SAFETY: iOS has a use for the keys that the game has none
                // for.
                let () = unsafe {
                    msg_send![super(self), pressesBegan: keys, withEvent: event]
                };
            }
        }

        #[unsafe(method(pressesEnded:withEvent:))]
        fn keys_up(
            &self,
            keys: &NSSet<UIPress>,
            event: Option<&UIPressesEvent>,
        ) {
            if !self.tell_the_keys(keys, false) {
                // SAFETY: as above.
                let () = unsafe {
                    msg_send![super(self), pressesEnded: keys, withEvent: event]
                };
            }
        }

        #[unsafe(method(pressesCancelled:withEvent:))]
        fn keys_taken_away(
            &self,
            keys: &NSSet<UIPress>,
            event: Option<&UIPressesEvent>,
        ) {
            if !self.tell_the_keys(keys, false) {
                // SAFETY: as above.
                let () = unsafe {
                    msg_send![
                        super(self),
                        pressesCancelled: keys,
                        withEvent: event
                    ]
                };
            }
        }
    }
);

impl Stage {
    pub fn new(
        controller: &UIViewController,
        main_thread: MainThreadMarker,
    ) -> Retained<Stage> {
        Session::of_this_app().mix_with_others();
        let calm = UIAccessibilityIsReduceMotionEnabled();
        let play =
            Play::open(&saves(), calm, Handset::new(controller, main_thread));
        let printer = Printer::new();
        let canvas = UIView::new(main_thread);
        canvas.setUserInteractionEnabled(false);
        let parts = Parts {
            play: RefCell::new(play),
            printer,
            canvas,
            rows: Cell::new(TALLEST_FRAME),
            metronome: OnceCell::new(),
        };
        // SAFETY: that is how a view is made.
        let stage: Retained<Stage> = unsafe {
            msg_send![super(Stage::alloc(main_thread).set_ivars(parts)), init]
        };
        stage.furnish();
        stage.introduce_itself(main_thread);
        stage.start_the_metronome();
        stage
    }

    /// Night behind the picture, and every finger counts.
    fn furnish(&self) {
        let [red, green, blue, alpha] =
            NIGHT.to_le_bytes().map(|part| f64::from(part) / 255.0);
        self.setBackgroundColor(Some(&UIColor::colorWithRed_green_blue_alpha(
            red, green, blue, alpha,
        )));
        self.setMultipleTouchEnabled(true);
        self.addSubview(&self.ivars().canvas);
    }

    /// For players who hear the screen read: this view reads itself out, and
    /// wants every touch.
    fn introduce_itself(&self, main_thread: MainThreadMarker) {
        self.setIsAccessibilityElement(true, main_thread);
        self.setAccessibilityLabel(
            Some(&NSString::from_str("STRUTHIO")),
            main_thread,
        );
        // SAFETY: a constant of the system.
        let every_touch =
            unsafe { UIAccessibilityTraitAllowsDirectInteraction };
        self.setAccessibilityTraits(every_touch, main_thread);
    }

    fn start_the_metronome(&self) {
        // SAFETY: the class has a method of this name, for just this.
        let metronome = unsafe {
            CADisplayLink::displayLinkWithTarget_selector(self, sel!(turn:))
        };
        metronome.setPreferredFrameRateRange(at_most(pace::FULL));
        // SAFETY: the main run loop is the one that a view lives by.
        unsafe {
            metronome.addToRunLoop_forMode(
                &NSRunLoop::mainRunLoop(),
                NSRunLoopCommonModes,
            )
        };
        let _ = self.ivars().metronome.set(metronome);
    }

    /// The game can be seen: it is drawn.
    pub fn draw(&self) {
        self.keep_time(true);
    }

    /// The player is there.
    pub fn look_back(&self) {
        let session = Session::of_this_app();
        session.begin();
        let mut play = self.ivars().play.borrow_mut();
        play.give_way(session.hears_music());
        play.look_back();
    }

    /// The player is looking elsewhere: a call, a message, another app.
    pub fn look_away(&self) {
        self.ivars().play.borrow_mut().look_away();
    }

    /// The game cannot be seen: it is not drawn.
    pub fn rest(&self) {
        self.keep_time(false);
    }

    fn keep_time(&self, on: bool) {
        if let Some(metronome) = self.ivars().metronome.get() {
            metronome.setPaused(!on);
        }
    }

    /// The game is over for good. (Its metronome holds on to it until it is
    /// told not to.)
    pub fn strike(&self) {
        if let Some(metronome) = self.ivars().metronome.get() {
            metronome.invalidate();
        }
    }

    /// Where the picture may be, in the points that iOS measures in.
    fn room(&self) -> Room {
        let CGSize { width, height } = self.bounds().size;
        let edges = self.safeAreaInsets();
        let (left, top, right) = (edges.left, edges.top, edges.right);
        Measures { width, height, left, top, right }.room()
    }

    /// Shows the picture in its place, and its sky above it.
    fn show(&self, picture: &Surface) {
        let Parts { printer, canvas, rows, .. } = self.ivars();
        rows.set(picture.height());
        let hanging = self.room().hang(picture.height());
        let above = hanging.rows_above();
        printer.show(picture, above, canvas);
        let in_points = |pixels: usize| pixels as f64 * hanging.scale;
        canvas.setFrame(CGRect::new(
            CGPoint::new(hanging.x, hanging.y - in_points(above)),
            CGSize::new(
                in_points(FRAME_WIDTH),
                in_points(above + picture.height()),
            ),
        ));
    }

    fn tell(&self, signal: Signal) {
        self.ivars().play.borrow_mut().tell(signal);
    }

    fn tell_the_fingers(&self, fingers: &NSSet<UITouch>, phase: Phase) {
        let hanging = self.room().hang(self.ivars().rows.get());
        for finger in fingers {
            let CGPoint { x, y } = finger.locationInView(Some(self));
            let (x, y) = hanging.on_picture(x, y);
            let tool = match finger.r#type() {
                UITouchType::Pencil => Tool::Pen,
                _ => Tool::Finger,
            };
            // A touch is one object from the first to the last, and objects lie
            // sixteen bytes apart.
            let id = (Retained::as_ptr(&finger).addr() >> 4) as u32;
            self.tell(Signal::Pointer { id, phase, tool, x, y });
        }
    }

    /// Whether any of them was one of the game's.
    fn tell_the_keys(&self, presses: &NSSet<UIPress>, down: bool) -> bool {
        let mut any = false;
        for signal in presses
            .iter()
            .filter_map(|press| keys::press(&*press.key(self.mtm())?, down))
        {
            any = true;
            self.tell(signal);
        }
        any
    }
}

/// As often as the screen likes, but no more often than this.
fn at_most(pictures: u32) -> CAFrameRateRange {
    CAFrameRateRange::new(pace::EASY as f32, pictures as f32, pictures as f32)
}

/// Where iOS wants an app to keep what the player never sees as files.
fn saves() -> PathBuf {
    PathBuf::from(NSHomeDirectory().to_string())
        .join("Library/Application Support/STRUTHIO")
}
