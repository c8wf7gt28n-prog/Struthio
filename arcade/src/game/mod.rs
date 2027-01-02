//! The game as a player meets it: it takes what the host says happened,
//! flies the run forward sixty ticks a second, and draws each frame.
mod arcade;
mod cabinet;
mod clock;
mod comeback;
mod darkroom;
mod demo;
mod film;
mod logbook;
mod run;
mod screen;
mod show;
mod words;

use crate::audio::Instrument;
use crate::gfx::{Rect, Surface};
use crate::host::{FRAME_WIDTH, Frame, Game, Request, Signal};
use crate::input::{Mode, WingPads};
use crate::ui::Title;
use crate::ui::palette::NIGHT;
use crate::view::world::{Loading, World};
use arcade::Arcade;
use cabinet::Cabinet;
use clock::Clock;

/// How many frame pixels down a thumb must flick to dart: on a phone as far as
/// in the old game.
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

/// The art and the sounds being made ready, a piece each frame: the title
/// first, to be looked at meanwhile.
#[derive(Default)]
struct Waking {
    title: Option<Title>,
    world: Loading,
    instrument: Option<Instrument>,
}

impl Waking {
    /// Makes the next piece ready; after the last, hands over what the arcade
    /// is made of.
    fn step(&mut self) -> Option<(World, Title, Instrument)> {
        if self.title.is_none() {
            self.title = Some(Title::load());
        } else if self.world.progress() < 1.0 {
            self.world.step();
        } else if self.instrument.is_none() {
            self.instrument = Some(Instrument::build());
        } else {
            return Some((
                self.world.finish()?,
                self.title.take()?,
                self.instrument.take()?,
            ));
        }
        None
    }

    /// Shows how far it has got.
    fn draw(&self, frame: &mut Surface) {
        if let Some(title) = &self.title {
            title.draw_waking(frame, self.world.progress());
        }
    }
}

impl Struthio {
    pub fn new() -> Struthio {
        let cabinet = Cabinet::new();
        Struthio {
            frame: Surface::filled(FRAME_WIDTH, cabinet.layout.height, NIGHT),
            cabinet,
            clock: Clock::default(),
            now_ms: 0.0,
            stage: Stage::Waking(Box::default()),
        }
    }

    /// Fits the frame to the room and to the hands that play in it, and puts
    /// the wings under them. True if the frame had to change for it.
    fn lay_out(&mut self) -> bool {
        self.cabinet.fit();
        let another_frame = self.frame.height() != self.cabinet.layout.height;
        if another_frame {
            self.frame =
                Surface::filled(FRAME_WIDTH, self.cabinet.layout.height, NIGHT);
        }
        self.place_wing_pads();
        another_frame
    }

    /// The wing pads are under the thumbs in flight and out of reach on a menu.
    fn place_wing_pads(&mut self) {
        let place = |spot: Rect| {
            [spot.x, spot.y, spot.w, spot.h].map(|side| side as f32)
        };
        let layout = &self.cabinet.layout;
        self.cabinet.controls.set_wing_pads(
            match self.cabinet.controls.mode() {
                Mode::Flying => WingPads {
                    left: place(layout.wings()[0]),
                    right: place(layout.wings()[1]),
                    both: place(layout.both()),
                    dart_travel: Some(DART_TRAVEL),
                },
                Mode::Menu => WingPads::OUT_OF_REACH,
            },
        );
    }

    /// Makes the next piece ready, and switches the arcade on after the last.
    fn wake(&mut self) {
        let Stage::Waking(waking) = &mut self.stage else { return };
        if let Some((world, title, instrument)) = waking.step() {
            self.stage = Stage::On(Box::new(Arcade::new(
                world,
                title,
                instrument,
                &mut self.cabinet,
            )));
        }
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
        self.cabinet.hear(&signal);
        if let Stage::On(arcade) = &mut self.stage {
            if upright != self.cabinet.upright() {
                // Nobody can fly while they turn the phone in their hands.
                arcade.look_away(&mut self.cabinet);
            }
            if arcade.hear(&signal, &mut self.cabinet) {
                return;
            }
        }
        self.cabinet.controls.hear(&signal, self.now_ms);
    }

    fn frame(&mut self, now_ms: f64) -> Option<Frame<'_>> {
        self.now_ms = now_ms;
        let ticks = self.clock.ticks_due(now_ms);
        self.wake();
        if let Stage::On(arcade) = &mut self.stage {
            arcade.begin_frame(now_ms);
            (0..ticks).for_each(|_| arcade.tick(&mut self.cabinet));
        }
        // The parts of the picture move only once a tick has heard every touch
        // where it was made.
        let waking = matches!(self.stage, Stage::Waking(_));
        let another_frame = (ticks > 0 || waking) && self.lay_out();
        let fresh_rows = match &mut self.stage {
            Stage::Waking(waking) => {
                waking.draw(&mut self.frame);
                self.frame.height()
            }
            Stage::On(arcade) => {
                if another_frame {
                    arcade.stir();
                }
                arcade.draw(
                    &mut self.frame,
                    &self.cabinet,
                    self.clock.share(),
                )?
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
