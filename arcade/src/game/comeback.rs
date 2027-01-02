//! A saved run on its way back. A save holds one moment of a run, and beside it
//! the flight that led there. That is flown again from its first tick, a little
//! at a time while the title is up. If it leads to the very moment that was
//! saved, the run goes on as if it had never been left: its climb and its
//! photograph are whole, its ghost is beside it, and it may yet become the best
//! flight there is.
use super::run::Run;
use super::seeds::Tower;
use crate::flight::{Flight, Verification};
use crate::sim::{Input, State};

pub struct Comeback {
    saved: State,
    way: Option<Way>,
    /// The run as far as it has been flown again.
    run: Option<Run>,
}

/// The way to a saved run: where it began, and what the wings did since. What
/// has been flown again is gone from it.
struct Way {
    seed: u32,
    tower: Tower,
    inputs: std::vec::IntoIter<Input>,
}

impl Comeback {
    /// The way back to `saved`, up a `tower`, by the `flight` that was saved
    /// with it. Without one, as when the old game saved the run, nothing is
    /// known but the save.
    pub fn to(
        saved: &State,
        tower: Tower,
        flight: Option<&Verification>,
    ) -> Comeback {
        // The flight may be a little longer than the run: it is saved first.
        let ticks = usize::try_from(saved.tick).unwrap_or(0);
        let way = flight.map(|flight| Way {
            seed: flight.seed(),
            tower,
            inputs: flight.inputs().take(ticks).collect::<Vec<_>>().into_iter(),
        });
        Comeback { saved: saved.clone(), way, run: None }
    }

    /// How many ticks of the way are still to fly.
    pub fn ticks_left(&self) -> usize {
        self.way.as_ref().map_or(0, |way| way.inputs.len())
    }

    /// Flies up to `ticks` more ticks of the way, with the ghost of the `best`
    /// flight beside the run.
    pub fn fly(&mut self, ticks: usize, best: Option<&Flight>) {
        let Some(Way { seed, tower, inputs }) = &mut self.way else { return };
        let run = self
            .run
            .get_or_insert_with(|| Run::new(*seed, tower.clone(), best));
        inputs.take(ticks).for_each(|input| drop(run.fly(&input)));
    }

    /// Flies the rest of the way and hands over the run, ready to go on.
    pub fn land(mut self, best: Option<&Flight>) -> Run {
        self.fly(usize::MAX, best);
        self.run
            .filter(|run| run.state == self.saved)
            .unwrap_or_else(|| Run::continued(self.saved))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::flight;
    use crate::game::run::Standing;
    use crate::pilot::{Pilot, Skill};

    /// A run flown by an expert.
    fn flown(seed: u32, best: Option<&Flight>, ticks: usize) -> Run {
        let (mut run, mut pilot) = (
            Run::new(seed, Tower::Fresh, best),
            Pilot::new(Skill::Expert, seed),
        );
        for _ in 0..ticks {
            let input = pilot.fly(&run.state);
            run.fly(&input);
        }
        run
    }

    /// The flight of a run as it comes back from storage.
    fn stored(run: &Run) -> Verification {
        flight::read(
            &run.flight().expect("it was flown from the start").to_text(),
        )
        .expect("it is undamaged")
    }

    #[test]
    fn a_run_comes_back_whole_with_its_ghost_where_it_was() {
        let best =
            flown(5, None, 4000).flight().expect("it was flown from the start");
        let left = flown(9, Some(&best), 3000);
        let mut comeback =
            Comeback::to(&left.state, Tower::Fresh, Some(&stored(&left)));
        (0..4).for_each(|_| comeback.fly(500, Some(&best)));
        assert_eq!(comeback.ticks_left(), 1000);
        let back = comeback.land(Some(&best));
        assert_eq!(
            (back.standing, &back.state),
            (Standing::Ranked, &left.state)
        );
        assert_eq!(back.flight(), left.flight());
        assert_eq!(back.profile.path(), left.profile.path());
        assert!(back.ghost().is_some());
        assert_eq!(back.ghost(), left.ghost());
        assert!(back.last_flight().is_some());
    }

    #[test]
    fn a_flight_that_was_saved_later_than_the_run_leads_to_it_all_the_same() {
        let (saved, later) = (flown(9, None, 1200), flown(9, None, 1500));
        let christmas = Tower::Daily("2026-12-25".into());
        let way = Some(&stored(&later));
        let back =
            Comeback::to(&saved.state, christmas.clone(), way).land(None);
        assert_eq!(
            (back.standing, back.profile.ticks()),
            (Standing::Ranked, 1200)
        );
        assert_eq!(back.tower, christmas);
        assert_eq!(back.state, saved.state);
    }

    #[test]
    fn a_flight_that_leads_elsewhere_is_forgotten_and_the_run_goes_on_from_its_save()
     {
        let saved = flown(9, None, 1500);
        let wrong =
            [flown(9, None, 1200), flown(8, None, 1500), flown(9, None, 0)]
                .map(|run| Some(stored(&run)));
        for flight in wrong.iter().chain([&None]) {
            let back =
                Comeback::to(&saved.state, Tower::Fresh, flight.as_ref())
                    .land(None);
            assert_eq!(
                (back.standing, &back.state),
                (Standing::Continued, &saved.state)
            );
            assert!(back.flight().is_none() && back.profile.ticks() == 0);
        }
    }

    #[test]
    fn a_run_saved_before_its_first_tick_comes_back_too() {
        let saved = flown(3, None, 0);
        let back =
            Comeback::to(&saved.state, Tower::Fresh, Some(&stored(&saved)))
                .land(None);
        assert_eq!(
            (back.standing, back.state),
            (Standing::Ranked, saved.state)
        );
    }
}
