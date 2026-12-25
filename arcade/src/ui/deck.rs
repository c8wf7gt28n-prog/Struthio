//! The deck under the thumbs: a wing on either side, the arrow for both
//! between them, and the stripes of the game's box running in from the edges.
use super::Layout;
use super::emblem::{self, BOTH_HEIGHT, BOTH_WIDTH, Dash, WING_SIDE};
use super::palette::{GOLD, GOLD_DEEP, GOLD_PALE, INK, LAVA, NIGHT};
use super::theme::Theme;
use crate::gfx::colour::{BLACK, mix, scaled};
use crate::gfx::shape::glow;
use crate::gfx::{Rect, Stamp, Surface};
use crate::save::Plumage;

/// Frame pixels to a pixel of the art.
const WING_SCALE: i32 = 4;
const BOTH_SCALE: i32 = 3;
/// How much light falls on what a thumb holds, of 255, and how far it is pressed in.
const HELD_LIGHT: u32 = 64;
const PRESS: i32 = 3;
/// The light around a wing: its reach, and its strength at rest and held.
const HALO_REACH: i32 = 150;
const HALO_AT_REST: u8 = 46;
const HALO_HELD: u8 = 190;
/// The stripes: their rows, the gap between them, and the clear ring they keep around a wing.
const STRIPE_ROWS: i32 = 18;
const STRIPE_GAP: i32 = 4;
const STRIPE_CLEARANCE: i32 = 12;
/// How bright the stripes are, of 255: at rest, what the beat adds, and beside a held wing.
const STRIPES_AT_REST: f32 = 150.0;
const STRIPES_ON_THE_BEAT: f32 = 40.0;
const STRIPES_HELD: f32 = 255.0;
/// Of 255: wings that lie over the world let it show, and wings nobody can flap yet are dim.
const OVER_THE_WORLD: u8 = 170;
const RESTING: u8 = 120;
/// With less than this share of its strength a wing is tired: its gauge turns red and blinks.
const TIRED: f32 = 0.2;
const BLINK_TICKS: u64 = 13;

/// What the player's hands, and the wings under them, are doing.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Hands {
    /// The left and the right wing.
    pub held: [bool; 2],
    pub darting: bool,
    /// The strength left in the wings, 0 to 1.
    pub strength: f32,
    /// A menu is up: the wings rest until it is gone.
    pub resting: bool,
    /// The music's beat, 1 as it lands.
    pub beat: f32,
    /// Ticks since the arcade was switched on.
    pub age: u64,
}

/// The deck's pictures in one plumage.
pub struct Deck {
    plumage: Plumage,
    theme: Theme,
    /// The left wing at rest, held, and held in a dart.
    wing: [Surface; 3],
    /// The arrow at rest, and with both wings held.
    both: [Surface; 2],
    halo: Surface,
    gauge: Vec<Dash>,
}

impl Deck {
    pub fn new(plumage: Plumage) -> Deck {
        let theme = Theme::of(plumage);
        let (lit, burning) = (theme.lit(HELD_LIGHT), Theme::of(Plumage::Ember).lit(HELD_LIGHT));
        Deck {
            plumage,
            theme,
            wing: [theme, lit, burning].map(|theme| emblem::wing(&theme, WING_SCALE)),
            both: [theme, lit].map(|theme| emblem::both(&theme, BOTH_SCALE)),
            halo: glow(HALO_REACH as usize),
            gauge: emblem::gauge(),
        }
    }

    /// Changes the plumage, if it is another.
    pub fn dress(&mut self, plumage: Plumage) {
        if plumage != self.plumage {
            *self = Deck::new(plumage);
        }
    }

    /// Draws the deck; or, on a frame without one, the wings over the foot of the world.
    pub fn draw(&self, frame: &mut Surface, layout: &Layout, hands: &Hands) {
        if layout.has_deck() {
            self.draw_panel(frame, layout, hands);
        }
        for (side, centre) in layout.wing_centres().into_iter().enumerate() {
            self.draw_wing(frame, centre, side == 1, hands.held[side], layout, hands);
        }
        let held = hands.held == [true; 2];
        let (left, top) = (layout.both.x + layout.both.w / 2, layout.both.y + layout.both.h / 2);
        let press = if held { PRESS } else { 0 };
        frame.stamp(
            &self.both[usize::from(held)],
            left - BOTH_WIDTH * BOTH_SCALE / 2,
            top - BOTH_HEIGHT * BOTH_SCALE / 2 + press,
            Stamp::OVER.faded(opacity(layout, hands)),
        );
    }

    /// The panel itself, with a gold rail along its top.
    fn draw_panel(&self, frame: &mut Surface, layout: &Layout, hands: &Hands) {
        let deck = layout.deck;
        frame.shade(deck, NIGHT, INK);
        for (side, centre) in layout.wing_centres().into_iter().enumerate() {
            let bright = STRIPES_AT_REST + STRIPES_ON_THE_BEAT * hands.beat.clamp(0.0, 1.0);
            self.draw_stripes(frame, centre, side == 1, if hands.held[side] { STRIPES_HELD } else { bright } as u32);
        }
        frame.shade(Rect::new(deck.x, deck.y, deck.w, 3), GOLD_PALE, GOLD);
        frame.shade(Rect::new(deck.x, deck.y + 3, deck.w, 3), GOLD, GOLD_DEEP);
    }

    /// Four stripes from the edge of the frame to the ring around a wing, cut to its curve.
    fn draw_stripes(&self, frame: &mut Surface, (x, y): (i32, i32), mirrored: bool, bright: u32) {
        let clear = WING_SIDE * WING_SCALE / 2 + STRIPE_CLEARANCE;
        let step = STRIPE_ROWS + STRIPE_GAP;
        let top = y - (4 * step - STRIPE_GAP) / 2;
        let inset = if mirrored { frame.width() as i32 - x } else { x };
        for (stripe, colour) in (0..).zip(self.theme.stripes) {
            for row in 0..STRIPE_ROWS {
                let level = top + stripe * step + row;
                let curve = ((clear * clear - (level - y).pow(2)).max(0) as f32).sqrt() as i32;
                // Each stripe is lit from above and falls a little into shade.
                let colour = mix(scaled(colour, 255), BLACK, (row * 60 / STRIPE_ROWS) as u32);
                let run = Rect::new(0, level, inset - curve, 1);
                let run = if mirrored { run.moved(frame.width() as i32 - run.w, 0) } else { run };
                frame.fill(run, mix(BLACK, colour, bright));
            }
        }
    }

    fn draw_wing(
        &self,
        frame: &mut Surface,
        (x, y): (i32, i32),
        mirrored: bool,
        held: bool,
        layout: &Layout,
        hands: &Hands,
    ) {
        let look = match (held, hands.darting) {
            (false, _) => 0,
            (true, false) => 1,
            (true, true) => 2,
        };
        let half = WING_SIDE * WING_SCALE / 2;
        let (left, top) = (x - half, y - half + if held { PRESS } else { 0 });
        let light = if look == 2 { LAVA } else { self.theme.sparks[0] };
        let halo =
            Stamp { tint: scaled(light, u32::from(if held { HALO_HELD } else { HALO_AT_REST })), ..Stamp::LIGHT };
        frame.stamp(&self.halo, x - HALO_REACH, y - HALO_REACH, halo);
        let opacity = opacity(layout, hands);
        frame.stamp(&self.wing[look], left, top, Stamp::OVER.mirrored(mirrored).faded(opacity));

        let tired = hands.strength < TIRED;
        if tired && (hands.age / BLINK_TICKS).is_multiple_of(2) {
            return;
        }
        let colour = scaled(if tired { LAVA } else { self.theme.sparks[0] }, u32::from(opacity));
        for dash in self.gauge.iter().filter(|dash| dash.along < hands.strength) {
            let column = if mirrored { WING_SIDE - 1 - dash.x } else { dash.x };
            let (x, y) = (left + column * WING_SCALE, top + dash.y * WING_SCALE);
            frame.fill(Rect::new(x, y, WING_SCALE, WING_SCALE), colour);
        }
    }
}

fn opacity(layout: &Layout, hands: &Hands) -> u8 {
    match (hands.resting, layout.has_deck()) {
        (true, _) => RESTING,
        (false, true) => 255,
        (false, false) => OVER_THE_WORLD,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RELAXED: Hands =
        Hands { held: [false; 2], darting: false, strength: 1.0, resting: false, beat: 0.0, age: BLINK_TICKS };

    fn drawn(layout: &Layout, hands: &Hands) -> Surface {
        let mut frame = Surface::filled(768, layout.height, BLACK);
        Deck::new(Plumage::Blue).draw(&mut frame, layout, hands);
        frame
    }

    /// How many pixels of the frame have the colour of a lit dash.
    fn lit_dashes(frame: &Surface, colour: u32) -> usize {
        frame.pixels().iter().filter(|pixel| **pixel == colour).count()
    }

    #[test]
    fn the_wings_are_mirror_images_on_the_deck() {
        let layout = Layout::fit(390.0, 844.0, true);
        let frame = drawn(&layout, &RELAXED);
        for y in layout.deck.y as usize..layout.height {
            let row = frame.row(y);
            let half = &row[..250];
            assert!(half.iter().eq(row[768 - 250..].iter().rev()), "row {y}");
        }
    }

    #[test]
    fn nothing_is_drawn_outside_the_deck() {
        let layout = Layout::fit(390.0, 844.0, true);
        let frame = drawn(&layout, &Hands { held: [true; 2], ..RELAXED });
        let above = layout.deck.y as usize - 80;
        assert!(frame.pixels()[..above * 768].iter().all(|pixel| *pixel == BLACK));
    }

    #[test]
    fn the_gauge_goes_dark_as_the_wings_tire() {
        let layout = Layout::fit(390.0, 844.0, true);
        let spark = Theme::of(Plumage::Blue).sparks[0];
        let count = |strength| lit_dashes(&drawn(&layout, &Hands { strength, ..RELAXED }), spark);
        assert!(count(1.0) > count(0.6) && count(0.6) > count(0.3));
        assert_eq!(count(1.0) - count(0.0), 2 * 56 * (WING_SCALE * WING_SCALE) as usize);
    }

    #[test]
    fn a_held_wing_lights_up_and_the_other_does_not() {
        let layout = Layout::fit(390.0, 844.0, true);
        let (rest, held) = (drawn(&layout, &RELAXED), drawn(&layout, &Hands { held: [true, false], ..RELAXED }));
        let [(left, row), (right, _)] = layout.wing_centres();
        let feather = |frame: &Surface, x: i32| frame.at(x as usize, row as usize + 20);
        assert_ne!(feather(&rest, left), feather(&held, left));
        assert_eq!(feather(&rest, right), feather(&held, right));
    }

    #[test]
    fn a_new_plumage_is_put_on_once() {
        let mut deck = Deck::new(Plumage::Blue);
        deck.dress(Plumage::Moon);
        assert_eq!((deck.plumage, deck.theme), (Plumage::Moon, Theme::of(Plumage::Moon)));
    }
}
