//! What the arcade looks like: the box, the world or a photograph, the card
//! laid over it, and the wings beneath.
use super::Arcade;
use crate::game::cabinet::Cabinet;
use crate::game::logbook::Awaited;
use crate::game::screen::Screen;
use crate::game::words::{self, LastFlightNotes};
use crate::game::{darkroom, demo};
use crate::gfx::colour::{BLACK, mix, of_255, rgba};
use crate::gfx::{Rect, Surface};
use crate::host::FRAME_WIDTH;
use crate::sim::State;
use crate::sim::rules::{TICKS_PER_SECOND, WING_MAX};
use crate::sim::state::Side;
use crate::ui::card::Card;
use crate::ui::deck::Hands;
use crate::ui::hud::Notes;
use crate::ui::palette::{GOLD, NIGHT};
use crate::ui::theme::Theme;
use crate::ui::title::Glimmer;
use crate::ui::{Layout, Title, dusk};
use crate::view::shot::Shot;

/// How dark the veil behind a card is, of 255, and behind one with a picture of
/// its own to show.
const VEIL: u32 = 214;
const THICK_VEIL: u32 = 236;
/// The climb on the last card of a run unfolds in this many ticks.
const UNFOLDING_TICKS: u64 = 100;
/// While nobody touches a card its lit choice, which glows, is drawn once in so
/// many ticks.
const RESTFUL_TICKS: u64 = 3;

/// What lies behind a card.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Behind {
    Night,
    Box,
    World,
    Photograph,
}

impl Arcade {
    /// Draws the frame for the screen the player is on, with a `share` of the
    /// last tick gone. Answers how many of its rows, from the top, may have
    /// changed; none if the picture is the last one still.
    pub fn draw(
        &mut self,
        frame: &mut Surface,
        cabinet: &Cabinet,
        share: f64,
    ) -> Option<usize> {
        let menu = self.menu(cabinet);
        let card = menu.as_ref().map(|menu| &menu.card);
        let stirred = std::mem::take(&mut self.stirred);
        if let Some(card) = card
            && !stirred
            && !self.is_moving()
        {
            return self.draw_at_rest(frame, &cabinet.layout, card);
        }
        self.draw_behind(frame, cabinet, card, share);
        self.draw_deck(frame, cabinet, card.is_some());
        if let Some(card) = card {
            self.draw_card(frame, cabinet, card);
        } else if self.screen == Screen::Waiting {
            self.draw_wait(frame, cabinet);
        }
        if self.curtain > 0 {
            darken(frame, self.curtain);
        }
        Some(cabinet.layout.height)
    }

    /// Whether the picture of a card moves though nobody touches it.
    fn is_moving(&self) -> bool {
        let unfolding = matches!(self.screen, Screen::Over | Screen::Thanks)
            && self.age - self.opened <= UNFOLDING_TICKS;
        unfolding || self.curtain > 0 || self.is_on_the_box()
    }

    /// Whether the box is what the screen shows, rather than what lies behind a
    /// card. Its lights never stand still.
    fn is_on_the_box(&self) -> bool {
        matches!(self.screen, Screen::Title | Screen::Waiting)
    }

    /// Draws what still moves while nobody touches a card: the glow of its lit
    /// choice, if it has one.
    fn draw_at_rest(
        &self,
        frame: &mut Surface,
        layout: &Layout,
        card: &Card,
    ) -> Option<usize> {
        if card.choices.is_empty() || !self.age.is_multiple_of(RESTFUL_TICKS) {
            return None;
        }
        let area = self.card_area(layout);
        card.draw_lit(frame, area, self.chosen, self.pulse());
        Some(area.bottom() as usize)
    }

    /// What lies behind the card of this screen: the box before a run, the
    /// world after.
    fn behind_the_card(&self) -> Behind {
        // What the player only visits lies over the screen they came from.
        let under =
            self.trail.first().map_or(self.screen, |(screen, _)| *screen);
        match (self.screen, under) {
            (Screen::MadeFor | Screen::Thanks, _) => Behind::Night,
            (Screen::Photo, _) => Behind::Photograph,
            (_, Screen::Title | Screen::Waiting) => Behind::Box,
            _ => Behind::World,
        }
    }

    /// Draws what is behind the card, if one is up, and the veil that keeps the
    /// two apart.
    fn draw_behind(
        &mut self,
        frame: &mut Surface,
        cabinet: &Cabinet,
        card: Option<&Card>,
        share: f64,
    ) {
        match self.behind_the_card() {
            Behind::Night => darken(frame, 255),
            Behind::Box => self.draw_box(frame, cabinet, share),
            Behind::World => {
                // Behind a card nothing moves: the world stands as its last
                // tick left it.
                let share = if card.is_some() { 1.0 } else { share };
                self.draw_world(frame, cabinet, share);
                self.draw_words(frame, cabinet);
                if let Some(card) = card {
                    let shows = card.exhibit_rows > 0;
                    darken(frame, if shows { THICK_VEIL } else { VEIL });
                }
                self.draw_hud(frame, cabinet);
            }
            Behind::Photograph => {
                if let Some(darkroom) = &mut self.darkroom {
                    darkroom.draw(frame);
                }
            }
        }
    }

    fn draw_box(&self, frame: &mut Surface, cabinet: &Cabinet, share: f64) {
        let ticks = self.age as f64 - 1.0 + share;
        let glimmer = Glimmer {
            seconds: ticks / TICKS_PER_SECOND as f64,
            beat: self.director.beat(),
        };
        let lively = !cabinet.calm && self.is_on_the_box();
        self.title.draw_box(frame, lively.then_some(glimmer));
        if !self.is_on_the_box() {
            darken(frame, VEIL);
        }
    }

    fn draw_card(&self, frame: &mut Surface, cabinet: &Cabinet, card: &Card) {
        let pulse = self.pulse();
        if self.screen == Screen::Title {
            return self.title.draw_panel(frame, card, self.chosen, pulse);
        }
        let area = self.card_area(&cabinet.layout);
        card.draw(frame, area, self.chosen, pulse);
        if card.exhibit_rows == 0 {
            return;
        }
        let open = (self.age - self.opened) as f32 / UNFOLDING_TICKS as f32;
        let (exhibit, shown) = (card.exhibit(area), open.min(1.0));
        if self.screen == Screen::Thanks {
            return draw_six_rings(frame, exhibit, shown);
        }
        let theme = Theme::of(cabinet.memory.settings().plumage);
        // Quick at first and gentle at the end.
        let shown = 1.0 - (1.0 - shown).powi(3);
        self.climb.draw(frame, exhibit, &self.run.profile, &theme, shown);
    }

    /// Where the card of this screen has its place.
    pub(super) fn card_area(&self, layout: &Layout) -> Rect {
        let rows = layout.height as i32;
        let whole = Rect::new(0, 0, FRAME_WIDTH as i32, rows);
        match self.screen {
            Screen::MadeFor => whole,
            Screen::Title => Title::panel(rows),
            Screen::Photo => {
                let foot = darkroom::print_area(rows).bottom();
                Rect { y: foot, h: rows - foot, ..whole }
            }
            _ => layout.playfield,
        }
    }

    /// A slow pulse for the lit choice of a card, 0 to 1: it comes and goes in
    /// a second and a half.
    fn pulse(&self) -> f32 {
        0.5 + 0.5 * (self.age as f32 / 14.0).sin()
    }

    /// How far the logbook has got with what the player waits for.
    fn draw_wait(&self, frame: &mut Surface, cabinet: &Cabinet) {
        let (awaited, work) = self.waited_for;
        let words = match awaited {
            Awaited::Ghost => "WAKING THE GHOST".to_string(),
            Awaited::Run => {
                let round = cabinet
                    .memory
                    .run_to_continue()
                    .map_or(1, |saved| saved.climb.round);
                format!("FLYING BACK TO ROUND {round}")
            }
        };
        let progress =
            1.0 - self.logbook.work_left(awaited) as f32 / work.max(1) as f32;
        self.title.draw_wait(frame, &words, progress);
    }

    /// The wings under the player's thumbs. On the settings they show the
    /// plumage being chosen.
    fn draw_deck(&self, frame: &mut Surface, cabinet: &Cabinet, menu_up: bool) {
        let layout = &cabinet.layout;
        let choosing = self.screen == Screen::Settings;
        // On a frame with no deck a card has the wings' place, unless it is
        // choosing how they look.
        let in_the_world = self.behind_the_card() == Behind::World
            && (layout.has_deck() || !menu_up);
        if !cabinet.touched() || !(in_the_world || choosing) {
            return;
        }
        let (held, darting) = match &self.demo {
            Some(demo) => (demo.wings_held(), demo.darting()),
            None => (
                [Side::Left, Side::Right]
                    .map(|side| cabinet.controls.wing_held(side)),
                cabinet.controls.darting(),
            ),
        };
        let strength = self.flyer().player.wing as f32 / WING_MAX as f32;
        let hands = Hands {
            held,
            darting,
            strength: if choosing { 1.0 } else { strength },
            resting: menu_up && !choosing,
        };
        self.deck.draw(frame, layout, &hands, self.director.beat(), self.age);
    }

    /// The world of the run, or of its last flight again.
    fn draw_world(
        &mut self,
        frame: &mut Surface,
        cabinet: &Cabinet,
        share: f64,
    ) {
        let (layout, settings) = (&cabinet.layout, cabinet.memory.settings());
        let (state, mut places) = match &self.last_flight {
            Some(last) => (last.replay.state(), last.places(share)),
            None => (&self.run.state, self.run.places(share)),
        };
        let below = i64::from(layout.room_below());
        places.view = places.view.with_room_below(below);
        let beside = settings.ghost && self.last_flight.is_none();
        let ghost = self.run.ghost().filter(|_| beside);
        let shot = Shot {
            places: &places,
            share,
            ghost,
            playfield: layout.playfield,
            beat: self.director.beat(),
            lively: !cabinet.calm,
            scanlines: settings.scanlines,
        };
        self.show.draw(frame, state, &shot, &settings);
        dusk::draw(frame, layout);
        self.show.hud.altimeter.draw(frame, layout.playfield, state, ghost);
    }

    /// The words over it, while a bird is in the air.
    fn draw_words(&self, frame: &mut Surface, cabinet: &Cabinet) {
        let (layout, state) = (&cabinet.layout, self.flyer());
        if let Some(last) = &self.last_flight {
            let notes = LastFlightNotes {
                progress: last.replay.progress(),
                open: last.replay.open_to_take_over(),
                age: self.age,
                keys: !cabinet.touched(),
            };
            words::draw_for_last_flight(frame, layout, &notes);
        } else if matches!(self.screen, Screen::Flying | Screen::Demo) {
            self.show.draw_news(frame, layout.playfield);
            words::draw_for_run(frame, layout.playfield, state);
        }
        if let Some(demo) = &self.demo {
            let device = cabinet.controls.device();
            let (tip, call) = (demo.tip(state, device), demo::call(device));
            words::draw_for_demo(frame, layout.playfield, tip, call, self.age);
        }
    }

    /// How the run, or its last flight again, stands.
    fn draw_hud(&self, frame: &mut Surface, cabinet: &Cabinet) {
        let again = self.last_flight.is_some();
        let best = cabinet.memory.records().best().map_or(0, |run| run.score);
        let notes = Notes {
            beat: self.director.beat(),
            moon_turn: self.show.world.moon_turn(),
            lively: !cabinet.calm,
            touch: cabinet.touched(),
            pausable: again
                || (self.screen == Screen::Flying && !self.run.over()),
            to_beat: (!again && self.run.standing.counts()).then_some(best),
        };
        self.show.hud.draw(frame, &notes);
    }

    /// The state of the bird on the screen: the run's, or that of its last
    /// flight again.
    fn flyer(&self) -> &State {
        self.last_flight
            .as_ref()
            .map_or(&self.run.state, |last| last.replay.state())
    }
}

/// Draws night over all of it, so much of 255.
fn darken(frame: &mut Surface, by: u32) {
    frame.fill(frame.bounds(), rgba(0x000000, by));
}

/// Six rings in a row, one for each line of the thanks. They turn to gold one
/// after another, each in a seventh of the time it takes.
fn draw_six_rings(frame: &mut Surface, area: Rect, shown: f32) {
    /// How thick a ring is.
    const BAND: i32 = 5;
    let (radius, apart) = (area.h / 2, area.h * 3 / 2);
    let (centre, level) = area.middle();
    for ring in 0..6 {
        let x = centre + (2 * ring - 5) * apart / 2;
        let colour = mix(NIGHT, GOLD, of_255(shown * 7.0 - ring as f32));
        let mut fill = |radius, colour, around| {
            let side = 2 * radius;
            let disc = Rect::new(x - radius, level - radius, side, side);
            frame.fill_rounded(disc, radius, colour, around);
        };
        fill(radius, colour, BLACK);
        fill(radius - BAND, BLACK, colour);
    }
}
