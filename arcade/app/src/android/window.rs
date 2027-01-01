//! The window, and the game's picture in it. The picture is handed over as the
//! game drew it, and the system stretches it to the window: it has hardware for
//! that.
use crate::room::{Place, Room};
use crate::sky::{self, NIGHT};
use ndk::hardware_buffer_format::HardwareBufferFormat;
use ndk::native_window::{FrameRateCompatibility, NativeWindow};
use std::{io, slice};
use struthio::gfx::Surface;
use struthio::host::{FRAME_WIDTH, TALLEST_FRAME};

pub struct Window {
    native: NativeWindow,
    width: f64,
    height: f64,
    /// Where the picture may be.
    room: Room,
    frame: Frame,
}

/// The picture and what is around it, in the game's own pixels.
#[derive(Default)]
struct Frame {
    width: usize,
    left: usize,
    top: usize,
    /// Rows of the picture.
    rows: usize,
}

impl Window {
    pub fn new(
        native: NativeWindow,
        width: f64,
        height: f64,
        room: Room,
    ) -> Window {
        Window { native, width, height, room, frame: Frame::default() }
    }

    /// Where the picture is, in the window's own pixels.
    pub fn place(&self) -> Place {
        self.room.place(if self.frame.rows == 0 {
            TALLEST_FRAME
        } else {
            self.frame.rows
        })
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
        if self.frame.rows != picture.height() {
            self.fit(picture.height())?;
        }
        let Frame { width, left, top, rows } = self.frame;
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
            let (before, rest) = line[..width].split_at_mut(left);
            let (within, after) = rest.split_at_mut(FRAME_WIDTH);
            before.fill(NIGHT);
            match y {
                _ if y < top => within
                    .iter_mut()
                    .zip(sky::row(picture, y, top))
                    .for_each(|(to, from)| *to = from),
                _ if y < top + rows => {
                    within.copy_from_slice(picture.row(y - top))
                }
                _ => within.fill(NIGHT),
            }
            after.fill(NIGHT);
        }
        Ok(())
    }

    /// Makes the window's picture as large, in the game's pixels, as the window
    /// is around a picture of so many rows.
    fn fit(&mut self, rows: usize) -> io::Result<()> {
        let Place { x, y, scale } = self.room.place(rows);
        let in_pixels = |length: f64| (length / scale).round() as usize;
        let (left, top) = (in_pixels(x), in_pixels(y));
        let width = in_pixels(self.width).max(left + FRAME_WIDTH);
        let height = in_pixels(self.height).max(top + rows);
        let format = Some(HardwareBufferFormat::R8G8B8X8_UNORM);
        self.native.set_buffers_geometry(
            width as i32,
            height as i32,
            format,
        )?;
        self.frame = Frame { width, left, top, rows };
        Ok(())
    }
}
