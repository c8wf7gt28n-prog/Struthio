//! The game's picture, in a form that the screen takes.
use crate::sky;
use objc2::runtime::AnyObject;
use objc2_core_foundation::CFRetained;
use objc2_core_graphics::{
    CGBitmapInfo, CGColorRenderingIntent, CGColorSpace, CGDataProvider,
    CGImage, CGImageAlphaInfo, CGImageByteOrderInfo, kCGColorSpaceSRGB,
};
use objc2_ui_kit::UIView;
use std::ffi::c_void;
use std::ptr::{self, NonNull};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};
use struthio::gfx::Surface;

/// Sheets that wait to be used again. More are never wanted at once.
const SPARE_SHEETS: usize = 3;

/// Makes the game's pictures into the system's. The system goes on reading one
/// for a while after the next has been shown: when it is done, its paper comes
/// back to be used again.
pub struct Printer {
    colours: Option<CFRetained<CGColorSpace>>,
    spares: Receiver<Vec<u32>>,
    give_back: SyncSender<Vec<u32>>,
}

/// A picture that the system is reading.
struct Print {
    pixels: Vec<u32>,
    give_back: SyncSender<Vec<u32>>,
}

impl Printer {
    pub fn new() -> Printer {
        // SAFETY: a constant of the system.
        let srgb = unsafe { kCGColorSpaceSRGB };
        let (give_back, spares) = sync_channel(SPARE_SHEETS);
        Printer {
            colours: CGColorSpace::with_name(Some(srgb)),
            spares,
            give_back,
        }
    }

    /// Shows a picture in a view, and so many rows of sky above it, as large as
    /// the view is. The system does the stretching.
    pub fn show(&self, picture: &Surface, above: usize, view: &UIView) {
        let image = self.print(picture, above);
        let contents: Option<&AnyObject> = image.as_deref().map(AsRef::as_ref);
        // SAFETY: an image is what the contents of a layer can be.
        unsafe { view.layer().setContents(contents) };
    }

    pub fn print(
        &self,
        picture: &Surface,
        above: usize,
    ) -> Option<CFRetained<CGImage>> {
        let mut pixels = self.spares.try_recv().unwrap_or_default();
        pixels.clear();
        for row in 0..above {
            let sky = sky::row(picture, row, above);
            pixels.extend(sky.map(as_the_screen_has_it));
        }
        pixels
            .extend(picture.pixels().iter().copied().map(as_the_screen_has_it));
        self.image(pixels, picture.width())
    }

    /// Hands the pixels to the system, as an image that is so many wide.
    fn image(
        &self,
        pixels: Vec<u32>,
        width: usize,
    ) -> Option<CFRetained<CGImage>> {
        let height = pixels.len() / width;
        let give_back = self.give_back.clone();
        let print = Box::new(Print { pixels, give_back });
        let start = print.pixels.as_ptr().cast::<c_void>();
        let bytes = size_of_val(print.pixels.as_slice());
        // SAFETY: the pixels stay where they are, and as they are, until the
        // system calls `has_been_read` with the box.
        let provider = unsafe {
            CGDataProvider::with_data(
                Box::into_raw(print).cast(),
                start,
                bytes,
                Some(has_been_read),
            )
        };
        let blue_first = CGBitmapInfo(
            CGImageByteOrderInfo::Order32Little.0
                | CGImageAlphaInfo::NoneSkipFirst.0,
        );
        let smoothly = true;
        // SAFETY: there are as many bytes as this says, and no table of colours
        // to decode.
        unsafe {
            CGImage::new(
                width,
                height,
                u8::BITS as usize,
                u32::BITS as usize,
                width * size_of::<u32>(),
                self.colours.as_deref(),
                blue_first,
                provider.as_deref(),
                ptr::null(),
                smoothly,
                CGColorRenderingIntent::RenderingIntentDefault,
            )
        }
    }
}

/// The system has read a print for the last time. It may say so on any thread.
unsafe extern "C-unwind" fn has_been_read(
    print: *mut c_void,
    _start: NonNull<c_void>,
    _bytes: usize,
) {
    // SAFETY: `print` is the box that `image` handed over, and the system hands
    // it back once.
    let Print { pixels, give_back } =
        *unsafe { Box::from_raw(print.cast::<Print>()) };
    // Where enough paper waits, or nobody prints any more, this is thrown away.
    let _ = give_back.try_send(pixels);
}

/// The game keeps a pixel as red, green, blue, alpha; the screen of a phone
/// wants blue first.
fn as_the_screen_has_it(pixel: u32) -> u32 {
    let [red, green, blue, alpha] = pixel.to_le_bytes();
    u32::from_le_bytes([blue, green, red, alpha])
}
