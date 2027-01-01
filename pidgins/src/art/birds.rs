//! The flight art is rendered offline into independent role sheets.
//! Keep only four regular roles, one boss, one extra character and two active
//! portrait banks resident. The icon grid lets the Book show everyone at once.
use super::{blit, smooth, stretched, texture, Light, Placed, POSES};
use ::image::RgbaImage;
use macroquad::prelude::*;
use std::cell::RefCell;
use std::num::NonZeroU32;
use std::sync::LazyLock;

mod faces;
pub use faces::{Bill, Lids, Mood};

macro_rules! pages {
    ($name:literal, $($id:literal),+) => { [$(include_bytes!(concat!("../../assets/art/birds/", $name, $id, ".webp")) as &[u8]),+] }
}
static FLIGHT: [&[u8]; 10] = pages!("flight", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9);
static FACE: [&[u8]; 10] = pages!("face", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9);
const ICONS: &[u8] = include_bytes!("../../assets/art/birds/icons.webp");
type Page = (usize, Texture2D);
/// The drawings in a flight bank: the 57 poses of flight, the ten greetings,
/// the four drawings a greeting passes through on its way in and out, and
/// the twelve between the poses of a bird's rise and fall.
const POSE_COUNT: usize = 83;
/// The portraits each bird has: poses 0, 1, 3 and 42, then the ten greetings.
const PORTRAITS: usize = 14;
/// The side of a drawing in a bank's halo.
const HALO: u32 = 96;
/// How far down its box a standing bird's toes rest, as the studio sets them.
pub const TOES: f32 = 87. / 96.;

/// What a bird is shown against.
#[derive(Clone, Copy, PartialEq)]
pub enum Setting {
    /// A page of the Book, or the title: the painting alone.
    Page,
    /// A room, as one of the flock, in the room's light.
    Room(Light),
    /// A room, as the pilot: in the same light, and more of it, so that the
    /// eye finds its own bird at once.
    Pilot(Light),
}

/// How a room's light lies on a bird. A painting has no ink line of its
/// own, and a line around it would make a sticker of it. Light parts it
/// from the scenery instead: a glow along the top of the silhouette, shade
/// along the bottom, and a little of each across the bird itself.
#[derive(Clone, Copy)]
struct Lighting {
    light: Light,
    /// How strong the glow and the shade are behind the bird's outline.
    rim: (f32, f32),
    /// How strong they are across the bird.
    wash: (f32, f32),
}

impl Setting {
    fn lighting(self) -> Option<Lighting> {
        match self {
            Setting::Page => None,
            Setting::Room(light) => Some(Lighting {
                light,
                rim: (0.55, 0.50),
                wash: (0.10, 0.16),
            }),
            Setting::Pilot(light) => Some(Lighting {
                light,
                rim: (0.95, 0.55),
                wash: (0.12, 0.14),
            }),
        }
    }
}

/// How a bird holds itself in a drawing.
#[derive(Clone, Copy)]
pub struct Pose {
    /// The frame of its animation.
    pub frame: usize,
    /// Whether it faces left.
    pub flip: bool,
    /// In the air, how far its body leans forward from upright, in
    /// radians: it is turned about its chest to carry itself so. Without a
    /// lean a pose is drawn as it was painted.
    pub lean: Option<f32>,
    /// How much wider and taller than it was painted it is just now, about
    /// its toes on a perch and about its chest in the air.
    pub stretch: Vec2,
    /// What its face is doing.
    pub mood: Mood,
}

impl Pose {
    /// A pose as it was painted, with the face of the painting.
    pub fn painted(frame: usize, flip: bool) -> Self {
        Self {
            frame,
            flip,
            lean: None,
            stretch: Vec2::ONE,
            mood: Mood::default(),
        }
    }
}

/// A bird's flight bank, and the soft shape of each of its drawings.
struct Bank {
    role: usize,
    ink: Texture2D,
    halo: Texture2D,
}

impl Bank {
    fn load(role: usize) -> Self {
        let ink = fitted(bank(role));
        Self {
            role,
            halo: upload(&halo(&ink)),
            ink: upload(&ink),
        }
    }
}

pub(super) struct Birds {
    flying: [RefCell<Option<Bank>>; 6],
    faces: faces::Faces,
    gallery: RefCell<Vec<Page>>,
    icons: Texture2D,
}

/// The drawing of a frame. The first 192 frames time the poses of flight,
/// and every later drawing has a frame of its own.
fn drawing(frame: usize) -> usize {
    const OWN: usize = POSE_COUNT - 57;
    if frame < 192 {
        POSES[frame]
    } else {
        debug_assert!(frame < 192 + OWN);
        57 + (frame - 192) % OWN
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
/// the chest rests in a cell of 96, the scale of the painting there, and
/// how far the stroke of the wings has heaved the chest down from its rest.
type Carriage = [f32; 5];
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
    let [upright, rest_x, rest_y, standing, _] = CARRIAGE[0];
    let [turn, x, y, scale, _] = CARRIAGE[index];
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

/// The halo of a bank: the shape of every drawing in it, small and soft and
/// white, to be the glow and the shade of a room's light on the bird. It
/// reaches a little way past the drawing and fades out there.
fn halo(bank: &RgbaImage) -> RgbaImage {
    let size = bank.width() / 9;
    let step = size / HALO;
    let mut halo = RgbaImage::new(9 * HALO, bank.height() / step);
    let mut cell = vec![0f32; (HALO * HALO) as usize];
    for index in 0..POSE_COUNT as u32 {
        let (left, top) = (index % 9, index / 9);
        for (i, v) in cell.iter_mut().enumerate() {
            let (x, y) = (i as u32 % HALO, i as u32 / HALO);
            let block = (0..step * step).map(|k| {
                let at = (
                    left * size + x * step + k % step,
                    top * size + y * step + k / step,
                );
                bank.get_pixel(at.0, at.1)[3] as f32
            });
            *v = block.sum::<f32>() / (255 * step * step) as f32;
        }
        soften(&mut cell, HALO as usize, 1);
        // A softened shape holds less of itself the farther out it is, as a
        // bell curve falls. The halo ends a set way out and is whole a
        // little way in. A spread wing is shown larger, so its halo ends
        // nearer to look as wide.
        let reach = 1. / spread(index as usize);
        let (none, whole) = (bell(-1.45 * reach), bell(0.35 * reach));
        for (i, v) in cell.iter().enumerate() {
            let (x, y) = (i as u32 % HALO, i as u32 / HALO);
            // Nothing for a neighbouring drawing to pick up.
            let inside = (1..HALO - 1).contains(&x) && (1..HALO - 1).contains(&y);
            let cover = if inside {
                ((v - none) / (whole - none)).clamp(0., 1.)
            } else {
                0.
            };
            let at = (left * HALO + x, top * HALO + y);
            halo.put_pixel(at.0, at.1, [255, 255, 255, (255. * cover) as u8].into());
        }
    }
    halo
}
/// How much of a bell curve lies below `x` standard deviations.
fn bell(x: f32) -> f32 {
    // Abramowitz and Stegun 7.1.26, good to a part in a million.
    let z = x.abs() / std::f32::consts::SQRT_2;
    let t = 1. / (1. + 0.3275911 * z);
    let poly =
        t * (0.2548296 + t * (-0.2844967 + t * (1.4214137 + t * (-1.453152 + t * 1.0614054))));
    let half = 0.5 * poly * (-z * z).exp();
    if x < 0. {
        half
    } else {
        1. - half
    }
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
        // The four regular roles stay resident; the other slots fill on demand.
        let mut resident = (0..4).map(Bank::load);
        Self {
            flying: std::array::from_fn(|_| RefCell::new(resident.next())),
            faces: faces::Faces::load(),
            gallery: RefCell::new(Vec::with_capacity(2)),
            icons: texture(ICONS),
        }
    }
    /// A bird in `rect`, the box of a standing pose.
    pub fn draw(&self, role: usize, pose: Pose, rect: Rect, tint: Color, setting: Setting) {
        let Pose {
            frame,
            flip,
            lean,
            stretch,
            mood,
        } = pose;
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
        if page.as_ref().map(|bank| bank.role) != Some(role) {
            *page = Some(Bank::load(role));
        }
        let bank = page.as_ref().unwrap();
        let index = drawing(frame);
        let side = rect.w;
        let (bounds, turn, about) = match lean {
            Some(lean) => aloft(index, rect, flip, lean),
            None => (flight_bounds(index, rect), 0., rect.center()),
        };
        let placed = |tex: &Texture2D| Placed {
            src: cell(index, 9, tex.width() / 9.),
            rect: bounds,
            flip,
            turn,
            about,
        };
        let (ink, halo) = (placed(&bank.ink), placed(&bank.halo));
        let painted = || {
            ink.plain(&bank.ink, tint);
            self.faces.draw(role, index, mood, &ink, tint);
        };
        let hold = match lean {
            Some(_) => about,
            None => vec2(rect.center().x, rect.y + rect.h * TOES),
        };
        stretched(hold, stretch, || {
            let Some(Lighting { light, rim, wash }) = setting.lighting() else {
                return painted();
            };
            let lit = |color: Color, strength: f32| Color {
                a: strength * tint.a,
                ..color
            };
            // Light falls from above and shade gathers below, level on the
            // glass however the bird is turned. `height` runs from about
            // -0.3 at the top of a bird to 0.3 at its feet.
            let height = |y: f32| (y - rect.center().y) / side;
            let fall = |slope: f32, from: f32, strength: f32, color: Color| {
                move |y: f32| lit(color, strength * smooth(from + height(y) * slope))
            };
            // Behind the bird the shade slips down and the glow up, and each
            // shows along its own side of the outline.
            halo.slipped(vec2(0.004, 0.026) * side)
                .graded(&bank.halo, fall(1.7, 0.55, rim.1, light.below));
            halo.slipped(vec2(-0.004, -0.018) * side)
                .graded(&bank.halo, fall(-1.7, 0.62, rim.0, light.above));
            painted();
            // Across the bird, a little of both.
            halo.graded(&bank.halo, fall(-2.2, 0.5, wash.0, light.above));
            halo.graded(&bank.halo, fall(2., 0.45, wash.1, light.below));
        });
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
        for id in 0..POSE_COUNT {
            assert!((flight_bounds(id, r).center() - r.center()).length() < 0.001);
        }
        assert_eq!(flight_bounds(0, r), r);
        assert_eq!(flight_bounds(43, r), r);
        assert!((flight_bounds(7, r).w * 0.085 - r.w * 0.1265).abs() < 0.001);
        // Of the greetings and the drawings between, only those in the air
        // are drawn smaller: four greetings, and the steps of rise and fall.
        for drawing in 57..POSE_COUNT {
            assert_eq!(
                flight_bounds(drawing, r) == r,
                !(62..=65).contains(&drawing) && drawing < 71
            );
        }
    }
    #[test]
    fn a_halo_is_a_little_wider_than_its_drawing_and_stays_in_its_own_cell() {
        let full = bank(0);
        for bank in [halved(&full), full] {
            let halo = halo(&bank);
            let step = bank.width() / 9 / HALO;
            assert_eq!(halo.dimensions(), (9 * HALO, bank.height() / step));
            for pose in 0..POSE_COUNT as u32 {
                let (left, top) = (pose % 9 * HALO, pose / 9 * HALO);
                let cells = || (0..HALO * HALO).map(|i| (left + i % HALO, top + i / HALO));
                // A texel of the halo stands for a block of the drawing.
                let ink =
                    |x: u32, y: u32| bank.get_pixel(x * step + step / 2, y * step + step / 2)[3];
                let drawn = cells().filter(|&(x, y)| ink(x, y) > 127).count();
                let soft = cells()
                    .filter(|&(x, y)| halo.get_pixel(x, y)[3] > 24)
                    .count();
                assert!(soft > drawn + drawn / 8, "pose {pose}: {soft} over {drawn}");
                assert!(soft < drawn * 2, "pose {pose}: {soft} over {drawn}");
                // Nothing for a neighbouring drawing to pick up.
                for i in 0..HALO {
                    for (x, y) in [(0, i), (HALO - 1, i), (i, 0), (i, HALO - 1)] {
                        assert_eq!(halo.get_pixel(left + x, top + y)[3], 0, "pose {pose}");
                    }
                }
            }
        }
    }
    #[test]
    fn the_bell_curve_is_the_one_in_the_tables() {
        for (x, below) in [(-1.45, 0.07353), (0., 0.5), (0.35, 0.63683), (2., 0.97725)] {
            assert!((bell(x) - below).abs() < 1e-4, "{x}: {}", bell(x));
        }
    }
    #[test]
    fn every_gesture_and_flight_drawing_is_addressable() {
        let mut used = [false; POSE_COUNT];
        for i in 0..192 + POSE_COUNT - 57 {
            used[drawing(i)] = true;
        }
        assert!(used.iter().all(|&u| u));
        assert_eq!(
            [
                drawing(0),
                drawing(1),
                drawing(6),
                drawing(124),
                drawing(201),
                drawing(205),
                drawing(217)
            ],
            [0, 1, 3, 42, 66, 70, 82]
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
                assert_eq!(
                    img.dimensions(),
                    (columns * size, n.div_ceil(columns) * size)
                );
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
