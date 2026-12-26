//! The deck under the thumbs: a wing on either side, the arrow for both
//! between them, and the stripes of the game's box running in from the edges,
//! all before what lies beneath the tower.
//!
//! The deck is a third of a phone's screen and seldom changes, so it is drawn
//! again only when something on it looks different.
mod undercroft;

use super::emblem::{self, Dash, WING_SIDE};
use super::palette::LAVA;
use super::theme::Theme;
use super::trim::Stripes;
use super::{Layout, Masonry};
use crate::gfx::colour::{BLACK, mix, scaled};
use crate::gfx::shape::glow;
use crate::gfx::{Cutout, Pixel, Rect, Stamp, Surface};
use crate::save::Plumage;
use undercroft::Undercroft;

/// Frame pixels to a pixel of the art.
const WING_SCALE: i32 = 4;
const BOTH_SCALE: i32 = 3;
/// How much light falls on what a thumb holds, of 255, and how far it is pressed in.
const HELD_LIGHT: u32 = 64;
const PRESS: i32 = 3;
/// The light around a wing: its reach, and its strength at rest and held.
const HALO_REACH: i32 = 150;
const HALO_AT_REST: u32 = 46;
const HALO_HELD: u32 = 190;
/// The clear ring the stripes keep around a wing.
const STRIPE_CLEARANCE: i32 = 12;
const STRIPES: Stripes = Stripes { rows: 18, gap: 4 };
/// How bright the stripes are, of 255: at rest, what each step of the beat adds, and beside a held wing.
const STRIPES_AT_REST: u32 = 150;
const STRIPES_A_STEP: u32 = 8;
const STRIPES_HELD: u32 = 255;
/// The beat is shown in this many steps, so that the deck is not drawn again for less than an eye can see.
const BEAT_STEPS: f32 = 5.0;
/// Of 255: wings that lie over the world let it show, and wings nobody can flap yet are dim.
const OVER_THE_WORLD: u8 = 170;
const RESTING: u8 = 120;
/// With less than this share of its strength a wing is tired: its gauge turns red and blinks.
const TIRED: f32 = 0.2;
const BLINK_TICKS: u64 = 13;
/// The lava moves on once in so many ticks.
const DRIFT_TICKS: u64 = 8;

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
}

/// What moves the deck by itself.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pulse {
    /// The music's beat, 1 as it lands.
    pub beat: f32,
    /// Ticks since the arcade was switched on.
    pub age: u64,
    /// The player lets things move that need not.
    pub lively: bool,
}

/// The deck's pictures in one plumage.
pub struct Deck {
    plumage: Plumage,
    theme: Theme,
    undercroft: Undercroft,
    /// The left wing at rest, held, and held in a dart; then the right one, its mirror image.
    wings: [[Cutout; 3]; 2],
    /// The light around a wing in each of those.
    halos: [Cutout; 3],
    /// The arrow at rest, and with both wings held.
    both: [Cutout; 2],
    gauge: Vec<Dash>,
    /// What the frame shows of the deck, unless something has been drawn over it since.
    shown: Option<Look>,
}

/// All that the picture of the deck depends on: the same look is the same picture.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Look {
    layout: Layout,
    /// How far the lava has moved on; none if nothing may move.
    drift: Option<u32>,
    /// The wings; none for a player who uses keys.
    wings: Option<Wings>,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Wings {
    /// Which of its three pictures each wing shows.
    pictures: [usize; 2],
    /// How many dashes of the gauge are lit.
    lit: usize,
    tired: bool,
    /// The step of the beat.
    pulse: u32,
    opacity: u8,
}

impl Deck {
    pub fn new(plumage: Plumage, masonry: &Masonry) -> Deck {
        let theme = Theme::of(plumage);
        let (lit, burning) = (theme.lit(HELD_LIGHT), Theme::of(Plumage::Ember).lit(HELD_LIGHT));
        let left = [theme, lit, burning].map(|theme| emblem::wing(&theme, WING_SCALE));
        let right = left.each_ref().map(flipped);
        let halo = glow(HALO_REACH as usize);
        let lights = [(theme.sparks[0], HALO_AT_REST), (theme.sparks[0], HALO_HELD), (LAVA, HALO_HELD)];
        Deck {
            plumage,
            theme,
            undercroft: Undercroft::new(masonry, &theme),
            wings: [left, right].map(|side| side.map(Cutout::of)),
            halos: lights.map(|(colour, strength)| Cutout::of(tinted(&halo, scaled(colour, strength)))),
            both: [theme, lit].map(|theme| Cutout::of(emblem::both(&theme, BOTH_SCALE))),
            gauge: emblem::gauge(),
            shown: None,
        }
    }

    /// Changes the plumage, if it is another.
    pub fn dress(&mut self, plumage: Plumage, masonry: &Masonry) {
        if plumage != self.plumage {
            *self = Deck::new(plumage, masonry);
        }
    }

    /// Something was drawn over the deck: the next `draw` starts afresh.
    pub fn painted_over(&mut self) {
        self.shown = None;
    }

    /// Draws the deck, if it looks any different; or, on a frame without one, the wings over the foot of
    /// the world. No `hands`, no wings: the player uses keys. True if anything was drawn.
    pub fn draw(&mut self, frame: &mut Surface, layout: &Layout, hands: Option<&Hands>, pulse: &Pulse) -> bool {
        let look = Look {
            layout: *layout,
            drift: pulse.lively.then_some((pulse.age / DRIFT_TICKS) as u32),
            wings: hands.map(|hands| self.wings_in(layout, hands, pulse)),
        };
        // The world is drawn afresh for every frame, and so is whatever lies over it.
        let afresh = !layout.has_deck() && look.wings.is_some();
        if self.shown == Some(look) && !afresh {
            return false;
        }
        self.shown = Some(look);
        if !layout.deck.is_empty() {
            self.undercroft.draw(frame, layout, look.wings.is_some(), look.drift);
        }
        if let Some(wings) = look.wings {
            if layout.has_deck() {
                self.light_up(frame, layout, &wings);
            }
            self.draw_wings(frame, layout, &wings);
        }
        true
    }

    fn wings_in(&self, layout: &Layout, hands: &Hands, pulse: &Pulse) -> Wings {
        let tired = hands.strength < TIRED;
        let blink = tired && (pulse.age / BLINK_TICKS).is_multiple_of(2);
        Wings {
            pictures: hands.held.map(|held| if !held { 0 } else { 1 + usize::from(hands.darting) }),
            lit: if blink { 0 } else { self.gauge.iter().filter(|dash| dash.along < hands.strength).count() },
            tired,
            pulse: (pulse.beat.clamp(0.0, 1.0) * BEAT_STEPS) as u32,
            opacity: match (hands.resting, layout.has_deck()) {
                (true, _) => RESTING,
                (false, true) => 255,
                (false, false) => OVER_THE_WORLD,
            },
        }
    }

    /// The stripes that run in to the wings, and the light the wings cast.
    fn light_up(&self, frame: &mut Surface, layout: &Layout, wings: &Wings) {
        for (side, centre) in layout.wing_centres().into_iter().enumerate() {
            let held = wings.pictures[side] > 0;
            let bright = if held { STRIPES_HELD } else { STRIPES_AT_REST + STRIPES_A_STEP * wings.pulse };
            self.draw_stripes(frame, centre, side == 1, bright);
        }
        for (centre, picture) in layout.wing_centres().into_iter().zip(wings.pictures) {
            lay_centred(frame, &self.halos[picture], centre, Stamp::LIGHT, layout.deck);
        }
    }

    /// The stripes from the edge of the frame to the ring around a wing, cut to its curve.
    fn draw_stripes(&self, frame: &mut Surface, (x, y): (i32, i32), mirrored: bool, bright: u32) {
        let clear = WING_SIDE * WING_SCALE / 2 + STRIPE_CLEARANCE;
        let across = frame.width() as i32;
        let colours = self.theme.stripes.map(|colour| mix(BLACK, colour, bright));
        STRIPES.draw(frame, &colours, y - STRIPES.height() / 2, |level| {
            let curve = ((clear * clear - (level - y).pow(2)).max(0) as f32).sqrt() as i32;
            if mirrored { (x + curve, across - x - curve) } else { (0, x - curve) }
        });
    }

    /// The two wings, their gauges, and the arrow between them.
    fn draw_wings(&self, frame: &mut Surface, layout: &Layout, wings: &Wings) {
        let whole = Rect::of(frame);
        let ink = Stamp::OVER.faded(wings.opacity);
        let spark = scaled(if wings.tired { LAVA } else { self.theme.sparks[0] }, u32::from(wings.opacity));
        for (side, (x, y)) in layout.wing_centres().into_iter().enumerate() {
            let picture = wings.pictures[side];
            let y = y + if picture > 0 { PRESS } else { 0 };
            lay_centred(frame, &self.wings[side][picture], (x, y), ink, whole);
            let corner = (x - WING_SIDE * WING_SCALE / 2, y - WING_SIDE * WING_SCALE / 2);
            self.light_gauge(frame, corner, side == 1, wings.lit, spark);
        }
        let held = wings.pictures.iter().all(|picture| *picture > 0);
        let (x, y) = (layout.both.x + layout.both.w / 2, layout.both.y + layout.both.h / 2);
        let y = y + if held { PRESS } else { 0 };
        lay_centred(frame, &self.both[usize::from(held)], (x, y), ink, whole);
    }

    /// The first `lit` dashes of the gauge around a wing whose picture has its corner at (`left`, `top`).
    fn light_gauge(&self, frame: &mut Surface, (left, top): (i32, i32), mirrored: bool, lit: usize, colour: Pixel) {
        for dash in &self.gauge[..lit] {
            let column = if mirrored { WING_SIDE - 1 - dash.x } else { dash.x };
            let (x, y) = (left + column * WING_SCALE, top + dash.y * WING_SCALE);
            frame.fill(Rect::new(x, y, WING_SCALE, WING_SCALE), colour);
        }
    }
}

/// Lays a cutout with its middle at `centre`.
fn lay_centred(frame: &mut Surface, cutout: &Cutout, (x, y): (i32, i32), how: Stamp, within: Rect) {
    let Rect { w, h, .. } = Rect::of(cutout.picture());
    frame.lay(cutout, x - w / 2, y - h / 2, how, within);
}

/// A picture flipped left to right.
fn flipped(picture: &Surface) -> Surface {
    let mut flipped = Surface::new(picture.width(), picture.height());
    flipped.stamp(picture, 0, 0, Stamp::REPLACE.mirrored(true));
    flipped
}

/// A picture in a colour.
fn tinted(picture: &Surface, tint: Pixel) -> Surface {
    let mut tinted = Surface::new(picture.width(), picture.height());
    tinted.stamp(picture, 0, 0, Stamp { tint, ..Stamp::REPLACE });
    tinted
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;

    const RELAXED: Hands = Hands { held: [false; 2], darting: false, strength: 1.0, resting: false };
    /// Nothing moves by itself, and nothing blinks.
    const STILL: Pulse = Pulse { beat: 0.0, age: BLINK_TICKS, lively: false };

    fn deck(plumage: Plumage) -> Deck {
        Deck::new(plumage, &Masonry::plain())
    }

    fn drawn(layout: &Layout, hands: &Hands) -> Surface {
        let mut frame = Surface::filled(768, layout.height, BLACK);
        deck(Plumage::Blue).draw(&mut frame, layout, Some(hands), &STILL);
        frame
    }

    /// How many pixels of the frame have the colour of a lit dash.
    fn lit_dashes(frame: &Surface, colour: u32) -> usize {
        frame.pixels().iter().filter(|pixel| **pixel == colour).count()
    }

    #[test]
    fn the_wings_are_mirror_images() {
        // On a wide screen they lie over the world, which is black here, so there is nothing but them to compare.
        let layout = Layout::fit(844.0, 390.0, true);
        let frame = drawn(&layout, &RELAXED);
        assert!(frame.rows().all(|row| row[..250].iter().eq(row[768 - 250..].iter().rev())));
        assert!(frame.pixels().iter().any(|pixel| *pixel != BLACK));
    }

    #[test]
    fn nothing_is_drawn_outside_the_deck() {
        for (width, height) in [(390.0, 844.0), (393.0, 659.0)] {
            let layout = Layout::fit(width, height, true);
            let frame = drawn(&layout, &Hands { held: [true; 2], ..RELAXED });
            assert!(frame.pixels()[..layout.deck.y as usize * 768].iter().all(|pixel| *pixel == BLACK));
        }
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
    fn the_deck_is_drawn_again_only_when_it_looks_different() {
        let layout = Layout::fit(390.0, 844.0, true);
        let mut frame = Surface::filled(768, layout.height, BLACK);
        let mut deck = deck(Plumage::Blue);
        let mut draw =
            |deck: &mut Deck, hands: Hands, pulse: Pulse| deck.draw(&mut frame, &layout, Some(&hands), &pulse);
        assert!(draw(&mut deck, RELAXED, STILL));
        let later = Pulse { beat: 0.1, age: 999, ..STILL };
        assert!(!draw(&mut deck, Hands { strength: 0.999, ..RELAXED }, later), "nobody could tell");
        assert!(draw(&mut deck, RELAXED, Pulse { beat: 0.9, ..STILL }), "the beat lands");
        assert!(draw(&mut deck, Hands { held: [false, true], ..RELAXED }, STILL), "a thumb comes down");
        let tired = Hands { strength: 0.5, ..RELAXED };
        assert!(draw(&mut deck, tired, STILL), "the wings tire");
        deck.painted_over();
        assert!(draw(&mut deck, tired, STILL), "something covered it");
        deck.dress(Plumage::Jade, &Masonry::plain());
        assert!(draw(&mut deck, tired, STILL), "it has new colours");
    }

    #[test]
    fn the_lava_moves_on_now_and_then_unless_the_player_wants_it_still() {
        let layout = Layout::fit(390.0, 844.0, true);
        let mut frame = Surface::filled(768, layout.height, BLACK);
        let mut deck = deck(Plumage::Blue);
        let mut drawn_in = |lively: bool| {
            (0..80).filter(|age| deck.draw(&mut frame, &layout, None, &Pulse { beat: 0.0, age: *age, lively })).count()
        };
        assert_eq!((drawn_in(true), drawn_in(false)), (10, 1));
    }

    #[test]
    fn wings_that_lie_over_the_world_are_drawn_with_every_frame() {
        let layout = Layout::fit(844.0, 390.0, true);
        let mut frame = Surface::filled(768, layout.height, BLACK);
        let mut deck = deck(Plumage::Blue);
        let mut draw = |hands: Option<&Hands>| deck.draw(&mut frame, &layout, hands, &STILL);
        assert!(draw(Some(&RELAXED)) && draw(Some(&RELAXED)));
        assert!(draw(None), "the player takes up the keys");
        assert!(!draw(None));
    }

    #[test]
    fn a_new_plumage_is_put_on_once() {
        let mut deck = deck(Plumage::Blue);
        deck.dress(Plumage::Moon, &Masonry::plain());
        assert_eq!((deck.plumage, deck.theme), (Plumage::Moon, Theme::of(Plumage::Moon)));
    }
}
