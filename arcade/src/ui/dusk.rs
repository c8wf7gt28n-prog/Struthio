//! Dusk. The world goes on behind the figures of the HUD and beneath the
//! player's thumbs, and sinks into the night there, at either end of the
//! screen, so that both are plain to see. So it does behind words that lie over
//! it.
use super::Layout;
use super::palette::NIGHT;
use crate::gfx::colour::{CLEAR, rgba};
use crate::gfx::{Rect, Surface, ease};

/// It is night on the first row of the frame. Between the first two of these
/// rows stand the figures of the HUD, behind which the world shows just a
/// little, and from the third on it is clear.
const FIGURES_FROM: f32 = 30.0;
const FIGURES_TO: f32 = 78.0;
const CLEAR_FROM: i32 = 210;
/// How dark it is behind the figures, of 1.
const BEHIND_FIGURES: f32 = 0.86;
/// It begins to grow dark so many rows above the foot of the playfield, and is
/// night on the last row of the frame.
const BEGINS_ABOVE_THE_FOOT: i32 = 40;
/// And behind words, of 255.
const BEHIND_WORDS: u32 = 190;

/// Draws it over the world.
pub fn draw(frame: &mut Surface, layout: &Layout) {
    let whole = frame.bounds();
    frame.veil(Rect { h: CLEAR_FROM, ..whole }, NIGHT, |down| {
        let row = down * CLEAR_FROM as f32;
        let above = 1.0 - (1.0 - BEHIND_FIGURES) * ease(0.0, FIGURES_FROM, row);
        above * (1.0 - ease(FIGURES_TO, CLEAR_FROM as f32, row))
    });
    if !layout.deck.is_empty() {
        let y = layout.deck.y - BEGINS_ABOVE_THE_FOOT;
        let foot = Rect { y, h: whole.h - y, ..whole };
        frame.veil(foot, NIGHT, |down| ease(0.0, 1.0, down));
    }
}

/// Draws it behind words in the middle of an area, where it is darkest: there
/// is none at the top and the foot. `share` is how much of it there is, of 255.
pub fn draw_behind_words(frame: &mut Surface, area: Rect, share: u32) {
    let dark = rgba(0x000000, BEHIND_WORDS * share / 255);
    let above = Rect { h: area.h / 2, ..area };
    frame.shade(above, CLEAR, dark);
    frame.shade(above.moved(0, above.h), dark, CLEAR);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::Pixel;
    use crate::gfx::colour::{WHITE, unpack};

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
