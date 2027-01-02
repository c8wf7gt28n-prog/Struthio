//! What is asked of a picture, and where on the frame things go.
use super::places::Places;
use super::steady::Position;
use crate::art::riders::{self, Place};
use crate::gfx::Rect;
use crate::sim::State;

/// What a frame is drawn from, besides the run itself.
#[derive(Clone, Copy)]
pub struct Shot<'a> {
    /// Where everything is at the moment shown, and where it is seen from.
    pub places: &'a Places,
    /// How far that moment is from the tick before last to the last one, 0 to
    /// 1.
    pub share: f64,
    /// The best flight on record, as it stood at this tick of its own run.
    pub ghost: Option<&'a State>,
    /// Where on the frame the playfield is. The world goes on above it and
    /// beneath it, to the edges of the frame.
    pub playfield: Rect,
    /// The music's beat, 1 as it lands, falling to 0.
    pub beat: f32,
    /// False for a player who asked for less motion.
    pub lively: bool,
    /// Lay the lines of an old tube over the picture.
    pub scanlines: bool,
}

/// From the playfield to the frame. The two are equally wide, so a column is
/// the same on both, and a row is further down.
impl Shot<'_> {
    /// The row of the frame on which a height of the world is drawn.
    pub fn row(&self, y: i64) -> i32 {
        self.places.view.row(y) as i32 + self.playfield.y
    }

    /// Where on the frame the cell of a rider goes that is at a place of the
    /// world: to both sides, if it is on the seam.
    pub fn cells(&self, at: Position) -> impl Iterator<Item = Place> {
        let down = self.playfield.y;
        riders::places(at, self.places.view)
            .map(move |cell| Place { top: cell.top + down, ..cell })
    }
}
