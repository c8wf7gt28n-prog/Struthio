//! The view the game is played on: fingers and keys go in, and with every beat
//! of the screen a picture comes out.
use super::device::Device;
use super::keys;
use super::pads::Pads;
use super::picture::Printer;
use crate::pace::{self, Pace};
use crate::room::{Place, Room};
use crate::shell::Shell;
use crate::sky::NIGHT;
use crate::speaker::Speaker;
use objc2::rc::Retained;
use objc2::runtime::NSObject;

use objc2::{
    DefinedClass, MainThreadMarker, MainThreadOnly, define_class, msg_send, sel,
};

use objc2_avf_audio::{AVAudioSession, AVAudioSessionCategoryAmbient};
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

use std::cell::{OnceCell, RefCell};
use std::path::PathBuf;
use std::time::Instant;
use struthio::host::{FRAME_WIDTH, Phase, Signal, TALLEST_FRAME, Tool};

/// The game, and what it is played with.
struct Play {
    shell: Shell<Device>,
    speaker: Speaker,
    pads: Pads,
    printer: Printer,
    pace: Pace,
    /// Rows in the game's last picture.
    rows: usize,
}

pub struct Parts {
    play: RefCell<Play>,
    /// The view that shows the picture, as large as fits and no larger.
    canvas: Retained<UIView>,
    beat: OnceCell<Retained<CADisplayLink>>,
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
        fn turn(&self, beat: &CADisplayLink) {
            let began = Instant::now();
            let mut play = self.ivars().play.borrow_mut();
            let Play { shell, speaker, pads, printer, pace, rows } = &mut *play;
            speaker.tend();
            pads.ask(|signal| shell.tell(signal));
            shell.turn(beat.targetTimestamp() * 1000.0, |frame| {
                *rows = frame.picture.height();
                let place = self.room().place(*rows);
                let above = place.rows_above();
                printer.show(frame.picture, above, &self.ivars().canvas);
                self.hang(place, above, *rows);
            });
            if let Some(slower) = pace.after(began.elapsed()) {
                beat.setPreferredFrameRateRange(at_most(slower));
            }
        }

        #[unsafe(method(layoutSubviews))]
        fn is_laid_out(&self) {
            // SAFETY: that is what an override of this method begins with.
            let () = unsafe { msg_send![super(self), layoutSubviews] };
            self.ivars().play.borrow_mut().shell.tell(self.room().signal());
        }

        #[unsafe(method(safeAreaInsetsDidChange))]
        fn edges_have_moved(&self) {
            self.setNeedsLayout();
        }

        #[unsafe(method(touchesBegan:withEvent:))]
        fn fingers_down(&self, fingers: &NSSet<UITouch>, _event: Option<&UIEvent>) {
            self.tell_the_fingers(fingers, Phase::Down);
        }

        #[unsafe(method(touchesMoved:withEvent:))]
        fn fingers_move(&self, fingers: &NSSet<UITouch>, _event: Option<&UIEvent>) {
            self.tell_the_fingers(fingers, Phase::Move);
        }

        #[unsafe(method(touchesEnded:withEvent:))]
        fn fingers_up(&self, fingers: &NSSet<UITouch>, _event: Option<&UIEvent>) {
            self.tell_the_fingers(fingers, Phase::Up);
        }

        #[unsafe(method(touchesCancelled:withEvent:))]
        fn fingers_taken_away(&self, fingers: &NSSet<UITouch>, _event: Option<&UIEvent>) {
            self.tell_the_fingers(fingers, Phase::Cancel);
        }

        /// Keys are only heard by the view that is asked first.
        #[unsafe(method(canBecomeFirstResponder))]
        fn hears_keys(&self) -> bool {
            true
        }

        #[unsafe(method(pressesBegan:withEvent:))]
        fn keys_down(&self, presses: &NSSet<UIPress>, event: Option<&UIPressesEvent>) {
            if !self.tell_the_keys(presses, true) {
                // SAFETY: iOS has a use for the keys that the game has none
                // for.
                let () = unsafe { msg_send![super(self), pressesBegan: presses, withEvent: event] };
            }
        }

        #[unsafe(method(pressesEnded:withEvent:))]
        fn keys_up(&self, presses: &NSSet<UIPress>, event: Option<&UIPressesEvent>) {
            if !self.tell_the_keys(presses, false) {
                // SAFETY: as above.
                let () = unsafe { msg_send![super(self), pressesEnded: presses, withEvent: event] };
            }
        }

        #[unsafe(method(pressesCancelled:withEvent:))]
        fn keys_taken_away(&self, presses: &NSSet<UIPress>, event: Option<&UIPressesEvent>) {
            if !self.tell_the_keys(presses, false) {
                // SAFETY: as above.
                let () = unsafe { msg_send![super(self), pressesCancelled: presses, withEvent: event] };
            }
        }
    }
);

impl Stage {
    pub fn new(
        controller: &UIViewController,
        main_thread: MainThreadMarker,
    ) -> Retained<Stage> {
        // The game's sounds go with the player's own music, and are silent when
        // the phone is. SAFETY: the session is there as long as the app is.
        if let Some(ambient) = unsafe { AVAudioSessionCategoryAmbient }
            && let Err(error) = unsafe {
                AVAudioSession::sharedInstance().setCategory_error(ambient)
            }
        {
            eprintln!("the sound is not mixed with others: {error}");
        }

        let calm = UIAccessibilityIsReduceMotionEnabled();
        let (shell, mixer) =
            Shell::open(&saves(), calm, Device::new(controller, main_thread));
        let play = Play {
            shell,
            speaker: Speaker::new(mixer),
            pads: Pads::default(),
            printer: Printer::new(),
            pace: Pace::default(),
            rows: TALLEST_FRAME,
        };
        let canvas = UIView::new(main_thread);
        canvas.setUserInteractionEnabled(false);
        let parts =
            Parts { play: RefCell::new(play), canvas, beat: OnceCell::new() };

        // SAFETY: that is how a view is made.
        let stage: Retained<Stage> = unsafe {
            msg_send![super(Stage::alloc(main_thread).set_ivars(parts)), init]
        };
        let [red, green, blue, alpha] =
            NIGHT.to_le_bytes().map(|part| f64::from(part) / 255.0);
        stage.setBackgroundColor(Some(
            &UIColor::colorWithRed_green_blue_alpha(red, green, blue, alpha),
        ));
        stage.setMultipleTouchEnabled(true);
        stage.addSubview(&stage.ivars().canvas);

        // For players who hear the screen read: this view reads itself out, and
        // wants every touch.
        stage.setIsAccessibilityElement(true, main_thread);
        stage.setAccessibilityLabel(
            Some(&NSString::from_str("STRUTHIO")),
            main_thread,
        );
        // SAFETY: a constant of the system.
        stage.setAccessibilityTraits(
            unsafe { UIAccessibilityTraitAllowsDirectInteraction },
            main_thread,
        );

        // SAFETY: the class has a method of this name, for just this.
        let beat = unsafe {
            CADisplayLink::displayLinkWithTarget_selector(&stage, sel!(turn:))
        };
        beat.setPreferredFrameRateRange(at_most(pace::FULL));
        // SAFETY: the main run loop is the one that a view lives by.
        unsafe {
            beat.addToRunLoop_forMode(
                &NSRunLoop::mainRunLoop(),
                NSRunLoopCommonModes,
            )
        };
        let _ = stage.ivars().beat.set(beat);
        stage
    }

    /// The game can be seen: it is drawn.
    pub fn draw(&self) {
        self.keep_time(true);
    }

    /// The player is there.
    pub fn look_back(&self) {
        // SAFETY: the session is there as long as the app is.
        let session = unsafe { AVAudioSession::sharedInstance() };
        // SAFETY: as above.
        if let Err(error) = unsafe { session.setActive_error(true) } {
            eprintln!("the phone keeps the sound to itself: {error}");
        }
        let mut play = self.ivars().play.borrow_mut();
        // SAFETY: as above.
        play.shell
            .give_way(unsafe { session.secondaryAudioShouldBeSilencedHint() });
        play.shell.look_back();
        play.speaker.turn_on();
    }

    /// The player is looking elsewhere: a call, a message, another app.
    pub fn look_away(&self) {
        let mut play = self.ivars().play.borrow_mut();
        play.shell.look_away();
        play.speaker.turn_off();
    }

    /// The game cannot be seen: it is not drawn.
    pub fn rest(&self) {
        self.keep_time(false);
    }

    /// The game is over for good. (Its beat holds on to it until it is told not
    /// to.)
    pub fn strike(&self) {
        if let Some(beat) = self.ivars().beat.get() {
            beat.invalidate();
        }
    }

    fn keep_time(&self, on: bool) {
        if let Some(beat) = self.ivars().beat.get() {
            beat.setPaused(!on);
        }
    }

    /// Where the picture may be: everywhere but under the camera. At the foot
    /// it goes to the edge.
    fn room(&self) -> Room {
        let CGSize { width, height } = self.bounds().size;
        let edges = self.safeAreaInsets();
        Room {
            x: edges.left,
            y: edges.top,
            width: width - edges.left - edges.right,
            height: height - edges.top,
        }
    }

    /// Puts the picture, which has so many rows and so many more of sky `above`
    /// it, in its place.
    fn hang(&self, place: Place, above: usize, rows: usize) {
        let [above, rows] =
            [above, above + rows].map(|rows| rows as f64 * place.scale);
        let size = CGSize::new(FRAME_WIDTH as f64 * place.scale, rows);
        self.ivars().canvas.setFrame(CGRect::new(
            CGPoint::new(place.x, place.y - above),
            size,
        ));
    }

    fn tell_the_fingers(&self, fingers: &NSSet<UITouch>, phase: Phase) {
        let mut play = self.ivars().play.borrow_mut();
        let place = self.room().place(play.rows);
        for finger in fingers {
            let CGPoint { x, y } = finger.locationInView(Some(self));
            let (x, y) = place.on_picture(x, y);
            play.shell.tell(Signal::Pointer {
                // A touch is one object from the first to the last, and objects
                // lie sixteen bytes apart.
                id: (Retained::as_ptr(&finger).addr() >> 4) as u32,
                phase,
                tool: if finger.r#type() == UITouchType::Pencil {
                    Tool::Pen
                } else {
                    Tool::Finger
                },
                x,
                y,
            });
        }
    }

    /// Whether any of them was one of the game's.
    fn tell_the_keys(&self, presses: &NSSet<UIPress>, down: bool) -> bool {
        let mut any = false;
        for code in presses
            .iter()
            .filter_map(|press| keys::name_of(press.key(self.mtm())?.keyCode()))
        {
            any = true;
            let key =
                Signal::Key { code: code.to_string(), down, repeat: false };
            self.ivars().play.borrow_mut().shell.tell(key);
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
