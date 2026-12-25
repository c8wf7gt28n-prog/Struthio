//! The wings under a player's thumbs: two pads that light when held.
use super::Layout;
use super::palette::CYAN;
use crate::gfx::colour::scaled;
use crate::gfx::{Align, Lettering, Surface};

/// Draws the two wing pads, each lit if it is held.
pub fn draw(frame: &mut Surface, layout: &Layout, held: [bool; 2]) {
    for ((wing, held), arrow) in layout.wings.iter().zip(held).zip(["←", "→"]) {
        frame.fill(*wing, scaled(CYAN, if held { 70 } else { 14 }));
        frame.outline(*wing, 3, scaled(CYAN, if held { 255 } else { 90 }));
        let lettering = Lettering::plain(8, scaled(CYAN, if held { 255 } else { 110 })).chiselled();
        frame.write(arrow, wing.x + wing.w / 2, wing.y + (wing.h - lettering.height()) / 2, Align::Centre, &lettering);
    }
}
