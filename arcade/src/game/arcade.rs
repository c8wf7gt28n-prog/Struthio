//! The arcade once it is switched on: the screens, the run being flown, and
//! what is drawn for each.
use super::screen::{Act, Facts, Menu, Screen};
use crate::gfx::colour::{BLACK, rgba};
use crate::gfx::{Rect, Stamp, Surface};
use crate::host::{FRAME_WIDTH, Music, Request};
use crate::input::{Bird, Controls, Device, Mode, Move};
use crate::sim::event::Event;
use crate::sim::state::{Shell, Side};
use crate::sim::{State, step};
use crate::ui::hud::{self, Notes};
use crate::ui::palette::INK;
use crate::ui::{Layout, deck};
use crate::view::camera::{Camera, View};
use crate::view::world::{Shot, World};

/// Rows at the foot of the title that its card takes.
const TITLE_CARD_ROWS: i32 = 420;
/// Rows over which the poster darkens into the card.
const TITLE_VEIL_ROWS: i32 = 220;
/// How dark a card's veil is, of 255.
const VEIL: u8 = 205;
/// What the curtain loses each tick as a screen opens from black.
const CURTAIN_LIFT: u8 = 17;
/// The music is 120 beats a minute.
const BEAT_MS: f64 = 500.0;
/// How quickly a beat's pulse dies away: the old game's own figure.
const BEAT_DECAY: f64 = 9.2;
/// The music's level and brightness while flying, and on a menu.
const MUSIC_FLYING: (f32, f32) = (0.6, 1.0);
const MUSIC_ON_A_MENU: (f32, f32) = (0.42, 0.35);
const MUSIC_GLIDE_MS: u16 = 600;

/// Everything that exists once the art is loaded.
pub struct Arcade {
    world: World,
    /// The title's picture, as wide as the frame.
    poster: Surface,
    run: Run,
    screen: Screen,
    /// Which choice of the card is lit.
    chosen: usize,
    /// The best score of this visit.
    best: i64,
    seeds: Seeds,
    /// Ticks since switching on: the clock of the menus.
    age: u64,
    /// How dark the curtain is: a screen opens from black.
    curtain: u8,
    /// Where the music is, in milliseconds, when it is playing.
    music_ms: Option<f64>,
    /// Shown to a player who asked for less motion.
    pub lively: bool,
}

/// One climb of the tower.
struct Run {
    state: State,
    camera: Camera,
    view: View,
    daily: bool,
}

impl Run {
    fn new(seed: u32, daily: bool) -> Run {
        let state = State::new(seed.max(1));
        let mut camera = Camera::new();
        let view = camera.follow(&state);
        Run { state, camera, view, daily }
    }
}

/// Where seeds for new runs come from.
pub struct Seeds {
    /// Randomness from the host, stirred for every run.
    pub entropy: u32,
    /// A seed asked for by whoever launched the game.
    pub asked: Option<u32>,
    /// Today's date, as the host wrote it.
    pub today: String,
}

impl Seeds {
    /// A seed nobody has flown.
    fn fresh(&mut self) -> u32 {
        // One step of xorshift: every run of a visit gets its own tower.
        self.entropy ^= self.entropy << 13;
        self.entropy ^= self.entropy >> 17;
        self.entropy ^= self.entropy << 5;
        self.asked.unwrap_or(self.entropy)
    }

    /// The seed of today's tower: the same for everyone, all day.
    fn daily(&self) -> u32 {
        self.today.bytes().fold(0x811C_9DC5_u32, |hash, byte| (hash ^ u32::from(byte)).wrapping_mul(0x0100_0193))
    }
}

impl Arcade {
    pub fn new(world: World, poster: Surface, seeds: Seeds) -> Arcade {
        let run = Run::new(1, false);
        Arcade {
            world,
            poster,
            run,
            screen: Screen::Title,
            chosen: 0,
            best: 0,
            seeds,
            age: 0,
            curtain: 255,
            music_ms: None,
            lively: true,
        }
    }

    /// The host says where the music is.
    pub fn hear_music(&mut self, at_ms: f64) {
        self.music_ms = at_ms.is_finite().then_some(at_ms);
    }

    /// The player's attention went elsewhere.
    pub fn look_away(&mut self, controls: &mut Controls, requests: &mut Vec<Request>) {
        if self.screen == Screen::Flying {
            self.open(Screen::Paused, controls, requests);
        }
    }

    /// A finger pressed where the HUD says to pause.
    pub fn press_pause(&mut self, controls: &mut Controls, requests: &mut Vec<Request>) -> bool {
        let flying = self.screen == Screen::Flying;
        if flying {
            self.open(Screen::Paused, controls, requests);
        }
        flying
    }

    /// One tick of the arcade: the run flies, or a menu listens.
    pub fn tick(&mut self, controls: &mut Controls, layout: &Layout, requests: &mut Vec<Request>) {
        self.age += 1;
        self.curtain = self.curtain.saturating_sub(CURTAIN_LIFT);
        let beat = self.beat();
        match self.screen {
            Screen::Flying => self.fly(controls, beat, requests),
            Screen::Paused => self.listen(controls, layout, requests),
            Screen::Title | Screen::Over => {
                self.world.tick(&[], beat);
                self.listen(controls, layout, requests);
            }
        }
    }

    fn fly(&mut self, controls: &mut Controls, beat: f32, requests: &mut Vec<Request>) {
        let input = controls.tick(Bird::of(&self.run.state));
        let events = step(&mut self.run.state, &input);
        self.run.view = self.run.camera.follow(&self.run.state);
        self.world.tick(&events, beat);
        if events.iter().any(|event| matches!(event, Event::PlayerDeath(_))) {
            controls.let_go();
        }
        if self.run.state.shell == Shell::GameOver {
            self.open(Screen::Over, controls, requests);
        } else if controls.moves().contains(&Move::Pause) {
            self.open(Screen::Paused, controls, requests);
        }
    }

    /// Takes the player's moves on a menu.
    fn listen(&mut self, controls: &mut Controls, layout: &Layout, requests: &mut Vec<Request>) {
        let Some(menu) = self.screen.menu(&self.facts(controls)) else { return };
        let spots = menu.card.spots(self.card_area(layout));
        for made in controls.moves() {
            let choices = menu.acts.len().max(1);
            let act = match made {
                Move::Up => {
                    self.chosen = (self.chosen + choices - 1) % choices;
                    None
                }
                Move::Down => {
                    self.chosen = (self.chosen + 1) % choices;
                    None
                }
                Move::Accept => menu.acts.get(self.chosen).copied(),
                Move::Back | Move::Pause => menu.back,
                Move::Tap { x, y } => {
                    spots.iter().position(|spot| spot.contains(x as i32, y as i32)).map(|tapped| menu.acts[tapped])
                }
                Move::Left | Move::Right => None,
            };
            if let Some(act) = act {
                self.perform(act, controls, requests);
                return;
            }
        }
    }

    fn perform(&mut self, act: Act, controls: &mut Controls, requests: &mut Vec<Request>) {
        match act {
            Act::Start | Act::Daily => {
                self.keep_record();
                let daily = act == Act::Daily;
                self.run = Run::new(if daily { self.seeds.daily() } else { self.seeds.fresh() }, daily);
                self.curtain = 255;
                self.open(Screen::Flying, controls, requests);
            }
            Act::Resume => self.open(Screen::Flying, controls, requests),
            Act::EndRun => self.open(Screen::Over, controls, requests),
            Act::ToTitle => {
                self.keep_record();
                self.curtain = 255;
                self.open(Screen::Title, controls, requests);
            }
        }
    }

    /// A run that is over and beat the best becomes the best.
    fn keep_record(&mut self) {
        if self.screen == Screen::Over {
            self.best = self.best.max(self.run.state.score);
        }
    }

    fn open(&mut self, screen: Screen, controls: &mut Controls, requests: &mut Vec<Request>) {
        self.screen = screen;
        self.chosen = 0;
        controls.set_mode(if screen == Screen::Flying { Mode::Flying } else { Mode::Menu });
        let (gain, brightness) = if screen == Screen::Flying { MUSIC_FLYING } else { MUSIC_ON_A_MENU };
        requests.push(Request::Music(Music { playing: true, gain, brightness, glide_ms: MUSIC_GLIDE_MS }));
    }

    fn facts(&self, controls: &Controls) -> Facts {
        Facts {
            score: self.run.state.score,
            round: self.run.state.climb.round,
            best: self.best,
            daily: self.run.daily,
            keys: controls.device() != Device::Touch,
        }
    }

    /// The music's beat: 1 as it lands, dying away before the next.
    fn beat(&self) -> f32 {
        self.music_ms.map_or(0.0, |at| (-(at.rem_euclid(BEAT_MS) / BEAT_MS) * BEAT_DECAY).exp() as f32)
    }

    /// A slow pulse for the lit choice of a card, 0 to 1.
    fn pulse(&self) -> f32 {
        0.5 + 0.5 * (self.age as f32 / 14.0).sin()
    }

    fn card_area(&self, layout: &Layout) -> Rect {
        match self.screen {
            Screen::Title => Rect::new(0, layout.height as i32 - TITLE_CARD_ROWS, FRAME_WIDTH as i32, TITLE_CARD_ROWS),
            _ => layout.playfield,
        }
    }

    /// Draws the frame for the screen the player is on.
    pub fn draw(&mut self, frame: &mut Surface, layout: &Layout, controls: &Controls) {
        let whole = Rect::new(0, 0, FRAME_WIDTH as i32, layout.height as i32);
        if self.screen == Screen::Title {
            frame.fill(whole, BLACK);
            frame.stamp(&self.poster, 0, 0, Stamp::REPLACE);
            let card = self.card_area(layout);
            frame.shade(Rect::new(0, card.y - TITLE_VEIL_ROWS, whole.w, TITLE_VEIL_ROWS), 0, rgba(0x000000, VEIL));
            frame.fill(card, rgba(0x000000, VEIL));
        } else {
            let touch = controls.device() == Device::Touch;
            let shot = Shot {
                ghost: None,
                playfield: layout.playfield,
                view: self.run.view,
                beat: self.beat(),
                lively: self.lively,
            };
            self.world.draw(frame, &self.run.state, &shot);
            frame.shade(layout.deck, INK, BLACK);
            if touch && self.screen == Screen::Flying {
                deck::draw(frame, layout, [Side::Left, Side::Right].map(|side| controls.wing_held(side)));
            }
            hud::draw(frame, layout, &self.run.state, &Notes { beat: shot.beat, touch, daily: self.run.daily });
            if self.screen == Screen::Flying {
                super::words::draw(frame, layout.playfield, &self.run.state);
            } else {
                frame.fill(layout.playfield, rgba(0x000000, VEIL));
            }
        }
        if let Some(Menu { card, .. }) = self.screen.menu(&self.facts(controls)) {
            card.draw(frame, self.card_area(layout), self.chosen, self.pulse());
        }
        if self.curtain > 0 {
            frame.fill(whole, rgba(0x000000, self.curtain));
        }
    }
}
