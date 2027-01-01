//! The controls under the thumbs: a wing on either side, the winged point for
//! both between them, and the stripes of the game's box running in from the
//! edges. They float over the foot of the world.
use super::Layout;
use super::emblem::{self, Spot, WING_REACH};
use super::palette::{LAVA, NIGHT, WHITE};
use super::theme::Theme;
use super::trim::Stripes;
use crate::gfx::colour::{lit, mix, over, scaled};
use crate::gfx::plane::length_of;
use crate::gfx::shape::glow;
use crate::gfx::{Cutout, Pixel, Rect, Stamp, Surface, ease};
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
/// The clear ring the stripes keep around a wing.
const STRIPE_CLEARANCE: i32 = 10;
const STRIPES: Stripes = Stripes { rows: 18, gap: 4 };
/// How much whiter than their colour the stripes are, of 255: with each step of
/// the beat, and beside a held wing.
const STRIPES_A_STEP: u32 = 7;
const STRIPES_HELD: u32 = 110;
/// The beat is shown in this many steps.
const BEAT_STEPS: f32 = 5.0;
/// Of 255: wings that lie over the world let it show, and wings nobody can flap
/// yet are dim.
const OVER_THE_WORLD: u8 = 170;
const RESTING: u8 = 120;
/// The gauge is a hoop of light in the colour of the wing's sparks, so much
/// whiter along its line, of 255. It shortens in this many steps.
const GAUGE_CORE: u32 = 80;
const GAUGE_STEPS: f32 = 96.0;
/// With less than this share of its strength a wing is tired: its gauge turns
/// red and blinks.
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
}

/// What moves the deck by itself.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Pulse {
    /// The music's beat, 1 as it lands.
    pub beat: f32,
    /// Ticks since the arcade was switched on.
    pub age: u64,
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
    gauge: Vec<Spot>,
}

/// What the wings look like now.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Wings {
    /// Which of its three pictures each wing shows.
    pictures: [usize; 2],
    /// How many steps of the gauge are lit.
    lit: u32,
    tired: bool,
    /// The step of the beat.
    pulse: u32,
    opacity: u8,
}

impl Deck {
    pub fn new(plumage: Plumage) -> Deck {
        let theme = Theme::of(plumage);
        let (lit, burning) =
            (theme.lit(HELD_LIGHT), Theme::of(Plumage::Ember).lit(HELD_LIGHT));
        let left = [theme, lit, burning].map(|theme| emblem::wing(&theme));
        let right = left.each_ref().map(flipped);
        let halo = glow(HALO_REACH as usize);
        let lights = [
            (theme.spark, HALO_AT_REST),
            (theme.spark, HALO_HELD),
            (LAVA, HALO_HELD),
        ];
        Deck {
            plumage,
            theme,
            shades: [WING_SHADE, BOTH_SHADE].map(shade),
            wings: [left, right].map(|side| side.each_ref().map(Cutout::of)),
            halos: lights.map(|(colour, strength)| {
                Cutout::of(&tinted(&halo, scaled(colour, strength)))
            }),
            both: [theme, lit].map(|theme| Cutout::of(&emblem::both(&theme))),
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
    /// that has no deck for them.
    pub fn draw(
        &self,
        frame: &mut Surface,
        layout: &Layout,
        hands: &Hands,
        pulse: &Pulse,
    ) {
        let wings = Wings::of(layout, hands, pulse);
        if layout.has_deck() {
            self.light_up(frame, layout, &wings);
        }
        self.draw_wings(frame, layout, &wings);
    }

    /// The stripes that run in to the wings, the dark behind those, and the
    /// light they cast.
    fn light_up(&self, frame: &mut Surface, layout: &Layout, wings: &Wings) {
        let (whole, [wing, both]) = (Rect::of(frame), &self.shades);
        lay_centred(frame, both, layout.both_centre(), Stamp::OVER, whole);
        layout.wing_centres().into_iter().for_each(|centre| {
            lay_centred(frame, wing, centre, Stamp::OVER, whole)
        });
        for (side, centre) in layout.wing_centres().into_iter().enumerate() {
            let held = wings.pictures[side] > 0;
            let white =
                if held { STRIPES_HELD } else { STRIPES_A_STEP * wings.pulse };
            self.draw_stripes(frame, centre, side == 1, white);
        }
        for (centre, picture) in
            layout.wing_centres().into_iter().zip(wings.pictures)
        {
            lay_centred(
                frame,
                &self.halos[picture],
                centre,
                Stamp::LIGHT,
                whole,
            );
        }
    }

    /// The stripes from the edge of the frame to the ring around a wing, cut to
    /// its curve.
    fn draw_stripes(
        &self,
        frame: &mut Surface,
        (x, y): (i32, i32),
        mirrored: bool,
        white: u32,
    ) {
        let clear = WING_REACH + STRIPE_CLEARANCE;
        let across = frame.width() as i32;
        let colours =
            self.theme.stripes.map(|colour| mix(colour, WHITE, white));
        STRIPES.draw(frame, &colours, y - STRIPES.height() / 2, |level| {
            let curve = ((clear * clear - (level - y).pow(2)).max(0) as f32)
                .sqrt() as i32;
            if mirrored {
                (x + curve, across - x - curve)
            } else {
                (0, x - curve)
            }
        });
    }

    /// The two wings, their gauges, and the winged point between them.
    fn draw_wings(&self, frame: &mut Surface, layout: &Layout, wings: &Wings) {
        let whole = Rect::of(frame);
        let ink = Stamp::OVER.faded(wings.opacity);
        let light = if wings.tired { LAVA } else { self.theme.spark };
        for (side, (x, y)) in layout.wing_centres().into_iter().enumerate() {
            let picture = wings.pictures[side];
            let y = y + if picture > 0 { PRESS } else { 0 };
            lay_centred(frame, &self.wings[side][picture], (x, y), ink, whole);
            self.light_gauge(frame, (x, y), side == 1, wings, light);
        }
        let held = wings.pictures.iter().all(|picture| *picture > 0);
        let (x, y) = layout.both_centre();
        let y = y + if held { PRESS } else { 0 };
        lay_centred(frame, &self.both[usize::from(held)], (x, y), ink, whole);
    }

    /// The gauge around the wing whose middle is at (`x`, `y`), as far as it is
    /// lit.
    fn light_gauge(
        &self,
        frame: &mut Surface,
        (x, y): (i32, i32),
        mirrored: bool,
        wings: &Wings,
        light: Pixel,
    ) {
        let lit_up = self.gauge.partition_point(|spot| {
            spot.along < wings.lit as f32 / GAUGE_STEPS
        });
        let line = mix(light, WHITE, GAUGE_CORE);
        let faded = |colour: Pixel, share: u32| {
            scaled(colour, share * u32::from(wings.opacity) / 255)
        };
        for spot in &self.gauge[..lit_up] {
            let column = x + if mirrored { -1 - spot.x } else { spot.x };
            let pixel =
                &mut frame.row_mut((y + spot.y) as usize)[column as usize];
            *pixel = over(
                lit(*pixel, faded(light, spot.glow)),
                faded(line, spot.line),
            );
        }
    }
}

impl Wings {
    fn of(layout: &Layout, hands: &Hands, pulse: &Pulse) -> Wings {
        let tired = hands.strength < TIRED;
        let blink = tired && (pulse.age / BLINK_TICKS).is_multiple_of(2);
        Wings {
            pictures: hands.held.map(|held| {
                if !held { 0 } else { 1 + usize::from(hands.darting) }
            }),
            lit: if blink {
                0
            } else {
                (hands.strength * GAUGE_STEPS).ceil() as u32
            },
            tired,
            pulse: (pulse.beat.clamp(0.0, 1.0) * BEAT_STEPS) as u32,
            opacity: match (hands.resting, layout.has_deck()) {
                (true, _) => RESTING,
                (false, true) => 255,
                (false, false) => OVER_THE_WORLD,
            },
        }
    }
}

/// A round piece of night, whole as far from its middle as the first length
/// says and gone at the second.
fn shade([whole, gone]: [f32; 2]) -> Cutout {
    let side = 2 * gone as usize;
    let mut shade = Surface::new(side, side);
    for (y, row) in shade.rows_mut().enumerate() {
        for (x, pixel) in row.iter_mut().enumerate() {
            let away = length_of([x, y].map(|at| at as f32 + 0.5 - gone));
            *pixel =
                scaled(NIGHT, (SHADE * (1.0 - ease(whole, gone, away))) as u32);
        }
    }
    Cutout::of(&shade)
}

/// Lays a cutout with its middle at `centre`.
fn lay_centred(
    frame: &mut Surface,
    cutout: &Cutout,
    (x, y): (i32, i32),
    how: Stamp,
    within: Rect,
) {
    let Rect { w, h, .. } = cutout.bounds();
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

    const RELAXED: Hands = Hands {
        held: [false; 2],
        darting: false,
        strength: 1.0,
        resting: false,
    };

    /// Nothing moves by itself, and nothing blinks.
    const STILL: Pulse = Pulse { beat: 0.0, age: BLINK_TICKS };

    fn drawn_over(
        ground: Pixel,
        layout: &Layout,
        hands: &Hands,
        pulse: &Pulse,
    ) -> Surface {
        let mut frame = Surface::filled(768, layout.height, ground);
        Deck::new(Plumage::Azure).draw(&mut frame, layout, hands, pulse);
        frame
    }

    fn drawn(layout: &Layout, hands: &Hands) -> Surface {
        drawn_over(BLACK, layout, hands, &STILL)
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
        let frame = drawn_over(WHITE, &layout, &RELAXED, &STILL);
        let seen = |(x, y): (i32, i32)| frame.at(x as usize, y as usize);
        let [(left, row), _] = layout.wing_centres();
        assert!(seen((left + WING_REACH + 4, row + 30)) & 0xFF < 110);
        assert_eq!(
            seen((left, row - WING_SHADE[1] as i32 - 2)),
            WHITE,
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
            drawn_over(
                BLACK,
                &layout,
                &Hands { strength, ..RELAXED },
                &Pulse { age, ..STILL },
            )
        };
        let [dark, lit, dark_again] =
            [0, BLINK_TICKS, 2 * BLINK_TICKS].map(|age| at(age, 0.1));
        assert!(changed(&dark, &lit) > 0 && changed(&dark, &dark_again) == 0);
        assert_eq!(
            changed(&at(0, 0.5), &at(BLINK_TICKS, 0.5)),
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
