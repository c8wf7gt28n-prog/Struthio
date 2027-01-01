//! The flight photograph: a whole run in one picture, taken with the shutter
//! open from its first beat to its last.
//!
//! It is the front of a box like the game's own, and in its window, where a
//! painting would be, is the night of the run. The tower stands there whole,
//! from its floor to the moon, in three panes: the foot of the climb on the
//! left, the summit on the right. The bird is gone, as moving things are from a
//! long exposure. What is left of it is the light of its lamp: a line wherever
//! it flew, and a glow on every island it passed. The rings it took still burn
//! where they hung, and behind the tower the stars have turned about the pole,
//! the further the longer the run.
//!
//! A photograph is set up once ([`Photograph::of`]) and exposed a stretch of
//! the flight at a time ([`Photograph::expose`]), so that whoever watches sees
//! the light climb. [`Photograph::print`] is the picture so far, and
//! [`Photograph::lamp`] the lamp that draws it.
mod caption;
mod film;
mod glass;
mod lens;
mod night;

use crate::art::decode;
use crate::art::islands::Islands;
use crate::flight::{Mark, Profile};
use crate::gfx::colour::{lit, mix, over, scaled, tinted};
use crate::gfx::surface::{pack, unpack};
use crate::gfx::{Pixel, Rect, Stamp, Surface};
use crate::sim::tower::GOLD_RING;
use crate::ui::theme::Theme;
use film::{Exposure, Film};
use glass::{Glass, PANES};
use lens::Lens;
use std::ops::Range;

pub use caption::Caption;

/// How much of an island is seen by the light of the night alone, of 255.
const BY_NIGHT: u32 = 84;
/// How much of the lamp's own colour is in the light it throws on an island, of
/// 255.
const LAMPLIGHT: u32 = 96;
/// How far the lamp follows the bird in a tick. It hangs from the saddle, so
/// its path is rounder than the bird's.
const SWING: f32 = 0.34;

/// What stands before the camera, whoever flies, and the colours of the one who
/// does.
pub struct Scene<'a> {
    pub islands: &'a Islands,
    /// The moon by itself.
    pub moon: &'a Surface,
    pub theme: &'a Theme,
}

/// A photograph being exposed.
pub struct Photograph {
    glass: Glass,
    exposure: Exposure,
    lens: Lens,
    night: Surface,
    panes: [Pane; PANES],
    /// What is in front of the glass, and where: the tip of the star that hangs
    /// over it, and the date.
    in_front: [(Surface, [i32; 2]); 2],
    /// The box, and in its window as much as has been exposed.
    print: Surface,
    /// Where the lamp is in the world.
    lamp: Option<[f32; 2]>,
    /// The ticks of the flight that are on the film.
    ticks: usize,
}

/// The box a photograph is mounted in, for [`Photograph::of`]: painted for it,
/// with its frame where the glass goes.
pub fn mount(width: usize, height: usize) -> Surface {
    decode(include_bytes!("../../art/photo-frame.webp")).resized(width, height)
}

/// One third of the tower.
struct Pane {
    islands: Surface,
    film: Film,
    /// The rings and the falls.
    flares: Surface,
}

impl Photograph {
    /// Sets up the camera for a flight of `ticks`, of which nothing is on the
    /// film yet. The print will be as large as `cover`, the front of the box.
    pub fn of(
        ticks: usize,
        scene: &Scene,
        mut cover: Surface,
        caption: &Caption,
    ) -> Photograph {
        let glass = Glass::of(cover.width());
        let panes = std::array::from_fn(|number| {
            let (columns, rows) =
                (glass.pane(number).w as usize, glass.pane(number).h as usize);
            Pane {
                islands: glass.islands_behind(number, scene.islands),
                film: Film::new(columns, rows, glass.scale()),
                flares: Surface::new(columns, rows),
            }
        });
        let in_front = [glass.tip_of_the_star(&cover), caption.date_on(&glass)];
        caption.print_on(&mut cover, glass.scale());
        glass.draw_leads(&mut cover);
        let mut photograph = Photograph {
            exposure: Exposure::of(ticks, scene.theme),
            lens: Lens::new(glass.scale(), scene.theme),
            night: night::photographed(&glass, scene.moon, ticks),
            panes,
            in_front,
            print: cover,
            lamp: None,
            ticks: 0,
            glass,
        };
        photograph.develop(
            [0; PANES].map(|top| Some(top..photograph.glass.area().h as usize)),
        );
        photograph
    }

    /// The picture as far as it is exposed.
    pub fn print(&self) -> &Surface {
        &self.print
    }

    /// The same, for whoever needs nothing else.
    pub fn into_print(self) -> Surface {
        self.print
    }

    /// The light of the lamp itself, and where on the print it is now. No long
    /// exposure keeps it.
    pub fn lamp(&self) -> Option<(&Surface, [i32; 2])> {
        let (pane, at) = self.glass.seen(self.lamp?)?;
        let area = self.glass.pane(pane);
        Some((self.lens.lamp(), [area.x + at[0] as i32, area.y + at[1] as i32]))
    }

    /// Exposes it to more of the flight, up to `tick`. Answers where the rings
    /// are that came into the picture: how far across it, and how high in the
    /// tower, 0 to 1.
    pub fn expose(&mut self, flight: &Profile, tick: usize) -> Vec<[f32; 2]> {
        let mut fallen_on: [Option<Range<usize>>; PANES] =
            std::array::from_fn(|_| None);
        let mut note = |pane: usize, rows: Range<usize>| {
            let already = fallen_on[pane].take().unwrap_or(rows.clone());
            fallen_on[pane] =
                Some(already.start.min(rows.start)..already.end.max(rows.end));
        };
        let until = tick.clamp(self.ticks, flight.ticks().max(self.ticks));
        for &bird in flight.path().get(self.ticks..until).unwrap_or(&[]) {
            let lamp = self.lamp.unwrap_or(bird);
            self.lamp = Some(glass::follow(lamp, bird, SWING, |lamp| {
                if let Some((pane, at)) = self.glass.seen(lamp) {
                    note(pane, self.panes[pane].film.catch(at));
                }
            }));
        }
        let mut rings = Vec::new();
        for (bird, mark) in flight.marks_in(self.ticks..until) {
            let place = if mark == Mark::Gold {
                GOLD_RING.map(|side| side as f32)
            } else {
                bird
            };
            if let Some((pane, at)) = self.glass.seen(place) {
                note(
                    pane,
                    self.lens.flare(&mut self.panes[pane].flares, at, mark),
                );
                let across = (self.glass.pane(pane).x as f32 + at[0])
                    / self.print.width() as f32;
                rings.extend((mark != Mark::Fall).then(|| {
                    [across, self.glass.height(pane, at[1] as usize)]
                }));
            }
        }
        self.ticks = until;
        self.develop(fallen_on);
        rings
    }

    /// Prints the rows of each pane on which something has changed.
    fn develop(&mut self, changed: [Option<Range<usize>>; PANES]) {
        for (number, rows) in changed.into_iter().enumerate() {
            for row in rows.into_iter().flatten() {
                self.develop_row(number, row);
            }
        }
    }

    /// Prints a row of a pane: the night, the islands by the light that fell on
    /// them, the light itself, and what is in front of the glass.
    fn develop_row(&mut self, number: usize, row: usize) {
        let (area, pane) = (self.glass.pane(number), &self.panes[number]);
        let first = (area.x - self.glass.area().x) as usize;
        let shades = self.exposure.at_height(self.glass.height(number, row));
        let edge = self.glass.edge(row);
        let night = &self.night.row(row)[first..];
        let (islands, flares) = (pane.islands.row(row), pane.flares.row(row));
        let print = &mut self.print.row_mut(area.y as usize + row)
            [area.x as usize..][..area.w as usize];
        for ((x, print), (line, spill)) in
            print.iter_mut().enumerate().zip(pane.film.row(row))
        {
            let mut pixel = night[x];
            if islands[x] != 0 {
                pixel = over(
                    pixel,
                    by_light(islands[x], shades.on_stone(spill), shades.lamp),
                );
            }
            pixel = lit(lit(pixel, shades.of(line)), flares[x]);
            *print = edge.around(first + x, pixel, *print);
        }
        let row = Rect::new(area.x, area.y + row as i32, area.w, 1);
        for (thing, [x, y]) in &self.in_front {
            let seen = Rect::of(thing).moved(*x, *y).intersection(row);
            self.print.stamp_part(
                thing,
                seen.moved(-x, -y),
                seen.x,
                seen.y,
                Stamp::OVER,
            );
        }
    }
}

/// A pixel of an island by night, and by as much of a coloured light, 0 to 255,
/// as falls on it.
fn by_light(stone: Pixel, light: u32, colour: Pixel) -> Pixel {
    let bright = mix(stone, tinted(stone, colour), LAMPLIGHT);
    let [.., cover] = unpack(stone);
    // An edge that is half there is never brighter than half of white, however
    // much light falls on it.
    let [red, green, blue, _] =
        unpack(lit(scaled(stone, BY_NIGHT), scaled(bright, light)))
            .map(|ink| ink.min(cover));
    pack(red, green, blue, cover)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::art::look::Look;
    use crate::gfx::colour::{BLACK, rgb, rgba};
    use crate::pilot::{Pilot, Skill};
    use crate::save::Plumage;
    use crate::sim::{State, step};
    use crate::view::backdrop::Backdrop;

    /// The profile of the first twenty seconds an expert flies.
    fn a_flight() -> Profile {
        let (mut state, mut pilot, mut profile) =
            (State::new(11), Pilot::new(Skill::Expert, 11), Profile::default());
        for _ in 0..1200 {
            let input = pilot.fly(&state);
            let events = step(&mut state, &input);
            profile.note(&state, &events);
        }
        profile
    }

    fn set_up(flight: &Profile, width: usize) -> Photograph {
        let islands = Islands::load_in(Look::Shown);
        let moon = Backdrop::load().moon(0.0);
        let theme = Theme::of(Plumage::Azure);
        let caption = Caption {
            score: 4_500,
            facts: "ROUND 1".into(),
            honour: String::new(),
            date: "'26 12 25".into(),
        };
        let cover = Surface::filled(width, width * 1364 / 768, BLACK);
        Photograph::of(
            flight.ticks(),
            &Scene { islands: &islands, moon: &moon, theme: &theme },
            cover,
            &caption,
        )
    }

    #[test]
    fn a_flight_exposed_bit_by_bit_is_the_flight_exposed_at_once() {
        let flight = a_flight();
        let (mut slowly, mut at_once) =
            (set_up(&flight, 768), set_up(&flight, 768));
        let dark = at_once.print().clone();
        let mut rings: Vec<[f32; 2]> = (0..=flight.ticks())
            .step_by(7)
            .flat_map(|t| slowly.expose(&flight, t))
            .collect();
        rings.extend(slowly.expose(&flight, flight.ticks()));
        assert_eq!(rings, at_once.expose(&flight, usize::MAX));
        assert!(
            slowly.print() == at_once.print(),
            "the picture does not say how it was exposed"
        );
        assert!(at_once.print() != &dark);
        assert_eq!(
            rings.len(),
            flight.count(Mark::Ring) + flight.count(Mark::Gold)
        );
        assert!(
            !rings.is_empty()
                && rings
                    .iter()
                    .flatten()
                    .all(|share| (0.0..=1.0).contains(share))
        );
    }

    #[test]
    fn a_soft_edge_in_full_light_is_no_brighter_than_it_is_there() {
        for cover in [1, 90, 128, 254, 255] {
            let lit_up = by_light(rgba(0xE0F8FF, cover), 255, rgb(0xFFFFFF));
            assert!(
                unpack(lit_up).iter().all(|ink| *ink <= cover)
                    && unpack(lit_up)[3] == cover,
                "{cover}"
            );
        }
    }

    #[test]
    fn the_mount_has_its_frame_where_the_glass_goes() {
        let (mount, glass) = (mount(768, 1364), Glass::of(768).area());
        let (middle, level) = (glass.x + glass.w / 2, glass.y + glass.h / 2);
        let around = [
            (glass.x - 6, level),
            (glass.right() + 5, level),
            (150, glass.y - 6),
            (middle, glass.bottom() + 5),
        ];
        for (x, y) in around {
            let [red, green, blue, _] =
                unpack(mount.at(x as usize, y as usize));
            assert!(
                red > 180 && green < 90 && blue < 90,
                "no frame at {x}, {y}: {red} {green} {blue}"
            );
        }
        assert!(
            unpack(mount.at(middle as usize, level as usize))[..3]
                .iter()
                .all(|ink| *ink < 8)
        );
    }

    #[test]
    fn light_falls_inside_the_window_and_nowhere_else() {
        let flight = a_flight();
        let mut photograph = set_up(&flight, 650);
        let dark = photograph.print().clone();
        photograph.expose(&flight, flight.ticks());
        let window = photograph.glass.area();
        let mut lit = 0;
        for (y, (row, before)) in
            (0..).zip(photograph.print().rows().zip(dark.rows()))
        {
            for (x, (pixel, before)) in (0..).zip(row.iter().zip(before)) {
                assert!(pixel == before || window.contains(x, y), "({x}, {y})");
                lit += usize::from(pixel != before);
            }
        }
        assert!(lit > 10_000);
    }

    #[test]
    fn the_lamp_is_seen_only_while_there_is_one() {
        let flight = a_flight();
        let mut photograph = set_up(&flight, 768);
        assert!(photograph.lamp().is_none());
        photograph.expose(&flight, 600);
        let (_, [x, y]) = photograph.lamp().expect("the bird is in the air");
        assert!(photograph.glass.area().contains(x, y));
    }
}
