//! The window, and the game's picture in it. The picture is handed over as the
//! game drew it, and the system stretches it to the window: it has hardware for
//! that.
use crate::room::{Hanging, Measures, Room};
use crate::sky::{self, NIGHT};
use ndk::hardware_buffer_format::HardwareBufferFormat;
use ndk::native_window::{FrameRateCompatibility, NativeWindow};
use std::{io, slice};
use struthio::gfx::Surface;
use struthio::host::{FRAME_WIDTH, TALLEST_FRAME};

pub struct Window {
    native: NativeWindow,
    measures: Measures,
    /// Those of the last picture, if there has been one.
    margins: Option<Margins>,
}

/// What is handed over is the picture with something around it, so that the
/// whole has the shape of the window. It is measured in the game's own pixels.
#[derive(Clone, Copy)]
struct Margins {
    left: usize,
    top: usize,
    /// Of the whole.
    width: usize,
    /// Of the picture.
    rows: usize,
}

impl Window {
    pub fn new(native: NativeWindow, measures: Measures) -> Window {
        Window { native, measures, margins: None }
    }

    /// Where the picture may be, in the window's own pixels.
    pub fn room(&self) -> Room {
        self.measures.room()
    }

    /// Where the picture is, in the window's own pixels.
    pub fn hanging(&self) -> Hanging {
        let rows = self.margins.map_or(TALLEST_FRAME, |margins| margins.rows);
        self.room().hang(rows)
    }

    /// Asks the screen for so many pictures a second. It does what it can.
    pub fn ask_for(&self, pictures: u32) {
        if let Err(error) = self
            .native
            .set_frame_rate(pictures as f32, FrameRateCompatibility::Default)
        {
            eprintln!("the screen keeps its own time: {error}");
        }
    }

    pub fn show(&mut self, picture: &Surface) -> io::Result<()> {
        let margins = self.fit(picture.height())?;
        let mut buffer = self.native.lock(None)?;
        let (stride, lines) = (buffer.stride(), buffer.height());
        // SAFETY: the system says that there are so many pixels, of four bytes
        // each, and that they are ours for now.
        let pixels = unsafe {
            slice::from_raw_parts_mut(
                buffer.bits().cast::<u32>(),
                stride * lines,
            )
        };
        for (line, y) in pixels.chunks_exact_mut(stride).zip(0..) {
            margins.fill(&mut line[..margins.width], y, picture);
        }
        Ok(())
    }

    /// Makes what is handed over as large, in the game's pixels, as the window
    /// is around a picture of so many rows, if it is not that large already.
    fn fit(&mut self, rows: usize) -> io::Result<Margins> {
        if let Some(margins) = self.margins
            && margins.rows == rows
        {
            return Ok(margins);
        }
        let Hanging { x, y, scale } = self.room().hang(rows);
        let in_pixels = |length: f64| (length / scale).round() as usize;
        let (left, top) = (in_pixels(x), in_pixels(y));
        let width = in_pixels(self.measures.width).max(left + FRAME_WIDTH);
        let height = in_pixels(self.measures.height).max(top + rows);
        let format = Some(HardwareBufferFormat::R8G8B8X8_UNORM);
        self.native.set_buffers_geometry(
            width as i32,
            height as i32,
            format,
        )?;
        Ok(*self.margins.insert(Margins { left, top, width, rows }))
    }
}

impl Margins {
    /// Fills line `y` of what is handed over: the picture, or its sky above it,
    /// or night, and night on either side.
    fn fill(&self, line: &mut [u32], y: usize, picture: &Surface) {
        let (before, rest) = line.split_at_mut(self.left);
        let (within, after) = rest.split_at_mut(FRAME_WIDTH);
        before.fill(NIGHT);
        if y < self.top {
            let sky = sky::row(picture, y, self.top);
            within.iter_mut().zip(sky).for_each(|(to, from)| *to = from);
        } else if y < self.top + self.rows {
            within.copy_from_slice(picture.row(y - self.top));
        } else {
            within.fill(NIGHT);
        }
        after.fill(NIGHT);
    }
}
