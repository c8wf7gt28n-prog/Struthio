//! Where things go on the frame. The frame is as wide as the playfield and
//! takes its height from the room it is shown in: the HUD always has a strip
//! of its own above the playfield, and a player who uses their thumbs gets a
//! deck beneath it, so that neither ever covers a bird. The world itself goes
//! on behind both. Only a phone held sideways has no room for a deck: there
//! the wings lie over the foot of the playfield.
use crate::gfx::Rect;
use crate::host::{FRAME_WIDTH, TALLEST_FRAME};

/// Rows of the playfield, which is two by three.
const PLAYFIELD_ROWS: i32 = 1152;
/// Rows of the strip the HUD is drawn on.
pub const HUD_ROWS: i32 = 112;
/// The fewest rows a deck for thumbs may have: a wing, and a margin around it.
const SHALLOWEST_DECK: i32 = 216;
/// From each side of the frame to the middle of its wing.
const WING_INSET: i32 = 190;
/// With no deck, from the foot of the playfield up to the middle of the wings.
const WINGS_ABOVE_FOOT: i32 = 116;
/// The tower's ground is drawn on this row of a playfield with nothing beneath
/// it. Where there is a deck the picture goes on, and the ground lies up to so
/// many rows lower, but stays so far above the middle of the wings.
const GROUND_AT: i32 = 1008;
const MOST_LOWER: i32 = 140;
const GROUND_ABOVE_WINGS: i32 = 124;
/// How far a thumb may stray above the deck, and off the frame, and still be on
/// its wing.
const ASTRAY_ABOVE: i32 = 72;
const ASTRAY_OUTSIDE: i32 = 4096;
/// The spot between the wings that beats both fills most of the gap between
/// their rings, and a thumb that comes down too low is still on it.
const BOTH_WIDTH: i32 = 188;
const BOTH_ABOVE: i32 = 96;

/// The parts of a frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Layout {
    /// Rows in the whole frame.
    pub height: usize,
    pub hud: Rect,
    pub playfield: Rect,
    /// The rows beneath the playfield; empty on a frame with none to spare.
    pub deck: Rect,
    /// The left and the right wing: everywhere a thumb flaps one.
    pub wings: [Rect; 2],
    /// Where a thumb flaps both.
    pub both: Rect,
    /// The row that the wings, and the picture for both, lie on.
    row: i32,
}

impl Layout {
    /// The frame for a room `width` by `height`, in any unit: tall rooms get
    /// taller frames, up to the tallest the game draws. `thumbs` says that the
    /// player flaps by touch and needs somewhere to do it.
    pub fn fit(width: f32, height: f32, thumbs: bool) -> Layout {
        let across = FRAME_WIDTH as i32;
        let shortest = HUD_ROWS + PLAYFIELD_ROWS;
        let shaped = if width > 0.0 && height > 0.0 {
            (FRAME_WIDTH as f32 * height / width).round() as i32
        } else {
            0
        };
        let upright = height > width;
        let least = if thumbs && upright {
            shortest + SHALLOWEST_DECK
        } else {
            shortest
        };
        let rows = shaped.clamp(least, TALLEST_FRAME as i32);
        let playfield = Rect::new(0, HUD_ROWS, across, PLAYFIELD_ROWS);
        let deck = Rect::new(0, shortest, across, rows - shortest);

        // With a deck a wing is its half of the deck; without one, its half of
        // the playfield.
        let has_deck = deck.h >= SHALLOWEST_DECK;
        let top = if has_deck { deck.y - ASTRAY_ABOVE } else { playfield.y };
        let reach = Rect::new(
            -ASTRAY_OUTSIDE,
            top,
            ASTRAY_OUTSIDE + across / 2,
            rows - top + ASTRAY_OUTSIDE,
        );
        let row = if has_deck {
            deck.y + deck.h * 47 / 100
        } else {
            playfield.bottom() - WINGS_ABOVE_FOOT
        };
        Layout {
            height: rows as usize,
            hud: Rect::new(0, 0, across, HUD_ROWS),
            playfield,
            deck,
            wings: [reach, reach.moved(reach.w, 0)],
            row,
            both: Rect::new(
                (across - BOTH_WIDTH) / 2,
                row - BOTH_ABOVE,
                BOTH_WIDTH,
                reach.bottom() - row + BOTH_ABOVE,
            ),
        }
    }

    /// The middle of the left and of the right wing's picture.
    pub fn wing_centres(&self) -> [(i32, i32); 2] {
        [(WING_INSET, self.row), (FRAME_WIDTH as i32 - WING_INSET, self.row)]
    }

    /// The middle of the picture for both.
    pub fn both_centre(&self) -> (i32, i32) {
        (FRAME_WIDTH as i32 / 2, self.row)
    }

    /// How many rows lower than on a playfield with nothing beneath it the
    /// tower's ground may lie.
    pub fn room_below(&self) -> i32 {
        let clear_of_the_wings =
            self.row - GROUND_ABOVE_WINGS - (self.playfield.y + GROUND_AT);
        if self.has_deck() { clear_of_the_wings.min(MOST_LOWER) } else { 0 }
    }

    /// Whether the rows beneath the playfield are deep enough to hold the
    /// wings.
    pub fn has_deck(&self) -> bool {
        self.deck.h >= SHALLOWEST_DECK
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
            let [left, right] = layout.wings;
            assert_eq!(
                (left.right(), left.y),
                (right.x, right.y),
                "they meet in the middle"
            );
            let [(x, y), (_, _)] = layout.wing_centres();
            assert!(
                left.contains(x, y)
                    && left.contains(-200, y)
                    && right.contains(900, y)
            );
            assert!(
                layout.both.contains(384, y) && !layout.both.contains(x, y)
            );
            assert!(
                layout.both.contains(384, layout.height as i32 - 1),
                "down to the edge of the screen"
            );
            assert!(
                layout.both.x > x + 90 && layout.both.right() < 768 - x - 90,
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
