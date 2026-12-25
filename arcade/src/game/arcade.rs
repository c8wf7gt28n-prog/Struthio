//! The arcade once it is switched on: the screens, the run on the cabinet,
//! and what each tick and each frame do with them.
use super::cabinet::Cabinet;
use super::demo::Demo;
use super::film::Film;
use super::run::{Run, Standing, Tower};
use super::screen::{Act, Ending, Facts, Menu, Screen, Setting};
use super::show::{Audience, Show};
use super::words::{self, FilmNotes};
use crate::audio::{Director, Instrument, Moment};
use crate::flight::{self, Flight, Verdict, Verification};
use crate::gfx::colour::rgba;
use crate::gfx::{Rect, Surface};
use crate::host::{FRAME_WIDTH, Request};
use crate::input::{Bird, Device, Mode, Move};
use crate::save::{Run as Entry, Settings};
use crate::sim::event::Event;
use crate::sim::rules::WING_MAX;
use crate::sim::state::{Flap, Side};
use crate::sim::{Input, State};
use crate::ui::deck::Hands;
use crate::ui::hud::Notes;
use crate::ui::theme::Theme;
use crate::ui::title::Lights;
use crate::ui::{Climb, Deck, Layout, Title};
use crate::view::world::{Shot, World};

/// How dark the veil behind a card is, of 255.
const VEIL: u8 = 205;
/// What the curtain loses each tick as a screen opens from black.
const CURTAIN_LIFT: u8 = 17;
/// The music is 120 beats a minute.
const BEAT_MS: f64 = 500.0;
/// How quickly a beat's pulse dies away: the old game's own figure.
const BEAT_DECAY: f64 = 9.2;
/// Word of where the music is goes stale after this long: the music has stopped.
const MUSIC_STALE_MS: f64 = 250.0;
/// When the last bird has fallen its feathers settle for this many ticks, at this pace, before the card comes.
const SETTLING_TICKS: u32 = 48;
const SETTLING_PACE: f64 = 0.4;
/// The end of a run comes under busy thumbs: for this many ticks its card takes no moves.
const HUSH_TICKS: u64 = 24;
/// A run shorter than this has no climb worth showing. On the card of any other it unfolds in so many ticks.
const SHORTEST_CLIMB_TICKS: usize = 5 * 60;
const UNFOLDING_TICKS: u64 = 100;
/// When nobody has touched the title for this long, the cabinet plays to itself.
const IDLE_TICKS: u64 = 20 * 60;
/// Ticks of a stored flight flown again each tick, until it is proven.
const PROOF_TICKS: usize = 1500;
/// A menu over the world that nobody is touching is drawn once in so many ticks: only its lit choice moves.
const RESTFUL_TICKS: u64 = 3;
/// The rules count sixty ticks to the second.
const TICKS_PER_SECOND: f64 = 60.0;

/// Everything that exists once the art is loaded.
pub struct Arcade {
    show: Show,
    deck: Deck,
    title: Title,
    climb: Climb,
    /// The run on the cabinet. Before the first START it is one that nobody flies.
    run: Run,
    screen: Screen,
    /// The screen that the records and the settings go back to.
    came_from: Screen,
    /// Which choice of the card is lit.
    chosen: usize,
    /// The end of the run being shown again.
    film: Option<Film>,
    /// What the cabinet plays to an empty room.
    demo: Option<Demo>,
    ending: Ending,
    /// The best flights on record, whose ghosts fly beside new runs: on fresh towers, and on today's.
    best: Option<Flight>,
    best_today: Option<Flight>,
    /// The stored best flight, being flown again before it is trusted.
    unproven: Option<Verification>,
    /// Ticks since switching on: the clock of the menus.
    age: u64,
    /// The clock when this screen opened, and when the player last did something on it.
    opened: u64,
    touched: u64,
    /// Ticks since the last bird of this run fell.
    settled: u32,
    /// How dark the curtain is: a screen opens from black.
    curtain: u8,
    /// The next picture is wanted at once: the player did something, or the frame changed.
    stirred: bool,
    now_ms: f64,
    /// Where the music was in its loop when the host last said, and when that was.
    music: Option<(f64, f64)>,
}

impl Arcade {
    /// Switches on: teaches the host the game's sounds and takes up what the cabinet remembers.
    pub fn new(world: World, title: Title, instrument: &Instrument, cabinet: &mut Cabinet) -> Arcade {
        cabinet.requests.extend(instrument.lessons());
        let mut arcade = Arcade {
            show: Show::new(world, Director::new(instrument), cabinet.memory.settings().plumage),
            deck: Deck::new(cabinet.memory.settings().plumage),
            title,
            climb: Climb::default(),
            run: Run::new(1, Tower::Fresh, None),
            screen: Screen::Title,
            came_from: Screen::Title,
            chosen: 0,
            film: None,
            demo: None,
            ending: Ending::Plain,
            best: None,
            best_today: None,
            unproven: cabinet.memory.best_flight().and_then(|text| flight::read(text).ok()),
            age: 0,
            opened: 0,
            touched: 0,
            settled: 0,
            curtain: 255,
            stirred: true,
            now_ms: 0.0,
            music: None,
        };
        arcade.obey(cabinet.memory.settings());
        arcade
    }

    /// A frame begins at `now_ms` on the host's clock.
    pub fn begin_frame(&mut self, now_ms: f64) {
        self.now_ms = now_ms;
        self.show.director.clock(now_ms);
    }

    /// The host says where the music is in its loop.
    pub fn hear_music(&mut self, at_ms: f64) {
        self.show.director.music_at(at_ms);
        self.music = at_ms.is_finite().then_some((at_ms, self.now_ms));
    }

    /// The picture is wanted afresh, all of it.
    pub fn stir(&mut self) {
        self.stirred = true;
        self.deck.painted_over();
    }

    /// The player's attention went elsewhere.
    pub fn look_away(&mut self, cabinet: &mut Cabinet) {
        if self.screen == Screen::Flying {
            self.pause(cabinet);
        }
    }

    /// A finger pressed where the HUD says to pause. True if that meant something.
    pub fn press_pause(&mut self, cabinet: &mut Cabinet) -> bool {
        match self.screen {
            Screen::Flying => self.pause(cabinet),
            Screen::LastFlight => self.end_film(cabinet),
            _ => return false,
        }
        true
    }

    /// One tick of the arcade: a bird flies, or a menu listens.
    pub fn tick(&mut self, cabinet: &mut Cabinet) {
        self.age += 1;
        self.curtain = self.curtain.saturating_sub(CURTAIN_LIFT);
        self.prove_a_little();
        match self.screen {
            Screen::Flying => self.fly(cabinet),
            Screen::LastFlight => self.watch(cabinet),
            Screen::Demo => self.demonstrate(cabinet),
            _ => self.listen(cabinet),
        }
    }

    /// Hands the host what the tick or the frame asked of it.
    pub fn leave_requests(&mut self, cabinet: &mut Cabinet) {
        cabinet.requests.extend(self.show.director.requests());
        cabinet.requests.extend(cabinet.memory.requests());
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
        let buzzes = cabinet.memory.settings().vibration.then_some(&mut cabinet.requests);
        self.show.tick(&self.run.state, &events, beat, 1.0, Audience::Player(buzzes));
        if events.iter().any(|event| matches!(event, Event::PlayerDeath(_))) {
            cabinet.controls.let_go();
        }
        if events.iter().any(|event| matches!(event, Event::Checkpoint(_))) {
            self.remember_run(cabinet);
        }
    }

    /// The last bird has fallen. Nothing flies any more, but its feathers settle before the card comes.
    fn settle(&mut self, cabinet: &mut Cabinet) {
        self.settled += 1;
        if self.settled > SETTLING_TICKS {
            return self.show_ending(cabinet);
        }
        self.run.rest();
        let beat = self.beat();
        self.show.tick(&self.run.state, &[], beat, SETTLING_PACE, Audience::Onlooker);
    }

    /// A run that counts for nothing is never saved: it would be continued as if it did.
    fn remember_run(&self, cabinet: &mut Cabinet) {
        if self.run.standing.counts() {
            cabinet.memory.save_run(&self.run.state);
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
            let stood = cabinet.memory.record(Entry::of(&self.run.state, &cabinet.seeds.today, daily));
            self.keep_flight(cabinet);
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

    /// A flight that beats the best of its tower becomes the ghost of the next run there.
    fn keep_flight(&mut self, cabinet: &mut Cabinet) {
        let Some(flight) = self.run.flight() else { return };
        let best = match self.run.tower {
            Tower::Fresh => &mut self.best,
            Tower::Daily => &mut self.best_today,
        };
        if flight.summary().beats(best.as_ref().map(Flight::summary)) {
            if self.run.tower == Tower::Fresh {
                cabinet.memory.keep_best_flight(&flight.to_text());
            }
            *best = Some(flight);
        }
    }

    /// The stored best flight is flown again, a little each tick, and trusted only if it ends as it claims.
    fn prove_a_little(&mut self) {
        match self.unproven.take().map(|unproven| unproven.fly(PROOF_TICKS)) {
            Some(Verdict::Pending(rest)) => self.unproven = Some(rest),
            Some(Verdict::Trusted(flight)) if flight.summary().beats(self.best.as_ref().map(Flight::summary)) => {
                self.best = Some(flight);
            }
            _ => {}
        }
    }

    /// LAST FLIGHT: the replay runs on until it ends, is skipped, or the player takes the wings back.
    fn watch(&mut self, cabinet: &mut Cabinet) {
        let moves = cabinet.controls.moves();
        let skipped = moves.iter().any(|made| matches!(made, Move::Back | Move::Pause | Move::Down));
        let flapped = moves.iter().any(|made| !matches!(made, Move::Back | Move::Pause | Move::Down));
        let beat = self.beat();
        let Some(film) = &mut self.film else { return self.end_film(cabinet) };
        if flapped && film.open_to_take_over() {
            return self.take_over(cabinet);
        }
        if skipped || film.finished() {
            return self.end_film(cabinet);
        }
        let events = film.roll();
        self.show.tick(film.state(), &events, beat, film.pace(), Audience::Onlooker);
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
                self.show.tick(&self.run.state, &events, beat, 1.0, Audience::EmptyRoom);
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

    /// The player flapped in LAST FLIGHT: the run goes on from that moment, for practice.
    fn take_over(&mut self, cabinet: &mut Cabinet) {
        let Some(film) = self.film.take() else { return };
        self.run = Run::second_chance(film.take_over(), self.run.tower);
        self.settled = 0;
        self.show.director.moment(Moment::RunStart);
        self.open(Screen::Flying, cabinet);
        // The beat that took the wings back is the first of the second chance.
        self.fly_tick(&Input { flap: Some(Flap::Straight), ..Input::default() }, cabinet);
        self.show.announce(words::second_chance());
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
                    let tapped = menu.card.choice_at(self.card_area(&cabinet.layout), x, y);
                    self.chosen = tapped.unwrap_or(self.chosen);
                    // A thumb on the resting wings wants to fly, and that is what the first choice does.
                    let flapped = self.wings_rest(cabinet) && cabinet.layout.deck.contains(x, y);
                    tapped.or(flapped.then_some(0)).map(|choice| menu.acts[choice])
                }
            };
            if let Some(act) = act {
                return self.perform(act, cabinet);
            }
        }
        if self.screen == Screen::Title && self.age - self.touched > IDLE_TICKS && !cabinet.calm {
            self.begin_demo(cabinet);
        }
    }

    /// The player steps `across` or `down` a menu: from choice to choice, or through what a setting can be.
    fn step_choice(&mut self, menu: &Menu, across: i32, down: i32, cabinet: &mut Cabinet) -> Option<Act> {
        if let (Some(Act::Turn(setting)), true) = (menu.acts.get(self.chosen), across != 0) {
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
            Act::Start => {
                self.begin(Run::new(cabinet.seeds.fresh(), Tower::Fresh, self.ghost_of(&self.best, cabinet)), cabinet)
            }
            Act::Daily => {
                self.begin(
                    Run::new(cabinet.seeds.daily(), Tower::Daily, self.ghost_of(&self.best_today, cabinet)),
                    cabinet,
                );
            }
            Act::Continue => match cabinet.memory.run_to_continue().cloned() {
                Some(saved) => self.begin(Run::continued(saved), cabinet),
                None => self.perform(Act::Start, cabinet),
            },
            Act::Resume => {
                cabinet.memory.dismiss_warning();
                self.show.director.moment(Moment::Resume);
                self.open(Screen::Flying, cabinet);
            }
            Act::EndRun => {
                self.record_run(cabinet);
                self.show_ending(cabinet);
            }
            Act::LastFlight => self.roll_film(cabinet),
            Act::ToTitle => {
                self.show.director.moment(Moment::Title);
                self.curtain = 255;
                self.open(Screen::Title, cabinet);
            }
            Act::ToRecords | Act::ToSettings => {
                self.came_from = self.screen;
                self.show.director.moment(Moment::Accept);
                self.open(if act == Act::ToRecords { Screen::Records } else { Screen::Settings }, cabinet);
            }
            Act::Back => {
                self.show.director.moment(Moment::Back);
                let came_by = if self.screen == Screen::Records { Act::ToRecords } else { Act::ToSettings };
                self.open(self.came_from, cabinet);
                let menu = self.screen.menu(&self.facts(cabinet));
                self.chosen = menu.and_then(|menu| menu.acts.iter().position(|act| *act == came_by)).unwrap_or(0);
            }
            Act::Turn(setting) => self.turn(setting, true, cabinet),
        }
    }

    /// The ghost a new run flies beside, if the player wants one.
    fn ghost_of<'a>(&self, best: &'a Option<Flight>, cabinet: &Cabinet) -> Option<&'a Flight> {
        best.as_ref().filter(|_| cabinet.memory.settings().ghost)
    }

    fn begin(&mut self, run: Run, cabinet: &mut Cabinet) {
        self.run = run;
        self.film = None;
        self.ending = Ending::Plain;
        self.settled = 0;
        self.show.begin(&self.run.state);
        self.show.director.moment(Moment::RunStart);
        self.remember_run(cabinet);
        self.curtain = 255;
        self.open(Screen::Flying, cabinet);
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
    }

    fn open(&mut self, screen: Screen, cabinet: &mut Cabinet) {
        self.screen = screen;
        (self.opened, self.touched) = (self.age, self.age);
        self.chosen = 0;
        self.stirred = true;
        cabinet.controls.set_mode(if screen == Screen::Flying { Mode::Flying } else { Mode::Menu });
        if let Some(Menu { card, .. }) = screen.menu(&self.facts(cabinet)) {
            let name = if screen == Screen::Title { "STRUTHIO" } else { card.heading.as_str() };
            let words: Vec<&str> = [name].into_iter().chain(card.lines.iter().map(|(line, _)| line.as_str())).collect();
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
            saved_round: cabinet.memory.run_to_continue().map(|saved| saved.climb.round),
            last_flight: self.run.state.tick > 0,
            climb: self.run.profile.ticks() >= SHORTEST_CLIMB_TICKS,
            forgetful: cabinet.memory.is_forgetful(),
            settings: cabinet.memory.settings(),
            table: if self.screen == Screen::Records { records.table().to_vec() } else { Vec::new() },
        }
    }

    /// The music's beat: 1 as it lands, dying away before the next; 0 when no music plays.
    fn beat(&self) -> f32 {
        match self.music {
            Some((at_ms, heard_ms)) if self.now_ms - heard_ms < MUSIC_STALE_MS => {
                (-(at_ms.rem_euclid(BEAT_MS) / BEAT_MS) * BEAT_DECAY).exp() as f32
            }
            _ => 0.0,
        }
    }

    /// A slow pulse for the lit choice of a card, 0 to 1.
    fn pulse(&self) -> f32 {
        0.5 + 0.5 * (self.age as f32 / 14.0).sin()
    }

    /// What lies behind the card of this screen: the box before a run, the world after.
    fn behind_the_card(&self) -> Backdrop {
        match self.screen {
            Screen::Title => Backdrop::Box,
            Screen::Records | Screen::Settings if self.came_from == Screen::Title => Backdrop::Box,
            _ => Backdrop::World,
        }
    }

    fn card_area(&self, layout: &Layout) -> Rect {
        match self.screen {
            Screen::Title => Title::panel(layout.height as i32),
            _ => layout.playfield,
        }
    }

    /// Draws the frame for the screen the player is on, with a `share` of the last tick gone. Answers how
    /// many of its rows, from the top, may have changed; none if the picture would only be the last one again.
    pub fn draw(&mut self, frame: &mut Surface, cabinet: &Cabinet, share: f64) -> Option<usize> {
        let layout = &cabinet.layout;
        let menu = self.screen.menu(&self.facts(cabinet));
        let unfolding = self.screen == Screen::Over && self.age - self.opened <= UNFOLDING_TICKS;
        let moving = unfolding || self.curtain > 0 || self.screen == Screen::Title;
        let stirred = std::mem::take(&mut self.stirred) || moving;
        if menu.is_some() && !stirred && !self.age.is_multiple_of(RESTFUL_TICKS) {
            return None;
        }
        let whole = Rect::new(0, 0, FRAME_WIDTH as i32, layout.height as i32);
        let behind = self.behind_the_card();
        match behind {
            Backdrop::Box => {
                let seconds = (self.age as f64 - 1.0 + share) / TICKS_PER_SECOND;
                let lively = !cabinet.calm && self.screen == Screen::Title;
                self.title.draw_box(frame, &Lights { seconds, beat: self.beat(), lively });
                if self.screen != Screen::Title {
                    frame.fill(whole, rgba(0x000000, VEIL));
                }
            }
            Backdrop::World => {
                // Behind a card nothing moves: the world stands as its last tick left it.
                self.draw_world(frame, cabinet, if menu.is_some() { 1.0 } else { share });
                if menu.is_some() {
                    frame.fill(layout.playfield, rgba(0x000000, VEIL));
                }
                self.draw_hud(frame, cabinet);
            }
        }
        let deck_changed = self.draw_deck(frame, cabinet, menu.is_some());
        match menu {
            Some(Menu { card, .. }) if self.screen == Screen::Title => {
                self.title.draw_panel(frame, &card, self.chosen, self.pulse());
            }
            Some(Menu { card, .. }) => {
                let area = self.card_area(layout);
                card.draw(frame, area, self.chosen, self.pulse());
                if card.exhibit_rows > 0 {
                    let shown = ((self.age - self.opened) as f32 / UNFOLDING_TICKS as f32).min(1.0);
                    let theme = Theme::of(cabinet.memory.settings().plumage);
                    self.climb.draw(frame, card.exhibit(area), &self.run.profile, &theme, eased(shown));
                }
            }
            None => {}
        }
        if self.curtain > 0 {
            frame.fill(whole, rgba(0x000000, self.curtain));
        }
        let covered = behind == Backdrop::Box || self.curtain > 0;
        if covered {
            self.deck.painted_over();
        }
        Some(if deck_changed || covered { layout.height } else { layout.deck.y as usize })
    }

    /// The wings are under the player's thumbs, but a card is up and they rest.
    fn wings_rest(&self, cabinet: &Cabinet) -> bool {
        matches!(self.screen, Screen::Paused | Screen::Over) && cabinet.touched() && cabinet.layout.has_deck()
    }

    /// The wings under the player's thumbs. On the settings they show the plumage being chosen.
    /// True if anything was drawn.
    fn draw_deck(&mut self, frame: &mut Surface, cabinet: &Cabinet, menu_up: bool) -> bool {
        let layout = &cabinet.layout;
        let choosing = self.screen == Screen::Settings;
        if self.behind_the_card() == Backdrop::Box && !choosing {
            return false;
        }
        let (held, darting) = match &self.demo {
            Some(demo) => (demo.wings_held(), demo.darting()),
            None => {
                ([Side::Left, Side::Right].map(|side| cabinet.controls.wing_held(side)), cabinet.controls.darting())
            }
        };
        let hands = Hands {
            held,
            darting,
            strength: if choosing { 1.0 } else { self.flyer().player.wing as f32 / WING_MAX as f32 },
            resting: menu_up && !choosing,
            beat: self.beat(),
            age: self.age,
        };
        // On a frame with no deck a card has the wings' place, unless it is choosing how they look.
        let shown = cabinet.touched() && (layout.has_deck() || choosing || !menu_up);
        self.deck.draw(frame, layout, shown.then_some(&hands))
    }

    /// The world of the run, or of the film of its end, with the words that go with it.
    fn draw_world(&mut self, frame: &mut Surface, cabinet: &Cabinet, share: f64) {
        let (playfield, settings) = (cabinet.layout.playfield, cabinet.memory.settings());
        let (state, places) = match &self.film {
            Some(film) => (film.state(), film.places(share)),
            None => (&self.run.state, self.run.places(share)),
        };
        let shot = Shot {
            places: &places,
            share,
            ghost: self.run.ghost().filter(|_| self.film.is_none() && settings.ghost),
            playfield,
            beat: self.beat(),
            lively: !cabinet.calm,
            scanlines: settings.scanlines,
        };
        self.show.draw(frame, state, &shot, &settings);
        if let Some(film) = &self.film {
            let notes = FilmNotes {
                progress: film.progress(),
                open: film.open_to_take_over(),
                age: self.age,
                keys: !cabinet.touched(),
            };
            words::draw_for_last_flight(frame, playfield, &notes);
        } else if matches!(self.screen, Screen::Flying | Screen::Demo) {
            self.show.draw_news(frame, playfield);
            words::draw_for_run(frame, playfield, state);
        }
        if let Some(demo) = &self.demo {
            let device = cabinet.controls.device();
            let call = match device {
                Device::Touch => "TAP TO PLAY",
                Device::Keys => "PRESS ENTER",
                Device::Pad => "PRESS START",
            };
            words::draw_for_demo(frame, playfield, demo.tip(state, device), call, self.age);
        }
    }

    /// How the run, or the film of its end, stands.
    fn draw_hud(&self, frame: &mut Surface, cabinet: &Cabinet) {
        let notes = Notes {
            beat: self.beat(),
            touch: cabinet.touched(),
            pausable: self.film.is_some() || (self.screen == Screen::Flying && !self.run.over()),
            flight: match (&self.film, self.run.standing, self.run.tower) {
                (Some(_), ..) => "LAST FLIGHT",
                (_, Standing::Demo, _) => "DEMO",
                (_, Standing::Practice, _) => "SECOND CHANCE",
                (_, _, Tower::Daily) => "DAILY TOWER",
                _ => "SCORE",
            },
            best: cabinet.memory.records().best().map_or(0, |run| run.score),
            counts: self.film.is_none() && self.run.standing.counts(),
        };
        self.show.hud.draw(frame, &cabinet.layout, self.flyer(), &notes);
    }

    /// The state of the bird on the screen: the run's, or that of the film of its end.
    fn flyer(&self) -> &State {
        self.film.as_ref().map_or(&self.run.state, Film::state)
    }
}

/// Quick at first and gentle at the end, 0 to 1.
fn eased(share: f32) -> f32 {
    1.0 - (1.0 - share).powi(3)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Backdrop {
    Box,
    World,
}
