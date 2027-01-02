//! The arcade once it is switched on: which screen the player is on, and what
//! a tick does there. How a run is flown is in `flying`, what is only watched
//! in `watching`, what a choice does in `menus`, and what it all looks like in
//! `picture`.
mod flying;
mod menus;
mod picture;
mod watching;

use super::cabinet::Cabinet;
use super::cards::{Ending, Facts, Menu};
use super::darkroom::Darkroom;
use super::demo::Demo;
use super::last_flight::LastFlight;
use super::logbook::{Awaited, Logbook};
use super::run::Run;
use super::screen::{Act, Screen};
use super::seeds::Tower;
use super::show::Show;
use crate::audio::{Director, Instrument, Moment};
use crate::host::{Phase, Request, Signal};
use crate::input::{self, Mode};
use crate::sim::rules::TICKS_PER_SECOND;
use crate::ui::{ClimbChart, Deck, Hud, Title, hud};
use crate::view::world::World;

/// The curtain is so dark when it is shut, of 255, and loses this much each
/// tick as a screen opens from black.
const CURTAIN_SHUT: u32 = 255;
const CURTAIN_LIFT: u32 = 17;
/// A run shorter than this has nothing to show: no climb, no photograph.
const SHORTEST_SHOWN_TICKS: usize = 5 * TICKS_PER_SECOND as usize;

/// Everything that exists once the art is loaded.
pub struct Arcade {
    show: Show,
    director: Director,
    title: Title,
    deck: Deck,
    climb: ClimbChart,
    /// The run on the cabinet. Before the first START it is one that nobody
    /// flies.
    run: Run,
    screen: Screen,
    /// The way back from this screen: those the player came by, and the choice
    /// that was lit on each.
    trail: Vec<(Screen, usize)>,
    /// Which choice of the card is lit.
    chosen: usize,
    /// The end of the run being shown again.
    last_flight: Option<LastFlight>,
    /// Where the photograph of the run is being made, or looked at.
    darkroom: Option<Darkroom>,
    /// What the cabinet plays to an empty room.
    demo: Option<Demo>,
    ending: Ending,
    logbook: Logbook,
    /// What the player waits for, and how much the logbook had left to do when
    /// they began to.
    waited_for: (Awaited, usize),
    /// Ticks since switching on: the clock of the menus.
    age: u64,
    /// The clock when this screen opened, and when the player last did
    /// something on it.
    opened: u64,
    touched: u64,
    /// Ticks since the last bird of this run fell.
    settled: u32,
    /// How dark the curtain is: a screen opens from black. Not the first, whose
    /// box has been on show while the game woke.
    curtain: u32,
    /// The next picture is wanted at once: the player did something, or the
    /// frame changed.
    stirred: bool,
    /// The clock when the last picture was drawn.
    drawn: u64,
}

impl Arcade {
    /// Switches on: teaches the host the game's sounds and takes up what the
    /// cabinet remembers.
    pub fn new(
        world: World,
        title: Title,
        instrument: Instrument,
        cabinet: &mut Cabinet,
    ) -> Arcade {
        let director = Director::new(&instrument);
        cabinet.requests.extend(instrument.lessons());
        let settings = cabinet.memory.settings();
        let hud = Hud::new(settings.plumage, world.rings());
        let mut arcade = Arcade {
            show: Show::new(world, hud),
            director,
            title,
            deck: Deck::new(settings.plumage),
            climb: ClimbChart::default(),
            run: Run::new(1, Tower::Fresh, None),
            screen: Screen::Title,
            trail: Vec::new(),
            chosen: 0,
            last_flight: None,
            darkroom: None,
            demo: None,
            ending: Ending::Plain,
            logbook: Logbook::open(cabinet),
            waited_for: (Awaited::Ghost, 0),
            age: 0,
            opened: 0,
            touched: 0,
            settled: 0,
            curtain: 0,
            stirred: true,
            drawn: 0,
        };
        arcade.obey(settings);
        if cabinet.at_desk() {
            arcade.perform(Act::Start, cabinet);
        } else {
            arcade.open(Screen::Title, cabinet);
        }
        arcade
    }

    /// A frame begins at `now_ms` on the host's clock.
    pub fn begin_frame(&mut self, now_ms: f64) {
        self.director.clock(now_ms);
    }

    /// One tick of the arcade: a bird flies, or a menu listens.
    pub fn tick(&mut self, cabinet: &mut Cabinet) {
        self.age += 1;
        self.curtain = self.curtain.saturating_sub(CURTAIN_LIFT);
        match self.screen {
            Screen::Title => self.attract(cabinet),
            Screen::Demo => self.demonstrate(cabinet),
            Screen::Waiting => self.wait(cabinet),
            Screen::Flying => self.fly(cabinet),
            Screen::LastFlight => self.watch(cabinet),
            Screen::Photo => self.develop(cabinet),
            _ => self.listen(cabinet),
        }
    }

    /// Hands the host what the tick or the frame asked of it.
    pub fn leave_requests(&mut self, cabinet: &mut Cabinet) {
        cabinet.requests.extend(self.director.requests());
        cabinet.requests.extend(cabinet.memory.requests());
    }

    /// Something happened outside. True if that is all there is to it: the
    /// controls need not hear of it.
    pub fn hear(&mut self, signal: &Signal, cabinet: &mut Cabinet) -> bool {
        match signal {
            Signal::MusicAt(at_ms) => self.director.music_at(*at_ms),
            Signal::Focus(here) => {
                // While it was hidden the host may have lost the picture.
                self.stir();
                if !here {
                    self.look_away(cabinet);
                }
            }
            // The card that is up warns of it.
            Signal::NotStored { .. } if self.screen == Screen::Paused => {
                self.stir();
                self.read_out(cabinet);
            }
            // Its card has other choices now.
            Signal::KeepsPictures(_) if self.screen == Screen::Photo => {
                self.chosen = 0;
                self.stir();
                self.read_out(cabinet);
            }
            Signal::Key { code, down: true, repeat: false }
                if cabinet.at_desk() && input::is_wing_key(code) =>
            {
                self.press_wing(cabinet);
            }
            Signal::Pointer { phase: Phase::Down, x, y, .. }
                if hud::PAUSE_SPOT.contains(*x as i32, *y as i32) =>
            {
                return self.press_pause(cabinet);
            }
            _ => {}
        }
        false
    }

    /// The picture is wanted afresh, all of it.
    pub fn stir(&mut self) {
        self.stirred = true;
    }

    /// The player's attention went elsewhere.
    pub fn look_away(&mut self, cabinet: &mut Cabinet) {
        if self.screen == Screen::Flying {
            self.pause(cabinet);
        }
    }

    /// At the desk a wing key takes up the run that waits for it, and is then
    /// its first beat.
    fn press_wing(&mut self, cabinet: &mut Cabinet) {
        if matches!(self.screen, Screen::Ready | Screen::Paused)
            && self.chosen == 0
        {
            self.resume(cabinet);
        }
    }

    /// A finger pressed where the HUD says to pause. True if that meant
    /// something.
    fn press_pause(&mut self, cabinet: &mut Cabinet) -> bool {
        match self.screen {
            Screen::Flying => self.pause(cabinet),
            Screen::LastFlight => self.end_last_flight(cabinet),
            _ => return false,
        }
        true
    }

    /// Goes to another screen, with the sound that belongs to it.
    fn go(&mut self, screen: Screen, moment: Moment, cabinet: &mut Cabinet) {
        self.director.moment(moment);
        self.open(screen, cabinet);
    }

    /// Goes to a screen that leads back to this one.
    fn visit(&mut self, screen: Screen, moment: Moment, cabinet: &mut Cabinet) {
        self.trail.push((self.screen, self.chosen));
        self.go(screen, moment, cabinet);
    }

    /// Back along the trail, to the choice that led away.
    fn go_back(&mut self, cabinet: &mut Cabinet) {
        let Some((screen, chosen)) = self.trail.pop() else { return };
        self.director.moment(Moment::Back);
        self.open_at(screen, chosen, cabinet);
    }

    /// Opens a screen, with the first of its choices lit.
    fn open(&mut self, screen: Screen, cabinet: &mut Cabinet) {
        self.open_at(screen, 0, cabinet);
    }

    /// Opens a screen, with the `chosen` of its choices lit.
    fn open_at(
        &mut self,
        screen: Screen,
        chosen: usize,
        cabinet: &mut Cabinet,
    ) {
        (self.screen, self.chosen) = (screen, chosen);
        (self.opened, self.touched) = (self.age, self.age);
        self.darkroom = None;
        self.stir();
        cabinet.controls.set_mode(if screen == Screen::Flying {
            Mode::Flying
        } else {
            Mode::Menu
        });
        self.read_out(cabinet);
    }

    /// Reads the card that is up to someone who cannot see it.
    fn read_out(&self, cabinet: &mut Cabinet) {
        if let Some(Menu { card, .. }) = self.menu(cabinet) {
            let words = self.screen.read_out(&card, self.chosen);
            cabinet.requests.push(Request::Announce(words));
        }
    }

    /// Tells them which choice is lit now, and what it is set to.
    fn read_out_choice(&self, cabinet: &mut Cabinet) {
        if let Some(Menu { card, .. }) = self.menu(cabinet) {
            let words = card.choices[self.chosen].words();
            cabinet.requests.push(Request::Announce(words));
        }
    }

    /// The menu that is up, if one is. A photograph has none until it has
    /// developed.
    fn menu(&self, cabinet: &Cabinet) -> Option<Menu> {
        let keeps = cabinet.keeps_pictures;
        if self.darkroom.as_ref().is_some_and(|room| !room.developed(keeps)) {
            return None;
        }
        let memory = &cabinet.memory;
        self.screen.menu(&Facts {
            score: self.run.state.score,
            round: self.run.state.climb.round,
            best: memory.records().best().map_or(0, |run| run.score),
            ending: self.ending,
            daily: self.run.tower == Tower::Daily,
            keys: !cabinet.touched(),
            desk: cabinet.at_desk(),
            saved_round: memory
                .run_to_continue()
                .map(|saved| saved.climb.round),
            last_flight: self.run.profile.ticks() > 0,
            flown: self.run.profile.ticks() >= SHORTEST_SHOWN_TICKS,
            keeps_pictures: keeps,
            has_extras: cabinet.has_extras,
            forgetful: memory.is_forgetful(),
            at_risk: !self.run.standing.counts() || memory.run_at_risk(),
            settings: memory.settings(),
            table: memory.records().table(),
        })
    }
}
