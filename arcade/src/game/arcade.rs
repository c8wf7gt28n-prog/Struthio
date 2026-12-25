//! The arcade once it is switched on: the screens, the run on the cabinet,
//! and what each tick and each frame do with them.
use super::cabinet::Cabinet;
use super::run::{Run, Standing, Tower};
use super::screen::{Act, Ending, Facts, Menu, Screen, Setting};
use super::show::Show;
use super::words::{self, Film};
use crate::audio::{Director, Instrument, Moment};
use crate::flight::{self, Flight, Replay, Verdict, Verification};
use crate::gfx::colour::{BLACK, rgba};
use crate::gfx::{Rect, Stamp, Surface};
use crate::host::{FRAME_WIDTH, Request};
use crate::input::{Bird, Mode, Move};
use crate::save::{Run as Entry, Settings};
use crate::sim::event::Event;
use crate::sim::rules::WING_MAX;
use crate::sim::state::{Flap, Side};
use crate::sim::{Input, State};
use crate::ui::deck::Hands;
use crate::ui::hud::{self, Notes};
use crate::ui::{Deck, Layout};
use crate::view::camera::{Camera, View};
use crate::view::world::{Shot, World};

/// Rows at the foot of the title that its card takes, and rows over which the poster darkens into it.
const TITLE_CARD_ROWS: i32 = 560;
const TITLE_VEIL_ROWS: i32 = 220;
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
/// Ticks of a stored flight flown again each tick, until it is proven.
const PROOF_TICKS: usize = 1500;
/// A menu that nobody is touching is drawn once in so many ticks: only its lit choice moves.
const RESTFUL_TICKS: u64 = 3;

/// Everything that exists once the art is loaded.
pub struct Arcade {
    show: Show,
    deck: Deck,
    /// The title's picture, as wide as the frame.
    poster: Surface,
    /// The run on the cabinet. Before the first START it is one that nobody flies.
    run: Run,
    screen: Screen,
    /// The screen that the records and the settings go back to.
    came_from: Screen,
    /// Which choice of the card is lit.
    chosen: usize,
    /// The end of the run being shown again.
    film: Option<Showing>,
    ending: Ending,
    /// The best flights on record, whose ghosts fly beside new runs: on fresh towers, and on today's.
    best: Option<Flight>,
    best_today: Option<Flight>,
    /// The stored best flight, being flown again before it is trusted.
    unproven: Option<Verification>,
    /// Ticks since switching on: the clock of the menus.
    age: u64,
    /// How dark the curtain is: a screen opens from black.
    curtain: u8,
    /// The next picture is wanted at once: the player did something, or the frame changed.
    stirred: bool,
    now_ms: f64,
    /// Where the music was in its loop when the host last said, and when that was.
    music: Option<(f64, f64)>,
}

/// A replay on the screen, with a camera of its own.
struct Showing {
    replay: Replay,
    camera: Camera,
    view: View,
}

impl Arcade {
    /// Switches on: teaches the host the game's sounds and takes up what the cabinet remembers.
    pub fn new(world: World, poster: Surface, instrument: &Instrument, cabinet: &mut Cabinet) -> Arcade {
        cabinet.requests.extend(instrument.lessons());
        let mut arcade = Arcade {
            show: Show::new(world, Director::new(instrument)),
            deck: Deck::new(cabinet.memory.settings().plumage),
            poster,
            run: Run::new(1, Tower::Fresh, None),
            screen: Screen::Title,
            came_from: Screen::Title,
            chosen: 0,
            film: None,
            ending: Ending::Plain,
            best: None,
            best_today: None,
            unproven: cabinet.memory.best_flight().and_then(|text| flight::read(text).ok()),
            age: 0,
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
            _ => {
                if self.behind_the_card() == Backdrop::Poster {
                    self.show.world.idle(self.beat());
                }
                self.listen(cabinet);
            }
        }
    }

    /// Hands the host what the tick or the frame asked of it.
    pub fn leave_requests(&mut self, cabinet: &mut Cabinet) {
        cabinet.requests.extend(self.show.director.requests());
        cabinet.requests.extend(cabinet.memory.requests());
    }

    fn fly(&mut self, cabinet: &mut Cabinet) {
        let input = cabinet.controls.tick(Bird::of(&self.run.state));
        self.fly_tick(&input, cabinet);
        if self.run.over() {
            self.end_run(cabinet);
        } else if cabinet.controls.moves().contains(&Move::Pause) {
            self.pause(cabinet);
        }
    }

    /// One tick of the run, shown, heard and remembered.
    fn fly_tick(&mut self, input: &Input, cabinet: &mut Cabinet) {
        let events = self.run.fly(input);
        let beat = self.beat();
        let buzzes = cabinet.memory.settings().vibration.then_some(&mut cabinet.requests);
        self.show.tick(&self.run.state, &events, beat, buzzes);
        if events.iter().any(|event| matches!(event, Event::PlayerDeath(_))) {
            cabinet.controls.let_go();
        }
        if events.iter().any(|event| matches!(event, Event::Checkpoint(_))) {
            self.remember_run(cabinet);
        }
    }

    /// A second chance is never saved: it would be continued as if it were the run.
    fn remember_run(&self, cabinet: &mut Cabinet) {
        if self.run.standing != Standing::Practice {
            cabinet.memory.save_run(&self.run.state);
        }
    }

    fn pause(&mut self, cabinet: &mut Cabinet) {
        self.remember_run(cabinet);
        self.show.director.moment(Moment::Pause);
        self.open(Screen::Paused, cabinet);
    }

    /// The run is over, by the rules or by choice: it goes on record.
    fn end_run(&mut self, cabinet: &mut Cabinet) {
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
        let Some(showing) = &mut self.film else { return self.end_film(cabinet) };
        if flapped && showing.replay.open_to_take_over() {
            return self.take_over(cabinet);
        }
        if skipped || showing.replay.finished() {
            return self.end_film(cabinet);
        }
        let events = showing.replay.step();
        showing.view = showing.camera.follow(showing.replay.state());
        self.show.tick(showing.replay.state(), &events, beat, None);
    }

    fn end_film(&mut self, cabinet: &mut Cabinet) {
        self.film = None;
        self.show.director.moment(Moment::GameOver);
        self.open(Screen::Over, cabinet);
    }

    /// The player flapped in LAST FLIGHT: the run goes on from that moment, for practice.
    fn take_over(&mut self, cabinet: &mut Cabinet) {
        let Some(showing) = self.film.take() else { return };
        self.run = Run::second_chance(showing.replay.take_over(), self.run.tower);
        self.show.director.moment(Moment::RunStart);
        self.open(Screen::Flying, cabinet);
        // The beat that took the wings back is the first of the second chance.
        self.fly_tick(&Input { flap: Some(Flap::Straight), ..Input::default() }, cabinet);
        self.show.announce(words::second_chance());
    }

    /// Takes the player's moves on a menu.
    fn listen(&mut self, cabinet: &mut Cabinet) {
        let Some(menu) = self.screen.menu(&self.facts(cabinet)) else { return };
        let spots = menu.card.spots(self.card_area(&cabinet.layout));
        let choices = menu.acts.len().max(1);
        for made in cabinet.controls.moves() {
            self.stirred = true;
            let act = match made {
                Move::Up | Move::Down => {
                    self.chosen = (self.chosen + if made == Move::Up { choices - 1 } else { 1 }) % choices;
                    self.show.director.moment(Moment::MenuMove);
                    None
                }
                Move::Left | Move::Right => match menu.acts.get(self.chosen) {
                    Some(Act::Turn(setting)) => {
                        self.turn(*setting, made == Move::Right, cabinet);
                        None
                    }
                    _ => None,
                },
                Move::Accept => menu.acts.get(self.chosen).copied(),
                Move::Back | Move::Pause => menu.back,
                Move::Tap { x, y } => {
                    let tapped = spots.iter().position(|spot| spot.contains(x as i32, y as i32));
                    self.chosen = tapped.unwrap_or(self.chosen);
                    tapped.map(|tapped| menu.acts[tapped])
                }
            };
            if let Some(act) = act {
                return self.perform(act, cabinet);
            }
        }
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
            Act::EndRun => self.end_run(cabinet),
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
                self.open(self.came_from, cabinet);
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
        self.show.begin();
        self.show.director.moment(Moment::RunStart);
        self.remember_run(cabinet);
        self.curtain = 255;
        self.open(Screen::Flying, cabinet);
    }

    fn roll_film(&mut self, cabinet: &mut Cabinet) {
        let Some(replay) = self.run.last_flight() else { return };
        let mut camera = Camera::new();
        let view = camera.follow(replay.state());
        self.film = Some(Showing { replay, camera, view });
        self.show.begin();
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
    }

    fn open(&mut self, screen: Screen, cabinet: &mut Cabinet) {
        // Back from the settings to a pause leaves the choice where it was: on SETTINGS.
        self.chosen = if screen == Screen::Paused && self.screen == Screen::Settings { 1 } else { 0 };
        self.screen = screen;
        self.stirred = true;
        cabinet.controls.set_mode(if screen == Screen::Flying { Mode::Flying } else { Mode::Menu });
        if let Some(Menu { card, .. }) = screen.menu(&self.facts(cabinet)) {
            let lines: Vec<&str> = card.lines.iter().map(|(line, _)| line.as_str()).collect();
            cabinet.requests.push(Request::Announce(format!("{}. {}", card.heading, lines.join(". "))));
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

    /// What lies behind the card of this screen: the poster before a run, the world after.
    fn behind_the_card(&self) -> Backdrop {
        let before_a_run = |screen| matches!(screen, Screen::Title);
        match self.screen {
            Screen::Title => Backdrop::Poster,
            Screen::Records | Screen::Settings if before_a_run(self.came_from) => Backdrop::Poster,
            _ => Backdrop::World,
        }
    }

    fn card_area(&self, layout: &Layout) -> Rect {
        match self.screen {
            Screen::Title => Rect::new(0, layout.height as i32 - TITLE_CARD_ROWS, FRAME_WIDTH as i32, TITLE_CARD_ROWS),
            _ => layout.playfield,
        }
    }

    /// Draws the frame for the screen the player is on. Answers how many of its rows, from the top, may
    /// have changed; none if the picture would only be the last one again.
    pub fn draw(&mut self, frame: &mut Surface, cabinet: &Cabinet) -> Option<usize> {
        let layout = &cabinet.layout;
        let menu = self.screen.menu(&self.facts(cabinet));
        let stirred = std::mem::take(&mut self.stirred) || self.curtain > 0;
        if menu.is_some() && !stirred && !self.age.is_multiple_of(RESTFUL_TICKS) {
            return None;
        }
        let whole = Rect::new(0, 0, FRAME_WIDTH as i32, layout.height as i32);
        let behind = self.behind_the_card();
        match behind {
            Backdrop::Poster => self.draw_poster(frame, whole, layout),
            Backdrop::World => {
                self.draw_world(frame, cabinet);
                if menu.is_some() {
                    frame.fill(layout.playfield, rgba(0x000000, VEIL));
                }
            }
        }
        let deck_changed = self.draw_deck(frame, cabinet, menu.is_some());
        if let Some(Menu { card, .. }) = menu {
            card.draw(frame, self.card_area(layout), self.chosen, self.pulse());
        }
        if self.curtain > 0 {
            frame.fill(whole, rgba(0x000000, self.curtain));
        }
        let covered = behind == Backdrop::Poster || self.curtain > 0;
        if covered {
            self.deck.painted_over();
        }
        Some(if deck_changed || covered { layout.height } else { layout.deck.y as usize })
    }

    /// The wings under the player's thumbs. On the settings they show the plumage being chosen.
    /// True if anything was drawn.
    fn draw_deck(&mut self, frame: &mut Surface, cabinet: &Cabinet, menu_up: bool) -> bool {
        let layout = &cabinet.layout;
        let choosing = self.screen == Screen::Settings;
        if self.behind_the_card() == Backdrop::Poster && !choosing {
            return false;
        }
        let flyer = self.film.as_ref().map_or(&self.run.state, |showing| showing.replay.state());
        let hands = Hands {
            held: [Side::Left, Side::Right].map(|side| cabinet.controls.wing_held(side)),
            darting: cabinet.controls.darting(),
            strength: if choosing { 1.0 } else { flyer.player.wing as f32 / WING_MAX as f32 },
            resting: menu_up && !choosing,
            beat: self.beat(),
            age: self.age,
        };
        // On a frame with no deck a card has the wings' place, unless it is choosing how they look.
        let shown = cabinet.touched() && (layout.has_deck() || choosing || !menu_up);
        self.deck.draw(frame, layout, shown.then_some(&hands))
    }

    fn draw_poster(&self, frame: &mut Surface, whole: Rect, layout: &Layout) {
        frame.fill(whole, BLACK);
        frame.stamp(&self.poster, 0, 0, Stamp::REPLACE);
        if self.screen == Screen::Title {
            let card = self.card_area(layout);
            frame.shade(Rect::new(0, card.y - TITLE_VEIL_ROWS, whole.w, TITLE_VEIL_ROWS), 0, rgba(0x000000, VEIL));
            frame.fill(card, rgba(0x000000, VEIL));
        } else {
            frame.fill(whole, rgba(0x000000, VEIL));
        }
    }

    /// The world of the run, or of the film of its end, with the HUD and the words that go with it.
    fn draw_world(&mut self, frame: &mut Surface, cabinet: &Cabinet) {
        let (layout, settings, beat) = (&cabinet.layout, cabinet.memory.settings(), self.beat());
        let filming = self.film.as_ref().filter(|_| self.screen == Screen::LastFlight);
        let (state, view): (&State, View) = match filming {
            Some(showing) => (showing.replay.state(), showing.view),
            None => (&self.run.state, self.run.view),
        };
        let ghost = self.run.ghost().filter(|_| filming.is_none() && settings.ghost);
        let shot = Shot {
            ghost,
            playfield: layout.playfield,
            view,
            beat,
            lively: !cabinet.calm,
            scanlines: settings.scanlines,
        };
        self.show.draw(frame, state, &shot, &settings);
        let flight = match (filming.is_some(), self.run.standing, self.run.tower) {
            (true, ..) => "LAST FLIGHT",
            (_, Standing::Practice, _) => "SECOND CHANCE",
            (_, _, Tower::Daily) => "DAILY TOWER",
            _ => "SCORE",
        };
        hud::draw(frame, layout, state, &Notes { beat, touch: cabinet.touched(), flight });
        match (self.screen, filming) {
            (Screen::Flying, _) => words::draw_for_run(frame, layout.playfield, state),
            (Screen::LastFlight, Some(showing)) => {
                let film = Film {
                    progress: showing.replay.progress(),
                    open: showing.replay.open_to_take_over(),
                    age: self.age,
                    keys: !cabinet.touched(),
                };
                words::draw_for_last_flight(frame, layout.playfield, &film);
            }
            _ => {}
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Backdrop {
    Poster,
    World,
}
