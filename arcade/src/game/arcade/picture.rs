//! What the arcade looks like: the box, the world or a photograph, the card
//! laid over it, and the wings beneath.
use super::Arcade;
use crate::game::cabinet::Cabinet;
use crate::game::darkroom::{self, Darkroom};
use crate::game::logbook::Awaited;
use crate::game::screen::{self, Menu, Screen};
use crate::game::words::{self, FilmNotes};
use crate::gfx::colour::{BLACK, mix, rgba};
use crate::gfx::{Rect, Surface};
use crate::host::FRAME_WIDTH;
use crate::input::Device;
use crate::sim::State;
use crate::sim::rules::WING_MAX;
use crate::sim::state::Side;
use crate::ui::card::Card;
use crate::ui::deck::{Hands, Pulse};
use crate::ui::hud::Notes;
use crate::ui::palette::{GOLD, NIGHT};
use crate::ui::theme::Theme;
use crate::ui::title::Lights;
use crate::ui::{Layout, Title, dusk};
use crate::view::world::Shot;

/// How dark the veil behind a card is, of 255, and behind one with a picture of
/// its own to show.
const VEIL: u8 = 214;
const THICK_VEIL: u8 = 236;
/// The climb on the last card of a run unfolds in this many ticks.
const UNFOLDING_TICKS: u64 = 100;
/// While nobody touches a card its lit choice, which glows, is drawn once in so
/// many ticks.
const RESTFUL_TICKS: u64 = 3;
/// The rules count sixty ticks to the second.
const TICKS_PER_SECOND: f64 = 60.0;

/// What lies behind a card.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Backdrop {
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
        let menu = self.screen.menu(&self.facts(cabinet));
        let unfolding = matches!(self.screen, Screen::Over | Screen::Thanks)
            && self.age - self.opened <= UNFOLDING_TICKS;
        let done = |darkroom: &Darkroom| {
            darkroom.developed(&self.run.profile, cabinet.keeps_pictures)
        };
        let developing =
            self.darkroom.as_ref().is_some_and(|darkroom| !done(darkroom));
        let moving =
            unfolding || developing || self.curtain > 0 || self.is_on_the_box();
        let stirred = std::mem::take(&mut self.stirred) || moving;
        if self.screen == Screen::MadeFor {
            return stirred.then(|| self.draw_made_for(frame));
        }
        if let (Some(menu), false) = (&menu, stirred) {
            return self.draw_at_rest(frame, &cabinet.layout, &menu.card);
        }
        self.draw_backdrop(
            frame,
            cabinet,
            menu.as_ref().map(|menu| &menu.card),
            share,
        );
        self.draw_deck(frame, cabinet, menu.is_some());
        match menu {
            Some(Menu { card, .. }) if !developing => {
                self.draw_card(frame, cabinet, &card)
            }
            None if self.screen == Screen::Waiting => {
                self.draw_wait(frame, cabinet)
            }
            _ => {}
        }
        if self.curtain > 0 {
            frame.fill(Rect::of(frame), rgba(0x000000, self.curtain));
        }
        Some(cabinet.layout.height)
    }

    /// His name, and nothing else.
    fn draw_made_for(&self, frame: &mut Surface) -> usize {
        let everything = Rect::of(frame);
        frame.fill(everything, rgba(0x000000, 255));
        screen::made_for().draw(frame, everything, 0, 0.0);
        frame.fill(everything, rgba(0x000000, self.curtain));
        frame.height()
    }

    /// Whether the box is what the screen shows, rather than what lies behind a
    /// card.
    fn is_on_the_box(&self) -> bool {
        matches!(self.screen, Screen::Title | Screen::Waiting)
    }

    /// Draws what is behind the card, if one is up, and the veil that keeps the
    /// two apart.
    fn draw_backdrop(
        &mut self,
        frame: &mut Surface,
        cabinet: &Cabinet,
        card: Option<&Card>,
        share: f64,
    ) {
        match self.behind_the_card() {
            Backdrop::Box => {
                let seconds =
                    (self.age as f64 - 1.0 + share) / TICKS_PER_SECOND;
                let lively = !cabinet.calm && self.is_on_the_box();
                self.title.draw_box(
                    frame,
                    &Lights { seconds, beat: self.beat(), lively },
                );
                if !self.is_on_the_box() {
                    frame.fill(Rect::of(frame), rgba(0x000000, VEIL));
                }
            }
            Backdrop::World => {
                // Behind a card nothing moves: the world stands as its last
                // tick left it.
                self.draw_world(
                    frame,
                    cabinet,
                    if card.is_some() { 1.0 } else { share },
                );
                if let Some(card) = card {
                    let veil =
                        if card.exhibit_rows > 0 { THICK_VEIL } else { VEIL };
                    frame.fill(Rect::of(frame), rgba(0x000000, veil));
                }
                self.draw_hud(frame, cabinet);
            }
            Backdrop::Night => frame.fill(Rect::of(frame), rgba(0x000000, 255)),
            Backdrop::Photograph => {
                if let Some(darkroom) = &mut self.darkroom {
                    darkroom.draw(frame, &self.run.profile);
                }
            }
        }
    }

    /// Draws what still moves while nobody touches a card: the glow of its lit
    /// choice.
    fn draw_at_rest(
        &self,
        frame: &mut Surface,
        layout: &Layout,
        card: &Card,
    ) -> Option<usize> {
        self.age.is_multiple_of(RESTFUL_TICKS).then(|| {
            let area = self.card_area(layout);
            card.draw_lit(frame, area, self.chosen, self.pulse());
            area.bottom() as usize
        })
    }

    fn draw_card(&self, frame: &mut Surface, cabinet: &Cabinet, card: &Card) {
        if self.screen == Screen::Title {
            return self.title.draw_panel(
                frame,
                card,
                self.chosen,
                self.pulse(),
            );
        }
        let area = self.card_area(&cabinet.layout);
        card.draw(frame, area, self.chosen, self.pulse());
        if card.exhibit_rows > 0 {
            let shown = ((self.age - self.opened) as f32
                / UNFOLDING_TICKS as f32)
                .min(1.0);
            if self.screen == Screen::Thanks {
                return draw_six_rings(frame, card.exhibit(area), shown);
            }
            let theme = Theme::of(cabinet.memory.settings().plumage);
            self.climb.draw(
                frame,
                card.exhibit(area),
                &self.run.profile,
                &theme,
                eased(shown),
            );
        }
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
        let (layout, choosing) =
            (&cabinet.layout, self.screen == Screen::Settings);
        // On a frame with no deck a card has the wings' place, unless it is
        // choosing how they look.
        let in_the_world = self.behind_the_card() == Backdrop::World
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
        let hands = Hands {
            held,
            darting,
            strength: if choosing {
                1.0
            } else {
                self.flyer().player.wing as f32 / WING_MAX as f32
            },
            resting: menu_up && !choosing,
        };
        self.deck.draw(
            frame,
            layout,
            &hands,
            &Pulse { beat: self.beat(), age: self.age },
        );
    }

    /// The world of the run, or of the film of its end, with the words that go
    /// with it.
    fn draw_world(
        &mut self,
        frame: &mut Surface,
        cabinet: &Cabinet,
        share: f64,
    ) {
        let (layout, settings) = (&cabinet.layout, cabinet.memory.settings());
        let (state, mut places) = match &self.film {
            Some(film) => (film.state(), film.places(share)),
            None => (&self.run.state, self.run.places(share)),
        };
        places.view =
            places.view.with_room_below(i64::from(layout.room_below()));
        let ghost =
            self.run.ghost().filter(|_| self.film.is_none() && settings.ghost);
        let shot = Shot {
            places: &places,
            share,
            ghost,
            playfield: layout.playfield,
            beat: self.beat(),
            lively: !cabinet.calm,
            scanlines: settings.scanlines,
        };
        self.show.draw(frame, state, &shot, &settings);
        dusk::draw(frame, layout);
        self.show.hud.draw_altimeter(frame, layout.playfield, state, ghost);
        if let Some(film) = &self.film {
            let notes = FilmNotes {
                progress: film.progress(),
                open: film.open_to_take_over(),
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
            let call = match device {
                Device::Touch => "TAP TO PLAY",
                Device::Keys => "PRESS ENTER",
                Device::Pad => "PRESS START",
            };
            words::draw_for_demo(
                frame,
                layout.playfield,
                demo.tip(state, device),
                call,
                self.age,
            );
        }
    }

    /// How the run, or the film of its end, stands.
    fn draw_hud(&self, frame: &mut Surface, cabinet: &Cabinet) {
        let notes = Notes {
            beat: self.beat(),
            moon_turn: self.show.world.moon_turn(),
            lively: !cabinet.calm,
            touch: cabinet.touched(),
            pausable: self.film.is_some()
                || (self.screen == Screen::Flying && !self.run.over()),
            to_beat: (self.film.is_none() && self.run.standing.counts()).then(
                || cabinet.memory.records().best().map_or(0, |run| run.score),
            ),
        };
        self.show.hud.draw(frame, &cabinet.layout, self.flyer(), &notes);
    }

    /// The state of the bird on the screen: the run's, or that of the film of
    /// its end.
    fn flyer(&self) -> &State {
        self.film.as_ref().map_or(&self.run.state, |film| film.state())
    }

    /// What lies behind the card of this screen: the box before a run, the
    /// world after.
    fn behind_the_card(&self) -> Backdrop {
        match self.screen {
            Screen::Title | Screen::Waiting => Backdrop::Box,
            Screen::Photo => Backdrop::Photograph,
            Screen::Thanks => Backdrop::Night,
            Screen::Records | Screen::Settings | Screen::Extras
                if self.came_from == Screen::Title =>
            {
                Backdrop::Box
            }
            _ => Backdrop::World,
        }
    }

    pub(super) fn card_area(&self, layout: &Layout) -> Rect {
        match self.screen {
            Screen::Title => Title::panel(layout.height as i32),
            Screen::Photo => {
                let (rows, foot) = (
                    layout.height as i32,
                    darkroom::print_area(layout.height as i32).bottom(),
                );
                Rect::new(0, foot, FRAME_WIDTH as i32, rows - foot)
            }
            _ => layout.playfield,
        }
    }

    /// A slow pulse for the lit choice of a card, 0 to 1.
    fn pulse(&self) -> f32 {
        0.5 + 0.5 * (self.age as f32 / 14.0).sin()
    }
}

/// Quick at first and gentle at the end, 0 to 1.
fn eased(share: f32) -> f32 {
    1.0 - (1.0 - share).powi(3)
}

/// Six rings in a row, one for each line of the thanks. They turn to gold one
/// after another.
fn draw_six_rings(frame: &mut Surface, area: Rect, shown: f32) {
    let (radius, apart, line) = (area.h / 2, area.h * 3 / 2, 5);
    let (centre, level) = (area.x + area.w / 2, area.y + area.h / 2);
    for ring in 0..6 {
        let x = centre + (2 * ring - 5) * apart / 2;
        let lit = ((shown * 7.0 - ring as f32).clamp(0.0, 1.0) * 255.0) as u32;
        let round = |radius| {
            Rect::new(x - radius, level - radius, 2 * radius, 2 * radius)
        };
        frame.fill_rounded(round(radius), radius, mix(NIGHT, GOLD, lit), BLACK);
        frame.fill_rounded(
            round(radius - line),
            radius - line,
            BLACK,
            mix(NIGHT, GOLD, lit),
        );
    }
}
