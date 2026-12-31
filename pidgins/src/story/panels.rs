//! The films' illustrations. Each panel is a picture of its own in
//! `film.bin`, so none borrows colour from its neighbour, and only the one
//! on the screen is decoded. It is rebuilt at twice its kept size.
use super::Story;
use ::image::{
    imageops::{resize, FilterType},
    DynamicImage, RgbImage,
};
use macroquad::prelude::*;
use serde::{de::Error, Deserialize, Deserializer};
use std::cell::{Cell, RefCell};

/// A panel as it is kept, in pixels.
const W: usize = 384;
const H: usize = 219;
/// A panel as it is shown.
pub const WIDTH: usize = W * 2;
pub const HEIGHT: usize = H * 2;
/// A film's cover in the Cinema.
const COVER: (u32, u32) = (240, 137);

/// One illustration, by its place on the sheet the films were painted on:
/// eight to a row, fourteen rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Panel(usize);

const COLUMNS: usize = 8;
const CELLS: usize = COLUMNS * 14;
/// The size of a panel on that sheet, in which the shots name their panels.
const SHEET: (usize, usize) = (384, 219);
/// A table of where each cell's picture begins, and the pictures after it.
const FILM: &[u8] = include_bytes!("../../assets/film.bin");

impl<'de> Deserialize<'de> for Panel {
    /// A shot names a panel by its rectangle on the sheet.
    fn deserialize<D: Deserializer<'de>>(rect: D) -> Result<Self, D::Error> {
        let [x, y, w, h] = <[usize; 4]>::deserialize(rect)?;
        let cell = y / SHEET.1 * COLUMNS + x / SHEET.0;
        let whole = (w, h) == SHEET && (x % SHEET.0, y % SHEET.1) == (0, 0);
        let panel = (whole && x < SHEET.0 * COLUMNS && cell < CELLS).then_some(Panel(cell));
        panel.ok_or_else(|| D::Error::custom("a film rectangle that is no panel of the sheet"))
    }
}
impl Panel {
    /// The picture as it is kept. A cell no shot shows keeps none.
    fn kept(self) -> &'static [u8] {
        &FILM[begins(self.0)..begins(self.0 + 1)]
    }
    fn decoded(self) -> RgbImage {
        let picture = ::image::load_from_memory(self.kept());
        picture.expect("a film illustration").into_rgb8()
    }
    /// The panel's corner on the sheet, as the shots name it.
    #[cfg(test)]
    pub fn corner(self) -> (usize, usize) {
        (self.0 % COLUMNS * SHEET.0, self.0 / COLUMNS * SHEET.1)
    }
}
/// Where a cell's picture begins in the film. One entry past the last cell
/// tells where the film ends.
fn begins(cell: usize) -> usize {
    u32::from_le_bytes(FILM[4 * cell..][..4].try_into().unwrap()) as usize
}

/// The pictures the Cinema has in hand: a cover for each film, and the one
/// panel now on the screen.
pub struct Panels {
    covers: Vec<Texture2D>,
    screen: Texture2D,
    shown: Cell<Option<Panel>>,
    work: RefCell<Work>,
}
impl Panels {
    pub fn load(story: &Story) -> Self {
        let cover = |panel: Panel| {
            let small = resize(&panel.decoded(), COVER.0, COVER.1, FilterType::Lanczos3);
            let pixels = DynamicImage::ImageRgb8(small).into_rgba8();
            Texture2D::from_rgba8(COVER.0 as u16, COVER.1 as u16, &pixels)
        };
        let work = Work::new();
        let screen = Texture2D::from_rgba8(WIDTH as u16, HEIGHT as u16, &work.output);
        screen.set_filter(FilterMode::Linear);
        Self {
            covers: story
                .films()
                .iter()
                .map(|film| cover(film.cover()))
                .collect(),
            screen,
            shown: Cell::new(None),
            work: RefCell::new(work),
        }
    }
    /// The cover of a film, by its place in the Cinema.
    pub fn cover(&self, film: usize) -> &Texture2D {
        &self.covers[film]
    }
    /// A panel's picture, decoded as it comes on.
    pub fn frame(&self, panel: Panel) -> &Texture2D {
        if self.shown.replace(Some(panel)) != Some(panel) {
            let mut work = self.work.borrow_mut();
            work.rebuild(&panel.decoded());
            self.screen
                .update_from_bytes(WIDTH as u32, HEIGHT as u32, &work.output);
        }
        &self.screen
    }
}

/// The doubling of a panel, and the room it is done in.
struct Work {
    horizontal: Vec<u8>,
    output: Vec<u8>,
}
impl Work {
    fn new() -> Self {
        Self {
            horizontal: vec![0; WIDTH * H * 3],
            output: vec![255; WIDTH * HEIGHT * 4],
        }
    }
    fn rebuild(&mut self, src: &RgbImage) {
        assert_eq!(src.dimensions(), (W as u32, H as u32));
        let pixels = src.as_raw();
        for row in 0..H {
            let line = &pixels[row * W * 3..(row + 1) * W * 3];
            let dst = &mut self.horizontal[row * WIDTH * 3..(row + 1) * WIDTH * 3];
            for col in 0..W {
                let a = col.saturating_sub(1) * 3;
                let b = col * 3;
                let c = (col + 1).min(W - 1) * 3;
                let d = (col + 2).min(W - 1) * 3;
                let p = col.saturating_sub(2) * 3;
                for k in 0..3 {
                    dst[b * 2 + k] = limited(line[c + k], line[b + k], line[a + k], line[p + k]);
                    dst[b * 2 + 3 + k] =
                        limited(line[a + k], line[b + k], line[c + k], line[d + k]);
                }
            }
        }
        for j in 0..HEIGHT {
            let q = j / 2;
            let sign = if j % 2 == 0 { -1 } else { 1 };
            let line = |offset: i32| {
                let y = (q as i32 + offset * sign).clamp(0, H as i32 - 1) as usize;
                &self.horizontal[y * WIDTH * 3..(y + 1) * WIDTH * 3]
            };
            let (a, b, c, d) = (line(-1), line(0), line(1), line(2));
            let out = &mut self.output[j * WIDTH * 4..(j + 1) * WIDTH * 4];
            for x in 0..WIDTH {
                for k in 0..3 {
                    let i = x * 3 + k;
                    out[x * 4 + k] = limited(a[i], b[i], c[i], d[i])
                }
            }
        }
    }
}
// Catmull-Rom at 1/4 pixel. Keep gradients monotone across high contrast ink.
#[inline]
fn limited(a: u8, b: u8, c: u8, d: u8) -> u8 {
    let v = (-9 * a as i32 + 111 * b as i32 + 29 * c as i32 - 3 * d as i32 + 64) >> 7;
    v.clamp(b.min(c) as i32, b.max(c) as i32) as u8
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn contrast_edges_do_not_overshoot() {
        for t in 0..=255 {
            assert_eq!(limited(t, t, t, t), t);
            assert_eq!(limited(0, t, t, 255), t);
        }
        assert_eq!(limited(0, 60, 120, 180), 75);
    }
    #[test]
    fn a_flat_panel_is_doubled_flat() {
        let image = RgbImage::from_pixel(W as u32, H as u32, ::image::Rgb([18, 86, 171]));
        let mut work = Work::new();
        work.rebuild(&image);
        let flat = work
            .output
            .as_chunks::<4>()
            .0
            .iter()
            .all(|p| *p == [18, 86, 171, 255]);
        assert!(flat);
    }
    #[test]
    fn every_pose_has_its_picture_and_no_picture_goes_unseen() {
        assert_eq!((begins(0), begins(CELLS)), ((CELLS + 1) * 4, FILM.len()));
        let story = Story::authored();
        let shots = story.films().iter().flat_map(|film| &film.shots);
        let poses = shots.flat_map(|shot| &shot.staging.poses);
        let seen: HashSet<Panel> = poses.map(|pose| pose.panel).collect();
        assert_eq!(seen.len(), 96);
        for panel in (0..CELLS).map(Panel) {
            assert_eq!(seen.contains(&panel), !panel.kept().is_empty(), "{panel:?}");
        }
        for panel in seen {
            assert_eq!(
                panel.decoded().dimensions(),
                (W as u32, H as u32),
                "{panel:?}"
            );
        }
    }
    #[test]
    fn a_rectangle_that_is_no_panel_is_refused() {
        let panel = |rect: &str| serde_json::from_str::<Panel>(rect);
        assert_eq!(panel("[2688, 2847, 384, 219]").unwrap(), Panel(CELLS - 1));
        assert_eq!(Panel(CELLS - 1).corner(), (2688, 2847));
        for rect in [
            "[3072, 0, 384, 219]",
            "[0, 3066, 384, 219]",
            "[1, 0, 384, 219]",
            "[0, 0, 768, 438]",
        ] {
            assert!(panel(rect).is_err(), "{rect}");
        }
    }
}
