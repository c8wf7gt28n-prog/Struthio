//! What is in the air over the tower, for how long, and where it is seen.
use super::law::AROUND;
use super::lights::{Dust, Flash, Gleam, Ripple};
use super::points::Points;
use super::scraps::Scrap;
use super::shapes::Shapes;
use super::sparks::{Glitter, Spark};
use crate::gfx::{Point, Surface};

/// Everything in the air, in the order it is drawn.
#[derive(Default)]
pub struct Air {
    pub flashes: Flock<Flash>,
    pub ripples: Flock<Ripple>,
    pub dust: Flock<Dust>,
    pub scraps: Flock<Scrap>,
    pub sparks: Flock<Spark>,
    pub glitter: Flock<Glitter>,
    pub gleams: Flock<Gleam>,
    pub points: Flock<Points>,
}

impl Air {
    /// A tick passes, or in slow motion the `pace` of one.
    pub fn tick(&mut self, pace: f32) {
        self.flashes.tick(pace);
        self.ripples.tick(pace);
        self.dust.tick(pace);
        self.scraps.tick(pace);
        self.sparks.tick(pace);
        self.glitter.tick(pace);
        self.gleams.tick(pace);
        self.points.tick(pace);
    }

    /// Draws it all. The wide light of a blow is left out unless it may be
    /// `flashing`.
    pub fn draw(&self, sight: &mut Sight, flashing: bool) {
        if flashing {
            self.flashes.draw(sight);
        }
        self.ripples.draw(sight);
        self.dust.draw(sight);
        self.scraps.draw(sight);
        self.sparks.draw(sight);
        self.glitter.draw(sight);
        self.gleams.draw(sight);
        self.points.draw(sight);
    }
}

/// Something that is in the air for a while.
pub trait Passing {
    /// Draws it as it is at this age, of the `ticks` that it stays.
    fn draw(&self, age: f32, ticks: f32, sight: &mut Sight);
}

/// Everything of one kind that is in the air, the oldest first.
pub struct Flock<T> {
    aloft: Vec<Aloft<T>>,
}

struct Aloft<T> {
    thing: T,
    ticks: f32,
    age: f32,
}

/// No more things of one kind than this are in the air at once.
const MOST: usize = 160;

impl<T> Default for Flock<T> {
    fn default() -> Flock<T> {
        Flock { aloft: Vec::new() }
    }
}

impl<T: Passing> Flock<T> {
    /// One more is in the air, and stays for so many ticks. If that is too
    /// many things, the oldest is gone.
    pub fn add(&mut self, thing: T, ticks: f32) {
        if self.aloft.len() == MOST {
            self.aloft.remove(0);
        }
        self.aloft.push(Aloft { thing, ticks, age: 0.0 });
    }

    fn tick(&mut self, pace: f32) {
        self.aloft.iter_mut().for_each(|one| one.age += pace);
        self.aloft.retain(|one| one.age < one.ticks);
    }

    fn draw(&self, sight: &mut Sight) {
        for Aloft { thing, ticks, age } in &self.aloft {
            thing.draw((age - sight.lag).max(0.0), *ticks, sight);
        }
    }

    /// All of them, each with its age in ticks.
    pub fn iter(&self) -> impl Iterator<Item = (&T, f32)> {
        self.aloft.iter().map(|one| (&one.thing, one.age))
    }
}

/// The part of the tower that is in sight, and the frame it is drawn on.
pub struct Sight<'a> {
    pub frame: &'a mut Surface,
    pub shapes: &'a Shapes,
    /// The row of the frame on which the tower has its height 0, and the first
    /// that is clear of the HUD.
    pub zero: f32,
    pub clear_from: i32,
    /// How far the picture lags behind the last tick, in ticks.
    pub lag: f32,
}

impl Sight<'_> {
    /// Where on the frame a thing shows that stands at a place of the tower and
    /// reaches so far each way from it: nowhere if it is out of sight, and
    /// twice if it lies on the seam where the world closes.
    pub fn spots(
        &self,
        [x, y]: Point,
        reach: f32,
    ) -> impl Iterator<Item = Point> + use<> {
        let (x, y) = (x.rem_euclid(AROUND), y + self.zero);
        let rows = self.frame.height() as f32;
        let in_sight =
            move |at: f32, last: f32| -reach < at && at < last + reach;
        [x - AROUND, x, x + AROUND]
            .into_iter()
            .filter(move |x| in_sight(*x, AROUND) && in_sight(y, rows))
            .map(move |x| [x, y])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Leaf;

    impl Passing for Leaf {
        fn draw(&self, _: f32, _: f32, _: &mut Sight) {}
    }

    #[test]
    fn a_flock_loses_its_old_and_when_it_is_too_large_its_oldest() {
        let mut flock = Flock::default();
        flock.add(Leaf, 10.0);
        (0..9).for_each(|_| flock.tick(1.0));
        assert_eq!(flock.iter().count(), 1);
        flock.add(Leaf, 10.0);
        flock.tick(1.0);
        assert_eq!(flock.iter().count(), 1, "the older of the two is gone");
        (0..2 * MOST).for_each(|_| flock.add(Leaf, 10.0));
        assert_eq!(flock.iter().count(), MOST);
    }

    #[test]
    fn a_thing_on_the_seam_shows_at_both_edges_and_one_out_of_sight_nowhere() {
        let (mut frame, shapes) = (Surface::new(768, 400), Shapes::draw());
        let sight = Sight {
            frame: &mut frame,
            shapes: &shapes,
            zero: -1000.0,
            clear_from: 0,
            lag: 0.0,
        };
        let spots = |at: Point| sight.spots(at, 20.0).collect::<Vec<_>>();
        assert_eq!(spots([400.0, 1050.0]), [[400.0, 50.0]]);
        assert_eq!(spots([5.0, 1050.0]), [[5.0, 50.0], [773.0, 50.0]]);
        assert_eq!(spots([-5.0, 1050.0]), [[-5.0, 50.0], [763.0, 50.0]]);
        assert_eq!(spots([400.0, 1010.0 + 420.0]), Vec::<Point>::new());
        assert_eq!(spots([400.0, 970.0]), Vec::<Point>::new());
    }
}
