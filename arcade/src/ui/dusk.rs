//! Dusk at either end of the screen. The world goes on behind the figures of
//! the HUD and beneath the player's thumbs, and sinks into the night there, so
//! that both are plain to see.
use super::Layout;
use super::palette::NIGHT;
use crate::gfx::{Rect, Surface, ease};

/// It is night at the top of the frame. Behind the figures of the HUD the world
/// shows just a little, and from beneath them on it clears: the rows from the
/// top at which each of these is so.
const FIGURES_FROM: f32 = 30.0;
const FIGURES_TO: f32 = 78.0;
const CLEAR_FROM: i32 = 210;
const BEHIND_FIGURES: f32 = 0.86;
/// It begins to grow dark so many rows above the foot of the playfield, and is
/// night on the last row of the frame.
const BEGINS_ABOVE_THE_FOOT: i32 = 40;

/// Draws it over the world.
pub fn draw(frame: &mut Surface, layout: &Layout) {
    let whole = Rect::of(frame);
    frame.veil(Rect { h: CLEAR_FROM, ..whole }, NIGHT, |down| {
        let row = down * CLEAR_FROM as f32;
        let above = 1.0 - (1.0 - BEHIND_FIGURES) * ease(0.0, FIGURES_FROM, row);
        above * (1.0 - ease(FIGURES_TO, CLEAR_FROM as f32, row))
    });
    if !layout.deck.is_empty() {
        let foot = layout.deck.y - BEGINS_ABOVE_THE_FOOT;
        frame.veil(
            Rect { y: foot, h: whole.h - foot, ..whole },
            NIGHT,
            |down| ease(0.0, 1.0, down),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::Pixel;
    use crate::gfx::colour::WHITE;
    use crate::gfx::surface::unpack;

    /// How light every row is after dusk where the world is white.
    fn light(layout: &Layout) -> Vec<u8> {
        let mut frame = Surface::filled(4, layout.height, WHITE);
        draw(&mut frame, layout);
        let light = |row: &[Pixel]| {
            assert!(
                row.iter().all(|pixel| *pixel == row[0]),
                "it is as dark from one side to the other"
            );
            unpack(row[0])[0]
        };
        frame.rows().map(light).collect()
    }

    #[test]
    fn it_is_night_at_both_ends_and_the_playfield_between_is_clear() {
        let layout = Layout::fit(390.0, 844.0, true);
        let light = light(&layout);
        let night = unpack(NIGHT)[0];
        assert_eq!((light[0], light[light.len() - 1]), (night, night));
        assert!(light[..CLEAR_FROM as usize].is_sorted());
        assert!(
            light[CLEAR_FROM as usize..layout.deck.y as usize - 40]
                .iter()
                .all(|light| *light == 255)
        );
        assert!(
            light[layout.deck.y as usize..]
                .is_sorted_by(|above, below| above >= below)
        );
    }

    #[test]
    fn a_frame_without_a_deck_is_clear_to_its_foot() {
        assert_eq!(light(&Layout::fit(844.0, 390.0, true)).last(), Some(&255));
    }
}
