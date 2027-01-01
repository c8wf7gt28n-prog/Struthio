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
use std::sync::{Arc, Mutex, PoisonError};
use struthio::gfx::Surface;

/// Sheets that wait to be used again. More are never wanted at once.
const SPARE_SHEETS: usize = 3;

/// Paper for pictures: the system goes on reading one for a while after the
/// next has been shown.
type Spares = Mutex<Vec<Vec<u32>>>;

/// Makes the game's pictures into the system's.
pub struct Printer {
    colours: Option<CFRetained<CGColorSpace>>,
    spares: Arc<Spares>,
}

impl Printer {
    pub fn new() -> Printer {
        // SAFETY: a constant of the system.
        let srgb = unsafe { kCGColorSpaceSRGB };
        Printer {
            colours: CGColorSpace::with_name(Some(srgb)),
            spares: Arc::default(),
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
        let mut sheet = lock(&self.spares).pop().unwrap_or_default();
        sheet.clear();
        (0..above).for_each(|row| {
            sheet
                .extend(sky::row(picture, row, above).map(as_the_screen_has_it))
        });
        sheet.extend(
            picture.pixels().iter().map(|pixel| as_the_screen_has_it(*pixel)),
        );
        let sheet =
            Box::new(Sheet { pixels: sheet, spares: self.spares.clone() });
        let (pixels, bytes) = (
            sheet.pixels.as_ptr().cast::<c_void>(),
            size_of_val(sheet.pixels.as_slice()),
        );
        // SAFETY: the pixels stay where they are, and as they are, until the
        // system calls `give_back` with the box.
        let provider = unsafe {
            CGDataProvider::with_data(
                Box::into_raw(sheet).cast(),
                pixels,
                bytes,
                Some(give_back),
            )
        };
        // SAFETY: there are as many bytes as this says, and no table of colours
        // to decode.
        unsafe {
            CGImage::new(
                picture.width(),
                above + picture.height(),
                8,
                32,
                picture.width() * 4,
                self.colours.as_deref(),
                CGBitmapInfo(
                    CGImageByteOrderInfo::Order32Little.0
                        | CGImageAlphaInfo::NoneSkipFirst.0,
                ),
                provider.as_deref(),
                ptr::null(),
                true,
                CGColorRenderingIntent::RenderingIntentDefault,
            )
        }
    }
}

/// A picture that the system is reading.
struct Sheet {
    pixels: Vec<u32>,
    spares: Arc<Spares>,
}

/// The system has read a sheet for the last time. It may say so on any thread.
unsafe extern "C-unwind" fn give_back(
    sheet: *mut c_void,
    _pixels: NonNull<c_void>,
    _bytes: usize,
) {
    // SAFETY: `sheet` is the box that `print` handed over, and the system hands
    // it back once.
    let Sheet { pixels, spares } =
        *unsafe { Box::from_raw(sheet.cast::<Sheet>()) };
    let mut spares = lock(&spares);
    if spares.len() < SPARE_SHEETS {
        spares.push(pixels);
    }
}

fn lock(spares: &Spares) -> std::sync::MutexGuard<'_, Vec<Vec<u32>>> {
    spares.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The game keeps a pixel as red, green, blue, alpha; the screen of a phone
/// wants blue first.
fn as_the_screen_has_it(pixel: u32) -> u32 {
    (pixel & 0xFF00_FF00) | (pixel & 0xFF) << 16 | (pixel >> 16 & 0xFF)
}
