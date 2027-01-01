//! A face in another mood. The sheets show every pose with the face of the
//! cover painting: eyes wide, and the bill open in a laugh. The studio cut
//! the same face into small pieces in other moods, with each eye half shut
//! and shut and the bill shut by thirds, and says where on the painting
//! each one lies. Laid over a drawing, turned and scaled as its pose
//! carries the body, they let a bird blink and shut its bill in any pose.
use super::{fitted, halved, upload, Placed, CARRIAGE};
use ::image::RgbaImage;
use macroquad::prelude::*;
use serde::Deserialize;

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
    row: f32,
    /// The point of the painting that a pose carries the body by.
    chest: [f32; 2],
    pieces: Pieces,
    /// Whether each drawing has shut its own lids.
    lids: Vec<u8>,
}

impl Map {
    fn read() -> Self {
        serde_json::from_slice(include_bytes!("../../../assets/art/birds/moods.json"))
            .expect("the map of the moods")
    }
    /// The pieces that make a drawing's face into `mood`.
    fn pieces(&self, index: usize, mood: Mood) -> impl Iterator<Item = &Piece> {
        let pieces = &self.pieces;
        // A drawing that has shut its own lids has nothing left to blink.
        let open = self.lids[index] == 0;
        let lids = move |lids, half, shut| match lids {
            Lids::Half if open => Some(half),
            Lids::Shut if open => Some(shut),
            _ => None,
        };
        let bill = match mood.bill {
            Bill::Open => None,
            Bill::Ajar => Some(&pieces.bill_ajar),
            Bill::Half => Some(&pieces.bill_half),
            Bill::Shut => Some(&pieces.bill_shut),
        };
        [
            lids(mood.near, &pieces.near_half, &pieces.near_shut),
            lids(mood.far, &pieces.far_half, &pieces.far_shut),
            bill,
        ]
        .into_iter()
        .flatten()
    }
    /// Where a piece lies on the glass over the drawing `index` placed as
    /// `under`: its middle, its size, and its turn about its middle.
    fn placed(&self, piece: &Piece, index: usize, under: &Placed) -> (Vec2, Vec2, f32) {
        let [turn, seat_x, seat_y, scale, heave] = CARRIAGE[index];
        let [left, top, wide, high, ..] = *piece;
        // In the drawing's cell of 96, as its pose carries the body.
        let arm = vec2(left + wide / 2., top + high / 2.) - Vec2::from(self.chest);
        let mut at = vec2(seat_x, seat_y + heave) + Vec2::from_angle(turn).rotate(arm) * scale;
        let mut turn = turn;
        if under.flip {
            (at.x, turn) = (96. - at.x, -turn);
        }
        // On the glass, and round with the drawing.
        let unit = under.rect.w / 96.;
        let arm = under.rect.point() + at * unit - under.about;
        (
            under.about + Vec2::from_angle(under.turn).rotate(arm),
            vec2(wide, high) * scale * unit,
            turn + under.turn,
        )
    }
}

pub(super) struct Faces {
    map: Map,
    sheet: Texture2D,
    /// The studio's texels to one of this sheet's, each way.
    coarse: f32,
}

impl Faces {
    pub(super) fn load() -> Self {
        let studio =
            ::image::load_from_memory(include_bytes!("../../../assets/art/birds/moods.webp"))
                .expect("the sheet of moods")
                .into_rgba8();
        // The studio cut the pieces at a portrait's detail. A drawing in a
        // flight bank shows the painting at half of that.
        let mut sheet = fitted(halved(&studio));
        bleed(&mut sheet);
        let map = Map::read();
        Self {
            coarse: (map.sheet[0] / sheet.width()) as f32,
            sheet: upload(&sheet),
            map,
        }
    }
    /// Lay `mood` over a drawing of `role` that was placed as `under`.
    pub(super) fn draw(&self, role: usize, index: usize, mood: Mood, under: &Placed, tint: Color) {
        let Some(row) = self.map.birds.iter().position(|&bird| bird == role) else {
            return;
        };
        for piece in self.map.pieces(index, mood) {
            let (middle, size, turn) = self.map.placed(piece, index, under);
            let [_, _, wide, high, across, down] = *piece;
            let source = Rect::new(
                across,
                down + row as f32 * self.map.row,
                wide * self.map.detail,
                high * self.map.detail,
            );
            draw_texture_ex(
                &self.sheet,
                middle.x - size.x / 2.,
                middle.y - size.y / 2.,
                tint,
                DrawTextureParams {
                    source: Some(Rect::new(
                        source.x / self.coarse,
                        source.y / self.coarse,
                        source.w / self.coarse,
                        source.h / self.coarse,
                    )),
                    dest_size: Some(size),
                    flip_x: under.flip,
                    rotation: turn,
                    ..Default::default()
                },
            );
        }
    }
}

/// Let the colour of every piece run two texels out into the clear around
/// it. A texel drawn between a clear one and a coloured one takes half its
/// colour from each, and the clear one's must not be black.
fn bleed(sheet: &mut RgbaImage) {
    let (wide, high) = (sheet.width() as usize, sheet.height() as usize);
    let mut coloured: Vec<bool> = sheet.pixels().map(|texel| texel[3] > 0).collect();
    for _ in 0..2 {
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
    use crate::art::birds::POSE_COUNT;

    fn studio() -> RgbaImage {
        ::image::load_from_memory(include_bytes!("../../../assets/art/birds/moods.webp"))
            .unwrap()
            .into_rgba8()
    }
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
        let (map, sheet) = (Map::read(), studio());
        assert_eq!(map.sheet, [sheet.width(), sheet.height()]);
        assert_eq!(map.lids.len(), POSE_COUNT);
        assert_eq!(map.birds, [0, 1, 2, 3, 9]);
        assert_eq!(map.row as u32 * map.birds.len() as u32, sheet.height());
        for piece in every(&map.pieces) {
            let [_, _, wide, high, across, down] = *piece;
            let texels = [wide * map.detail, high * map.detail, across, down, map.row];
            // Whole texels, and still whole when the sheet is halved twice.
            let whole = |side: &f32| (side - side.round()).abs() < 1e-3 && side.round() % 4. == 0.;
            assert!(texels.iter().all(whole), "{texels:?}");
            let [wide, high, across, down, row] = texels.map(|side| side.round() as u32);
            assert!(across + wide <= sheet.width() && down + high <= row);
            for bird in 0..map.birds.len() as u32 {
                let alpha = |x: u32, y: u32| sheet.get_pixel(across + x, bird * row + down + y)[3];
                let mut changed = 0;
                for (x, y) in (0..wide * high).map(|i| (i % wide, i / wide)) {
                    // Two halvings leave one clear texel all round.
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
    fn a_piece_goes_where_its_pose_carries_the_face() {
        let map = Map::read();
        let eye = &map.pieces.near_shut;
        let rect = Rect::new(100., 200., 96., 96.);
        let under = |flip, turn| Placed {
            src: Rect::default(),
            rect,
            flip,
            turn,
            about: vec2(130., 260.),
        };
        for index in 0..POSE_COUNT {
            let [turn, x, y, scale, heave] = CARRIAGE[index];
            let (middle, size, turned) = map.placed(eye, index, &under(false, 0.));
            // As large as the pose draws the painting, and turned with it.
            assert_eq!(size, vec2(eye[2], eye[3]) * scale);
            assert_eq!(turned, turn);
            // As far from the chest as on the painting.
            let chest = rect.point() + vec2(x, y + heave);
            let arm = vec2(eye[0] + eye[2] / 2., eye[1] + eye[3] / 2.) - Vec2::from(map.chest);
            assert!((middle.distance(chest) - arm.length() * scale).abs() < 1e-3);
            // A bird that faces left is the same bird in a mirror.
            let (mirrored, same, back) = map.placed(eye, index, &under(true, 0.));
            let across = 2. * rect.center().x - middle.x;
            assert!((mirrored - vec2(across, middle.y)).length() < 1e-3);
            assert_eq!((same, back), (size, -turn));
            // A drawing turned in the air takes its face round with it.
            let lean = 0.4;
            let (swung, _, further) = map.placed(eye, index, &under(false, lean));
            let about = under(false, lean).about;
            assert!((swung.distance(about) - middle.distance(about)).abs() < 1e-3);
            let swing = (middle - about).angle_between(swung - about);
            assert!((swing - lean).abs() < 1e-4 && further == turn + lean);
        }
        // A standing bird holds its head up: the eye is above the chest.
        assert!(map.placed(eye, 0, &under(false, 0.)).0.y < rect.y + CARRIAGE[0][2] - 15.);
    }

    #[test]
    fn a_drawing_with_its_lids_shut_is_not_given_lids() {
        let map = Map::read();
        let asleep = Mood {
            near: Lids::Shut,
            far: Lids::Half,
            bill: Bill::Shut,
        };
        let count = |index| map.pieces(index, asleep).count();
        let shut = map.lids.iter().position(|&lids| lids != 0).unwrap();
        assert_eq!((count(0), count(shut)), (3, 1));
        assert_eq!(map.pieces(0, Mood::default()).count(), 0);
        assert!(std::ptr::eq(
            map.pieces(shut, asleep).next().unwrap(),
            &map.pieces.bill_shut
        ));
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
        bleed(&mut sheet);
        let texels: Vec<[u8; 4]> = sheet.pixels().map(|texel| texel.0).collect();
        let (clear, run) = ([0, 0, 0, 0], [200, 100, 50, 0]);
        assert_eq!(
            texels,
            [clear, run, run, [200, 100, 50, 255], run, run, clear]
        );
    }
}
