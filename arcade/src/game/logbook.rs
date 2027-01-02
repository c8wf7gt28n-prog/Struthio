//! The flights the cabinet knows of: the best up each tower, whose ghosts fly
//! beside new runs, and what an earlier visit left. Nothing that was stored is
//! trusted before it has been flown again: first the best flight, then the run
//! that waits to be continued, which wants the ghost of that flight beside it.
//! The title leaves time enough for it.
use super::cabinet::Cabinet;
use super::comeback::Comeback;
use super::run::Run;
use super::seeds::{Tower, daily};
use crate::flight::{self, Flight, Proof, Verification};
use crate::save::Memory;

/// Ticks of a stored flight that are flown again in one while the title is up,
/// which has to stay smooth.
pub const TICKS_AT_LEISURE: usize = 600;
/// The same while the player waits for it, and has only that to look at.
pub const TICKS_IN_HASTE: usize = 5000;
/// A tick of a run is work for two of a flight: its ghost flies too.
const WORK_OF_A_RUN: usize = 2;

/// What of an earlier visit a player may have to wait for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Awaited {
    /// The ghost of the best flight, for a new run.
    Ghost,
    /// The run that was left.
    Run,
}

#[derive(Default)]
pub struct Logbook {
    best: Option<Flight>,
    /// The best flight up the tower of this day.
    best_daily: Option<(String, Flight)>,
    /// The stored best flight, until it has been flown again.
    unproven: Option<Verification>,
    /// The run that an earlier visit left.
    comeback: Option<Comeback>,
}

impl Logbook {
    /// The book as an earlier visit left it.
    pub fn open(cabinet: &Cabinet) -> Logbook {
        let memory = &cabinet.memory;
        let read = |text: Option<&str>| flight::read(text?).ok();
        let comeback = memory.run_to_continue().map(|saved| {
            let flight = read(memory.flight_so_far());
            let today = &cabinet.seeds.today;
            let tower = match &flight {
                Some(flight) if flight.seed() == daily(today) => {
                    Tower::Daily(today.clone())
                }
                _ => Tower::Fresh,
            };
            Comeback::to(saved, tower, flight.as_ref())
        });
        Logbook {
            unproven: read(memory.best_flight()),
            comeback,
            ..Logbook::default()
        }
    }

    /// How much is still to be flown again before that is there.
    pub fn work_left(&self, awaited: Awaited) -> usize {
        let proof = self.unproven.as_ref().map_or(0, Verification::ticks_left);
        let way = match (awaited, &self.comeback) {
            (Awaited::Run, Some(comeback)) => comeback.ticks_left(),
            _ => 0,
        };
        proof + way * WORK_OF_A_RUN
    }

    /// Flies so many more `ticks` of what was stored.
    pub fn read_on(&mut self, ticks: usize) {
        if let Some(unproven) = self.unproven.take() {
            match unproven.fly(ticks) {
                Proof::Pending(rest) => self.unproven = Some(rest),
                Proof::Trusted(flight) => self.best = Some(flight),
                Proof::Refused => {}
            }
        } else if let Some(comeback) = &mut self.comeback {
            comeback.fly(ticks / WORK_OF_A_RUN, self.best.as_ref());
        }
    }

    /// The best flight up a tower: up any, or up that of a day.
    pub fn best(&self, tower: &Tower) -> Option<&Flight> {
        match tower {
            Tower::Fresh => self.best.as_ref(),
            Tower::Daily(day) => {
                let (its_day, flight) = self.best_daily.as_ref()?;
                (its_day == day).then_some(flight)
            }
        }
    }

    /// The run that an earlier visit left, ready to go on.
    pub fn take_up(&mut self) -> Option<Run> {
        self.comeback.take().map(|comeback| comeback.land(self.best.as_ref()))
    }

    /// Enters the flight of a run that is over. One that beats the best of its
    /// tower takes its place.
    pub fn enter(&mut self, run: &Run, memory: &mut Memory) {
        let Some(flight) = run.flight() else { return };
        if !flight.beats(self.best(&run.tower)) {
            return;
        }
        match &run.tower {
            Tower::Fresh => {
                memory.keep_best_flight(&flight.to_text());
                self.best = Some(flight);
            }
            Tower::Daily(day) => {
                self.best_daily = Some((day.clone(), flight));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::run::Standing;
    use crate::host::Signal;
    use crate::pilot::{Pilot, Skill};

    const CHRISTMAS: &str = "2026-12-25";
    const BOXING_DAY: &str = "2026-12-26";

    fn on(day: &str) -> Tower {
        Tower::Daily(day.into())
    }

    /// A run flown by an expert for so many ticks.
    fn flown(seed: u32, tower: Tower, ticks: usize) -> Run {
        let (mut run, mut pilot) =
            (Run::new(seed, tower, None), Pilot::new(Skill::Expert, seed));
        for _ in 0..ticks {
            let input = pilot.fly(&run.state);
            run.fly(&input);
        }
        run
    }

    /// A cabinet on Christmas Day whose memory holds a run that was left and a
    /// best flight.
    fn cabinet_after(left: &Run, best: &Run) -> Cabinet {
        let text = |run: &Run| {
            run.flight().expect("it was flown from its start").to_text()
        };
        let mut cabinet = Cabinet::new();
        cabinet.hear(&Signal::Flag {
            name: "date".into(),
            value: CHRISTMAS.into(),
        });
        cabinet.memory.keep_best_flight(&text(best));
        cabinet.memory.save_run(&left.state, Some(&text(left)));
        cabinet
    }

    #[test]
    fn what_was_left_is_there_after_as_much_work_as_was_announced() {
        let (left, best) =
            (flown(9, Tower::Fresh, 2300), flown(5, Tower::Fresh, 4100));
        let mut logbook = Logbook::open(&cabinet_after(&left, &best));
        assert_eq!(
            [Awaited::Ghost, Awaited::Run]
                .map(|awaited| logbook.work_left(awaited)),
            [4100, 4100 + 2 * 2300]
        );
        assert!(
            logbook.best(&Tower::Fresh).is_none(),
            "nothing is trusted yet"
        );
        while logbook.work_left(Awaited::Ghost) > 0 {
            logbook.read_on(TICKS_AT_LEISURE);
        }
        assert_eq!(logbook.work_left(Awaited::Run), 2 * 2300);
        assert_eq!(logbook.best(&Tower::Fresh), best.flight().as_ref());
        while logbook.work_left(Awaited::Run) > 0 {
            logbook.read_on(TICKS_IN_HASTE);
        }
        let back = logbook.take_up().expect("the run that was left");
        assert_eq!(
            (back.standing, &back.tower, &back.state),
            (Standing::Ranked, &Tower::Fresh, &left.state)
        );
        assert!(back.ghost().is_some(), "the best flight goes with it");
        assert!(logbook.take_up().is_none());
    }

    #[test]
    fn a_daily_run_stays_one_on_its_day() {
        let best = flown(5, Tower::Fresh, 100);
        let left = flown(daily(CHRISTMAS), on(CHRISTMAS), 700);
        let mut cabinet = cabinet_after(&left, &best);
        let tower = |cabinet: &Cabinet| {
            Logbook::open(cabinet).take_up().map(|run| run.tower)
        };
        assert_eq!(tower(&cabinet), Some(on(CHRISTMAS)));
        cabinet.hear(&Signal::Flag {
            name: "date".into(),
            value: BOXING_DAY.into(),
        });
        assert_eq!(
            tower(&cabinet),
            Some(Tower::Fresh),
            "today's tower is another"
        );
    }

    #[test]
    fn only_a_better_flight_takes_the_place_of_the_best_up_its_tower() {
        let (short, long) =
            (flown(9, Tower::Fresh, 2000), flown(9, Tower::Fresh, 6000));
        assert!(long.state.score > short.state.score && short.state.score > 0);
        let (mut logbook, mut memory) = (Logbook::default(), Memory::default());
        for (run, best) in [(&short, &short), (&long, &long), (&short, &long)] {
            logbook.enter(run, &mut memory);
            assert_eq!(logbook.best(&Tower::Fresh), best.flight().as_ref());
            assert_eq!(
                memory.best_flight(),
                best.flight().map(|flight| flight.to_text()).as_deref()
            );
        }
    }

    #[test]
    fn the_best_flight_up_a_daily_tower_flies_beside_no_run_up_another() {
        let (mut logbook, mut memory) = (Logbook::default(), Memory::default());
        let better = flown(9, Tower::Fresh, 6000);
        logbook.enter(&better, &mut memory);
        for day in [CHRISTMAS, BOXING_DAY] {
            assert_eq!(logbook.best(&on(day)), None);
            let run = flown(daily(day), on(day), 2000);
            logbook.enter(&run, &mut memory);
            assert_eq!(logbook.best(&on(day)), run.flight().as_ref());
        }
        assert_eq!(logbook.best(&Tower::Fresh), better.flight().as_ref());
    }
}
