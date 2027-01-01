//! The air over the tower, and the one law that everything thrown into it
//! obeys: it flies off, the air slows it down, and in the end it falls as fast
//! as the air lets it. So where a thing is depends on nothing but how it was
//! thrown and how long ago.
use super::scraps::Shapes;
use crate::gfx::{Point, Rect, Surface};

/// The world is this many frame pixels round.
const AROUND: f32 = 768.0;
/// No more things of one kind than this are in the air at once.
const MOST: usize = 160;

/// How the air takes a thing.
#[derive(Clone, Copy, Debug)]
pub struct Drift {
    /// The share of its speed that the air takes from it in a tick.
    pub drag: f32,
    /// How fast it falls in the end, in frame pixels a tick. What is lighter
    /// than air rises: less than nothing.
    pub fall: f32,
}

/// From where a thing was thrown, how fast in frame pixels a tick, and how the
/// air takes it.
#[derive(Clone, Copy, Debug)]
pub struct Throw {
    pub from: Point,
    pub speed: Point,
    pub drift: Drift,
}

impl Throw {
    /// Where the thing is so many ticks after it was thrown.
    pub fn at(&self, age: f32) -> Point {
        let Drift { drag, fall } = self.drift;
        let flown = (1.0 - (-drag * age).exp()) / drag;
        [
            self.from[0] + self.speed[0] * flown,
            self.from[1] + self.speed[1] * flown + fall * (age - flown),
        ]
    }
}

/// How far it is from one place to another, across and down, the short way
/// round the world.
pub fn way(from: Point, to: Point) -> Point {
    let across = to[0] - from[0] + AROUND / 2.0;
    [across.rem_euclid(AROUND) - AROUND / 2.0, to[1] - from[1]]
}

/// Something that is in the air for a while.
pub trait Passing {
    /// How many ticks it is there.
    fn ticks(&self) -> f32;

    /// Draws it as it is at this age.
    fn draw(&self, age: f32, sight: &mut Sight);
}

/// Everything of one kind that is in the air, the oldest first, each with its
/// age.
pub struct Flock<T> {
    aloft: Vec<(T, f32)>,
}

impl<T> Default for Flock<T> {
    fn default() -> Flock<T> {
        Flock { aloft: Vec::new() }
    }
}

impl<T: Passing> Flock<T> {
    /// One more is in the air. If that is too many, the oldest is gone.
    pub fn add(&mut self, thing: T) {
        if self.aloft.len() == MOST {
            self.aloft.remove(0);
        }
        self.aloft.push((thing, 0.0));
    }

    /// A tick passes, or in slow motion the `pace` of one.
    pub fn tick(&mut self, pace: f32) {
        self.aloft.retain_mut(|(thing, age)| {
            *age += pace;
            *age < thing.ticks()
        });
    }

    pub fn draw(&self, sight: &mut Sight) {
        self.aloft.iter().for_each(|(thing, age)| {
            thing.draw((age - sight.since).max(0.0), sight)
        });
    }

    /// All of them, each with its age in ticks.
    pub fn iter(&self) -> impl Iterator<Item = (&T, f32)> + Clone {
        self.aloft.iter().map(|(thing, age)| (thing, *age))
    }
}

/// The part of the tower that is in sight, and the frame it is drawn on.
pub struct Sight<'a> {
    pub frame: &'a mut Surface,
    pub shapes: &'a Shapes,
    /// What the tower fills of the frame, and the first row of it that is clear
    /// of the HUD.
    pub field: Rect,
    pub clear_from: i32,
    /// The row of the tower at the top of the field, in frame pixels below its
    /// height 0.
    pub top: f32,
    /// How much of the last tick is still to come at the moment that is drawn.
    pub since: f32,
}

impl Sight<'_> {
    /// Where on the frame a thing shows that stands at a place of the tower and
    /// reaches so far each way from it: nowhere if it is out of sight, and
    /// twice if it lies on the seam where the world closes.
    pub fn spots(
        &self,
        at: Point,
        reach: f32,
    ) -> impl Iterator<Item = Point> + use<> {
        let (across, down) = (at[0].rem_euclid(AROUND), at[1] - self.top);
        let in_sight = -reach < down && down < self.field.h as f32 + reach;
        let corner = [self.field.x as f32, self.field.y as f32];
        [across - AROUND, across, across + AROUND]
            .into_iter()
            .filter(move |across| {
                in_sight && -reach < *across && *across < AROUND + reach
            })
            .map(move |across| [corner[0] + across, corner[1] + down])
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Leaf;

    impl Passing for Leaf {
        fn ticks(&self) -> f32 {
            10.0
        }

        fn draw(&self, _: f32, _: &mut Sight) {}
    }

    #[test]
    fn what_is_thrown_flies_off_slows_down_and_falls_as_fast_as_the_air_lets_it()
     {
        let throw = Throw {
            from: [100.0, 200.0],
            speed: [6.0, -8.0],
            drift: Drift { drag: 0.1, fall: 1.5 },
        };
        assert_eq!(throw.at(0.0), [100.0, 200.0]);
        let step = |age: f32| {
            [0, 1].map(|axis| throw.at(age + 1.0)[axis] - throw.at(age)[axis])
        };
        assert!(
            step(0.0)[0] > 5.0 && step(0.0)[1] < -6.0,
            "at first it goes where it was thrown"
        );
        assert!(step(100.0)[0] < 0.01, "in the end it goes nowhere");
        assert!((step(100.0)[1] - 1.5).abs() < 0.01, "but down");
    }

    #[test]
    fn the_way_between_two_places_is_the_short_one() {
        assert_eq!(way([700.0, 10.0], [60.0, 30.0]), [128.0, 20.0]);
        assert_eq!(way([60.0, 30.0], [700.0, 10.0]), [-128.0, -20.0]);
        assert_eq!(way([100.0, 0.0], [400.0, 0.0]), [300.0, 0.0]);
    }

    #[test]
    fn a_flock_loses_its_old_and_when_it_is_too_large_its_oldest() {
        let mut flock = Flock::default();
        flock.add(Leaf);
        (0..9).for_each(|_| flock.tick(1.0));
        assert_eq!(flock.iter().count(), 1);
        flock.add(Leaf);
        flock.tick(1.0);
        assert_eq!(flock.iter().count(), 1, "the older of the two is gone");
        (0..2 * MOST).for_each(|_| flock.add(Leaf));
        assert_eq!(flock.iter().count(), MOST);
    }

    #[test]
    fn a_thing_on_the_seam_shows_at_both_edges_and_one_out_of_sight_nowhere() {
        let (mut frame, shapes) = (Surface::new(1, 1), Shapes::draw());
        let field = Rect::new(0, 100, 768, 400);
        let sight = Sight {
            frame: &mut frame,
            shapes: &shapes,
            field,
            clear_from: 100,
            top: 1000.0,
            since: 0.0,
        };
        let spots = |at: Point| sight.spots(at, 20.0).collect::<Vec<_>>();
        assert_eq!(spots([400.0, 1050.0]), [[400.0, 150.0]]);
        assert_eq!(spots([5.0, 1050.0]), [[5.0, 150.0], [773.0, 150.0]]);
        assert_eq!(spots([-5.0, 1050.0]), [[-5.0, 150.0], [763.0, 150.0]]);
        assert_eq!(spots([400.0, 1010.0 + 420.0]), Vec::<Point>::new());
        assert_eq!(spots([400.0, 970.0]), Vec::<Point>::new());
    }
}
