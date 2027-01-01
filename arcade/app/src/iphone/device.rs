//! What the device does for the game beyond showing and sounding: a shake, a
//! word, a picture to keep.
use super::picture::Printer;
use crate::shell::Phone;
use block2::RcBlock;
use objc2::MainThreadMarker;
use objc2::rc::{Retained, Weak};
use objc2::runtime::AnyObject;
use objc2_core_foundation::{CGPoint, CGRect, CGSize};

use objc2_foundation::{
    NSArray, NSOperationQueue, NSString, NSTemporaryDirectory, NSURL,
};

use objc2_ui_kit::{
    UIAccessibilityAnnouncementNotification, UIAccessibilityPostNotification,
    UIActivityViewController, UIImage, UIImpactFeedbackGenerator,
    UIImpactFeedbackStyle, UIViewController,
};

use struthio::gfx::Surface;

pub struct Device {
    light: Retained<UIImpactFeedbackGenerator>,
    medium: Retained<UIImpactFeedbackGenerator>,
    heavy: Retained<UIImpactFeedbackGenerator>,
    controller: Weak<UIViewController>,
    main_thread: MainThreadMarker,
}

impl Device {
    pub fn new(
        controller: &UIViewController,
        main_thread: MainThreadMarker,
    ) -> Device {
        #[allow(deprecated)] // What replaces it is only there from iOS 17.5 on.
        let tap = |style| {
            UIImpactFeedbackGenerator::initWithStyle(main_thread.alloc(), style)
        };
        Device {
            light: tap(UIImpactFeedbackStyle::Light),
            medium: tap(UIImpactFeedbackStyle::Medium),
            heavy: tap(UIImpactFeedbackStyle::Heavy),
            controller: Weak::new(controller),
            main_thread,
        }
    }

    /// Writes the picture to a file, for the player to do with as they like.
    fn file_of(name: &str, picture: &Surface) -> Option<Retained<NSURL>> {
        let png =
            UIImage::imageWithCGImage(&*Printer::new().print(picture, 0)?)
                .png_representation()?;
        let file = NSTemporaryDirectory().to_string() + name;
        let file = NSURL::fileURLWithPath(&NSString::from_str(&file));
        png.writeToURL_atomically(&file, true).then_some(file)
    }
}

impl Phone for Device {
    /// An iPhone taps rather than buzzes: what is to last longer is a harder
    /// tap.
    fn buzz(&self, ms: u16) {
        let tap = match ms {
            0..=10 => &self.light,
            11..=30 => &self.medium,
            _ => &self.heavy,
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
        let (Some(controller), Some(file)) =
            (self.controller.load(), Device::file_of(name, picture))
        else {
            return;
        };
        let things =
            NSArray::from_retained_slice(&[Retained::<AnyObject>::from(file)]);
        // SAFETY: a file is one of the things that can be shared.
        let sheet = unsafe {
            UIActivityViewController::initWithActivityItems_applicationActivities(
                self.main_thread.alloc(),
                &things,
                None,
            )
        };
        // On an iPad the sheet is a bubble, and has to point at something.
        if let (Some(bubble), Some(view)) =
            (sheet.popoverPresentationController(), controller.view())
        {
            let CGSize { width, height } = view.bounds().size;
            bubble.setSourceView(Some(&view));
            bubble.setSourceRect(CGRect::new(
                CGPoint::new(width / 2.0, height * 0.8),
                CGSize::new(1.0, 1.0),
            ));
        }
        let show = RcBlock::new(move || {
            controller
                .presentViewController_animated_completion(&sheet, true, None)
        });
        // The game is in the middle of a frame. The sheet comes after it.
        // SAFETY: the block runs on the main thread, where it was made.
        unsafe { NSOperationQueue::mainQueue().addOperationWithBlock(&show) };
    }

    /// An app does not leave an iPhone's screen by itself.
    fn leave(&self) {}
}
