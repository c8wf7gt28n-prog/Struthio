//! The island sheet: ten painted masters, nine island looks and the ground,
//! and where on each the walkable lip runs.
use crate::gfx::Surface;
use crate::gfx::surface::unpack;
use std::ops::Range;

/// One painting on the sheet. From its top down: decoration that stands on
/// the island, then at `cap_top` the walkable lip and the cap under it, then
/// the body hanging below.
pub(super) struct Master {
    pub left: usize,
    pub top: usize,
    pub width: usize,
    pub height: usize,
    /// The row of the walkable top, counted from the master's own top.
    pub cap_top: usize,
}

/// Rows of every master, from its walkable top down, that are the cap: the
/// lip and its underside, which keep their thickness however deep the body is.
pub(super) const CAP_ROWS: usize = 22;

/// The look the ground wears; islands wear 1 to 9.
pub(super) const GROUND_LOOK: usize = 0;

/// The masters by look.
pub(super) const MASTERS: [Master; 10] = [
    master(0, 266, 705, 212, 93),
    master(0, 0, 164, 225, 119),
    master(168, 0, 160, 205, 102),
    master(332, 0, 152, 216, 126),
    master(488, 0, 169, 224, 117),
    master(661, 0, 173, 219, 114),
    master(838, 0, 138, 193, 98),
    master(980, 0, 168, 214, 105),
    master(1152, 0, 232, 250, 133),
    master(1388, 0, 268, 262, 144),
];

const fn master(
    left: usize,
    top: usize,
    width: usize,
    height: usize,
    cap_top: usize,
) -> Master {
    Master { left, top, width, height, cap_top }
}

/// Paint at least this solid is something to stand on.
const SOLID_ALPHA: u8 = 128;

/// The narrowest lip a master may have, in sheet pixels.
const NARROWEST_LIP: usize = 8;

impl Master {
    /// The columns of the master its lip spans: the solid paint on the row of
    /// the walkable top and the rows either side of it. An island is as wide
    /// as its lip; whatever is painted beyond it overhangs.
    pub fn lip(&self, sheet: &Surface) -> Range<usize> {
        let rows = self.cap_top.saturating_sub(1)
            ..=(self.cap_top + 1).min(self.height - 1);
        let solid = |column: &usize| {
            rows.clone()
                .any(|row| self.alpha(sheet, *column, row) >= SOLID_ALPHA)
        };
        let left = (0..self.width).find(solid).unwrap_or(self.width);
        let right = (0..self.width).rfind(solid).map_or(0, |column| column + 1);
        assert!(
            left + NARROWEST_LIP <= right,
            "every master on the sheet has a lip to stand on"
        );
        left..right
    }

    fn alpha(&self, sheet: &Surface, column: usize, row: usize) -> u8 {
        unpack(sheet.at(self.left + column, self.top + row))[3]
    }
}
