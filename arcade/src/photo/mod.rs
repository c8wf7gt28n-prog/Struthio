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
mod exposure;
mod film;
mod glass;
mod lens;
mod mount;
mod night;
mod pane;
mod soft;
mod trail;

use crate::art::islands::Islands;
use crate::flight::{Mark, Profile};
use crate::gfx::{Point, Rect, Stamp, Surface};
use crate::sim::tower::GOLD_RING;
use crate::ui::theme::Theme;
use exposure::Exposure;
use glass::{Glass, PANES};
use lens::Lens;
use pane::Pane;
use std::array::from_fn;
use std::mem;

pub use caption::Caption;
pub use mount::mount;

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
    lens: Lens,
    exposure: Exposure,
    night: Surface,
    panes: [Pane; PANES],
    /// What is in front of the glass, and where: the tip of the star that hangs
    /// over it, and the date.
    in_front: [(Surface, (i32, i32)); 2],
    /// The box, and in its window as much as has been exposed.
    print: Surface,
    /// Where the lamp is in the world.
    lamp: Option<Point>,
    /// The ticks of the flight that are on the film.
    ticks: usize,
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
        let in_front =
            [mount::tip_of_the_star(&cover, &glass), caption.date_on(&glass)];
        caption.print_on(&mut cover, glass.scale);
        mount::draw_leads(&mut cover, &glass);
        let mut photograph = Photograph {
            lens: Lens::new(glass.scale, scene.theme),
            exposure: Exposure::of(ticks, scene.theme),
            night: night::photographed(&glass, scene.moon, ticks),
            panes: from_fn(|number| {
                let islands = glass.islands_behind(number, scene.islands);
                Pane::new(islands, glass.scale)
            }),
            in_front,
            print: cover,
            lamp: None,
            ticks: 0,
            glass,
        };
        photograph.develop();
        photograph
    }

    /// Exposes it to more of the flight, up to `tick`. Answers where the rings
    /// are that came into the picture: how far across it, and how high in the
    /// tower, 0 to 1.
    pub fn expose(&mut self, flight: &Profile, tick: usize) -> Vec<[f32; 2]> {
        let more = self.ticks..tick.clamp(self.ticks, flight.ticks());
        self.ticks = more.end;
        for &bird in &flight.path()[more.clone()] {
            let lamp = self.lamp.get_or_insert(bird);
            let places = trail::follow(lamp, bird);
            for (pane, at) in places.filter_map(|place| self.glass.seen(place))
            {
                self.panes[pane].catch(at);
            }
        }
        let rings = flight
            .marks_in(more)
            .filter_map(|(bird, mark)| self.burn(bird, mark))
            .collect();
        self.develop();
        rings
    }

    /// Burns a mark of the flight into the picture, and answers where it is if
    /// it is a ring. The gold one burns where it hangs, before the moon.
    fn burn(&mut self, bird: Point, mark: Mark) -> Option<[f32; 2]> {
        let place = match mark {
            Mark::Gold => GOLD_RING.map(|side| side as f32),
            Mark::Ring | Mark::Fall => bird,
        };
        let (pane, at) = self.glass.seen(place)?;
        self.panes[pane].burn(at, mark, &self.lens);
        let across = (self.glass.panes[pane].x as f32 + at[0])
            / self.print.width() as f32;
        let height = self.glass.height(pane, at[1] as usize);
        (mark != Mark::Fall).then_some([across, height])
    }

    /// Prints every row anew on which light has fallen, and over them what is in
    /// front of the glass.
    fn develop(&mut self) {
        for (number, pane) in self.panes.iter_mut().enumerate() {
            let Rect { x, y, w, .. } = self.glass.panes[number];
            let first = (x - self.glass.area.x) as usize;
            let rows = mem::take(&mut pane.fresh);
            for row in rows.clone() {
                let height = self.glass.height(number, row);
                let night = &self.night.row(row)[first..];
                let seen = pane.seen(row, height, night, &self.exposure);
                let print =
                    &mut self.print.row_mut(y as usize + row)[x as usize..];
                for ((column, print), pixel) in (first..).zip(print).zip(seen) {
                    *print =
                        mount::framed(&self.glass, column, row, pixel, *print);
                }
            }
            let printed =
                Rect::new(x, y + rows.start as i32, w, rows.len() as i32);
            for (thing, at) in &self.in_front {
                self.print.stamp_within(thing, *at, Stamp::OVER, printed);
            }
        }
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
    pub fn lamp(&self) -> Option<(&Surface, (i32, i32))> {
        let (number, [x, y]) = self.glass.seen(self.lamp?)?;
        let pane = self.glass.panes[number];
        Some((&self.lens.lamp, (pane.x + x as i32, pane.y + y as i32)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;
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
        let islands = Islands::load();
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
    fn light_falls_inside_the_window_and_nowhere_else() {
        let flight = a_flight();
        let mut photograph = set_up(&flight, 650);
        let dark = photograph.print().clone();
        photograph.expose(&flight, flight.ticks());
        let window = photograph.glass.area;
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
        let (_, (x, y)) = photograph.lamp().expect("the bird is in the air");
        assert!(photograph.glass.area.contains(x, y));
    }
}
