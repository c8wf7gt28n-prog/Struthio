//! The controls under the thumbs: a wing on either side, the winged point for
//! both between them, and the stripes of the game's box running in from the
//! edges. They float over the foot of the world.
use super::Layout;
use super::emblem::{self, Bead, WING_REACH};
use super::hud::TIRED;
use super::palette::{LAVA, NIGHT, STARLIGHT};
use super::theme::Theme;
use super::trim::Stripes;
use crate::gfx::colour::{lit, mix, over, scaled};
use crate::gfx::plane::length_of;
use crate::gfx::{Cutout, Stamp, Surface, ease, soft_light};
use crate::save::Plumage;

/// How much light falls on what a thumb holds, of 255, and how far it is
/// pressed in.
const HELD_LIGHT: u32 = 64;
const PRESS: i32 = 3;
/// The dark behind a wing, and behind the picture for both: how far it is
/// whole, where it ends, and how dark it is, of 255.
const WING_SHADE: [f32; 2] = [88.0, 170.0];
const BOTH_SHADE: [f32; 2] = [40.0, 110.0];
const SHADE: f32 = 200.0;
/// The light around a wing: its reach, and its strength at rest and held.
const HALO_REACH: i32 = 150;
const HALO_AT_REST: u32 = 46;
const HALO_HELD: u32 = 190;
const STRIPES: Stripes = Stripes { rows: 18, gap: 4 };
/// The stripes keep this far from the middle of a wing.
const STRIPES_CLEAR: i32 = WING_REACH + 10;
/// How much whiter than their colour the stripes are, of 255: with each step of
/// the beat, and beside a held wing.
const STRIPES_A_STEP: u32 = 7;
const STRIPES_HELD: u32 = 110;
/// The beat is shown in this many steps.
const BEAT_STEPS: f32 = 5.0;
/// Of 255: wings that lie over the world let it show, and wings nobody can flap
/// yet are dim.
const OVER_THE_WORLD: u32 = 170;
const RESTING: u32 = 120;
/// The gauge is a hoop of light in the colour of the wing's sparks, so much
/// whiter along its line, of 255. It shortens in this many steps.
const GAUGE_CORE: u32 = 80;
const GAUGE_STEPS: f32 = 96.0;
/// The gauge of a tired wing blinks: it is dark and lit for so many ticks by
/// turns.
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
}

/// The deck's pictures in one plumage.
pub struct Deck {
    plumage: Plumage,
    theme: Theme,
    /// The dark behind a wing, and behind the picture for both.
    shades: [Cutout; 2],
    /// The left wing at rest, held, and held in a dart; then the right one, its
    /// mirror image.
    wings: [[Cutout; 3]; 2],
    /// The light around a wing in each of those.
    halos: [Cutout; 3],
    /// The winged point at rest, and with both wings held.
    both: [Cutout; 2],
    gauge: Vec<Bead>,
}

impl Hands {
    /// Which of its three pictures each wing shows.
    fn pictures(&self) -> [usize; 2] {
        self.held.map(|held| match (held, self.darting) {
            (false, _) => 0,
            (true, false) => 1,
            (true, true) => 2,
        })
    }
}

impl Deck {
    pub fn new(plumage: Plumage) -> Deck {
        let theme = Theme::of(plumage);
        let held = theme.lit(HELD_LIGHT);
        let burning = Theme::of(Plumage::Ember).lit(HELD_LIGHT);
        let left = [theme, held, burning].map(|theme| emblem::wing(&theme));
        let right = left
            .each_ref()
            .map(|wing| stamped(wing, Stamp::REPLACE.mirrored()));
        let light = soft_light(HALO_REACH as usize);
        let halos = [
            (theme.spark, HALO_AT_REST),
            (theme.spark, HALO_HELD),
            (LAVA, HALO_HELD),
        ];
        Deck {
            plumage,
            theme,
            shades: [WING_SHADE, BOTH_SHADE].map(shade),
            wings: [left, right].map(|side| side.each_ref().map(Cutout::of)),
            halos: halos.map(|(colour, strength)| {
                let how = Stamp::REPLACE.inked(scaled(colour, strength));
                Cutout::of(&stamped(&light, how))
            }),
            both: [theme, held].map(|theme| Cutout::of(&emblem::both(&theme))),
            gauge: emblem::gauge(),
        }
    }

    /// Changes the plumage, if it is another.
    pub fn dress(&mut self, plumage: Plumage) {
        if plumage != self.plumage {
            *self = Deck::new(plumage);
        }
    }

    /// Draws the controls over the world, which shows through them on a frame
    /// that has no deck for them. The music's `beat` is 1 as it lands, and the
    /// `age` is the arcade's, in ticks.
    pub fn draw(
        &self,
        frame: &mut Surface,
        layout: &Layout,
        hands: &Hands,
        beat: f32,
        age: u64,
    ) {
        if layout.has_deck() {
            self.draw_lights(frame, layout, hands, beat);
        }
        let opacity = match (hands.resting, layout.has_deck()) {
            (true, _) => RESTING,
            (false, true) => 255,
            (false, false) => OVER_THE_WORLD,
        };
        let ink = Stamp::OVER.faded(opacity);
        let pressed = |(x, y): (i32, i32), held: bool| {
            (x, y + if held { PRESS } else { 0 })
        };
        let [left, right] = layout.wing_centres();
        let wings =
            [pressed(left, hands.held[0]), pressed(right, hands.held[1])];
        for (side, picture) in hands.pictures().into_iter().enumerate() {
            frame.lay_centred(&self.wings[side][picture], wings[side], ink);
        }
        self.draw_gauges(frame, wings, hands.strength, age, opacity);
        let held = hands.held == [true; 2];
        let both = &self.both[usize::from(held)];
        frame.lay_centred(both, pressed(layout.both_centre(), held), ink);
    }

    /// The dark behind the wings, the stripes that run in to them, and the
    /// light that they cast.
    fn draw_lights(
        &self,
        frame: &mut Surface,
        layout: &Layout,
        hands: &Hands,
        beat: f32,
    ) {
        let centres = layout.wing_centres();
        let [wing, both] = &self.shades;
        frame.lay_centred(both, layout.both_centre(), Stamp::OVER);
        for centre in centres {
            frame.lay_centred(wing, centre, Stamp::OVER);
        }
        let resting = STRIPES_A_STEP * (beat * BEAT_STEPS) as u32;
        for (centre, held) in centres.into_iter().zip(hands.held) {
            let white = if held { STRIPES_HELD } else { resting };
            self.draw_stripes(frame, centre, white);
        }
        for (centre, picture) in centres.into_iter().zip(hands.pictures()) {
            frame.lay_centred(&self.halos[picture], centre, Stamp::LIGHT);
        }
    }

    /// The stripes from the nearer edge of the frame to the ring around a wing,
    /// cut to its curve.
    fn draw_stripes(
        &self,
        frame: &mut Surface,
        (x, y): (i32, i32),
        white: u32,
    ) {
        let colours =
            self.theme.stripes.map(|colour| mix(colour, STARLIGHT, white));
        let across = frame.width() as i32;
        STRIPES.draw(frame, &colours, y - STRIPES.height() / 2, |level| {
            let squared = STRIPES_CLEAR.pow(2) - (level - y).pow(2);
            let curve = (squared as f32).sqrt() as i32;
            if x < across / 2 {
                (0, x - curve)
            } else {
                (x + curve, across - x - curve)
            }
        });
    }

    /// The gauges around the wings, as far as they are lit.
    fn draw_gauges(
        &self,
        frame: &mut Surface,
        [left, right]: [(i32, i32); 2],
        strength: f32,
        age: u64,
        opacity: u32,
    ) {
        let tired = strength < TIRED;
        let dark = tired && (age / BLINK_TICKS).is_multiple_of(2);
        let lit_to = if dark {
            0.0
        } else {
            (strength * GAUGE_STEPS).ceil() / GAUGE_STEPS
        };
        let colour = if tired { LAVA } else { self.theme.spark };
        let core = mix(colour, STARLIGHT, GAUGE_CORE);
        for bead in self.gauge.iter().take_while(|bead| bead.along < lit_to) {
            let glow = scaled(colour, bead.glow * opacity / 255);
            let line = scaled(core, bead.line * opacity / 255);
            let places = [
                (left.0 + bead.x, left.1 + bead.y),
                (right.0 - 1 - bead.x, right.1 + bead.y),
            ];
            for (x, y) in places {
                let pixel = &mut frame.row_mut(y as usize)[x as usize];
                *pixel = over(lit(*pixel, glow), line);
            }
        }
    }
}

/// A round piece of night, whole as far from its middle as the first length
/// says and gone at the second.
fn shade([whole, gone]: [f32; 2]) -> Cutout {
    let night = |from_the_middle| {
        let light = ease(whole, gone, length_of(from_the_middle));
        scaled(NIGHT, (SHADE * (1.0 - light)) as u32)
    };
    Cutout::of(&Surface::painted_from_the_middle(2 * gone as usize, night))
}

/// A picture as it is when it is stamped like this.
fn stamped(picture: &Surface, how: Stamp) -> Surface {
    let mut stamped = Surface::new(picture.width(), picture.height());
    stamped.stamp(picture, (0, 0), how);
    stamped
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;
    use crate::gfx::{Pixel, Rect};

    const RELAXED: Hands = Hands {
        held: [false; 2],
        darting: false,
        strength: 1.0,
        resting: false,
    };

    /// An age at which nothing that blinks is dark.
    const LIT: u64 = BLINK_TICKS;

    fn drawn_over(
        ground: Pixel,
        layout: &Layout,
        hands: &Hands,
        age: u64,
    ) -> Surface {
        let mut frame = Surface::filled(768, layout.height, ground);
        Deck::new(Plumage::Azure).draw(&mut frame, layout, hands, 0.0, age);
        frame
    }

    fn drawn(layout: &Layout, hands: &Hands) -> Surface {
        drawn_over(BLACK, layout, hands, LIT)
    }

    /// How many pixels are not the same in two frames.
    fn changed(frame: &Surface, other: &Surface) -> usize {
        frame
            .pixels()
            .iter()
            .zip(other.pixels())
            .filter(|(pixel, other)| pixel != other)
            .count()
    }

    #[test]
    fn the_controls_are_the_same_on_both_sides() {
        for (across, down) in [(844.0, 390.0), (390.0, 844.0)] {
            let layout = Layout::fit(across, down, true);
            let frame = drawn(&layout, &Hands { strength: 0.6, ..RELAXED });
            assert!(frame.rows().all(|row| {
                row[..280].iter().eq(row[768 - 280..].iter().rev())
            }));
            assert!(frame.pixels().iter().any(|pixel| *pixel != BLACK));
        }
    }

    #[test]
    fn it_is_dark_behind_a_wing_however_bright_the_world_is() {
        let layout = Layout::fit(390.0, 844.0, true);
        let frame = drawn_over(STARLIGHT, &layout, &RELAXED, LIT);
        let seen = |(x, y): (i32, i32)| frame.at(x as usize, y as usize);
        let [(left, row), _] = layout.wing_centres();
        assert!(seen((left + WING_REACH + 4, row + 30)) & 0xFF < 110);
        assert_eq!(
            seen((left, row - WING_SHADE[1] as i32 - 2)),
            STARLIGHT,
            "and further off it is as it was"
        );
    }

    #[test]
    fn the_gauge_goes_dark_as_the_wings_tire() {
        let layout = Layout::fit(390.0, 844.0, true);
        let spent = drawn(&layout, &Hands { strength: 0.0, ..RELAXED });
        let lit = |strength| {
            changed(&spent, &drawn(&layout, &Hands { strength, ..RELAXED }))
                as f32
        };
        let whole = lit(1.0);
        for share in [0.25, 0.5, 0.75] {
            assert!(
                (lit(share) / whole - share).abs() < 0.02,
                "{share}: {} of {whole}",
                lit(share)
            );
        }
    }

    #[test]
    fn the_gauge_of_a_tired_wing_blinks() {
        let layout = Layout::fit(390.0, 844.0, true);
        let at = |age, strength| {
            drawn_over(BLACK, &layout, &Hands { strength, ..RELAXED }, age)
        };
        let [dark, lit, dark_again] =
            [0, BLINK_TICKS, 2 * BLINK_TICKS].map(|age| at(age, 0.99 * TIRED));
        assert!(changed(&dark, &lit) > 0 && changed(&dark, &dark_again) == 0);
        assert_eq!(
            changed(&at(0, TIRED), &at(BLINK_TICKS, TIRED)),
            0,
            "a rested one does not"
        );
    }

    #[test]
    fn a_wing_has_room_on_every_frame() {
        for height in (200..1000).step_by(7) {
            let layout = Layout::fit(390.0, height as f32, true);
            let room =
                if layout.has_deck() { layout.deck } else { layout.playfield };
            for (x, y) in layout.wing_centres() {
                let wing = Rect::new(x, y, 0, 0).grown(WING_REACH + PRESS);
                assert_eq!(
                    room.intersection(wing),
                    wing,
                    "in a room {height} high"
                );
            }
        }
    }

    #[test]
    fn a_held_wing_lights_up_and_the_other_does_not() {
        let layout = Layout::fit(390.0, 844.0, true);
        let (rest, held) = (
            drawn(&layout, &RELAXED),
            drawn(&layout, &Hands { held: [true, false], ..RELAXED }),
        );
        let [(left, row), (right, _)] = layout.wing_centres();
        let feather =
            |frame: &Surface, x: i32| frame.at(x as usize, row as usize + 20);
        assert_ne!(feather(&rest, left), feather(&held, left));
        assert_eq!(feather(&rest, right), feather(&held, right));
    }

    #[test]
    fn a_new_plumage_is_put_on_once() {
        let mut deck = Deck::new(Plumage::Azure);
        deck.dress(Plumage::Moon);
        assert_eq!(
            (deck.plumage, deck.theme),
            (Plumage::Moon, Theme::of(Plumage::Moon))
        );
    }
}
