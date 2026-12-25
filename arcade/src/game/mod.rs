//! The game as a player meets it: it takes what the host says happened,
//! flies the run forward sixty ticks a second, and draws each frame.
mod arcade;
mod cabinet;
mod clock;
mod demo;
mod film;
mod run;
mod screen;
mod show;
mod words;

use crate::art::decode;
use crate::audio::Instrument;
use crate::gfx::colour::BLACK;
use crate::gfx::{Align, Lettering, Rect, Surface};
use crate::host::{FRAME_WIDTH, Frame, Game, Phase, Request, Signal};
use crate::input::{self, Controls, Device, Mode, WingPads};
use crate::save::Seat;
use crate::ui::Title;
use crate::ui::hud;
use crate::ui::palette::{CYAN, DIM, GOLD, GOLD_DEEP, GOLD_PALE, INK};
use crate::view::world::{Loading, World};
use arcade::Arcade;
use cabinet::Cabinet;
use clock::Clock;

const CENTRE: i32 = FRAME_WIDTH as i32 / 2;
/// The pieces to make ready: the world's, the title, and the sounds.
const WAKING_STEPS: usize = Loading::STEPS + 2;
/// How many frame pixels down a thumb must flick to dart: on a phone as far as in the old game.
const DART_TRAVEL: f32 = 22.0;

/// STRUTHIO, ready for a host to run.
pub struct Struthio {
    cabinet: Cabinet,
    frame: Surface,
    clock: Clock,
    /// The time of the frame being made, on the host's clock.
    now_ms: f64,
    stage: Stage,
}

enum Stage {
    Waking(Box<Waking>),
    On(Box<Arcade>),
}

/// The art and the sounds being made ready, a piece each frame.
#[derive(Default)]
struct Waking {
    world: Loading,
    title: Option<Title>,
    instrument: Option<Instrument>,
    /// The loading screen has been seen, so a slow step may begin.
    shown: bool,
}

impl Waking {
    fn done(&self) -> usize {
        self.world.done() + usize::from(self.title.is_some()) + usize::from(self.instrument.is_some())
    }

    /// Makes the next piece ready; after the last, hands over what the arcade is made of.
    fn step(&mut self) -> Option<(World, Title, Instrument)> {
        if !self.shown {
            self.shown = true;
        } else if self.title.is_none() {
            self.title = Some(Title::new(&decode(include_bytes!("../../assets/art/hero-art.webp"))));
        } else if self.world.done() < Loading::STEPS {
            self.world.step();
        } else if self.instrument.is_none() {
            self.instrument = Some(Instrument::build());
        } else {
            return Some((self.world.finish()?, self.title.take()?, self.instrument.take()?));
        }
        None
    }
}

impl Struthio {
    pub fn new() -> Struthio {
        let cabinet = Cabinet::new();
        Struthio {
            frame: Surface::filled(FRAME_WIDTH, cabinet.layout.height, BLACK),
            cabinet,
            clock: Clock::default(),
            now_ms: 0.0,
            stage: Stage::Waking(Box::default()),
        }
    }

    fn flag(&mut self, name: &str, value: &str) {
        match name {
            "desk" => self.cabinet.sit(Seat::from_flag(value)),
            "touch" if !self.cabinet.at_desk() => self.cabinet.controls = Controls::new(Device::Touch),
            "calm" => self.cabinet.calm = true,
            "seed" => self.cabinet.seeds.asked = value.parse().ok(),
            "date" => self.cabinet.seeds.today = value.to_string(),
            _ => {}
        }
    }

    /// Fits the frame to the room and to the hands that play in it, and puts the wings under them.
    /// True if the frame had to change for it.
    fn lay_out(&mut self) -> bool {
        self.cabinet.fit();
        let another_frame = self.frame.height() != self.cabinet.layout.height;
        if another_frame {
            self.frame = Surface::filled(FRAME_WIDTH, self.cabinet.layout.height, BLACK);
        }
        self.place_wing_pads();
        another_frame
    }

    /// The wing pads are under the thumbs in flight and out of reach on a menu.
    fn place_wing_pads(&mut self) {
        let place = |spot: Rect| [spot.x, spot.y, spot.w, spot.h].map(|side| side as f32);
        let layout = &self.cabinet.layout;
        self.cabinet.controls.set_wing_pads(match self.cabinet.controls.mode() {
            Mode::Flying => WingPads {
                left: place(layout.wings[0]),
                right: place(layout.wings[1]),
                both: place(layout.both),
                dart_travel: Some(DART_TRAVEL),
            },
            Mode::Menu => WingPads::OUT_OF_REACH,
        });
    }

    /// Makes the next piece ready, and switches the arcade on after the last.
    fn wake(&mut self) {
        let Stage::Waking(waking) = &mut self.stage else { return };
        if let Some((world, title, instrument)) = waking.step() {
            self.stage = Stage::On(Box::new(Arcade::new(world, title, &instrument, &mut self.cabinet)));
        }
    }

    fn draw_waking(&mut self, done: usize) {
        let whole = Rect::new(0, 0, FRAME_WIDTH as i32, self.cabinet.layout.height as i32);
        self.frame.fill(whole, BLACK);
        let middle = whole.h / 2;
        let name = Lettering::plain(13, GOLD).shaded(GOLD_PALE, GOLD_DEEP).edged(INK).chiselled();
        self.frame.write("STRUTHIO", CENTRE, middle - 110, Align::Centre, &name);
        let bar = Rect::new(CENTRE - 200, middle + 30, 400, 12);
        self.frame.outline(bar.grown(4), 2, DIM);
        self.frame.fill(Rect::new(bar.x, bar.y, bar.w * done as i32 / WAKING_STEPS as i32, bar.h), CYAN);
        self.frame.write("WAKING THE BIRDS", CENTRE, middle + 70, Align::Centre, &Lettering::plain(3, CYAN));
    }
}

impl Default for Struthio {
    fn default() -> Struthio {
        Struthio::new()
    }
}

impl Game for Struthio {
    fn signal(&mut self, signal: Signal) {
        if self.cabinet.at_desk() && matches!(signal, Signal::Pointer { .. }) {
            return;
        }
        let upright = self.cabinet.upright();
        self.cabinet.memory.hear(&signal);
        self.cabinet.hear(&signal);
        // Nobody can fly while they turn the phone in their hands.
        if let (Stage::On(arcade), true) = (&mut self.stage, upright != self.cabinet.upright()) {
            arcade.look_away(&mut self.cabinet);
        }
        match &signal {
            Signal::Flag { name, value } => self.flag(name, value),
            Signal::Entropy(entropy) => self.cabinet.seeds.entropy = (*entropy).max(1),
            Signal::MusicAt(at_ms) => {
                if let Stage::On(arcade) = &mut self.stage {
                    arcade.hear_music(*at_ms);
                }
            }
            Signal::Focus(here) => {
                if let Stage::On(arcade) = &mut self.stage {
                    // While it was hidden the host may have lost the picture.
                    arcade.stir();
                    if !here {
                        arcade.look_away(&mut self.cabinet);
                    }
                }
            }
            Signal::Key { code, down: true, repeat: false } if self.cabinet.at_desk() && input::is_wing_key(code) => {
                if let Stage::On(arcade) = &mut self.stage {
                    arcade.press_wing(&mut self.cabinet);
                }
            }
            Signal::Pointer { phase: Phase::Down, x, y, .. }
                if hud::pause_spot(&self.cabinet.layout).contains(*x as i32, *y as i32) =>
            {
                if let Stage::On(arcade) = &mut self.stage
                    && arcade.press_pause(&mut self.cabinet)
                {
                    return;
                }
            }
            _ => {}
        }
        self.cabinet.controls.signal(&signal, self.now_ms);
    }

    fn frame(&mut self, now_ms: f64) -> Option<Frame<'_>> {
        self.now_ms = now_ms;
        let ticks = self.clock.ticks_due(now_ms);
        if let Stage::On(arcade) = &mut self.stage {
            arcade.begin_frame(now_ms);
            (0..ticks).for_each(|_| arcade.tick(&mut self.cabinet));
        }
        // The parts of the picture move only once a tick has heard every touch where it was made.
        let another_frame = ticks > 0 && self.lay_out();
        let fresh_rows = match &mut self.stage {
            Stage::Waking(waking) => {
                let done = waking.done();
                self.lay_out();
                self.draw_waking(done);
                self.wake();
                self.frame.height()
            }
            Stage::On(arcade) => {
                if another_frame {
                    arcade.stir();
                }
                arcade.draw(&mut self.frame, &self.cabinet, self.clock.share())?
            }
        };
        Some(Frame { picture: &self.frame, fresh_rows })
    }

    fn requests(&mut self) -> Vec<Request> {
        if let Stage::On(arcade) = &mut self.stage {
            arcade.leave_requests(&mut self.cabinet);
        }
        std::mem::take(&mut self.cabinet.requests)
    }
}
