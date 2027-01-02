//! Where things go on the frame. The frame is as wide as the playfield and
//! takes its height from the room it is shown in: the HUD always has a strip
//! of its own above the playfield, and a player who uses their thumbs gets a
//! deck beneath it, so that neither ever covers a bird. The world itself goes
//! on behind both. Only a screen held sideways has no room for a deck: there
//! the wings lie over the foot of the playfield.
use crate::gfx::Rect;
use crate::host::{FRAME_WIDTH, TALLEST_FRAME};

const WIDTH: i32 = FRAME_WIDTH as i32;
/// Rows of the strip the HUD is drawn on, and of the playfield, which is two by
/// three.
pub const HUD_ROWS: i32 = 112;
const PLAYFIELD_ROWS: i32 = 1152;
/// The fewest rows a deck for thumbs may have: a wing, and a margin around it.
const SHALLOWEST_DECK: i32 = 216;
/// From each side of the frame to the middle of its wing.
const WING_INSET: i32 = 190;
/// From the top of a deck down to the middle of the wings, in hundredths of it;
/// with no deck, from the foot of the playfield up to them.
const WINGS_DOWN_THE_DECK: i32 = 47;
const WINGS_ABOVE_FOOT: i32 = 116;
/// How far a thumb may stray above the deck, and off the frame, and still be on
/// its wing.
const ASTRAY_ABOVE: i32 = 108;
const ASTRAY_OUTSIDE: i32 = 4096;
/// The spot between the wings that beats both fills most of the gap between
/// their rings, and a thumb that comes down too low is still on it.
const BOTH_WIDTH: i32 = 188;
const BOTH_ABOVE: i32 = 96;
/// The tower's ground is drawn on this row of a playfield with nothing beneath
/// it, an eighth of it from its foot. Where there is a deck the picture goes
/// on, and the ground lies up to so many rows lower, but stays so far above the
/// middle of the wings.
const GROUND_AT: i32 = PLAYFIELD_ROWS * 7 / 8;
const MOST_LOWER: i32 = 140;
const GROUND_ABOVE_WINGS: i32 = 124;

/// The parts of a frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Layout {
    /// Rows in the whole frame.
    pub height: usize,
    /// It has the same place on every frame.
    pub playfield: Rect,
    /// The rows beneath the playfield; empty on a frame with none to spare.
    pub deck: Rect,
}

impl Layout {
    /// The frame for a room `width` by `height`, in any unit: tall rooms get
    /// taller frames, up to the tallest the game draws. `thumbs` says that the
    /// player flaps by touch and needs somewhere to do it.
    pub fn fit(width: f32, height: f32, thumbs: bool) -> Layout {
        let playfield = Rect::new(0, HUD_ROWS, WIDTH, PLAYFIELD_ROWS);
        let upright = height > width;
        let least_deck = if thumbs && upright { SHALLOWEST_DECK } else { 0 };
        // A room that has no width yet has no shape either.
        let shaped =
            if width > 0.0 { WIDTH as f32 * height / width } else { 0.0 };
        let shortest = playfield.bottom();
        let rows = (shaped.round() as i32)
            .clamp(shortest + least_deck, TALLEST_FRAME as i32);
        let deck = Rect::new(0, shortest, WIDTH, rows - shortest);
        Layout { height: rows as usize, playfield, deck }
    }

    /// Whether the rows beneath the playfield are deep enough to hold the
    /// wings.
    pub fn has_deck(&self) -> bool {
        self.deck.h >= SHALLOWEST_DECK
    }

    /// The row that the wings, and the picture for both, lie on.
    fn wings_row(&self) -> i32 {
        if self.has_deck() {
            self.deck.y + self.deck.h * WINGS_DOWN_THE_DECK / 100
        } else {
            self.playfield.bottom() - WINGS_ABOVE_FOOT
        }
    }

    /// The middle of the left and of the right wing's picture.
    pub fn wing_centres(&self) -> [(i32, i32); 2] {
        [WING_INSET, WIDTH - WING_INSET].map(|x| (x, self.wings_row()))
    }

    /// The middle of the picture for both.
    pub fn both_centre(&self) -> (i32, i32) {
        (WIDTH / 2, self.wings_row())
    }

    /// Everywhere a thumb flaps the left wing, and the right one: a half of the
    /// deck each, or of the playfield where there is none, and on past the
    /// edges of the frame.
    pub fn wings(&self) -> [Rect; 2] {
        let top = if self.has_deck() {
            self.deck.y - ASTRAY_ABOVE
        } else {
            self.playfield.y
        };
        let left =
            self.down_from(top, -ASTRAY_OUTSIDE, WIDTH / 2 + ASTRAY_OUTSIDE);
        [left, left.moved(left.w, 0)]
    }

    /// Where a thumb flaps both.
    pub fn both(&self) -> Rect {
        let left = (WIDTH - BOTH_WIDTH) / 2;
        self.down_from(self.wings_row() - BOTH_ABOVE, left, BOTH_WIDTH)
    }

    /// Some columns of the frame, from a row down and on past its foot.
    fn down_from(&self, top: i32, left: i32, columns: i32) -> Rect {
        let foot = self.height as i32 + ASTRAY_OUTSIDE;
        Rect::new(left, top, columns, foot - top)
    }

    /// How many rows lower than on a playfield with nothing beneath it the
    /// tower's ground may lie.
    pub fn room_below(&self) -> i32 {
        let clear_of_the_wings = self.wings_row()
            - GROUND_ABOVE_WINGS
            - (self.playfield.y + GROUND_AT);
        if self.has_deck() { clear_of_the_wings.min(MOST_LOWER) } else { 0 }
    }
}

impl Default for Layout {
    fn default() -> Layout {
        Layout::fit(0.0, 0.0, false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_room_gets_the_shortest_frame() {
        let layout = Layout::fit(1280.0, 800.0, false);
        assert_eq!((layout.height, layout.deck.h), (1264, 0));
        assert_eq!(layout.playfield, Rect::new(0, 112, 768, 1152));
    }

    #[test]
    fn a_tall_phone_gives_its_spare_rows_to_the_deck() {
        let layout = Layout::fit(390.0, 844.0, true);
        assert_eq!(
            (layout.height, layout.deck),
            (1662, Rect::new(0, 1264, 768, 398))
        );
        assert_eq!(
            Layout::fit(360.0, 900.0, true).height,
            1664,
            "no frame is taller than the tallest"
        );
    }

    #[test]
    fn thumbs_get_a_deck_even_where_the_browser_leaves_little_room() {
        let in_a_browser = Layout::fit(393.0, 659.0, true);
        assert_eq!(
            (in_a_browser.height, in_a_browser.deck.h),
            (1480, SHALLOWEST_DECK)
        );
        assert!(in_a_browser.has_deck());
        assert!(!Layout::fit(393.0, 659.0, false).has_deck(), "keys need none");
    }

    #[test]
    fn on_its_side_a_phone_has_the_wings_over_the_world() {
        let layout = Layout::fit(844.0, 390.0, true);
        assert_eq!((layout.height, layout.has_deck()), (1264, false));
        let [(_, left), (_, right)] = layout.wing_centres();
        assert!(left == right && layout.playfield.contains(190, left));
    }

    #[test]
    fn the_wings_share_the_deck_and_reach_past_its_edges() {
        for layout in
            [Layout::fit(390.0, 844.0, true), Layout::fit(844.0, 390.0, true)]
        {
            let ([left, right], both) = (layout.wings(), layout.both());
            assert_eq!(
                (left.right(), left.y),
                (right.x, right.y),
                "they meet in the middle"
            );
            let [(x, y), (_, _)] = layout.wing_centres();
            let highest = if layout.has_deck() {
                layout.deck.y - 108
            } else {
                layout.playfield.y
            };
            assert_eq!(left.y, highest, "a thumb may land as high as this");
            assert!(
                left.contains(x, y)
                    && left.contains(-200, y)
                    && right.contains(900, y)
            );
            assert!(both.contains(384, y) && !both.contains(x, y));
            assert!(
                both.contains(384, layout.height as i32 - 1),
                "down to the edge of the screen"
            );
            assert!(
                both.x > x + 90 && both.right() < 768 - x - 90,
                "and a wing keeps its ring"
            );
        }
    }

    #[test]
    fn over_a_deck_the_ground_lies_lower_and_above_the_wings() {
        for (down, lower) in [(844.0, 140), (787.0, 140), (659.0, 121)] {
            let layout = Layout::fit(393.0, down, true);
            assert_eq!(layout.room_below(), lower, "in a room {down} high");
            let [(_, row), _] = layout.wing_centres();
            assert!(
                layout.playfield.y + 1008 + lower < row - 100,
                "no wing lies over the ground"
            );
        }
        assert_eq!(
            [(1280.0, 800.0), (844.0, 390.0)]
                .map(|(x, y)| Layout::fit(x, y, true).room_below()),
            [0, 0]
        );
    }

    #[test]
    fn a_room_with_no_shape_yet_gets_the_shortest_frame() {
        assert_eq!(Layout::default().height, 1264);
    }
}
