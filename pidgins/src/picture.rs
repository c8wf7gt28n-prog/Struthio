//! Film illustrations are independently encoded, so no adjacent panels share
//! chroma samples. Only the current pose is decoded, then reconstructed at 2x.
use crate::{arr, n, V};
use ::image::{
    imageops::{resize, FilterType},
    RgbImage,
};
use macroquad::prelude::*;
use std::cell::{Cell, RefCell};

const W: usize = 384;
const H: usize = 219;
const SCALE: usize = 2;
const OW: usize = W * SCALE;
const OH: usize = H * SCALE;
pub struct Cinema {
    key: Cell<Option<(usize, usize)>>,
    active: Texture2D,
    work: RefCell<Work>,
    pub covers: Vec<Texture2D>,
}
struct Work {
    horizontal: Vec<u8>,
    output: Vec<u8>,
}
impl Work {
    fn new() -> Self {
        Self {
            horizontal: vec![0; OW * H * 3],
            output: vec![255; OW * OH * 4],
        }
    }
    fn rebuild(&mut self, src: &RgbImage, x: usize, y: usize) {
        let pitch = src.width() as usize * 3;
        assert!(x + W <= src.width() as usize && y + H <= src.height() as usize);
        let pixels = src.as_raw();
        for row in 0..H {
            let i = (row + y) * pitch + x * 3;
            let line = &pixels[i..i + W * 3];
            let dst = &mut self.horizontal[row * OW * 3..(row + 1) * OW * 3];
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
        for j in 0..OH {
            let q = j / 2;
            let sign = if j % 2 == 0 { -1 } else { 1 };
            let line = |offset: i32| {
                let y = (q as i32 + offset * sign).clamp(0, H as i32 - 1) as usize;
                &self.horizontal[y * OW * 3..(y + 1) * OW * 3]
            };
            let (a, b, c, d) = (line(-1), line(0), line(1), line(2));
            let out = &mut self.output[j * OW * 4..(j + 1) * OW * 4];
            for x in 0..OW {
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

const FILM: &[u8] = include_bytes!("../assets/film.bin");
const COLS: usize = 8;
const CELLS: usize = COLS * 14;
fn offset(slot: usize) -> usize {
    let start = 4 * slot;
    u32::from_le_bytes(FILM[start..start + 4].try_into().unwrap()) as usize
}
fn panel(x: usize, y: usize) -> RgbImage {
    let slot = (y / H) * COLS + x / W;
    assert!(slot < CELLS && x < W * COLS);
    let frame = &FILM[offset(slot)..offset(slot + 1)];
    ::image::load_from_memory(frame)
        .expect("film illustration")
        .into_rgb8()
}
impl Cinema {
    pub fn load(shots: &V) -> Self {
        let covers = arr(shots)
            .iter()
            .filter(|s| s["shotIndex"] == 0)
            .map(|s| {
                let r = &s["presentation"]["poses"][0]["rect"];
                let tile = panel(n(&r[0]) as usize, n(&r[1]) as usize);
                let small = resize(&tile, 240, 137, FilterType::Lanczos3);
                let p = ::image::DynamicImage::ImageRgb8(small).into_rgba8();
                Texture2D::from_rgba8(240, 137, &p)
            })
            .collect();
        let work = Work::new();
        let active = Texture2D::from_rgba8(OW as u16, OH as u16, &work.output);
        active.set_filter(FilterMode::Linear);
        Self {
            key: Cell::new(None),
            active,
            work: RefCell::new(work),
            covers,
        }
    }
    pub fn frame(&self, x: usize, y: usize) -> &Texture2D {
        if self.key.get() != Some((x, y)) {
            let mut work = self.work.borrow_mut();
            work.rebuild(&panel(x, y), 0, 0);
            self.active
                .update_from_bytes(OW as u32, OH as u32, &work.output);
            self.key.set(Some((x, y)));
        }
        &self.active
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn contrast_edges_do_not_overshoot() {
        for t in 0..=255 {
            assert_eq!(limited(t, t, t, t), t);
            assert_eq!(limited(0, t, t, 255), t);
        }
        assert_eq!(limited(0, 60, 120, 180), 75);
    }
    #[test]
    fn no_adjacent_colors_enter_a_pose() {
        let mut image = RgbImage::from_pixel(W as u32 * 2, H as u32 * 2, ::image::Rgb([255, 0, 0]));
        for x in 0..W as u32 {
            for y in 0..H as u32 {
                image.put_pixel(x, y, ::image::Rgb([18, 86, 171]));
            }
        }
        let mut work = Work::new();
        work.rebuild(&image, 0, 0);
        assert!(work
            .output
            .as_chunks::<4>()
            .0
            .iter()
            .all(|p| *p == [18, 86, 171, 255]));
    }
    #[test]
    fn every_shot_and_pose_fits_the_master() {
        let cuts: V = serde_json::from_str(include_str!("../assets/shots.json")).unwrap();
        assert_eq!(offset(0), (CELLS + 1) * 4);
        assert_eq!(offset(CELLS), FILM.len());
        let mut panels = std::collections::HashSet::new();
        for shot in arr(&cuts) {
            for pose in arr(&shot["presentation"]["poses"]) {
                let r = &pose["rect"];
                let (x, y) = (n(&r[0]) as usize, n(&r[1]) as usize);
                assert_eq!((x % W, y % H), (0, 0));
                assert_eq!(panel(x, y).dimensions(), (W as u32, H as u32));
                panels.insert((x, y));
            }
        }
        assert_eq!(panels.len(), 96);
        for i in 0..CELLS {
            let origin = (i % COLS * W, i / COLS * H);
            assert_eq!(panels.contains(&origin), offset(i + 1) > offset(i));
        }
    }
}
