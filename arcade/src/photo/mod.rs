//! The flight photograph: a whole run in one picture, taken with the shutter
//! open from its first beat to its last.
//!
//! It is the box the game came in, and in the window of the box, where the
//! painting was, is the night of the run. The tower stands there whole, from
//! its floor to the moon, in three panes: the foot of the climb on the left,
//! the summit on the right. The bird is gone, as moving things are from a
//! long exposure. What is left of it is the light of its lamp: a line
//! wherever it flew, and a glow on every island it passed. The rings it took
//! still burn where they hung, and behind the tower the stars have turned
//! about the pole, the further the longer the run.
//!
//! A photograph is set up once ([`Photograph::of`]) and exposed a stretch of
//! the flight at a time ([`Photograph::expose`]), so that whoever watches sees
//! the light climb. [`Photograph::print`] is the picture so far.
mod caption;
mod film;
mod glass;
mod lens;
mod night;

use crate::art::islands::Islands;
use crate::flight::{Mark, Profile};
use crate::gfx::colour::{lit, mix, over, scaled, tinted};
use crate::gfx::surface::unpack;
use crate::gfx::{Pixel, Stamp, Surface};
use crate::sim::tower::GOLD_RING;
use crate::ui::theme::Theme;
use film::{Exposure, Film};
use glass::{Glass, PANES};
use lens::Lens;
use std::ops::Range;

pub use caption::Caption;

/// How much of an island is seen by the light of the night alone, of 255.
const BY_NIGHT: u32 = 84;
/// How much of the lamp's own colour is in the light it throws on an island, of 255.
const LAMPLIGHT: u32 = 96;
/// How far the lamp follows the bird in a tick. It hangs from the saddle, so its path is rounder than the bird's.
const SWING: f32 = 0.34;

/// What stands before the camera, whoever flies, and the colours of the one who does.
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
    /// What is in front of the glass, and where: the tip of the star that hangs over it, and the date.
    in_front: [(Surface, [i32; 2]); 2],
    /// The box, and in its window as much as has been exposed.
    print: Surface,
    /// Where the lamp is in the world.
    lamp: Option<[f32; 2]>,
    /// The ticks and the marks of the flight that are on the film.
    ticks: usize,
    marks: usize,
}

/// One third of the tower.
struct Pane {
    islands: Surface,
    film: Film,
    /// The rings and the falls.
    flares: Surface,
}

impl Photograph {
    /// Sets up the camera for a flight of `ticks`, of which nothing is on the film yet. The print will be
    /// as large as `cover`, the front of the box.
    pub fn of(ticks: usize, scene: &Scene, mut cover: Surface, caption: &Caption) -> Photograph {
        let glass = Glass::of(cover.width());
        let panes = std::array::from_fn(|number| {
            let (columns, rows) = (glass.pane(number).w as usize, glass.pane(number).h as usize);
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
            lens: Lens::new(glass.scale()),
            night: night::photographed(&glass, scene.moon, ticks),
            panes,
            in_front,
            print: cover,
            lamp: None,
            ticks: 0,
            marks: 0,
            glass,
        };
        photograph.develop([0; PANES].map(|top| Some(top..photograph.glass.area().h as usize)));
        photograph
    }

    /// The picture as far as it is exposed.
    pub fn print(&self) -> &Surface {
        &self.print
    }

    /// Exposes it to more of the flight, up to `tick`.
    pub fn expose(&mut self, flight: &Profile, tick: usize) {
        let mut fallen_on: [Option<Range<usize>>; PANES] = std::array::from_fn(|_| None);
        let mut note = |pane: usize, rows: Range<usize>| {
            let already = fallen_on[pane].take().unwrap_or(rows.clone());
            fallen_on[pane] = Some(already.start.min(rows.start)..already.end.max(rows.end));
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
        for (bird, mark) in flight.marks_until(until).skip(self.marks) {
            self.marks += 1;
            let place = if mark == Mark::Gold { GOLD_RING.map(|side| side as f32) } else { bird };
            if let Some((pane, at)) = self.glass.seen(place) {
                note(pane, self.lens.flare(&mut self.panes[pane].flares, at, mark));
            }
        }
        self.ticks = until;
        self.develop(fallen_on);
    }

    /// Prints the rows of each pane on which something has changed.
    fn develop(&mut self, changed: [Option<Range<usize>>; PANES]) {
        for (number, rows) in changed.into_iter().enumerate() {
            for row in rows.into_iter().flatten() {
                self.develop_row(number, row);
            }
        }
        for (thing, [x, y]) in &self.in_front {
            self.print.stamp(thing, *x, *y, Stamp::OVER);
        }
    }

    /// Prints a row of a pane: the night, the islands by the light that fell on them, and the light itself.
    fn develop_row(&mut self, number: usize, row: usize) {
        let (area, pane) = (self.glass.pane(number), &self.panes[number]);
        let first = (area.x - self.glass.area().x) as usize;
        let shades = self.exposure.at_height(self.glass.height(number, row));
        let edge = self.glass.edge(row);
        let night = &self.night.row(row)[first..];
        let (islands, flares) = (pane.islands.row(row), pane.flares.row(row));
        let print = &mut self.print.row_mut(area.y as usize + row)[area.x as usize..][..area.w as usize];
        for ((x, print), (line, spill)) in print.iter_mut().enumerate().zip(pane.film.row(row)) {
            let mut pixel = night[x];
            if islands[x] != 0 {
                pixel = over(pixel, by_light(islands[x], shades.on_stone(spill), shades.lamp));
            }
            pixel = lit(lit(pixel, shades.of(line)), flares[x]);
            *print = edge.around(first + x, pixel, *print);
        }
    }
}

/// A pixel of an island by night, and by as much of a coloured light, 0 to 255, as falls on it.
fn by_light(stone: Pixel, light: u32, colour: Pixel) -> Pixel {
    let bright = mix(stone, tinted(stone, colour), LAMPLIGHT);
    let [.., alpha] = unpack(stone);
    lit(scaled(stone, BY_NIGHT), scaled(bright, light)) & 0x00FF_FFFF | (alpha as u32) << 24
}
