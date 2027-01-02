//! The island sheet: ten paintings, nine island looks and the ground, and
//! where on each the lip runs that an island is stood on.
use crate::gfx::Rect;
use std::ops::Range;

/// One painting on the sheet. From its top down: decoration that stands on
/// the island, then the lip and the cap under it, then the body hanging below.
pub struct Painting {
    /// Where it is on the sheet.
    pub area: Rect,
    /// The row that is walked on, counted from the painting's own top.
    pub lip_row: usize,
    /// The columns that are: an island is as wide as these, and whatever is
    /// painted beyond them overhangs.
    pub lip: Range<usize>,
}

/// Rows of every painting, from its lip down, that are the cap: the lip and its
/// underside, which keep their thickness however large the island is.
pub const CAP_ROWS: usize = 22;

/// The look of the ground; the islands wear 1 to 9.
pub const GROUND_LOOK: usize = 0;

/// The paintings by look.
pub const PAINTINGS: [Painting; 10] = [
    Painting { area: Rect::new(0, 266, 705, 212), lip_row: 93, lip: 0..705 },
    Painting { area: Rect::new(0, 0, 164, 225), lip_row: 119, lip: 3..161 },
    Painting { area: Rect::new(168, 0, 160, 205), lip_row: 102, lip: 3..157 },
    Painting { area: Rect::new(332, 0, 152, 216), lip_row: 126, lip: 3..150 },
    Painting { area: Rect::new(488, 0, 169, 224), lip_row: 117, lip: 3..166 },
    Painting { area: Rect::new(661, 0, 173, 219), lip_row: 114, lip: 3..170 },
    Painting { area: Rect::new(838, 0, 138, 193), lip_row: 98, lip: 3..135 },
    Painting { area: Rect::new(980, 0, 168, 214), lip_row: 105, lip: 2..165 },
    Painting { area: Rect::new(1152, 0, 232, 250), lip_row: 133, lip: 3..230 },
    Painting { area: Rect::new(1388, 0, 268, 262), lip_row: 144, lip: 2..266 },
];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::decode;
    use crate::gfx::colour::unpack;

    /// Paint at least this solid is something to stand on.
    const SOLID_ALPHA: u8 = 128;

    #[test]
    fn every_lip_is_solid_paint_from_end_to_end_and_no_farther() {
        let sheet = decode(include_bytes!("../../../art/islands.webp"));
        for (look, Painting { area, lip_row, lip }) in
            PAINTINGS.iter().enumerate()
        {
            let paint = sheet.part(*area);
            // The row that is walked on, and the one on either side of it.
            let solid = |column: &usize| {
                (lip_row - 1..=lip_row + 1)
                    .any(|row| unpack(paint.at(*column, row))[3] >= SOLID_ALPHA)
            };
            let columns: Vec<usize> =
                (0..paint.width()).filter(solid).collect();
            assert_eq!(columns.first(), Some(&lip.start), "look {look}");
            assert_eq!(columns.last(), Some(&(lip.end - 1)), "look {look}");
        }
    }
}
