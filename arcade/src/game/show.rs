//! The show: what turns a tick of the rules into something seen, heard and
//! felt. The same show plays for a run being flown and for one being watched
//! again.
use super::words;
use crate::audio::Director;
use crate::gfx::{Rect, Surface};
use crate::host::Request;
use crate::save::Settings;
use crate::sim::State;
use crate::sim::event::Event;
use crate::ui::banner::Banner;
use crate::view::fx::Effects;
use crate::view::world::{Shot, World};

/// How long the cabinet buzzes in the hand for a joust won, and for a death, in milliseconds.
const WIN_BUZZ_MS: u16 = 25;
const DEATH_BUZZ_MS: u16 = 70;

pub struct Show {
    pub world: World,
    pub director: Director,
    effects: Effects,
    banner: Option<Banner>,
}

impl Show {
    pub fn new(world: World, director: Director) -> Show {
        Show { world, director, effects: Effects::new(), banner: None }
    }

    /// A run, or a replay of one, begins: nothing is left in the air.
    pub fn begin(&mut self) {
        self.world.begin();
        self.effects.clear();
        self.banner = None;
    }

    pub fn announce(&mut self, banner: Banner) {
        self.banner = Some(banner);
    }

    /// A tick has passed, or in slow motion the `pace` of one, leaving `state`; `buzzes` collects what the
    /// hand should feel.
    pub fn tick(&mut self, state: &State, events: &[Event], beat: f32, pace: f64, buzzes: Option<&mut Vec<Request>>) {
        self.world.tick(state, events, beat, pace);
        self.effects.tick(pace as f32);
        self.effects.take_in(events, state);
        self.director.hear(events, state);
        if self.banner.as_mut().is_some_and(|banner| !banner.tick()) {
            self.banner = None;
        }
        if let Some(news) = events.iter().filter_map(words::banner_for).next_back() {
            self.banner = Some(news);
        }
        if let Some(buzzes) = buzzes {
            buzzes.extend(events.iter().filter_map(|event| match event {
                Event::JoustWin { .. } => Some(Request::Buzz { ms: WIN_BUZZ_MS }),
                Event::PlayerDeath(_) => Some(Request::Buzz { ms: DEATH_BUZZ_MS }),
                _ => None,
            }));
        }
    }

    /// Draws the world of `state` and everything in the air over it, jolted and lit as the player allows.
    pub fn draw(&mut self, frame: &mut Surface, state: &State, shot: &Shot, settings: &Settings) {
        let playfield = shot.playfield;
        self.world.draw(frame, state, shot);
        self.effects.draw(frame, playfield, shot.places.view, shot.share);
        if settings.shake && shot.lively {
            let [across, down] = self.effects.jolt();
            if (across, down) != (0, 0) {
                frame.nudge(playfield.y as usize..playfield.bottom() as usize, across, down);
            }
        }
        if !settings.reduced_flashing && shot.lively {
            self.effects.draw_flash(frame, playfield);
        }
        if let Some(banner) = &self.banner {
            banner.draw(frame, Rect::new(playfield.x, playfield.y, playfield.w, playfield.h));
        }
    }
}
