//! A bird is painted once, in six parts, and drawn from them live: a
//! skeleton carries every part to where the bird's figure holds it at that
//! instant, so a bird moves through every pose between two and never swaps
//! one drawing for the next.
//! Keep only four regular roles, one boss, one extra character and two
//! active portrait banks resident. The icon grid lets the Book show
//! everyone at once.
use super::{blit, smooth, texture, Light, POSES};
use macroquad::prelude::*;
use std::cell::RefCell;

mod arcade;
mod faces;
mod figure;
mod parts;
pub use faces::{Bill, Lids, Mood};
pub use figure::{Figure, STANDING, STRIDE, UPRIGHT};
use figure::{Part, Skeleton, CELL, DRAWINGS, TOE_LINE};
use parts::{Sheet, LATTICES};

macro_rules! pages {
    ($name:literal, $($id:literal),+) => { [$(include_bytes!(concat!("../../assets/art/birds/", $name, $id, ".webp")) as &[u8]),+] }
}
static FACE: [&[u8]; 10] = pages!("face", 0, 1, 2, 3, 4, 5, 6, 7, 8, 9);
const ICONS: &[u8] = include_bytes!("../../assets/art/birds/icons.webp");
type Page = (usize, Texture2D);
/// The portraits each bird has: poses 0, 1, 3 and 42, then the ten greetings.
const PORTRAITS: usize = 14;
/// How far down its box a standing bird's toes rest.
pub const TOES: f32 = TOE_LINE / CELL;
/// The most corners a bird's mesh has, and the most corners of triangles:
/// room for the whole of one bird in a single batch of the renderer, which
/// would otherwise cut the mesh short.
pub(super) const BATCH: (usize, usize) = (10_000, 20_000);

/// What a bird is shown against.
#[derive(Clone, Copy, PartialEq)]
pub enum Setting {
    /// A page of the Book, or the title: the painting alone.
    Page,
    /// A room, in the room's light.
    Room(Light),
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
        }
    }
}

/// How a bird is drawn at an instant.
#[derive(Clone, Copy)]
pub struct Pose {
    /// How it holds itself.
    pub figure: Figure,
    /// Whether it faces left.
    pub flip: bool,
    /// How much wider and taller than it was painted it is just now, about
    /// its toes on a perch and about its chest in the air.
    pub stretch: Vec2,
    /// What its face is doing.
    pub mood: Mood,
}

impl Pose {
    /// A frame of the studio's animation, as the studio drew it.
    pub fn painted(frame: usize, flip: bool) -> Self {
        let drawing = drawing(frame);
        Self {
            figure: Figure::painted(drawing),
            flip,
            stretch: Vec2::ONE,
            mood: if Figure::blinks(drawing) {
                Mood::BLINK
            } else {
                Mood::default()
            },
        }
    }
}

/// The mesh of the bird being drawn, and where its figure carries every
/// point of each of its parts on the glass, with the light left on it
/// there. Kept from one bird to the next, to be filled again.
struct Easel {
    mesh: Mesh,
    carried: [Vec<(Vec2, f32)>; 6],
}

impl Easel {
    /// Lay some cells of a lattice on the mesh: its points as they are
    /// carried, moved `slip` across the glass, each with its place on the
    /// texture and the colour `ink` gives its height on the glass and its
    /// light.
    fn lay(
        mesh: &mut Mesh,
        carried: &[(Vec2, f32)],
        texels: &[Vec2],
        corners: &[u16],
        slip: Vec2,
        ink: impl Fn(f32, f32) -> Color,
    ) {
        if corners.is_empty() {
            return;
        }
        let first = mesh.vertices.len() as u16;
        let corner = |(&(at, light), texel): (&(Vec2, f32), &Vec2)| {
            let at = at + slip;
            Vertex::new(at.x, at.y, 0., texel.x, texel.y, ink(at.y, light))
        };
        mesh.vertices.extend(carried.iter().zip(texels).map(corner));
        mesh.indices.extend(corners.iter().map(|at| first + at));
    }
}

pub(super) struct Birds {
    sheets: [RefCell<Option<(usize, Sheet)>>; 6],
    easel: RefCell<Easel>,
    gallery: RefCell<Vec<Page>>,
    icons: Texture2D,
    pilot: arcade::Sprite,
}

/// The drawing of a frame. The first 192 frames time the poses of the
/// studio's animation, and the ten greetings after them have a frame each.
fn drawing(frame: usize) -> usize {
    const GREETINGS: usize = DRAWINGS - 57;
    if frame < 192 {
        POSES[frame]
    } else {
        debug_assert!(frame < 192 + GREETINGS);
        57 + (frame - 192) % GREETINGS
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
/// The box a portrait of a drawing fills. The studio drew a bird in the
/// air smaller in its cell than one on its feet, and a portrait shows the
/// cell grown about its middle, so that the bird is one size in both.
fn framed(drawing: usize, rect: Rect) -> Rect {
    let grown = Figure::zoom(drawing) - 1.;
    Rect::new(
        rect.x - rect.w * grown * 0.5,
        rect.y - rect.h * grown * 0.5,
        rect.w * (1. + grown),
        rect.h * (1. + grown),
    )
}

impl Birds {
    pub fn load() -> Self {
        // The four regular roles stay resident; the other slots fill on demand.
        let mut resident = (0..4).map(|role| (role, Sheet::load(role)));
        Self {
            sheets: std::array::from_fn(|_| RefCell::new(resident.next())),
            easel: RefCell::new(Easel {
                mesh: Mesh {
                    vertices: Vec::with_capacity(BATCH.0),
                    indices: Vec::with_capacity(BATCH.1),
                    texture: None,
                },
                carried: Default::default(),
            }),
            gallery: RefCell::new(Vec::with_capacity(2)),
            icons: texture(ICONS),
            pilot: arcade::Sprite::load(
                include_bytes!("../../assets/art/arcade/pidgin.webp"),
                include_str!("../../assets/art/arcade/pidgin.json"),
            ),
        }
    }
    /// A frame of a bird's animation on a page of the Book or on the
    /// title, in `rect`, the box of a standing pose.
    pub fn page(&self, role: usize, frame: usize, rect: Rect, flip: bool, tint: Color) {
        // The large title and gallery poses use the full portrait master.
        if matches!(frame, 194 | 195) {
            return self.portrait(role, frame - 188, rect, flip, tint);
        }
        self.draw(role, Pose::painted(frame, flip), rect, tint, Setting::Page)
    }
    /// Pidgin as the player flies him, in `rect`, the box of a standing pose,
    /// where a unit is `density` pixels of the glass.
    pub fn pilot(&self, pose: Pose, rect: Rect, density: f32) {
        let toes = vec2(rect.center().x, rect.y + rect.h * TOES);
        // Two pixels of a phone's glass to one of the sprite, as near as half
        // a pixel allows.
        let grain = (density * 4. / 3.).round().max(2.) / 2.;
        self.pilot.draw(&pose, toes, density, grain, WHITE);
    }
    /// A bird in `rect`, the box of a standing pose.
    pub fn draw(&self, role: usize, pose: Pose, rect: Rect, tint: Color, setting: Setting) {
        let slot = match role {
            0..=3 => role,
            9 => 5,
            _ => 4,
        };
        let mut page = self.sheets[slot].borrow_mut();
        if page.as_ref().map(|(of, _)| *of) != Some(role) {
            *page = Some((role, Sheet::load(role)));
        }
        let (_, sheet) = page.as_ref().expect("a sheet was just loaded");
        let skeleton = Skeleton::new(&pose.figure);
        // From the box of the pose onto the glass. A stretch holds a bird
        // by its toes on a perch and by its chest in the air.
        let (side, unit) = (rect.w, rect.w / CELL);
        let on_glass = |at: Vec2| {
            let across = if pose.flip { CELL - at.x } else { at.x };
            rect.point() + vec2(across, at.y) * unit
        };
        let toes = vec2(rect.center().x, rect.y + rect.h * TOES);
        let hold = toes.lerp(on_glass(skeleton.chest()), pose.figure.air.clamp(0., 1.));
        let place = |at: Vec2| hold + (on_glass(at) - hold) * pose.stretch;

        let mut easel = self.easel.borrow_mut();
        let Easel { mesh, carried } = &mut *easel;
        mesh.vertices.clear();
        mesh.indices.clear();
        mesh.texture = Some(sheet.texture.clone());
        for (lattice, carried) in LATTICES.iter().zip(carried.iter_mut()) {
            carried.clear();
            carried.extend(lattice.points.iter().map(|&p| {
                let (at, light) = skeleton.carry(lattice.part, p);
                (place(at), light)
            }));
        }
        // The far wing comes out from behind the body as it opens.
        let shown = |part: Part| match part {
            Part::DistantWing => tint.a * skeleton.far,
            _ => tint.a,
        };
        // Light falls from above and shade gathers below, level on the
        // glass however the bird is turned. `height` runs from about -0.3
        // at the top of a bird to 0.3 at its feet.
        let height = |y: f32| (y - rect.center().y) / side;
        let fall = |slope: f32, from: f32, strength: f32, color: Color| {
            move |y: f32| Color {
                a: strength * smooth(from + height(y) * slope),
                ..color
            }
        };
        let lighting = setting.lighting();
        if let Some(Lighting { light, rim, .. }) = lighting {
            // Behind the bird the shade slips down and the glow up, and each
            // shows along its own side of the outline.
            for (slip, grade) in [
                (vec2(0.004, 0.026), fall(1.7, 0.55, rim.1, light.below)),
                (vec2(-0.004, -0.018), fall(-1.7, 0.62, rim.0, light.above)),
            ] {
                for (i, lattice) in LATTICES.iter().enumerate() {
                    let seen = shown(lattice.part);
                    Easel::lay(
                        mesh,
                        &carried[i],
                        &lattice.shape,
                        if seen > 0. { &sheet.shape[i] } else { &[] },
                        slip * side,
                        |y, _| {
                            let grade = grade(y);
                            grade.with_alpha(grade.a * seen)
                        },
                    );
                }
            }
        }
        for (i, lattice) in LATTICES.iter().enumerate() {
            let seen = shown(lattice.part);
            if seen <= 0. {
                continue;
            }
            Easel::lay(
                mesh,
                &carried[i],
                &lattice.ink,
                &sheet.ink[i],
                Vec2::ZERO,
                |_, light| Color::new(tint.r * light, tint.g * light, tint.b * light, seen),
            );
            if lattice.part == Part::Body && sheet.face {
                for patch in faces::laid(pose.mood) {
                    let first = mesh.vertices.len() as u16;
                    let corner = |(&p, texel): (&Vec2, &Vec2)| {
                        let at = place(skeleton.carry(Part::Body, p).0);
                        Vertex::new(at.x, at.y, 0., texel.x, texel.y, tint)
                    };
                    mesh.vertices
                        .extend(patch.points.iter().zip(&patch.texels).map(corner));
                    mesh.indices
                        .extend(patch.corners.iter().map(|at| first + at));
                }
            }
            let Some(Lighting { light, wash, .. }) = lighting else {
                continue;
            };
            // Across the part, a little of the glow and then of the shade,
            // as one coat.
            let (glow, shade) = (
                fall(-2.2, 0.5, wash.0, light.above),
                fall(2., 0.45, wash.1, light.below),
            );
            Easel::lay(
                mesh,
                &carried[i],
                &lattice.shape,
                &sheet.shape[i],
                Vec2::ZERO,
                |y, _| {
                    let (glow, shade) = (glow(y), shade(y));
                    let both = glow.a + shade.a - glow.a * shade.a;
                    if both <= 0. {
                        return BLANK;
                    }
                    let (under, over) = (glow.a * (1. - shade.a) / both, shade.a / both);
                    Color::new(
                        glow.r * under + shade.r * over,
                        glow.g * under + shade.g * over,
                        glow.b * under + shade.b * over,
                        both * seen,
                    )
                },
            );
        }
        debug_assert!(mesh.vertices.len() < BATCH.0 && mesh.indices.len() < BATCH.1);
        draw_mesh(mesh);
    }
    pub fn portrait(&self, role: usize, row: usize, rect: Rect, flip: bool, tint: Color) {
        debug_assert!(role < 10 && row < PORTRAITS);
        let rect = framed(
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
    use ::image::RgbaImage;

    #[test]
    fn a_portrait_in_the_air_is_shown_as_large_as_one_on_its_feet() {
        let r = Rect::new(31., 17., 46., 46.);
        for drawing in 0..DRAWINGS {
            assert!((framed(drawing, r).center() - r.center()).length() < 0.001);
        }
        assert_eq!(framed(0, r), r);
        assert_eq!(framed(43, r), r);
        assert!((framed(7, r).w * 0.085 - r.w * 0.1265).abs() < 0.001);
        // Of the greetings only the four in the air are drawn smaller.
        for drawing in 57..DRAWINGS {
            assert_eq!(framed(drawing, r) == r, !(62..=65).contains(&drawing));
        }
    }
    #[test]
    fn a_whole_bird_fits_one_batch_of_the_renderer() {
        // Three coats of every part's shape, its painting, and a face.
        let points: usize = LATTICES.iter().map(|lattice| lattice.points.len()).sum();
        assert!(4 * points + 3 * 30 < BATCH.0, "{points} points");
        for role in 0..10 {
            let cells = parts::Cells::of(&parts::composed(role).0);
            let corners = |cells: &[Vec<u16>; 6]| cells.iter().map(Vec::len).sum::<usize>();
            let (ink, shape) = (corners(&cells.ink), corners(&cells.shape));
            assert!(ink > 2000 && shape > ink, "role {role}: {ink}, {shape}");
            assert!(
                ink + 3 * shape + 3 * 100 < BATCH.1,
                "role {role}: {ink}, {shape}"
            );
        }
    }
    #[test]
    fn every_drawing_has_a_frame() {
        let mut used = [false; DRAWINGS];
        for i in 0..192 + DRAWINGS - 57 {
            used[drawing(i)] = true;
        }
        assert!(used.iter().all(|&u| u));
        assert_eq!([0, 1, 6, 124, 192, 201].map(drawing), [0, 1, 3, 42, 57, 66]);
    }
    #[test]
    fn every_portrait_bank_has_the_expected_ink_and_gutters() {
        for (role, bytes) in FACE.into_iter().enumerate() {
            let (columns, size, n) = (4, 384, PORTRAITS as u32);
            let img = ::image::load_from_memory(bytes).unwrap().into_rgba8();
            assert_eq!(
                img.dimensions(),
                (columns * size, n.div_ceil(columns) * size)
            );
            for id in 0..n {
                let (x, y) = ((id % columns) * size, (id / columns) * size);
                let ink =
                    (0..size).any(|dy| (0..size).any(|dx| img.get_pixel(x + dx, y + dy)[3] > 0));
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
            for face in [0, shot.expression()] {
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
