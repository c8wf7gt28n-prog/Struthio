//! Where things go on the frame. The frame is as wide as the playfield and
//! takes its height from the room it is shown in: the HUD always has a strip
//! of its own above the playfield, and on a tall phone the rows left over
//! beneath the playfield hold the wings.
use crate::gfx::Rect;
use crate::host::{FRAME_WIDTH, PLAYFIELD_HEIGHT, TALLEST_FRAME};

/// Rows of the strip the HUD is drawn on.
pub const HUD_ROWS: i32 = 112;
/// A deck with fewer rows than this is too shallow for thumbs: the wings lie over the playfield instead.
const SHALLOWEST_DECK: i32 = 200;
/// The gap between a wing and the edges around it.
const WING_MARGIN: i32 = 24;
/// The wings as the old game had them, where they lie over the foot of the playfield.
const WING_OVER_PLAYFIELD: Rect = Rect::new(WING_MARGIN, 912, 336, 216);

/// The parts of a frame.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Layout {
    /// Rows in the whole frame.
    pub height: usize,
    pub hud: Rect,
    pub playfield: Rect,
    /// The rows beneath the playfield; empty on a frame with no room to spare.
    pub deck: Rect,
    /// The left and the right wing: where thumbs flap.
    pub wings: [Rect; 2],
}

impl Layout {
    /// The frame for a room `width` by `height`, in any unit: tall rooms get
    /// taller frames, up to the tallest the game draws.
    pub fn fit(width: f32, height: f32) -> Layout {
        let across = FRAME_WIDTH as i32;
        let shortest = HUD_ROWS + PLAYFIELD_HEIGHT as i32;
        let shaped = if width > 0.0 && height > 0.0 { (FRAME_WIDTH as f32 * height / width).round() as i32 } else { 0 };
        let rows = shaped.clamp(shortest, TALLEST_FRAME as i32);
        let playfield = Rect::new(0, HUD_ROWS, across, PLAYFIELD_HEIGHT as i32);
        let deck = Rect::new(0, shortest, across, rows - shortest);
        let left = if deck.h >= SHALLOWEST_DECK {
            Rect::new(WING_MARGIN, deck.y + WING_MARGIN, across / 2 - WING_MARGIN * 3 / 2, deck.h - 2 * WING_MARGIN)
        } else {
            WING_OVER_PLAYFIELD.moved(0, playfield.y)
        };
        let right = Rect::new(across - left.right(), left.y, left.w, left.h);
        Layout { height: rows as usize, hud: Rect::new(0, 0, across, HUD_ROWS), playfield, deck, wings: [left, right] }
    }
}

impl Default for Layout {
    fn default() -> Layout {
        Layout::fit(0.0, 0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_wide_room_gets_the_shortest_frame_with_the_wings_over_the_playfield() {
        let layout = Layout::fit(1280.0, 800.0);
        assert_eq!((layout.height, layout.deck.h), (1264, 0));
        assert_eq!(layout.playfield, Rect::new(0, 112, 768, 1152));
        assert_eq!(layout.wings, [Rect::new(24, 1024, 336, 216), Rect::new(408, 1024, 336, 216)]);
    }

    #[test]
    fn a_tall_phone_gets_a_deck_for_the_wings() {
        let layout = Layout::fit(390.0, 844.0);
        assert_eq!((layout.height, layout.deck), (1662, Rect::new(0, 1264, 768, 398)));
        assert_eq!(layout.wings, [Rect::new(24, 1288, 348, 350), Rect::new(396, 1288, 348, 350)]);
        assert_eq!(Layout::fit(360.0, 900.0).height, 1664, "no frame is taller than the tallest");
    }

    #[test]
    fn a_room_with_no_shape_yet_gets_the_shortest_frame() {
        assert_eq!(Layout::default().height, 1264);
    }
}
