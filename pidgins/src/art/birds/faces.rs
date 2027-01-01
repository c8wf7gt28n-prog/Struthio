//! A face in another mood. A bird's sheet shows the face of the cover
//! painting: eyes wide, and the bill open in a laugh. The studio cut the
//! same face into small pieces in other moods, with each eye half shut and
//! shut and the bill shut by thirds, and says where on the painting each
//! one lies. Laid over the head and carried by its joints, they let a bird
//! blink and shut its bill however it holds itself.
use super::parts::{HIGH, PITCH, WIDE};
use ::image::{imageops, RgbaImage};
use macroquad::prelude::*;
use serde::Deserialize;
use std::sync::LazyLock;

/// How far an eye has shut.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Lids {
    #[default]
    Open,
    Half,
    Shut,
}

/// How far the bill has shut, from the laugh it was painted in.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Bill {
    #[default]
    Open,
    Ajar,
    Half,
    Shut,
}

impl Bill {
    const STAGES: [Self; 4] = [Self::Open, Self::Ajar, Self::Half, Self::Shut];
    /// The bill one stage nearer to `aim`.
    pub fn toward(self, aim: Self) -> Self {
        let stage = self as usize;
        Self::STAGES[match self.cmp(&aim) {
            std::cmp::Ordering::Less => stage + 1,
            std::cmp::Ordering::Equal => stage,
            std::cmp::Ordering::Greater => stage - 1,
        }]
    }
}

/// What a bird's face is doing. At rest it is the face of the painting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Mood {
    /// The eye on the near side of the bill, and the one beyond it.
    pub near: Lids,
    pub far: Lids,
    pub bill: Bill,
}

impl Mood {
    /// A face with both eyes shut, as the studio drew a blink.
    pub const BLINK: Self = Self {
        near: Lids::Shut,
        far: Lids::Shut,
        bill: Bill::Open,
    };
}

/// A piece on the painting, in its pixels: left, top, width and height.
/// Then its place in the first row of the studio's sheet, in texels.
type Piece = [f32; 6];

#[derive(Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Pieces {
    near_half: Piece,
    near_shut: Piece,
    far_half: Piece,
    far_shut: Piece,
    bill_ajar: Piece,
    bill_half: Piece,
    bill_shut: Piece,
}

/// Where the studio put everything.
#[derive(Deserialize)]
struct Map {
    /// The size of the studio's sheet, and its texels to a pixel of the
    /// painting.
    sheet: [u32; 2],
    detail: f32,
    /// The birds that wear this face, a row of the sheet each, and how far
    /// apart the rows are.
    birds: Vec<usize>,
    row: u32,
    pieces: Pieces,
}

/// Where a bird's own row of the studio's sheet goes on its texture, in
/// texels: under the shapes of its parts.
pub(super) const SHELF: [u32; 2] = [520, 444];

/// A piece as a bird's texture holds it: a lattice of points of the
/// painting, row by row, where each is on the texture, and the corners of
/// its triangles.
pub(super) struct Patch {
    pub points: Vec<Vec2>,
    pub texels: Vec<Vec2>,
    pub corners: Vec<u16>,
}

impl Patch {
    fn cut(piece: &Piece, detail: f32) -> Self {
        let [left, top, wide, high, across, down] = *piece;
        let cells = [wide, high].map(|side| (side / PITCH).ceil() as u16);
        let place = vec2(SHELF[0] as f32 + across, SHELF[1] as f32 + down);
        let size = vec2(WIDE as f32, HIGH as f32);
        let lattice = (0..=cells[1]).flat_map(|j| (0..=cells[0]).map(move |i| (i, j)));
        let (mut points, mut texels, mut corners) = (vec![], vec![], vec![]);
        for (i, j) in lattice {
            let within = vec2(wide, high) * vec2(i as f32, j as f32)
                / vec2(cells[0] as f32, cells[1] as f32);
            points.push(vec2(left, top) + within);
            texels.push((place + within * detail) / size);
            if i < cells[0] && j < cells[1] {
                let a = j * (cells[0] + 1) + i;
                let b = a + cells[0] + 1;
                corners.extend([a, a + 1, b, b, a + 1, b + 1]);
            }
        }
        Self {
            points,
            texels,
            corners,
        }
    }
}

/// The face the studio cut up, as the game lays it.
struct Face {
    map: Map,
    /// The two stages of the near eye's lids, then of the far eye's, then
    /// the three of the bill.
    patches: [Patch; 7],
}

static FACE: LazyLock<Face> = LazyLock::new(|| {
    let map: Map = serde_json::from_slice(include_bytes!("../../../assets/art/birds/moods.json"))
        .expect("the map of the moods");
    let pieces = &map.pieces;
    let patches = [
        &pieces.near_half,
        &pieces.near_shut,
        &pieces.far_half,
        &pieces.far_shut,
        &pieces.bill_ajar,
        &pieces.bill_half,
        &pieces.bill_shut,
    ]
    .map(|piece| Patch::cut(piece, map.detail));
    Face { map, patches }
});

/// The pieces that make the face of the painting into `mood`.
pub(super) fn laid(mood: Mood) -> impl Iterator<Item = &'static Patch> {
    let lids = |lids: Lids, half: usize| match lids {
        Lids::Open => None,
        Lids::Half => Some(half),
        Lids::Shut => Some(half + 1),
    };
    let bill = match mood.bill {
        Bill::Open => None,
        Bill::Ajar => Some(4),
        Bill::Half => Some(5),
        Bill::Shut => Some(6),
    };
    [lids(mood.near, 0), lids(mood.far, 2), bill]
        .into_iter()
        .flatten()
        .map(|piece| &FACE.patches[piece])
}

fn studio() -> RgbaImage {
    ::image::load_from_memory(include_bytes!("../../../assets/art/birds/moods.webp"))
        .expect("the sheet of moods")
        .into_rgba8()
}

/// Put a bird's own pieces on its texture, and say whether it has any:
/// only the birds with the head of the painting wear its face.
pub(super) fn paste(role: usize, texture: &mut RgbaImage) -> bool {
    let map = &FACE.map;
    let Some(row) = map.birds.iter().position(|&bird| bird == role) else {
        return false;
    };
    let studio = studio();
    let pieces = imageops::crop_imm(&studio, 0, row as u32 * map.row, map.sheet[0], map.row);
    imageops::replace(texture, &*pieces, i64::from(SHELF[0]), i64::from(SHELF[1]));
    true
}

/// Let the colour of everything on a sheet run `reach` texels out into the
/// clear around it. A texel drawn between a clear one and a coloured one
/// takes half its colour from each, and the clear one's must not be black.
pub(super) fn bleed(sheet: &mut RgbaImage, reach: usize) {
    let (wide, high) = (sheet.width() as usize, sheet.height() as usize);
    let mut coloured: Vec<bool> = sheet.pixels().map(|texel| texel[3] > 0).collect();
    for _ in 0..reach {
        let known = coloured.clone();
        for at in (0..wide * high).filter(|&at| !known[at]) {
            let (x, y) = (at % wide, at / wide);
            let beside = [
                (x > 0).then(|| at - 1),
                (x + 1 < wide).then(|| at + 1),
                (y > 0).then(|| at - wide),
                (y + 1 < high).then(|| at + wide),
            ];
            let mut sum = [0u32; 3];
            let mut count = 0;
            for near in beside.into_iter().flatten().filter(|&near| known[near]) {
                let texel = sheet.as_raw()[near * 4..near * 4 + 3].iter();
                sum.iter_mut()
                    .zip(texel)
                    .for_each(|(sum, &c)| *sum += u32::from(c));
                count += 1;
            }
            if count > 0 {
                let texel = &mut sheet.as_mut()[at * 4..at * 4 + 3];
                texel
                    .iter_mut()
                    .zip(sum)
                    .for_each(|(c, sum)| *c = (sum / count) as u8);
                coloured[at] = true;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn every(pieces: &Pieces) -> [&Piece; 7] {
        [
            &pieces.near_half,
            &pieces.near_shut,
            &pieces.far_half,
            &pieces.far_shut,
            &pieces.bill_ajar,
            &pieces.bill_half,
            &pieces.bill_shut,
        ]
    }

    #[test]
    fn the_map_is_of_the_sheet_and_every_piece_has_a_clear_edge() {
        let (map, sheet) = (&FACE.map, studio());
        assert_eq!(map.sheet, [sheet.width(), sheet.height()]);
        assert_eq!(map.birds, [0, 1, 2, 3, 9]);
        assert_eq!(map.row * map.birds.len() as u32, sheet.height());
        assert!(SHELF[0] + sheet.width() <= WIDE && SHELF[1] + map.row <= HIGH);
        for piece in every(&map.pieces) {
            let [_, _, wide, high, across, down] = *piece;
            let texels = [wide * map.detail, high * map.detail, across, down];
            let whole = |side: &f32| (side - side.round()).abs() < 1e-3;
            assert!(texels.iter().all(whole), "{texels:?}");
            let [wide, high, across, down] = texels.map(|side| side.round() as u32);
            assert!(across + wide <= sheet.width() && down + high <= map.row);
            for bird in 0..map.birds.len() as u32 {
                let alpha =
                    |x: u32, y: u32| sheet.get_pixel(across + x, bird * map.row + down + y)[3];
                let mut changed = 0;
                for (x, y) in (0..wide * high).map(|i| (i % wide, i / wide)) {
                    // Shown at a quarter of its size, a piece still has a
                    // clear texel all round, and none of its neighbour's.
                    let edge = x < 4 || y < 4 || x + 4 >= wide || y + 4 >= high;
                    assert!(!edge || alpha(x, y) == 0, "a piece spills at {x}, {y}");
                    changed += u32::from(alpha(x, y) > 200);
                }
                assert!(
                    changed > 40,
                    "a piece of bird {bird} changes {changed} texels"
                );
            }
        }
    }

    #[test]
    fn a_patch_covers_its_piece_on_the_painting_and_on_the_texture() {
        let map = &FACE.map;
        let size = vec2(WIDE as f32, HIGH as f32);
        for (piece, patch) in every(&map.pieces).into_iter().zip(&FACE.patches) {
            let [left, top, wide, high, across, down] = *piece;
            let (first, last) = (0, patch.points.len() - 1);
            assert_eq!(patch.points[first], vec2(left, top));
            assert!((patch.points[last] - vec2(left + wide, top + high)).length() < 1e-3);
            let corner = vec2(SHELF[0] as f32 + across, SHELF[1] as f32 + down);
            assert!((patch.texels[first] * size - corner).length() < 1e-3);
            let far = corner + vec2(wide, high) * map.detail;
            assert!((patch.texels[last] * size - far).length() < 1e-2);
            // No cell is wider than a cell of the body under it.
            assert!(patch.points[1].x - patch.points[0].x <= PITCH);
            assert!(patch
                .corners
                .iter()
                .all(|&corner| usize::from(corner) <= last));
            assert_eq!(patch.corners.len() % 6, 0);
        }
    }

    #[test]
    fn a_bird_with_another_head_has_no_pieces() {
        let mut texture = RgbaImage::new(WIDE, HIGH);
        assert!(!paste(4, &mut texture));
        assert!(texture.pixels().all(|texel| texel[3] == 0));
        assert!(paste(9, &mut texture));
        let inked = |x: u32, y: u32| texture.get_pixel(x, y)[3] > 0;
        let (wide, high) = (FACE.map.sheet[0], FACE.map.row);
        for (x, y) in (0..WIDE * HIGH).map(|i| (i % WIDE, i / WIDE)) {
            let shelf = (SHELF[0]..SHELF[0] + wide).contains(&x)
                && (SHELF[1]..SHELF[1] + high).contains(&y);
            assert!(shelf || !inked(x, y), "a piece off its shelf at {x}, {y}");
        }
        assert!((0..wide).any(|x| inked(SHELF[0] + x, SHELF[1] + high / 2)));
    }

    #[test]
    fn a_mood_lays_only_the_pieces_that_change_the_painted_face() {
        let asleep = Mood {
            near: Lids::Shut,
            far: Lids::Half,
            bill: Bill::Shut,
        };
        let laid = |mood| -> Vec<*const Patch> { laid(mood).map(std::ptr::from_ref).collect() };
        let patch = |piece: usize| std::ptr::from_ref(&FACE.patches[piece]);
        assert_eq!(laid(asleep), [patch(1), patch(2), patch(6)]);
        assert_eq!(laid(Mood::BLINK), [patch(1), patch(3)]);
        assert!(laid(Mood::default()).is_empty());
    }

    #[test]
    fn a_bill_moves_a_stage_at_a_time() {
        let mut bill = Bill::Open;
        let mut stages = vec![bill];
        for aim in [
            Bill::Shut,
            Bill::Shut,
            Bill::Shut,
            Bill::Shut,
            Bill::Ajar,
            Bill::Ajar,
        ] {
            bill = bill.toward(aim);
            stages.push(bill);
        }
        use Bill::*;
        assert_eq!(stages, [Open, Ajar, Half, Shut, Shut, Half, Ajar]);
    }

    #[test]
    fn colour_runs_out_into_the_clear_and_stays_clear() {
        let mut sheet = RgbaImage::new(7, 1);
        sheet.put_pixel(3, 0, [200, 100, 50, 255].into());
        bleed(&mut sheet, 2);
        let texels: Vec<[u8; 4]> = sheet.pixels().map(|texel| texel.0).collect();
        let (clear, run) = ([0, 0, 0, 0], [200, 100, 50, 0]);
        assert_eq!(
            texels,
            [clear, run, run, [200, 100, 50, 255], run, run, clear]
        );
    }
}
