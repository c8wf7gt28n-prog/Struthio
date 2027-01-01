//! The arcade once it is switched on: the screens, the run on the cabinet,
//! and what each tick and each move of the player do with them. What it all
//! looks like is in `picture`.
mod picture;

use super::cabinet::Cabinet;
use super::darkroom::{Darkroom, Subject};
use super::demo::Demo;
use super::film::Film;
use super::logbook::{Awaited, Logbook};
use super::run::{Run, Standing, Tower};
use super::screen::{self, Act, Ending, Facts, Menu, Screen, Setting};
use super::show::{Audience, Show};
use super::words;
use crate::audio::{Director, Instrument, Moment};
use crate::host::{Phase, Request, Signal};
use crate::input::{self, Bird, Mode, Move};
use crate::save::{Run as Entry, Settings};
use crate::sim::Input;
use crate::sim::event::Event;
use crate::sim::state::Flap;
use crate::ui::theme::Theme;
use crate::ui::{Climb, Deck, Hud, Title, hud};
use crate::view::world::World;

/// What the curtain loses each tick as a screen opens from black.
const CURTAIN_LIFT: u8 = 17;
/// How far it falls as the shutter closes on a photograph.
const CURTAIN_BLINK: u8 = 170;
/// When the last bird has fallen its feathers settle for this many ticks, at
/// this pace, before the card comes.
const SETTLING_TICKS: u32 = 48;
const SETTLING_PACE: f64 = 0.4;
/// The end of a run comes under busy thumbs: for this many ticks its card takes
/// no moves.
const HUSH_TICKS: u64 = 24;
/// A run shorter than this has nothing to show: no climb, no photograph.
const SHORTEST_SHOWN_TICKS: usize = 5 * 60;
/// The name of whom the game is made for is shown for this many ticks, unless
/// the player goes on before.
const MADE_FOR_TICKS: u64 = 4 * 60;
/// When nobody has touched the title for this long, the cabinet plays to
/// itself.
const IDLE_TICKS: u64 = 20 * 60;

/// Everything that exists once the art is loaded.
pub struct Arcade {
    show: Show,
    deck: Deck,
    /// The stone that the HUD and the deck are cut from, whenever they change
    /// their colours.
    title: Title,
    climb: Climb,
    /// The run on the cabinet. Before the first START it is one that nobody
    /// flies.
    run: Run,
    screen: Screen,
    /// The screen that the records, the settings and the photograph go back to.
    came_from: Screen,
    /// Which choice of the card is lit.
    chosen: usize,
    /// The end of the run being shown again.
    film: Option<Film>,
    /// Where the photograph of the run is being made, or looked at.
    darkroom: Option<Darkroom>,
    /// What the cabinet plays to an empty room.
    demo: Option<Demo>,
    ending: Ending,
    logbook: Logbook,
    /// How much the logbook had left to do when the player began to wait for
    /// it, and for what.
    waited_for: (Awaited, usize),
    /// Ticks since switching on: the clock of the menus.
    age: u64,
    /// The clock when this screen opened, and when the player last did
    /// something on it.
    opened: u64,
    touched: u64,
    /// Ticks since the last bird of this run fell.
    settled: u32,
    /// How dark the curtain is: a screen opens from black.
    curtain: u8,
    /// The next picture is wanted at once: the player did something, or the
    /// frame changed.
    stirred: bool,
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
        let plumage = cabinet.memory.settings().plumage;
        let hud = Hud::new(plumage, world.rings());
        let mut arcade = Arcade {
            deck: Deck::new(plumage),
            show: Show::new(world, director, hud),
            title,
            climb: Climb::default(),
            run: Run::new(1, Tower::Fresh, None),
            screen: Screen::Title,
            came_from: Screen::Title,
            chosen: 0,
            film: None,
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
        };
        arcade.obey(cabinet.memory.settings());
        if cabinet.at_desk() {
            arcade.perform(Act::Start, cabinet);
        } else {
            arcade.curtain = 255;
            arcade.open(Screen::MadeFor, cabinet);
        }
        arcade
    }

    /// A frame begins at `now_ms` on the host's clock.
    pub fn begin_frame(&mut self, now_ms: f64) {
        self.show.director.clock(now_ms);
    }

    /// Something happened outside. True if that is all there is to it: the
    /// controls need not hear of it.
    pub fn hear(&mut self, signal: &Signal, cabinet: &mut Cabinet) -> bool {
        match signal {
            Signal::MusicAt(at_ms) => self.show.director.music_at(*at_ms),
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
            Signal::KeepsPictures(_) if self.screen == Screen::Photo => {
                self.chosen = 0;
                self.stir();
            }
            Signal::Key { code, down: true, repeat: false }
                if cabinet.at_desk() && input::is_wing_key(code) =>
            {
                self.press_wing(cabinet);
            }
            Signal::Pointer { phase: Phase::Down, x, y, .. }
                if hud::pause_spot(&cabinet.layout)
                    .contains(*x as i32, *y as i32) =>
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

    /// A finger pressed where the HUD says to pause. True if that meant
    /// something.
    fn press_pause(&mut self, cabinet: &mut Cabinet) -> bool {
        match self.screen {
            Screen::Flying => self.pause(cabinet),
            Screen::LastFlight => self.end_film(cabinet),
            _ => return false,
        }
        true
    }

    /// At the desk a wing key takes up the run that waits for it, and is then
    /// its first beat.
    fn press_wing(&mut self, cabinet: &mut Cabinet) {
        if matches!(self.screen, Screen::Ready | Screen::Paused)
            && self.chosen == 0
        {
            self.perform(Act::Resume, cabinet);
        }
    }

    /// One tick of the arcade: a bird flies, or a menu listens.
    pub fn tick(&mut self, cabinet: &mut Cabinet) {
        self.age += 1;
        self.curtain = self.curtain.saturating_sub(CURTAIN_LIFT);
        match self.screen {
            Screen::Flying => self.fly(cabinet),
            Screen::LastFlight => self.watch(cabinet),
            Screen::Demo => self.demonstrate(cabinet),
            Screen::Photo => self.develop(cabinet),
            Screen::Waiting => self.wait(cabinet),
            Screen::MadeFor => self.dedicate(cabinet),
            Screen::Title => {
                self.logbook.read_on(false);
                self.listen(cabinet);
            }
            _ => self.listen(cabinet),
        }
    }

    /// Hands the host what the tick or the frame asked of it.
    pub fn leave_requests(&mut self, cabinet: &mut Cabinet) {
        cabinet.requests.extend(self.show.director.requests());
        cabinet.requests.extend(cabinet.memory.requests());
    }

    /// A quiet moment before the title.
    fn dedicate(&mut self, cabinet: &mut Cabinet) {
        self.logbook.read_on(false);
        if !cabinet.controls.moves().is_empty()
            || self.age - self.opened > MADE_FOR_TICKS
        {
            self.curtain = 255;
            self.open(Screen::Title, cabinet);
        }
    }

    fn fly(&mut self, cabinet: &mut Cabinet) {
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

    /// One tick of the run, shown, heard and remembered.
    fn fly_tick(&mut self, input: &Input, cabinet: &mut Cabinet) {
        let events = self.run.fly(input);
        let beat = self.beat();
        let buzzes = cabinet
            .memory
            .settings()
            .vibration
            .then_some(&mut cabinet.requests);
        self.show.tick(
            &self.run.state,
            &events,
            beat,
            1.0,
            Audience::Player(buzzes),
        );
        if events.iter().any(|event| matches!(event, Event::PlayerDeath(_))) {
            cabinet.controls.let_go();
        }
        if events.iter().any(|event| matches!(event, Event::Checkpoint(_))) {
            self.remember_run(cabinet);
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
        let beat = self.beat();
        self.show.tick(
            &self.run.state,
            &[],
            beat,
            SETTLING_PACE,
            Audience::Onlooker,
        );
    }

    /// A run that counts for nothing is never saved: it would be continued as
    /// if it did.
    fn remember_run(&self, cabinet: &mut Cabinet) {
        if self.run.standing.counts() {
            let flight = self.run.flight().map(|flight| flight.to_text());
            cabinet.memory.save_run(&self.run.state, flight.as_deref());
        }
    }

    fn pause(&mut self, cabinet: &mut Cabinet) {
        if self.run.over() {
            return;
        }
        self.remember_run(cabinet);
        self.show.director.moment(Moment::Pause);
        self.open(Screen::Paused, cabinet);
    }

    /// The run is over, by the rules or by choice: it goes on record.
    fn record_run(&mut self, cabinet: &mut Cabinet) {
        self.ending = if self.run.standing == Standing::Practice {
            Ending::Practice
        } else {
            let daily = self.run.tower == Tower::Daily;
            let stood = cabinet.memory.record(Entry::of(
                &self.run.state,
                &cabinet.seeds.today,
                daily,
            ));
            self.logbook.enter(&self.run, &mut cabinet.memory);
            if !self.run.over() {
                cabinet.memory.clear_run();
            }
            if stood.best { Ending::NewHighScore } else { Ending::Plain }
        };
    }

    fn show_ending(&mut self, cabinet: &mut Cabinet) {
        self.show.director.moment(Moment::GameOver);
        if self.ending == Ending::NewHighScore {
            self.show.director.moment(Moment::Record);
        }
        self.open(Screen::Over, cabinet);
    }

    /// LAST FLIGHT: the replay runs on until it ends, is skipped, or the player
    /// takes the wings back.
    fn watch(&mut self, cabinet: &mut Cabinet) {
        let moves = cabinet.controls.moves();
        let skipped = moves
            .iter()
            .any(|made| matches!(made, Move::Back | Move::Pause | Move::Down));
        let flapped = moves
            .iter()
            .any(|made| !matches!(made, Move::Back | Move::Pause | Move::Down));
        let beat = self.beat();
        let Some(film) = &mut self.film else { return self.end_film(cabinet) };
        if flapped && film.open_to_take_over() {
            return self.take_over(cabinet);
        }
        if skipped || film.finished() {
            return self.end_film(cabinet);
        }
        let events = film.roll();
        self.show.tick(
            film.state(),
            &events,
            beat,
            film.pace(),
            Audience::Onlooker,
        );
    }

    /// Nobody is there: the cabinet begins a run of its own.
    fn begin_demo(&mut self, cabinet: &mut Cabinet) {
        let seed = cabinet.seeds.fresh();
        self.run = Run::demo(seed);
        self.demo = Some(Demo::new(seed));
        self.show.begin(&self.run.state);
        self.curtain = 255;
        self.open(Screen::Demo, cabinet);
    }

    /// The demonstration goes on until its time is up or somebody comes.
    fn demonstrate(&mut self, cabinet: &mut Cabinet) {
        let somebody_came = !cabinet.controls.moves().is_empty();
        let beat = self.beat();
        match &mut self.demo {
            Some(demo) if !somebody_came && !demo.over(&self.run.state) => {
                let input = demo.fly(&self.run.state);
                let events = self.run.fly(&input);
                self.show.tick(
                    &self.run.state,
                    &events,
                    beat,
                    1.0,
                    Audience::EmptyRoom,
                );
            }
            _ => {
                self.demo = None;
                self.curtain = 255;
                self.open(Screen::Title, cabinet);
            }
        }
    }

    fn end_film(&mut self, cabinet: &mut Cabinet) {
        self.film = None;
        self.show.director.moment(Moment::GameOver);
        self.open(Screen::Over, cabinet);
    }

    /// The player flapped in LAST FLIGHT: the run goes on from that moment, for
    /// practice.
    fn take_over(&mut self, cabinet: &mut Cabinet) {
        let Some(film) = self.film.take() else { return };
        self.run = Run::second_chance(film.take_over(), self.run.tower);
        self.settled = 0;
        self.show.director.moment(Moment::RunStart);
        self.open(Screen::Flying, cabinet);
        // The beat that took the wings back is the first of the second chance.
        self.fly_tick(
            &Input { flap: Some(Flap::Straight), ..Input::default() },
            cabinet,
        );
        self.show.announce(words::second_chance());
    }

    /// The shutter opens on the whole of the run.
    fn take_photo(&mut self, cabinet: &mut Cabinet) {
        let theme = Theme::of(cabinet.memory.settings().plumage);
        self.show.director.moment(Moment::Shutter);
        self.curtain = 255;
        self.came_from = self.screen;
        self.open(Screen::Photo, cabinet);
        self.darkroom = Some(Darkroom::of(
            &self.run,
            self.ending,
            &cabinet.seeds.today,
            theme,
        ));
    }

    /// The photograph develops: the light of the flight climbs, or falls all at
    /// once if the player will not wait, and the host is given a print to keep.
    /// Then its card is a menu like any other.
    fn develop(&mut self, cabinet: &mut Cabinet) {
        let Some(darkroom) = &mut self.darkroom else { return };
        let flight = &self.run.profile;
        let subject = Subject { flight, world: &self.show.world };
        darkroom.set_up(&subject, cabinet.layout.height as i32);
        if darkroom.developed(flight, cabinet.keeps_pictures) {
            return self.listen(cabinet);
        }
        let hurried = cabinet.calm || !cabinet.controls.moves().is_empty();
        if !darkroom.ready() {
            // There is nothing to be seen yet.
            self.curtain = 255;
        } else if !darkroom.exposed(flight) {
            darkroom
                .expose(flight, hurried)
                .into_iter()
                .for_each(|ring| self.show.director.chime(ring));
            if darkroom.exposed(flight) {
                self.show.director.moment(Moment::Shutter);
                self.curtain = CURTAIN_BLINK;
            }
        } else if self.curtain == 0 {
            let (name, picture) = darkroom.enlarge(&subject);
            cabinet.requests.push(Request::Picture { name, picture });
            self.stirred = true;
        }
    }

    /// Takes the player's moves on a menu.
    fn listen(&mut self, cabinet: &mut Cabinet) {
        let Some(menu) = self.screen.menu(&self.facts(cabinet)) else { return };
        let moves = cabinet.controls.moves();
        if self.screen == Screen::Over && self.age - self.opened < HUSH_TICKS {
            return;
        }
        for made in moves {
            self.stirred = true;
            self.touched = self.age;
            let act = match made {
                Move::Up => self.step_choice(&menu, 0, -1, cabinet),
                Move::Down => self.step_choice(&menu, 0, 1, cabinet),
                Move::Left => self.step_choice(&menu, -1, 0, cabinet),
                Move::Right => self.step_choice(&menu, 1, 0, cabinet),
                Move::Accept => menu.acts.get(self.chosen).copied(),
                Move::Back | Move::Pause => menu.back,
                Move::Tap { x, y } => {
                    let (x, y) = (x as i32, y as i32);
                    let tapped = menu.card.choice_at(
                        self.card_area(&cabinet.layout),
                        x,
                        y,
                    );
                    self.chosen = tapped.unwrap_or(self.chosen);
                    // A thumb on the resting wings wants to fly, and that is
                    // what the first choice does.
                    let flapped = self.wings_rest(cabinet)
                        && cabinet.layout.deck.contains(x, y);
                    tapped
                        .or(flapped.then_some(0))
                        .map(|choice| menu.acts[choice])
                }
            };
            if let Some(act) = act {
                return self.perform(act, cabinet);
            }
        }
        if self.screen == Screen::Title
            && self.age - self.touched > IDLE_TICKS
            && !cabinet.calm
        {
            self.begin_demo(cabinet);
        }
    }

    /// The player steps `across` or `down` a menu: from choice to choice, or
    /// through what a setting can be.
    fn step_choice(
        &mut self,
        menu: &Menu,
        across: i32,
        down: i32,
        cabinet: &mut Cabinet,
    ) -> Option<Act> {
        if let (Some(Act::Turn(setting)), true) =
            (menu.acts.get(self.chosen), across != 0)
        {
            self.turn(*setting, across > 0, cabinet);
            return None;
        }
        let next = menu.card.stepped(self.chosen, across, down);
        if next != self.chosen {
            self.chosen = next;
            self.show.director.moment(Moment::MenuMove);
        }
        None
    }

    fn perform(&mut self, act: Act, cabinet: &mut Cabinet) {
        match act {
            Act::Start => self.wait_for(Awaited::Ghost, cabinet),
            Act::Daily => self.begin_on(Tower::Daily, cabinet),
            Act::Continue => self.wait_for(Awaited::Run, cabinet),
            Act::Resume => {
                let begun = self.run.state.tick > 0;
                self.show.director.moment(if begun {
                    Moment::Resume
                } else {
                    Moment::RunStart
                });
                self.open(Screen::Flying, cabinet);
            }
            Act::EndRun => {
                self.record_run(cabinet);
                self.show_ending(cabinet);
            }
            Act::LastFlight => self.roll_film(cabinet),
            Act::Photo => self.take_photo(cabinet),
            Act::KeepPhoto => {
                self.show.director.moment(Moment::Accept);
                cabinet.requests.push(Request::KeepPicture);
            }
            Act::ToTitle => {
                self.show.director.moment(Moment::Title);
                self.curtain = 255;
                self.open(Screen::Title, cabinet);
            }
            Act::ToThanks => {
                self.show.director.moment(Moment::Accept);
                self.open(Screen::Thanks, cabinet);
            }
            // The thanks lie behind the records, which still know where the
            // player came from.
            Act::ToRecords if self.screen == Screen::Thanks => {
                self.show.director.moment(Moment::Back);
                self.open(Screen::Records, cabinet);
            }
            Act::ToExtras => {
                self.show.director.moment(Moment::Accept);
                self.open(Screen::Extras, cabinet);
            }
            // The extras lie behind the settings, which still know where the
            // player came from.
            Act::ToSettings if self.screen == Screen::Extras => {
                self.show.director.moment(Moment::Back);
                self.open(Screen::Settings, cabinet);
            }
            Act::ToRecords | Act::ToSettings => {
                self.came_from = self.screen;
                self.show.director.moment(Moment::Accept);
                self.open(
                    if act == Act::ToRecords {
                        Screen::Records
                    } else {
                        Screen::Settings
                    },
                    cabinet,
                );
            }
            Act::HandOver(extra) => {
                self.show.director.moment(Moment::Accept);
                cabinet.requests.push(Request::HandOver(extra));
            }
            Act::Back => {
                self.show.director.moment(Moment::Back);
                let came_by = match self.screen {
                    Screen::Records => Act::ToRecords,
                    Screen::Photo => Act::Photo,
                    _ => Act::ToSettings,
                };
                self.open(self.came_from, cabinet);
                let menu = self.screen.menu(&self.facts(cabinet));
                self.chosen = menu
                    .and_then(|menu| {
                        menu.acts.iter().position(|act| *act == came_by)
                    })
                    .unwrap_or(0);
            }
            Act::Leave => cabinet.requests.push(Request::Leave),
            Act::Turn(setting) => self.turn(setting, true, cabinet),
        }
    }

    /// The player is to have what an earlier visit left: at once if it has been
    /// flown again by now, which it mostly has.
    fn wait_for(&mut self, awaited: Awaited, cabinet: &mut Cabinet) {
        let work = self.logbook.work_left(awaited);
        if work > 0 {
            self.waited_for = (awaited, work);
            self.show.director.moment(Moment::Accept);
            return self.open(Screen::Waiting, cabinet);
        }
        match awaited {
            Awaited::Ghost => self.begin_on(Tower::Fresh, cabinet),
            Awaited::Run => self.come_back(cabinet),
        }
    }

    /// The player waits, and whatever they press meanwhile is not meant for
    /// what comes next.
    fn wait(&mut self, cabinet: &mut Cabinet) {
        drop(cabinet.controls.moves());
        self.logbook.read_on(true);
        let (awaited, _) = self.waited_for;
        if self.logbook.work_left(awaited) == 0 {
            self.wait_for(awaited, cabinet);
        }
    }

    /// The run that was left is taken up. It waits, as a paused one does, for
    /// thumbs that have yet to find the wings.
    fn come_back(&mut self, cabinet: &mut Cabinet) {
        let Some(run) = self.logbook.take_up() else {
            return self.begin_on(Tower::Fresh, cabinet);
        };
        self.put_on(run, cabinet);
        self.show.take_up(&self.run.state);
        self.show.director.moment(Moment::Pause);
        self.open(Screen::Paused, cabinet);
    }

    /// A new run up a tower, beside the ghost of the best flight there.
    fn begin_on(&mut self, tower: Tower, cabinet: &mut Cabinet) {
        let seed = match tower {
            Tower::Fresh => cabinet.seeds.fresh(),
            Tower::Daily => cabinet.seeds.daily(),
        };
        self.put_on(Run::new(seed, tower, self.logbook.best(tower)), cabinet);
        if cabinet.at_desk() {
            return self.open(Screen::Ready, cabinet);
        }
        self.show.director.moment(Moment::RunStart);
        self.open(Screen::Flying, cabinet);
    }

    /// Puts a run on the cabinet, behind the curtain.
    fn put_on(&mut self, run: Run, cabinet: &mut Cabinet) {
        self.run = run;
        self.film = None;
        self.ending = Ending::Plain;
        self.settled = 0;
        self.show.begin(&self.run.state);
        self.remember_run(cabinet);
        self.curtain = 255;
    }

    fn roll_film(&mut self, cabinet: &mut Cabinet) {
        let Some(replay) = self.run.last_flight() else { return };
        let film = Film::of(replay);
        self.show.begin(film.state());
        self.film = Some(film);
        self.show.director.moment(Moment::Replay);
        self.curtain = 255;
        self.open(Screen::LastFlight, cabinet);
    }

    fn turn(&mut self, setting: Setting, up: bool, cabinet: &mut Cabinet) {
        let settings = setting.turned(cabinet.memory.settings(), up);
        cabinet.memory.set_settings(settings);
        self.obey(settings);
        self.show.director.moment(Moment::MenuMove);
    }

    /// Puts the settings into effect where they are not simply read as needed.
    fn obey(&mut self, settings: Settings) {
        self.show.director.set_sound_volume(settings.sound.level());
        self.show.director.set_music_volume(settings.music.level());
        self.deck.dress(settings.plumage);
        self.show.hud.dress(settings.plumage);
        self.show.dress_player(&Theme::of(settings.plumage).feathers);
    }

    fn open(&mut self, screen: Screen, cabinet: &mut Cabinet) {
        self.screen = screen;
        (self.opened, self.touched) = (self.age, self.age);
        self.chosen = 0;
        self.stirred = true;
        self.darkroom = None;
        cabinet.controls.set_mode(if screen == Screen::Flying {
            Mode::Flying
        } else {
            Mode::Menu
        });
        self.read_out(cabinet);
    }

    /// Reads the card that is up to someone who cannot see it.
    fn read_out(&self, cabinet: &mut Cabinet) {
        if self.screen == Screen::MadeFor {
            let card = screen::made_for();
            let words: Vec<String> = [card.heading.clone()]
                .into_iter()
                .chain(card.words())
                .collect();
            cabinet.requests.push(Request::Announce(words.join(". ")));
        } else if let Some(Menu { card, .. }) =
            self.screen.menu(&self.facts(cabinet))
        {
            let words: Vec<String> = [self.screen.name(&card).to_string()]
                .into_iter()
                .chain(card.words())
                .collect();
            cabinet.requests.push(Request::Announce(words.join(". ")));
        }
    }

    fn facts(&self, cabinet: &Cabinet) -> Facts {
        let records = cabinet.memory.records();
        Facts {
            score: self.run.state.score,
            round: self.run.state.climb.round,
            best: records.best().map_or(0, |run| run.score),
            ending: self.ending,
            daily: self.run.tower == Tower::Daily,
            keys: !cabinet.touched(),
            desk: cabinet.at_desk(),
            saved_round: cabinet
                .memory
                .run_to_continue()
                .map(|saved| saved.climb.round),
            last_flight: self.run.state.tick > 0,
            flown: self.run.profile.ticks() >= SHORTEST_SHOWN_TICKS,
            keeps_pictures: cabinet.keeps_pictures,
            has_extras: cabinet.has_extras,
            forgetful: cabinet.memory.is_forgetful(),
            at_risk: cabinet.memory.run_at_risk(),
            settings: cabinet.memory.settings(),
            table: if self.screen == Screen::Records {
                records.table().to_vec()
            } else {
                Vec::new()
            },
        }
    }

    /// The wings are under the player's thumbs, but a card is up and they rest.
    fn wings_rest(&self, cabinet: &Cabinet) -> bool {
        matches!(self.screen, Screen::Paused | Screen::Over)
            && cabinet.touched()
            && cabinet.layout.has_deck()
    }

    /// The music's beat, which the lights of every screen keep time with.
    fn beat(&self) -> f32 {
        self.show.director.beat()
    }
}
