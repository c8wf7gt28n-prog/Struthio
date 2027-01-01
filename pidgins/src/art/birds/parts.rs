//! The parts of a bird's painting, cut apart for the game to move. The
//! studio lays the six parts of every bird out on a sheet, alike for all of
//! them. Here each part gets a lattice of points for a skeleton to carry,
//! and each bird a texture: its sheet, and beside it the soft shape of
//! every part, which is the glow and the shade of a room's light, and the
//! pieces of its face in other moods.
use super::faces;
use super::figure::{Part, ORDER};
use ::image::RgbaImage;
use macroquad::miniquad::{FilterMode as Filter, MipmapFilterMode};
use macroquad::prelude::*;
use serde::Deserialize;
use std::sync::LazyLock;

macro_rules! sheets {
    ($($id:literal),+) => { [$(include_bytes!(concat!("../../../assets/art/birds/parts", $id, ".webp")) as &[u8]),+] }
}
static SHEETS: [&[u8]; 10] = sheets!(0, 1, 2, 3, 4, 5, 6, 7, 8, 9);

/// A part as the studio placed it: its box on the painting, left, top,
/// width and height in the painting's pixels, then the corner of that box
/// on the sheet, in texels.
type Place = [f32; 6];

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Places {
    distant_wing: Place,
    tail: Place,
    right_foot: Place,
    left_foot: Place,
    body: Place,
    wing: Place,
}

/// Where the studio put everything.
#[derive(Deserialize)]
struct Map {
    /// The side of the studio's sheet, and its texels to a pixel of the
    /// painting.
    side: u32,
    detail: f32,
    parts: Places,
}

/// A bird's texture: the studio's sheet in its left half, the shapes and
/// the face in its right. Both sides are powers of two, as the oldest
/// browsers need of a texture that is shown smaller than it is.
pub(super) const WIDE: u32 = 1024;
pub(super) const HIGH: u32 = 512;
/// How far apart the points of a lattice are at most, in the painting's
/// pixels. A phone shows that as eight of its own.
pub(super) const PITCH: f32 = 32.;
/// How far round a part its shape is kept, in the painting's pixels.
const FRINGE: f32 = 32.;
/// Texels of a shape to a pixel of the painting.
const COARSE: f32 = 0.25;
/// How far a shape is blurred each way, in its texels, three times over:
/// near enough to a bell curve two and a half texels wide.
const BLUR: usize = 2;
/// Where along that curve a shape ends, outside its part, and where it is
/// whole, inside.
const EDGE: (f32, f32) = (-1.65, 0.4);

/// A part's lattice: points of the painting across the part's box and once
/// more a fringe beyond it, row by row.
pub(super) struct Lattice {
    pub part: Part,
    pub points: Vec<Vec2>,
    /// Where each point is on a bird's texture: in the painting of the
    /// part, and in its shape.
    pub ink: Vec<Vec2>,
    pub shape: Vec<Vec2>,
    /// The cells across and down, fringe and all.
    across: usize,
    down: usize,
    /// The part's box on the sheet and its shape's on the texture, in
    /// texels: left, top, width and height.
    painted: [u32; 4],
    shaped: [u32; 4],
    /// The texels of the sheet, each way, to one of a shape.
    block: i64,
}

impl Lattice {
    /// The corners of a cell, as two triangles.
    fn corners(&self, cell: usize) -> [u16; 6] {
        let (i, j) = (cell % self.across, cell / self.across);
        let a = (j * (self.across + 1) + i) as u16;
        let b = a + self.across as u16 + 1;
        [a, a + 1, b, b, a + 1, b + 1]
    }
    /// Whether a cell lies in the part's own box, not in its fringe.
    fn inner(&self, cell: usize) -> bool {
        let (i, j) = (cell % self.across, cell / self.across);
        (1..self.across - 1).contains(&i) && (1..self.down - 1).contains(&j)
    }
    /// The texels a cell covers, through one of its two maps, with one
    /// more all round: left, top, right, bottom.
    fn texels(&self, cell: usize, map: &[Vec2]) -> [u32; 4] {
        let [a, .., d] = self.corners(cell);
        let size = vec2(WIDE as f32, HIGH as f32);
        let (low, high) = (map[a as usize] * size, map[d as usize] * size);
        [
            (low.x.floor() as u32).saturating_sub(1),
            (low.y.floor() as u32).saturating_sub(1),
            (high.x.ceil() as u32 + 1).min(WIDE),
            (high.y.ceil() as u32 + 1).min(HIGH),
        ]
    }
}

/// The lattices of the six parts, in the order they are painted.
pub(super) static LATTICES: LazyLock<[Lattice; 6]> = LazyLock::new(|| {
    let map: Map = serde_json::from_slice(include_bytes!("../../../assets/art/birds/parts.json"))
        .expect("the map of the parts");
    let parts = &map.parts;
    let places = [
        parts.distant_wing,
        parts.tail,
        parts.right_foot,
        parts.left_foot,
        parts.body,
        parts.wing,
    ];
    // The shapes go on shelves in the right half, the tallest first, and
    // stop short of the shelf the face is kept on.
    let shaped = |place: &Place| {
        [place[2], place[3]].map(|side| ((side + 2. * FRINGE) * COARSE).ceil() as u32)
    };
    let mut tallest_first: Vec<usize> = (0..6).collect();
    tallest_first.sort_by_key(|&i| std::cmp::Reverse(shaped(&places[i])[1]));
    let mut corners = [[0u32; 2]; 6];
    let (mut across, mut down, mut shelf) = (0, 0, 0);
    for i in tallest_first {
        let [wide, high] = shaped(&places[i]).map(|side| side + 2);
        if across + wide > WIDE - map.side {
            (across, down, shelf) = (0, down + shelf, 0);
        }
        corners[i] = [map.side + across + 1, down + 1];
        across += wide;
        shelf = shelf.max(high);
        assert!(
            down + shelf <= faces::SHELF[1],
            "the shapes run into the face"
        );
    }
    std::array::from_fn(|i| {
        let [left, top, wide, high, sheet_x, sheet_y] = places[i];
        let lines = |from: f32, length: f32| {
            let cells = (length / PITCH).ceil().max(1.);
            let inner = (0..=cells as usize).map(move |k| from + length * k as f32 / cells);
            std::iter::once(from - FRINGE)
                .chain(inner)
                .chain(std::iter::once(from + length + FRINGE))
                .collect::<Vec<f32>>()
        };
        let (xs, ys) = (lines(left, wide), lines(top, high));
        let points: Vec<Vec2> = ys
            .iter()
            .flat_map(|&y| xs.iter().map(move |&x| vec2(x, y)))
            .collect();
        let size = vec2(WIDE as f32, HIGH as f32);
        let corner = vec2(left, top);
        let [shape_x, shape_y] = corners[i].map(|side| side as f32);
        let [shape_wide, shape_high] = shaped(&places[i]);
        Lattice {
            part: ORDER[i],
            ink: points
                .iter()
                .map(|&p| (vec2(sheet_x, sheet_y) + (p - corner) * map.detail) / size)
                .collect(),
            shape: points
                .iter()
                .map(|&p| (vec2(shape_x, shape_y) + (p - corner + FRINGE) * COARSE) / size)
                .collect(),
            points,
            across: xs.len() - 1,
            down: ys.len() - 1,
            painted: [
                sheet_x as u32,
                sheet_y as u32,
                (wide * map.detail) as u32,
                (high * map.detail) as u32,
            ],
            shaped: [shape_x as u32, shape_y as u32, shape_wide, shape_high],
            block: (map.detail / COARSE) as i64,
        }
    })
});

/// The cells of each part's lattice that have paint in them on one bird's
/// texture, and those that have shape, as the corners of their triangles.
pub(super) struct Cells {
    pub ink: [Vec<u16>; 6],
    pub shape: [Vec<u16>; 6],
}

impl Cells {
    pub(super) fn of(image: &RgbaImage) -> Self {
        let cells = |lattice: &Lattice, map: &[Vec2], inner: bool| -> Vec<u16> {
            (0..lattice.across * lattice.down)
                .filter(|&cell| !inner || lattice.inner(cell))
                .filter(|&cell| {
                    let [left, top, right, bottom] = lattice.texels(cell, map);
                    (top..bottom).any(|y| (left..right).any(|x| image.get_pixel(x, y)[3] > 0))
                })
                .flat_map(|cell| lattice.corners(cell))
                .collect()
        };
        Self {
            ink: std::array::from_fn(|i| cells(&LATTICES[i], &LATTICES[i].ink, true)),
            shape: std::array::from_fn(|i| cells(&LATTICES[i], &LATTICES[i].shape, false)),
        }
    }
}

/// One bird's parts: its texture, and the cells of it to draw.
pub(super) struct Sheet {
    pub texture: Texture2D,
    pub ink: [Vec<u16>; 6],
    pub shape: [Vec<u16>; 6],
    /// Whether the texture holds the pieces of a face in other moods.
    pub face: bool,
}

impl Sheet {
    pub(super) fn load(role: usize) -> Self {
        let (image, face) = composed(role);
        let texture = Texture2D::from_rgba8(WIDE as u16, HIGH as u16, &image);
        // A phone shows a bird at about half the size it is kept at. Let
        // it read the texture at the size it shows it.
        let id = texture.raw_miniquad_id();
        // SAFETY: the renderer belongs to the thread that paints, which is
        // this one, and the borrow ends with this function.
        let gl = unsafe { get_internal_gl() }.quad_context;
        gl.texture_generate_mipmaps(id);
        gl.texture_set_min_filter(id, Filter::Linear, MipmapFilterMode::Linear);
        gl.texture_set_mag_filter(id, Filter::Linear);
        let Cells { ink, shape } = Cells::of(&image);
        Self {
            texture,
            ink,
            shape,
            face,
        }
    }
}

/// A bird's texture: the studio's sheet, the shape of every part beside
/// it, and the pieces of its face if it wears the face of the painting,
/// which this says. Colour runs out into the clear round everything.
pub(super) fn composed(role: usize) -> (RgbaImage, bool) {
    let sheet = ::image::load_from_memory(SHEETS[role])
        .expect("a sheet of parts")
        .into_rgba8();
    let mut image = RgbaImage::new(WIDE, HIGH);
    ::image::imageops::replace(&mut image, &sheet, 0, 0);
    // A softened shape holds less of itself the farther out it is, as a
    // bell curve falls. The shape ends a set way out and is whole a little
    // way in.
    let (none, whole) = (bell(EDGE.0), bell(EDGE.1));
    for lattice in LATTICES.iter() {
        let [left, top, wide, high] = lattice.shaped;
        let mut field = covered(&sheet, lattice);
        soften(&mut field, wide as usize, BLUR);
        for (i, v) in field.into_iter().enumerate() {
            let cover = ((v - none) / (whole - none)).clamp(0., 1.);
            let (x, y) = (i as u32 % wide, i as u32 / wide);
            // Nothing at the edge for a neighbour to pick up.
            let inside = (1..wide - 1).contains(&x) && (1..high - 1).contains(&y);
            let alpha = if inside { (255. * cover) as u8 } else { 0 };
            image.put_pixel(left + x, top + y, [255, 255, 255, alpha].into());
        }
    }
    let face = faces::paste(role, &mut image);
    // Shown at a quarter of its size, a texel takes its colour from
    // sixteen, and a clear one's must not be black.
    faces::bleed(&mut image, 4);
    (image, face)
}

/// How much of each texel of a part's shape the part covers, before any
/// softening.
fn covered(sheet: &RgbaImage, lattice: &Lattice) -> Vec<f32> {
    let [left, top, wide, high] = lattice.painted;
    let [_, _, shape_wide, shape_high] = lattice.shaped;
    // A texel of the shape stands for a block of the sheet's.
    let block = lattice.block;
    let fringe = (FRINGE * COARSE) as i64;
    (0..shape_wide as i64 * shape_high as i64)
        .map(|i| {
            let (x, y) = (
                i % shape_wide as i64 - fringe,
                i / shape_wide as i64 - fringe,
            );
            let texels = (0..block * block).map(|k| (x * block + k % block, y * block + k / block));
            let inked: u32 = texels
                .filter(|&(x, y)| (0..wide as i64).contains(&x) && (0..high as i64).contains(&y))
                .map(|(x, y)| u32::from(sheet.get_pixel(left + x as u32, top + y as u32)[3]))
                .sum();
            inked as f32 / (255 * block * block) as f32
        })
        .collect()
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

/// Blur a field three times each way: near enough to a bell curve.
fn soften(field: &mut [f32], wide: usize, reach: usize) {
    let high = field.len() / wide;
    let span = (2 * reach + 1) as f32;
    let mut next = vec![0f32; field.len()];
    for _ in 0..3 {
        // Along the rows, then down the columns. Past an edge there is
        // nothing.
        for (step, count) in [(1, wide), (wide, high)] {
            for (i, v) in next.iter_mut().enumerate() {
                let at = i / step % count;
                let (from, to) = (at.saturating_sub(reach), (at + reach).min(count - 1));
                let line = i - at * step;
                *v = (from..=to).map(|k| field[line + k * step]).sum::<f32>() / span;
            }
            field.copy_from_slice(&next);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_part_and_every_shape_has_room_of_its_own_on_the_texture() {
        let mut boxes: Vec<[u32; 4]> = LATTICES
            .iter()
            .flat_map(|lattice| [lattice.painted, lattice.shaped])
            .collect();
        boxes.push([faces::SHELF[0], faces::SHELF[1], WIDE - faces::SHELF[0], 60]);
        for (i, a) in boxes.iter().enumerate() {
            assert!(a[0] + a[2] <= WIDE && a[1] + a[3] <= HIGH, "box {i}");
            for b in &boxes[..i] {
                let apart = a[0] + a[2] <= b[0]
                    || b[0] + b[2] <= a[0]
                    || a[1] + a[3] <= b[1]
                    || b[1] + b[3] <= a[1];
                assert!(apart, "box {i} lies on another");
            }
        }
    }

    #[test]
    fn a_lattice_spans_its_part_and_a_fringe_beyond() {
        for lattice in LATTICES.iter() {
            assert_eq!(
                lattice.points.len(),
                (lattice.across + 1) * (lattice.down + 1)
            );
            let (first, last) = (lattice.points[0], *lattice.points.last().unwrap());
            let [left, top, wide, high] = lattice.painted.map(|side| side as f32);
            // The first point of the part's own box is the corner of its
            // painting, and the last is the far corner.
            let size = vec2(WIDE as f32, HIGH as f32);
            let corner = lattice.ink[lattice.across + 2] * size;
            assert!(
                (corner - vec2(left, top)).length() < 0.01,
                "{:?}",
                lattice.part
            );
            let far = lattice.ink[lattice.points.len() - lattice.across - 3] * size;
            assert!(
                (far - vec2(left + wide, top + high)).length() < 1.,
                "{:?}",
                lattice.part
            );
            assert!(last.x - first.x > 2. * FRINGE && last.y - first.y > 2. * FRINGE);
            let step = lattice.points[2].x - lattice.points[1].x;
            assert!(step > PITCH / 2. && step <= PITCH, "{:?}", lattice.part);
        }
    }

    #[test]
    fn a_shape_is_a_little_wider_than_its_part_and_fades_out_within_its_box() {
        for role in [0, 5] {
            let (image, _) = composed(role);
            for lattice in LATTICES.iter() {
                let [left, top, wide, high] = lattice.shaped;
                let alpha = |x: u32, y: u32| image.get_pixel(left + x, top + y)[3];
                for x in 0..wide {
                    assert_eq!(
                        (alpha(x, 0), alpha(x, high - 1)),
                        (0, 0),
                        "{:?}",
                        lattice.part
                    );
                }
                for y in 0..high {
                    assert_eq!(
                        (alpha(0, y), alpha(wide - 1, y)),
                        (0, 0),
                        "{:?}",
                        lattice.part
                    );
                }
                let soft = (0..wide * high)
                    .filter(|i| alpha(i % wide, i / wide) > 24)
                    .count();
                let [left, top, wide, high] = lattice.painted;
                let drawn = (0..wide * high)
                    .filter(|i| image.get_pixel(left + i % wide, top + i / wide)[3] > 127)
                    .count();
                // A texel of a shape stands for four of the painting.
                assert!(
                    soft * 4 > drawn + drawn / 8,
                    "{:?}: {soft} over {drawn}",
                    lattice.part
                );
                assert!(
                    soft * 4 < drawn * 3,
                    "{:?}: {soft} over {drawn}",
                    lattice.part
                );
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
    fn colour_runs_out_into_the_clear_round_a_part() {
        // A texel shown at half size takes a quarter of its colour from
        // each of four, and a clear one's must not be black.
        let (image, face) = composed(0);
        assert!(face);
        let [left, top, wide, high] = LATTICES[4].painted;
        let mut checked = 0;
        for y in top + 2..top + high - 2 {
            for x in left + 2..left + wide - 2 {
                let clear_by_paint = image.get_pixel(x, y)[3] == 0
                    && [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)]
                        .into_iter()
                        .any(|(x, y)| image.get_pixel(x, y)[3] > 0);
                if clear_by_paint {
                    let texel = image.get_pixel(x, y);
                    assert!(
                        texel[0].max(texel[1]).max(texel[2]) > 40,
                        "black at {x}, {y}"
                    );
                    checked += 1;
                }
            }
        }
        assert!(checked > 200);
    }
}
