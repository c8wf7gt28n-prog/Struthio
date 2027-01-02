//! A run on the cabinet: how it begins, what a tick of it does, and how it
//! ends.
use super::{Arcade, CURTAIN_SHUT};
use crate::audio::Moment;
use crate::game::cabinet::Cabinet;
use crate::game::cards::Ending;
use crate::game::logbook::{Awaited, TICKS_IN_HASTE};
use crate::game::run::{Run, Standing};
use crate::game::screen::Screen;
use crate::game::seeds::{Tower, daily};
use crate::input::{Bird, Move};
use crate::save::Entry;
use crate::sim::Input;
use crate::sim::event::Event;

/// When the last bird has fallen its feathers settle for this many ticks, at
/// this pace, before the card comes.
const SETTLING_TICKS: u32 = 48;
const SETTLING_PACE: f64 = 0.4;

impl Arcade {
    /// The player is to have a run: at once if all that an earlier visit left
    /// has been flown again by now, which it mostly has.
    pub(super) fn wait_for(&mut self, awaited: Awaited, cabinet: &mut Cabinet) {
        let work = self.logbook.work_left();
        if work > 0 {
            self.waited_for = (awaited, work);
            return self.go(Screen::Waiting, Moment::Accept, cabinet);
        }
        match awaited {
            Awaited::New(tower) => self.begin_on(tower, cabinet),
            Awaited::Left => self.come_back(cabinet),
        }
    }

    /// The player waits, while the logbook reads on in haste.
    pub(super) fn wait(&mut self, cabinet: &mut Cabinet) {
        self.logbook.read_on(TICKS_IN_HASTE);
        if self.logbook.work_left() == 0 {
            let (awaited, _) = self.waited_for.clone();
            self.wait_for(awaited, cabinet);
        }
    }

    /// A new run up a tower, beside the ghost of the best flight there. The one
    /// that was left is given up for it.
    fn begin_on(&mut self, tower: Tower, cabinet: &mut Cabinet) {
        if let Some(left) = self.logbook.take_up() {
            self.run = left;
            self.record_run(cabinet);
        }
        let seed = match &tower {
            Tower::Fresh => cabinet.seeds.fresh(),
            Tower::Daily(day) => daily(day),
        };
        let best = self.logbook.best(&tower);
        self.put_on(Run::new(seed, tower, best), cabinet);
        if cabinet.at_desk() {
            return self.open(Screen::Ready, cabinet);
        }
        self.go(Screen::Flying, Moment::RunStart, cabinet);
    }

    /// The run that was left is taken up. It waits, as a paused one does, for
    /// thumbs that have yet to find the wings.
    fn come_back(&mut self, cabinet: &mut Cabinet) {
        let Some(run) = self.logbook.take_up() else {
            return self.begin_on(Tower::Fresh, cabinet);
        };
        self.put_on(run, cabinet);
        self.show.take_up(&self.run.state);
        self.go(Screen::Paused, Moment::Pause, cabinet);
    }

    /// Puts a run on the cabinet, behind the curtain.
    fn put_on(&mut self, run: Run, cabinet: &mut Cabinet) {
        self.run = run;
        self.last_flight = None;
        self.ending = Ending::Plain;
        self.settled = 0;
        self.show.begin(&self.run.state);
        self.remember_run(cabinet);
        self.curtain = CURTAIN_SHUT;
    }

    /// The player takes the wings, for the first time or again.
    pub(super) fn resume(&mut self, cabinet: &mut Cabinet) {
        let begun = self.run.state.tick > 0;
        let moment = if begun { Moment::Resume } else { Moment::RunStart };
        self.go(Screen::Flying, moment, cabinet);
    }

    /// The player flies, until the last bird has fallen.
    pub(super) fn fly(&mut self, cabinet: &mut Cabinet) {
        if self.run.over() {
            return self.settle(cabinet);
        }
        let input = cabinet.controls.tick(Bird::of(&self.run.state));
        self.fly_tick(&input, cabinet);
        if self.run.over() {
            self.record_run(cabinet);
        } else if cabinet.controls.moves().contains(&Move::Pause) {
            self.pause(cabinet);
        }
    }

    /// One tick of the run: flown, seen, heard, felt and remembered.
    pub(super) fn fly_tick(&mut self, input: &Input, cabinet: &mut Cabinet) {
        let events = self.run.fly(input);
        let state = &self.run.state;
        let buzz = self.show.tick(state, &events, self.director.beat(), 1.0);
        self.director.hear(&events, state);
        if cabinet.memory.settings().vibration {
            cabinet.requests.extend(buzz);
        }
        if events.iter().any(|event| matches!(event, Event::PlayerDeath { .. }))
        {
            cabinet.controls.let_go();
        }
        if events.iter().any(|event| matches!(event, Event::Checkpoint(_))) {
            self.remember_run(cabinet);
        }
    }

    pub(super) fn pause(&mut self, cabinet: &mut Cabinet) {
        if self.run.over() {
            return;
        }
        self.remember_run(cabinet);
        self.go(Screen::Paused, Moment::Pause, cabinet);
    }

    /// A run that counts for nothing is never saved: it would be continued as
    /// if it did.
    fn remember_run(&self, cabinet: &mut Cabinet) {
        if self.run.standing.counts() {
            let flight = self.run.flight().map(|flight| flight.to_text());
            cabinet.memory.save_run(&self.run.state, flight.as_deref());
        }
    }

    /// The last bird has fallen. Nothing flies any more, but its feathers
    /// settle before the card comes.
    fn settle(&mut self, cabinet: &mut Cabinet) {
        self.settled += 1;
        if self.settled > SETTLING_TICKS {
            return self.show_ending(cabinet);
        }
        self.run.rest();
        let state = &self.run.state;
        self.show.tick(state, &[], self.director.beat(), SETTLING_PACE);
        self.director.hear(&[], state);
    }

    /// The player gives the run up.
    pub(super) fn end_run(&mut self, cabinet: &mut Cabinet) {
        self.record_run(cabinet);
        self.show_ending(cabinet);
    }

    /// The run is over, by the rules or by choice: it goes on record.
    fn record_run(&mut self, cabinet: &mut Cabinet) {
        if self.run.standing == Standing::Practice {
            self.ending = Ending::Practice;
            return;
        }
        let stood = cabinet.memory.record(Entry::of(
            &self.run.state,
            self.run.tower.day(&cabinet.seeds.today),
            self.run.tower.is_daily(),
        ));
        self.ending =
            if stood.best { Ending::NewHighScore } else { Ending::Plain };
        self.logbook.enter(&self.run, &mut cabinet.memory);
        if !self.run.over() {
            cabinet.memory.clear_run();
        }
    }

    fn show_ending(&mut self, cabinet: &mut Cabinet) {
        self.director.moment(Moment::GameOver);
        if self.ending == Ending::NewHighScore {
            self.director.moment(Moment::Record);
        }
        self.open(Screen::Over, cabinet);
    }
}
