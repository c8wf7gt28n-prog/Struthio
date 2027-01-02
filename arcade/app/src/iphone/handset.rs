//! The phone, or an iPad: what it does for the game beyond showing and
//! sounding.
use super::gamepads::Gamepads;
use super::printer::Printer;
use crate::host::{LICENCES, Phone, Shake, file_name};
use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2::rc::{Retained, Weak};
use objc2::runtime::AnyObject;
use objc2_core_foundation::{CGPoint, CGRect, CGSize};
use objc2_foundation::{
    NSArray, NSData, NSOperationQueue, NSString, NSTemporaryDirectory, NSURL,
};
use objc2_ui_kit::{
    UIAccessibilityAnnouncementNotification, UIAccessibilityPostNotification,
    UIActivityViewController, UIImage, UIImpactFeedbackGenerator,
    UIImpactFeedbackStyle, UIViewController,
};
use struthio::gfx::Surface;
use struthio::host::{Extra, Signal};

pub struct Handset {
    light: Retained<UIImpactFeedbackGenerator>,
    medium: Retained<UIImpactFeedbackGenerator>,
    heavy: Retained<UIImpactFeedbackGenerator>,
    gamepads: Gamepads,
    controller: Weak<UIViewController>,
    main_thread: MainThreadMarker,
}

impl Handset {
    pub fn new(
        controller: &UIViewController,
        main_thread: MainThreadMarker,
    ) -> Handset {
        #[allow(deprecated)] // What replaces it is only there from iOS 17.5 on.
        let tap = |style| {
            UIImpactFeedbackGenerator::initWithStyle(main_thread.alloc(), style)
        };
        Handset {
            light: tap(UIImpactFeedbackStyle::Light),
            medium: tap(UIImpactFeedbackStyle::Medium),
            heavy: tap(UIImpactFeedbackStyle::Heavy),
            gamepads: Gamepads::default(),
            controller: Weak::new(controller),
            main_thread,
        }
    }

    /// Shows the sheet by which iOS has the player keep a file of this name,
    /// or send it, or open it.
    fn give(&self, name: &str, contents: &NSData) {
        let (Some(controller), Some(file)) =
            (self.controller.load(), file_of(name, contents))
        else {
            return;
        };
        let sheet = sheet_for(file, self.main_thread);
        point_at_the_choices(&sheet, &controller);
        let show = RcBlock::new(move || {
            controller
                .presentViewController_animated_completion(&sheet, true, None)
        });
        // The game is in the middle of a frame. The sheet comes after it.
        // SAFETY: the block runs on the main thread, where it was made.
        unsafe { NSOperationQueue::mainQueue().addOperationWithBlock(&show) };
    }
}

impl Phone for Handset {
    fn gamepads(&mut self) -> Vec<Signal> {
        self.gamepads.ask()
    }

    /// An iPhone taps rather than buzzes: what is to last longer is a harder
    /// tap.
    fn shake(&self, shake: Shake) {
        let tap = match shake {
            Shake::Light => &self.light,
            Shake::Firm => &self.medium,
            Shake::Long { .. } => &self.heavy,
        };
        tap.impactOccurred();
        tap.prepare();
    }

    fn announce(&self, words: &str) {
        // SAFETY: an announcement is made of words.
        unsafe {
            UIAccessibilityPostNotification(
                UIAccessibilityAnnouncementNotification,
                Some(&NSString::from_str(words)),
            );
        }
    }

    fn offer(&self, name: &str, picture: &Surface) {
        if let Some(png) = png_of(picture) {
            self.give(name, &png);
        }
    }

    /// This app has nothing but the licences.
    fn hand_over(&self, extra: Extra) {
        let words = NSData::with_bytes(LICENCES.as_bytes());
        self.give(file_name(extra), &words);
    }

    /// An app does not leave an iPhone's screen by itself.
    fn leave(&self) {}
}

fn png_of(picture: &Surface) -> Option<Retained<NSData>> {
    let image = Printer::new().print(picture, 0)?;
    UIImage::imageWithCGImage(&image).png_representation()
}

/// A file of this name with these contents, for the player to do with as they
/// like.
fn file_of(name: &str, contents: &NSData) -> Option<Retained<NSURL>> {
    let path = NSTemporaryDirectory().to_string() + name;
    let file = NSURL::fileURLWithPath(&NSString::from_str(&path));
    contents.writeToURL_atomically(&file, true).then_some(file)
}

fn sheet_for(
    file: Retained<NSURL>,
    main_thread: MainThreadMarker,
) -> Retained<UIActivityViewController> {
    let things =
        NSArray::from_retained_slice(&[Retained::<AnyObject>::from(file)]);
    // SAFETY: a file is one of the things that can be shared.
    unsafe {
        UIActivityViewController::initWithActivityItems_applicationActivities(
            main_thread.alloc(),
            &things,
            None,
        )
    }
}

/// On an iPad the sheet is a bubble, and has to point at something: at the
/// lower part of the picture, where the game has its choices.
fn point_at_the_choices(
    sheet: &UIActivityViewController,
    controller: &UIViewController,
) {
    let (Some(bubble), Some(view)) =
        (sheet.popoverPresentationController(), controller.view())
    else {
        return;
    };
    let CGSize { width, height } = view.bounds().size;
    bubble.setSourceView(Some(&view));
    bubble.setSourceRect(CGRect::new(
        CGPoint::new(width / 2.0, height * 0.8),
        CGSize::new(1.0, 1.0),
    ));
}
