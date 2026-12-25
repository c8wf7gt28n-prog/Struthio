//! The show: what turns a tick of the rules into something seen, heard and
//! felt. The same show plays for a run being flown and for one being watched
//! again.
use super::words;
use crate::audio::Director;
use crate::gfx::{Rect, Surface};
use crate::host::Request;
use crate::save::{Plumage, Settings};
use crate::sim::State;
use crate::sim::event::Event;
use crate::ui::Hud;
use crate::ui::banner::Banner;
use crate::view::fx::Effects;
use crate::view::world::{Shot, World};

/// How long the cabinet buzzes in the hand when the bird lands, in milliseconds.
const LANDING_BUZZ_MS: u16 = 6;

/// Who a tick of the show is for.
pub enum Audience<'a> {
    /// The player flies. What their hand should feel is left here, if they want to feel it.
    Player(Option<&'a mut Vec<Request>>),
    /// The player watches.
    Onlooker,
    /// Nobody is there: it is played without a sound.
    EmptyRoom,
}

pub struct Show {
    pub world: World,
    pub director: Director,
    pub hud: Hud,
    effects: Effects,
    banner: Option<Banner>,
    /// The player's bird was in the air at the last tick.
    aloft: bool,
}

impl Show {
    pub fn new(world: World, director: Director, plumage: Plumage) -> Show {
        Show { world, director, hud: Hud::new(plumage), effects: Effects::new(), banner: None, aloft: false }
    }

    /// A run, or a replay of one, begins at `state`: nothing is left in the air.
    pub fn begin(&mut self, state: &State) {
        self.world.begin();
        self.hud.begin(state);
        self.effects.clear();
        self.banner = None;
        self.aloft = false;
    }

    pub fn announce(&mut self, banner: Banner) {
        self.banner = Some(banner);
    }

    /// A tick has passed, or in slow motion the `pace` of one, leaving `state`.
    pub fn tick(&mut self, state: &State, events: &[Event], beat: f32, pace: f64, audience: Audience) {
        self.world.tick(state, events, beat, pace);
        self.hud.tick(state);
        self.effects.tick(pace as f32);
        self.effects.take_in(events, state);
        let standing = state.player.grounded.is_some();
        let landed = self.aloft && standing;
        self.aloft = !standing && state.player.active();
        if landed {
            self.effects.land(state);
        }
        if !matches!(audience, Audience::EmptyRoom) {
            self.director.hear(events, state);
        }
        if self.banner.as_mut().is_some_and(|banner| !banner.tick()) {
            self.banner = None;
        }
        if let Some(news) = events.iter().filter_map(words::banner_for).next_back() {
            self.banner = Some(news);
        }
        if let Audience::Player(Some(buzzes)) = audience {
            let longest = events.iter().map(buzz_ms).max().unwrap_or(0).max(if landed { LANDING_BUZZ_MS } else { 0 });
            buzzes.extend((longest > 0).then_some(Request::Buzz { ms: longest }));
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
    }

    /// Draws the news of the run, if there is any, over the world.
    pub fn draw_news(&self, frame: &mut Surface, playfield: Rect) {
        if let Some(banner) = &self.banner {
            banner.draw(frame, playfield);
        }
    }
}

/// How long the cabinet buzzes in the hand for an event, in milliseconds.
fn buzz_ms(event: &Event) -> u16 {
    match event {
        Event::Ring { .. } => 8,
        Event::JoustClash { a: 0, .. } | Event::JoustClash { b: 0, .. } => 12,
        Event::JoustWin { .. } => 25,
        Event::RoundClear { .. } => 60,
        Event::PlayerDeath(_) => 70,
        _ => 0,
    }
}
