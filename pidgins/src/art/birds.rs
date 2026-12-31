//! The flight art is rendered offline into independent role sheets.
//! Keep only four regular roles, one boss, one extra character and two active
//! portrait banks resident. The icon grid lets the Book show everyone at once.
use super::{blit, texture, POSES};
use macroquad::prelude::*;
use std::cell::RefCell;
use std::num::NonZeroU32;

macro_rules! pages {
    ($name:literal, $($id:literal),+) => { [$(include_bytes!(concat!("../../assets/art/birds/", $name, $id, ".webp")) as &[u8]),+] }
}
static FLIGHT: [&[u8]; 10] = pages!("flight", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9);
static FACE: [&[u8]; 10] = pages!("face", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9);
const ICONS: &[u8] = include_bytes!("../../assets/art/birds/icons.webp");
type Page = (usize, Texture2D);
pub(super) struct Birds {
    flying: [RefCell<Option<Page>>; 6],
    gallery: RefCell<Vec<Page>>,
    icons: Texture2D,
}

fn pose(frame: usize) -> usize {
    if frame < 192 {
        POSES[frame]
    } else {
        debug_assert!(frame < 202);
        57 + (frame - 192) % 10
    }
}
fn cell(index: usize, columns: usize, size: f32) -> Rect {
    Rect::new(
        (index % columns) as f32 * size,
        (index / columns) as f32 * size,
        size,
        size,
    )
}

// A spread wing needs a wider atlas crop than a folded one, so a flying
// pose is drawn smaller in its cell than a standing one. Restore the bird's
// scale about the same actor center on takeoff, in the arena and in the
// Book alike. Only the visible quad grows, so the physical contacts and
// the camera remain unchanged.
fn flight_bounds(index: usize, rect: Rect) -> Rect {
    let factor = match index {
        4..=30 | 39..=41 | 45..=47 | 50..=53 | 62..=65 => 0.1265 / 0.085,
        54..=56 => 0.1265 / 0.078,
        _ => return rect,
    };
    Rect::new(
        rect.x - rect.w * (factor - 1.) * 0.5,
        rect.y - rect.h * (factor - 1.) * 0.5,
        rect.w * factor,
        rect.h * factor,
    )
}

fn load_bank(role: usize) -> Texture2D {
    let img = ::image::load_from_memory(FLIGHT[role])
        .expect("flight bank")
        .into_rgba8();
    // Downsample once on low-density screens. Weight by alpha so fully
    // transparent pixels never darken the feather tips.
    if screen_width() < 670. {
        let (w, h) = (img.width() / 2, img.height() / 2);
        let src = img.as_raw();
        let mut out = vec![0u8; (w * h * 4) as usize];
        let stride = w as usize * 8;
        for (i, p) in out.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            let a = (i / w as usize) * 2 * stride + (i % w as usize) * 8;
            let mut sum = [0u32; 4];
            for k in [a, a + 4, a + stride, a + stride + 4] {
                let alpha = src[k + 3] as u32;
                for c in 0..3 {
                    sum[c] += src[k + c] as u32 * alpha;
                }
                sum[3] += alpha;
            }
            // Four clear pixels stay clear.
            let Some(weight) = NonZeroU32::new(sum[3]) else {
                continue;
            };
            for c in 0..3 {
                p[c] = ((sum[c] + sum[3] / 2) / weight) as u8;
            }
            p[3] = sum[3].div_ceil(4) as u8;
        }
        Texture2D::from_rgba8(w as u16, h as u16, &out)
    } else {
        Texture2D::from_rgba8(img.width() as u16, img.height() as u16, &img)
    }
}
impl Birds {
    pub fn load() -> Self {
        Self {
            flying: std::array::from_fn(|i| RefCell::new((i < 4).then(|| (i, load_bank(i))))),
            gallery: RefCell::new(Vec::with_capacity(2)),
            icons: texture(ICONS),
        }
    }
    pub fn draw(
        &self,
        role: usize,
        frame: usize,
        rect: Rect,
        flip: bool,
        tint: Color,
        scene: bool,
    ) {
        // The large title and gallery poses use the full portrait master.
        if !scene && matches!(frame, 194 | 195) {
            self.portrait(role, frame - 188, rect, flip, tint);
            return;
        }
        let slot = match role {
            0..=3 => role,
            9 => 5,
            _ => 4,
        };
        let mut page = self.flying[slot].borrow_mut();
        if page.as_ref().map(|p| p.0) != Some(role) {
            *page = Some((role, load_bank(role)));
        }
        let tex = &page.as_ref().unwrap().1;
        let index = pose(frame);
        let src = cell(index, 9, tex.width() / 9.);
        let rect = flight_bounds(index, rect);
        if scene {
            // A narrow contact rim on the scenery side of the silhouette.
            // The original bird is drawn once at full opacity on top.
            // A painting has no ink line of its own, so the rim is a firm one.
            let d = rect.w * 0.022;
            let shadow = Color::new(0.035, 0.08, 0.24, 0.40 * tint.a);
            for (x, y) in [
                (-d, 0.42 * d),
                (d, 0.42 * d),
                (0., -0.82 * d),
                (0., 1.35 * d),
            ] {
                blit(
                    tex,
                    Some(src),
                    Rect::new(rect.x + x, rect.y + y, rect.w, rect.h),
                    flip,
                    shadow,
                );
            }
        }
        blit(tex, Some(src), rect, flip, tint)
    }
    pub fn portrait(&self, role: usize, row: usize, rect: Rect, flip: bool, tint: Color) {
        debug_assert!(role < 10 && row < 14);
        // The gallery holds poses 0, 1, 3 and 42, then the ten greetings.
        let rect = flight_bounds(
            if row < 4 {
                [0, 1, 3, 42][row]
            } else {
                53 + row
            },
            rect,
        );
        if rect.w <= 84. {
            blit(
                &self.icons,
                Some(cell(row * 10 + role, 10, 128.)),
                rect,
                flip,
                tint,
            );
        } else {
            let mut cache = self.gallery.borrow_mut();
            if let Some(i) = cache.iter().position(|p| p.0 == role) {
                cache.swap(0, i);
            } else {
                if cache.len() == 2 {
                    cache.pop();
                }
                cache.insert(0, (role, texture(FACE[role])));
            }
            blit(&cache[0].1, Some(cell(row, 4, 384.)), rect, flip, tint)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spread_wings_do_not_move_the_actor() {
        let r = Rect::new(31., 17., 46., 46.);
        for id in 0..67 {
            assert!((flight_bounds(id, r).center() - r.center()).length() < 0.001);
        }
        assert_eq!(flight_bounds(0, r), r);
        assert_eq!(flight_bounds(43, r), r);
        assert!((flight_bounds(7, r).w * 0.085 - r.w * 0.1265).abs() < 0.001);
        // Of the greetings, the four in the air keep the standing scale too.
        for greeting in 57..67 {
            assert_eq!(
                flight_bounds(greeting, r) == r,
                !(62..=65).contains(&greeting)
            );
        }
    }
    #[test]
    fn every_gesture_and_flight_drawing_is_addressable() {
        let mut used = [false; 67];
        for i in 0..202 {
            used[pose(i)] = true;
        }
        assert!(used.iter().all(|&u| u));
        assert_eq!(
            [pose(0), pose(1), pose(6), pose(124), pose(201)],
            [0, 1, 3, 42, 66]
        );
    }
    #[test]
    fn every_bank_has_the_expected_ink_and_gutters() {
        for role in 0..10 {
            for (bytes, columns, size, n) in [(FLIGHT[role], 9, 192, 67), (FACE[role], 4, 384, 14)]
            {
                let img = ::image::load_from_memory(bytes).unwrap().into_rgba8();
                assert_eq!(img.dimensions(), (columns * size, 1536));
                for id in 0..n {
                    let (x, y) = ((id % columns) * size, (id / columns) * size);
                    let intended_blank = n == 14
                        && ((id == 5 && !matches!(role, 6 | 8))
                            || (id == 9 && role != 7)
                            || (id == 13 && role != 1));
                    let ink = (0..size)
                        .any(|dy| (0..size).any(|dx| img.get_pixel(x + dx, y + dy)[3] > 0));
                    assert_ne!(ink, intended_blank, "role {role} pose {id}");
                    // No bilinear sampling across cells where colors are visible.
                    for i in 0..size {
                        for (dx, dy) in [(0, i), (size - 1, i), (i, 0), (i, size - 1)] {
                            assert_eq!(
                                img.get_pixel(x + dx, y + dy)[3],
                                0,
                                "role {role} pose {id} border"
                            );
                        }
                    }
                }
            }
        }
    }
}
