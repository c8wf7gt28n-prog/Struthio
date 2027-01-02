//! The game as a player meets it: it takes what the host says happened,
//! flies the run forward sixty ticks a second, and draws each frame.
mod arcade;
mod cabinet;
mod cards;
mod clock;
mod comeback;
mod darkroom;
mod demo;
mod last_flight;
mod logbook;
mod run;
mod screen;
mod seeds;
mod setting;
mod show;
mod waking;
mod words;

use crate::gfx::Surface;
use crate::host::{FRAME_WIDTH, Frame, Game, Request, Signal};
use crate::ui::palette::NIGHT;
use arcade::Arcade;
use cabinet::Cabinet;
use clock::Clock;
use waking::Waking;

/// STRUTHIO, ready for a host to run.
pub struct Struthio {
    cabinet: Cabinet,
    frame: Surface,
    clock: Clock,
    /// What the arcade is made of, while it is being made ready, and then the
    /// arcade. Each is some 200 000 bytes: too many to hand about.
    waking: Box<Waking>,
    arcade: Option<Box<Arcade>>,
}

impl Game for Struthio {
    fn signal(&mut self, signal: Signal) {
        if self.cabinet.at_desk() && matches!(signal, Signal::Pointer { .. }) {
            return;
        }
        let upright = self.cabinet.upright();
        self.cabinet.hear(&signal);
        if let Some(arcade) = &mut self.arcade {
            if upright != self.cabinet.upright() {
                // Nobody can fly while they turn the phone in their hands.
                arcade.look_away(&mut self.cabinet);
            }
            if arcade.hear(&signal, &mut self.cabinet) {
                return;
            }
        }
        self.cabinet.controls.hear(&signal, self.clock.now_ms());
    }

    fn frame(&mut self, now_ms: f64) -> Option<Frame<'_>> {
        let ticks = self.clock.ticks_due(now_ms);
        if self.arcade.is_none() {
            self.arcade = self.waking.step(&mut self.cabinet);
        }
        let Some(arcade) = &mut self.arcade else {
            self.cabinet.lay_out(&mut self.frame);
            self.waking.draw(&mut self.frame);
            let fresh_rows = self.frame.height();
            return Some(Frame { picture: &self.frame, fresh_rows });
        };

        arcade.begin_frame(now_ms);
        (0..ticks).for_each(|_| arcade.tick(&mut self.cabinet));
        // The parts of the picture move only once a tick has heard every touch
        // where it was made.
        if ticks > 0 && self.cabinet.lay_out(&mut self.frame) {
            arcade.stir();
        }
        let share = self.clock.share();
        let fresh_rows = arcade.draw(&mut self.frame, &self.cabinet, share)?;
        Some(Frame { picture: &self.frame, fresh_rows })
    }

    fn requests(&mut self) -> Vec<Request> {
        if let Some(arcade) = &mut self.arcade {
            arcade.leave_requests(&mut self.cabinet);
        }
        std::mem::take(&mut self.cabinet.requests)
    }
}

impl Struthio {
    pub fn new() -> Struthio {
        let cabinet = Cabinet::new();
        Struthio {
            frame: Surface::filled(FRAME_WIDTH, cabinet.layout.height, NIGHT),
            cabinet,
            clock: Clock::default(),
            waking: Box::default(),
            arcade: None,
        }
    }
}

impl Default for Struthio {
    fn default() -> Struthio {
        Struthio::new()
    }
}
