//! The ghost: the player's own bird as it flew its best flight.
use super::*;
use crate::art::riders::CELL;
use crate::gfx::Typeface;

/// It is its bird made of moonlight: added to the night behind it, so the night
/// shows through.
const GHOST_TINT: u32 = 0x9FE8FF;
const GHOSTLY: Stamp = Stamp::LIGHT.tinted(GHOST_TINT, 190);

/// What its name is written in, and how many columns are clear beside it.
static GHOST_TAG: Typeface = Typeface::light(16);
const GHOST_TAG_INK: Pixel = rgba(GHOST_TINT, 230);
const GHOST_TAG_MARGIN: i32 = 4;
/// How far its name hangs below the top of its cell, and how far inside the
/// edge it is marked when out of sight.
const GHOST_TAG_DROP: i32 = 14;
const GHOST_MARK_INSET: i32 = 12;

impl World {
    /// The ghost is seen through. Out of sight above or below, it is marked at
    /// the edge it left by, so that the player knows which of them leads.
    pub(super) fn draw_ghost(&mut self, frame: &mut Surface, shot: &Shot) {
        let Some(ghost) = shot.ghost else { return };
        let gait = &mut self.past.ghost_gait;
        gait.watch(ghost, false);
        let Some((pose, at)) = gait.pose(PLAYER).zip(shot.places.ghost) else {
            return;
        };
        let (livery, facing) = (Livery::Player, ghost.player.facing);
        let bird = Mount { livery, pose, at, facing, ink: GHOSTLY };
        self.draw_rider(frame, bird, shot);
        let across = shot.playfield.w;
        for cell in shot.cells(at) {
            let (middle, _) = cell.middle();
            // On the seam it is seen at both sides, and named at one.
            if (0..across).contains(&middle) {
                let (words, row) = ghost_tag(cell.top, shot.playfield);
                let half = GHOST_TAG.width(words) / 2 + GHOST_TAG_MARGIN;
                let column = middle.clamp(half, across - half);
                let lettering = GHOST_TAG.centred(GHOST_TAG_INK);
                frame.write(words, (column, row), lettering);
            }
        }
    }
}

/// What the tag of a ghost says whose cell begins on a row of the frame, and
/// which row it stands on: its name, or the way to it once it is out of sight.
fn ghost_tag(top: i32, playfield: Rect) -> (&'static str, i32) {
    let words = if top + CELL <= playfield.y {
        "BEST ↑"
    } else if top >= playfield.bottom() {
        "BEST ↓"
    } else {
        "BEST"
    };
    let highest = playfield.y + GHOST_MARK_INSET;
    let lowest = playfield.bottom() - GHOST_MARK_INSET - GHOST_TAG.height();
    (words, (top + GHOST_TAG_DROP).clamp(highest, lowest))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_ghosts_tag_follows_it_and_stays_in_sight() {
        let (cell, playfield) = (CELL, Rect::new(0, 48, 768, 1104));
        assert_eq!(ghost_tag(500, playfield), ("BEST", 500 + GHOST_TAG_DROP));
        let tags: Vec<_> = (-2 * cell..1152 + cell)
            .map(|top| ghost_tag(top, playfield))
            .collect();
        assert!(tags.iter().all(|(_, row)| *row > playfield.y
            && row + GHOST_TAG.height() < playfield.bottom()));
        assert!(
            tags.windows(2)
                .all(|pair| (0..=1).contains(&(pair[1].1 - pair[0].1))),
            "it never jumps"
        );
        assert_eq!((tags[0].0, tags[tags.len() - 1].0), ("BEST ↑", "BEST ↓"));
    }
}
