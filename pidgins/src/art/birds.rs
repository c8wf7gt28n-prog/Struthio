//! The flight art is rendered offline into independent role sheets.
//! Keep only four regular roles, one boss, one extra character and two active
//! portrait banks resident. The icon grid lets the Book show everyone at once.
use super::{blit, texture, turned, POSES};
use ::image::RgbaImage;
use macroquad::prelude::*;
use std::cell::RefCell;
use std::num::NonZeroU32;
use std::sync::LazyLock;

macro_rules! pages {
    ($name:literal, $($id:literal),+) => { [$(include_bytes!(concat!("../../assets/art/birds/", $name, $id, ".webp")) as &[u8]),+] }
}
static FLIGHT: [&[u8]; 10] = pages!("flight", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9);
static FACE: [&[u8]; 10] = pages!("face", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9);
const ICONS: &[u8] = include_bytes!("../../assets/art/birds/icons.webp");
type Page = (usize, Texture2D);
/// The drawings in a flight bank.
const POSE_COUNT: usize = 67;
/// The portraits each bird has: poses 0, 1, 3 and 42, then the ten greetings.
const PORTRAITS: usize = 14;
/// The dark rim that parts a bird from the scenery behind it.
const RIM: Color = Color::new(0.035, 0.08, 0.24, 0.40);
/// The pilot's pale edge, between the bird and that rim.
const EDGE: Color = Color::new(1., 0.97, 0.88, 0.96);

/// What a bird is shown against.
#[derive(Clone, Copy, PartialEq)]
pub enum Setting {
    /// A page of the Book, or the title: the painting alone.
    Page,
    /// A room, as one of the flock: a dark rim parts it from the scenery.
    Room,
    /// A room, as the pilot: a pale edge inside that rim, so that the eye
    /// finds its own bird at once.
    Pilot,
}
pub(super) struct Birds {
    flying: [RefCell<Option<Page>>; 6],
    edge: Texture2D,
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

/// How a pose carries the body, as the studio drew it: the body's turn from
/// the attitude of the flight illustration, clockwise in radians, then where
/// the chest rests in a cell of 96 and the scale of the painting there.
type Carriage = [f32; 4];
static CARRIAGE: LazyLock<[Carriage; POSE_COUNT]> = LazyLock::new(|| {
    let rows: Vec<Carriage> =
        serde_json::from_slice(include_bytes!("../../assets/art/birds/carriage.json"))
            .expect("the carriage of the poses");
    rows.try_into().expect("a carriage for every pose")
});

// A spread wing needs a wider atlas crop than a folded one, so a flying
// pose is drawn smaller in its cell than a standing one. Restore the bird's
// scale about the same actor center on takeoff, in the arena and in the
// Book alike. Only the visible quad grows, so the physical contacts and
// the camera remain unchanged.
fn spread(index: usize) -> f32 {
    CARRIAGE[0][3] / CARRIAGE[index][3]
}
fn flight_bounds(index: usize, rect: Rect) -> Rect {
    let factor = spread(index);
    Rect::new(
        rect.x - rect.w * (factor - 1.) * 0.5,
        rect.y - rect.h * (factor - 1.) * 0.5,
        rect.w * factor,
        rect.h * factor,
    )
}

/// Where a drawing goes for a bird in the air that leans `lean` radians
/// forward from upright: its box, its turn about the chest, and the chest.
/// The chest stays where a standing bird's is, whatever the pose, so a body
/// neither jumps nor tips over as one drawing follows another.
fn aloft(index: usize, rect: Rect, flip: bool, lean: f32) -> (Rect, f32, Vec2) {
    let [upright, rest_x, rest_y, standing] = CARRIAGE[0];
    let [turn, x, y, scale] = CARRIAGE[index];
    let side = |x: f32| if flip { 96. - x } else { x };
    let unit = rect.w / 96.;
    let grown = unit * standing / scale;
    let chest = rect.point() + vec2(side(rest_x), rest_y) * unit;
    let turn = upright + lean - turn;
    (
        Rect::new(
            chest.x - side(x) * grown,
            chest.y - y * grown,
            96. * grown,
            96. * grown,
        ),
        if flip { -turn } else { turn },
        chest,
    )
}

fn bank(role: usize) -> RgbaImage {
    ::image::load_from_memory(FLIGHT[role])
        .expect("flight bank")
        .into_rgba8()
}

/// The pilot's pale edge: the outline of every drawing in its bank, grown
/// by a hair and rounded off. Under the bird it parts the pilot from a busy
/// room, as the white border of a sticker would, and leaves the painting
/// as it is.
fn grown(bank: &RgbaImage) -> RgbaImage {
    let size = bank.width() / 9;
    let mut edge = RgbaImage::new(bank.width(), bank.height());
    let mut cell = vec![0f32; (size * size) as usize];
    for index in 0..POSE_COUNT {
        let place = |i: usize| {
            let (i, index) = (i as u32, index as u32);
            (index % 9 * size + i % size, index / 9 * size + i / size)
        };
        for (i, v) in cell.iter_mut().enumerate() {
            let (x, y) = place(i);
            *v = bank.get_pixel(x, y)[3] as f32 / 255.;
        }
        soften(&mut cell, size as usize, size as usize / 64);
        // The softened outline keeps less of its ink the farther it is from
        // the drawing, and the edge ends where it holds this much. A spread
        // wing is shown larger, so its edge ends nearer to look as wide.
        let hold = if spread(index) > 1. { 0.23 } else { 0.13 };
        for (i, v) in cell.iter().enumerate() {
            let (x, y) = place(i);
            let cover = ((v - hold) / 0.1 + 0.5).clamp(0., 1.);
            edge.put_pixel(x, y, [255, 255, 255, (255. * cover) as u8].into());
        }
    }
    edge
}
/// Blur a square drawing three times each way: near enough to a bell curve.
fn soften(cell: &mut [f32], size: usize, reach: usize) {
    let span = (2 * reach + 1) as f32;
    let mut next = vec![0f32; cell.len()];
    // Along the rows, then down the columns.
    for step in [1, size, 1, size, 1, size] {
        for (i, v) in next.iter_mut().enumerate() {
            let at = i / step % size;
            let (from, to) = (at.saturating_sub(reach), (at + reach).min(size - 1));
            let line = i - at * step;
            *v = (from..=to).map(|k| cell[line + k * step]).sum::<f32>() / span;
        }
        cell.copy_from_slice(&next);
    }
}

fn load_bank(role: usize) -> Texture2D {
    upload(&fitted(bank(role)))
}
fn upload(img: &RgbaImage) -> Texture2D {
    Texture2D::from_rgba8(img.width() as u16, img.height() as u16, img)
}
/// A bank at the size this screen can show.
fn fitted(img: RgbaImage) -> RgbaImage {
    if screen_width() < 670. {
        halved(&img)
    } else {
        img
    }
}
/// Downsample once on low-density screens. Weight by alpha so fully
/// transparent pixels never darken the feather tips.
fn halved(img: &RgbaImage) -> RgbaImage {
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
    RgbaImage::from_raw(w, h, out).expect("a halved bank")
}
impl Birds {
    pub fn load() -> Self {
        let pilot = fitted(bank(0));
        let edge = upload(&grown(&pilot));
        // The four regular roles stay resident; the other slots fill on demand.
        let resident = [upload(&pilot), load_bank(1), load_bank(2), load_bank(3)];
        let mut resident = resident.into_iter().enumerate();
        Self {
            edge,
            flying: std::array::from_fn(|_| RefCell::new(resident.next())),
            gallery: RefCell::new(Vec::with_capacity(2)),
            icons: texture(ICONS),
        }
    }
    /// A bird in `rect`, the box of a standing pose. One in the air that
    /// leans `lean` radians forward from upright is turned about its chest
    /// to carry its body so. Without a lean a pose is drawn as it was
    /// painted.
    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        role: usize,
        frame: usize,
        rect: Rect,
        flip: bool,
        tint: Color,
        setting: Setting,
        lean: Option<f32>,
    ) {
        // The large title and gallery poses use the full portrait master.
        if setting == Setting::Page && matches!(frame, 194 | 195) {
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
        let (rect, turn, chest) = match lean {
            Some(lean) => aloft(index, rect, flip, lean),
            None => (flight_bounds(index, rect), 0., rect.center()),
        };
        let put = |tex: &Texture2D, by: Vec2, tint: Color| {
            turned(tex, src, rect.offset(by), flip, tint, turn, chest + by)
        };
        let faded = |color: Color| Color::new(color.r, color.g, color.b, color.a * tint.a);
        // A narrow contact rim on the scenery side of the silhouette. A
        // painting has no ink line of its own, so the rim is a firm one.
        // The pilot's rim goes around its pale edge. The bird itself goes
        // on top, once, at full opacity.
        let outline = match setting {
            Setting::Page => None,
            Setting::Room => Some(tex),
            Setting::Pilot => Some(&self.edge),
        };
        if let Some(outline) = outline {
            let d = rect.w * 0.022;
            for (x, y) in [
                (-d, 0.42 * d),
                (d, 0.42 * d),
                (0., -0.82 * d),
                (0., 1.35 * d),
            ] {
                put(outline, vec2(x, y), faded(RIM));
            }
        }
        if setting == Setting::Pilot {
            put(&self.edge, Vec2::ZERO, faded(EDGE));
        }
        put(tex, Vec2::ZERO, tint)
    }
    pub fn portrait(&self, role: usize, row: usize, rect: Rect, flip: bool, tint: Color) {
        debug_assert!(role < 10 && row < PORTRAITS);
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
    fn the_pilots_edge_is_wider_than_the_pilot_and_stays_in_its_own_cell() {
        let full = bank(0);
        for bank in [halved(&full), full] {
            let edge = grown(&bank);
            let size = bank.width() / 9;
            for pose in 0..POSE_COUNT as u32 {
                let (left, top) = (pose % 9 * size, pose / 9 * size);
                let covered = |img: &RgbaImage| {
                    let cells = (0..size * size).map(|i| (left + i % size, top + i / size));
                    cells.filter(|&(x, y)| img.get_pixel(x, y)[3] > 127).count()
                };
                let (ink, pale) = (covered(&bank), covered(&edge));
                assert!(pale > ink + ink / 12, "pose {pose}: {pale} over {ink}");
                assert!(pale < ink + ink / 2, "pose {pose}: {pale} over {ink}");
                // Nothing for a neighbouring drawing to pick up.
                for i in 0..size {
                    for (x, y) in [(0, i), (size - 1, i), (i, 0), (i, size - 1)] {
                        assert_eq!(edge.get_pixel(left + x, top + y)[3], 0, "pose {pose}");
                    }
                }
            }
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
            for (bytes, columns, size, n) in [
                (FLIGHT[role], 9, 192, POSE_COUNT as u32),
                (FACE[role], 4, 384, PORTRAITS as u32),
            ] {
                let img = ::image::load_from_memory(bytes).unwrap().into_rgba8();
                assert_eq!(img.dimensions(), (columns * size, 1536));
                for id in 0..n {
                    let (x, y) = ((id % columns) * size, (id / columns) * size);
                    let ink = (0..size)
                        .any(|dy| (0..size).any(|dx| img.get_pixel(x + dx, y + dy)[3] > 0));
                    assert!(ink, "role {role} pose {id}");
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
    /// A film asks for its speaker's face by its place among the portraits,
    /// and shows the small one or the large one as the pose is framed.
    #[test]
    fn every_line_of_the_story_is_spoken_with_a_face() {
        let mut asked = std::collections::BTreeSet::new();
        let mut lines = 0;
        for shot in crate::story::Story::authored()
            .films()
            .iter()
            .flat_map(|film| &film.shots)
        {
            let Some((name, role)) = shot.voice().speaker() else {
                continue;
            };
            for face in [shot.face(0, false), shot.face(10, false)] {
                assert!(face < PORTRAITS, "{name}: {}", shot.line());
                asked.insert((role, face, name, shot.line().to_owned()));
            }
            lines += 1;
        }
        assert_eq!(lines, 30);
        let painted = |sheet: &RgbaImage, x: u32, y: u32, size: u32| {
            let seen = |i: u32| sheet.get_pixel(x + i % size, y + i / size)[3] > 128;
            (0..size * size).filter(|&i| seen(i)).count() * 12 > (size * size) as usize
        };
        let small = ::image::load_from_memory(ICONS).unwrap().into_rgba8();
        assert_eq!(small.dimensions(), (10 * 128, PORTRAITS as u32 * 128));
        let mut large = None;
        for (role, face, name, line) in asked {
            let (_, sheet) = large
                .take()
                .filter(|&(of, _)| of == role)
                .unwrap_or_else(|| {
                    let sheet = ::image::load_from_memory(FACE[role]).unwrap();
                    (role, sheet.into_rgba8())
                });
            let (r, f) = (role as u32, face as u32);
            assert!(
                painted(&small, r * 128, f * 128, 128)
                    && painted(&sheet, f % 4 * 384, f / 4 * 384, 384),
                "{name} has no face {face} for: {line}"
            );
            large = Some((role, sheet));
        }
    }
}
