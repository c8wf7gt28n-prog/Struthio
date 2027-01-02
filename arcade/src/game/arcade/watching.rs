//! What the player only watches: whom the game is made for, the cabinet playing
//! to an empty room, LAST FLIGHT, and a photograph as it develops.
use super::{Arcade, CURTAIN_SHUT};
use crate::audio::Moment;
use crate::game::cabinet::Cabinet;
use crate::game::darkroom::Darkroom;
use crate::game::demo::Demo;
use crate::game::last_flight::LastFlight;
use crate::game::logbook::TICKS_AT_LEISURE;
use crate::game::run::Run;
use crate::game::screen::Screen;
use crate::game::words;
use crate::input::Move;
use crate::sim::Input;
use crate::sim::rules::TICKS_PER_SECOND;
use crate::sim::state::Flap;
use crate::ui::theme::Theme;

/// The name of whom the game is made for is shown for this many ticks, unless
/// the player goes on before.
const MADE_FOR_TICKS: u64 = 4 * TICKS_PER_SECOND as u64;
/// When nobody has touched the title for this long, the cabinet plays to
/// itself.
const IDLE_TICKS: u64 = 20 * TICKS_PER_SECOND as u64;
/// How far the curtain falls as the shutter closes on a photograph.
const CURTAIN_BLINK: u32 = 170;

impl Arcade {
    /// A quiet moment before the title.
    pub(super) fn dedicate(&mut self, cabinet: &mut Cabinet) {
        self.logbook.read_on(TICKS_AT_LEISURE);
        let somebody_goes_on = !cabinet.controls.moves().is_empty();
        if somebody_goes_on || self.age - self.opened > MADE_FOR_TICKS {
            self.curtain = CURTAIN_SHUT;
            self.open(Screen::Title, cabinet);
        }
    }

    /// The title waits for a player, and has something else to do meanwhile.
    pub(super) fn attract(&mut self, cabinet: &mut Cabinet) {
        self.logbook.read_on(TICKS_AT_LEISURE);
        self.listen(cabinet);
        if self.screen == Screen::Title
            && self.age - self.touched > IDLE_TICKS
            && !cabinet.calm
        {
            self.begin_demo(cabinet);
        }
    }

    /// Nobody is there: the cabinet begins a run of its own.
    fn begin_demo(&mut self, cabinet: &mut Cabinet) {
        let seed = cabinet.seeds.fresh();
        self.run = Run::demo(seed);
        self.demo = Some(Demo::new(seed));
        self.show.begin(&self.run.state);
        self.curtain = CURTAIN_SHUT;
        self.open(Screen::Demo, cabinet);
    }

    /// The demonstration goes on, without a sound, until its time is up or
    /// somebody comes.
    pub(super) fn demonstrate(&mut self, cabinet: &mut Cabinet) {
        let somebody_came = !cabinet.controls.moves().is_empty();
        let Some(demo) = &mut self.demo else { return };
        if somebody_came || demo.over(&self.run.state) {
            self.demo = None;
            self.curtain = CURTAIN_SHUT;
            return self.open(Screen::Title, cabinet);
        }
        let input = demo.fly(&self.run.state);
        let events = self.run.fly(&input);
        self.show.tick(&self.run.state, &events, self.director.beat(), 1.0);
    }

    pub(super) fn show_last_flight(&mut self, cabinet: &mut Cabinet) {
        let Some(replay) = self.run.last_flight() else { return };
        self.show.begin(replay.state());
        self.last_flight = Some(LastFlight::of(replay));
        self.curtain = CURTAIN_SHUT;
        self.go(Screen::LastFlight, Moment::Replay, cabinet);
    }

    /// LAST FLIGHT: the replay runs on until it ends, is skipped, or the player
    /// takes the wings back.
    pub(super) fn watch(&mut self, cabinet: &mut Cabinet) {
        let skips =
            |made: &Move| matches!(made, Move::Back | Move::Pause | Move::Down);
        let moves = cabinet.controls.moves();
        let skipped = moves.iter().any(skips);
        let flapped = moves.iter().any(|made| !skips(made));
        let Some(last) = &mut self.last_flight else { return };
        if flapped && last.replay.open_to_take_over() {
            return self.take_over(cabinet);
        }
        if skipped || last.replay.finished() {
            return self.end_last_flight(cabinet);
        }
        let pace = last.replay.speed();
        let events = last.tick();
        let state = last.replay.state();
        self.show.tick(state, &events, self.director.beat(), pace);
        self.director.hear(&events, state);
    }

    pub(super) fn end_last_flight(&mut self, cabinet: &mut Cabinet) {
        self.last_flight = None;
        self.show.hud.begin(&self.run.state);
        self.go(Screen::Over, Moment::GameOver, cabinet);
    }

    /// The player flapped in LAST FLIGHT: the run goes on from that moment, for
    /// practice.
    fn take_over(&mut self, cabinet: &mut Cabinet) {
        let Some(last) = self.last_flight.take() else { return };
        self.run = Run::second_chance(last.replay.take_over(), self.run.tower);
        self.settled = 0;
        self.go(Screen::Flying, Moment::RunStart, cabinet);
        // The beat that took the wings back is the first of the second chance.
        let first = Input { flap: Some(Flap::Straight), ..Input::default() };
        self.fly_tick(&first, cabinet);
        self.show.announce(words::second_chance());
    }

    /// The shutter opens on the whole of the run.
    pub(super) fn take_photo(&mut self, cabinet: &mut Cabinet) {
        self.curtain = CURTAIN_SHUT;
        self.visit(Screen::Photo, Moment::Shutter, cabinet);
        self.darkroom = Some(Darkroom::of(
            &self.run,
            self.ending,
            &cabinet.seeds.today,
            Theme::of(cabinet.memory.settings().plumage),
        ));
    }

    /// The photograph develops: the light of the flight climbs, or falls all at
    /// once if the player will not wait, and the host is given a print to keep.
    /// Then its card is a menu like any other.
    pub(super) fn develop(&mut self, cabinet: &mut Cabinet) {
        let Some(darkroom) = &mut self.darkroom else { return };
        darkroom.set_up(&self.show.world, cabinet.layout.height as i32);
        if darkroom.developed(cabinet.keeps_pictures) {
            return self.listen(cabinet);
        }
        let hurried = cabinet.calm || !cabinet.controls.moves().is_empty();
        if !darkroom.ready() {
            // There is nothing to be seen yet.
            self.curtain = CURTAIN_SHUT;
        } else if !darkroom.exposed() {
            let rings = darkroom.expose(hurried);
            // All that are left, in one blow, would be a clang and no chord.
            if !hurried {
                rings.into_iter().for_each(|ring| self.director.chime(ring));
            }
            if darkroom.exposed() {
                self.director.moment(Moment::Shutter);
                self.curtain = CURTAIN_BLINK;
            }
        } else if self.curtain == 0 {
            cabinet.requests.push(darkroom.enlarge(&self.show.world));
            self.stir();
        }
    }
}
