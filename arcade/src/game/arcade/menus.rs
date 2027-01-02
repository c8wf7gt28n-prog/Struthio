//! Choosing from a menu: which choice is lit, which is picked, and what comes
//! of it.
use super::{Arcade, CURTAIN_SHUT};
use crate::audio::Moment;
use crate::game::cabinet::Cabinet;
use crate::game::cards::Menu;
use crate::game::logbook::Awaited;
use crate::game::screen::{Act, Screen};
use crate::game::seeds::Tower;
use crate::game::setting::Setting;
use crate::host::Request;
use crate::input::Move;
use crate::save::Settings;
use crate::ui::theme::Theme;

/// The end of a run comes under busy thumbs: for this many ticks its card takes
/// no moves.
const HUSH_TICKS: u64 = 24;

impl Arcade {
    /// Takes the player's moves on a menu, up to the first that leads
    /// somewhere.
    pub(super) fn listen(&mut self, cabinet: &mut Cabinet) {
        let Some(menu) = self.menu(cabinet) else { return };
        let moves = cabinet.controls.moves();
        if self.screen == Screen::Over && self.age - self.opened < HUSH_TICKS {
            return;
        }
        for made in moves {
            self.stir();
            self.touched = self.age;
            if let Some(act) = self.picked(made, &menu, cabinet) {
                return self.perform(act, cabinet);
            }
        }
    }

    /// What a move picks from the menu. A step picks nothing: it lights another
    /// choice, or turns the setting that is lit.
    fn picked(
        &mut self,
        made: Move,
        menu: &Menu,
        cabinet: &mut Cabinet,
    ) -> Option<Act> {
        let (across, down) = match made {
            Move::Accept => return menu.acts.get(self.chosen).copied(),
            Move::Back | Move::Pause => return menu.back,
            Move::Tap { x, y } => {
                return self.tapped(x as i32, y as i32, menu, cabinet);
            }
            Move::Up => (0, -1),
            Move::Down => (0, 1),
            Move::Left => (-1, 0),
            Move::Right => (1, 0),
        };
        if let Some(Act::Turn(setting)) = menu.acts.get(self.chosen)
            && across != 0
        {
            self.turn(*setting, across, cabinet);
            return None;
        }
        let next = menu.card.stepped(self.chosen, across, down);
        if next != self.chosen {
            self.chosen = next;
            self.director.moment(Moment::MenuMove);
            self.read_out_choice(cabinet);
        }
        None
    }

    /// What a tap at (`x`, `y`) picks: the choice that is there.
    fn tapped(
        &mut self,
        x: i32,
        y: i32,
        menu: &Menu,
        cabinet: &Cabinet,
    ) -> Option<Act> {
        let (layout, area) = (&cabinet.layout, self.card_area(&cabinet.layout));
        if let Some(choice) = menu.card.choice_at(area, x, y) {
            self.chosen = choice;
            return Some(menu.acts[choice]);
        }
        // The wings are under the player's thumbs, but a card is up and they
        // rest. A thumb there wants to fly, and that is what the first choice
        // does.
        let wings_rest = matches!(self.screen, Screen::Paused | Screen::Over)
            && cabinet.touched()
            && layout.has_deck();
        (wings_rest && layout.deck.contains(x, y)).then(|| menu.acts[0])
    }

    /// Does what the player picked.
    pub(super) fn perform(&mut self, act: Act, cabinet: &mut Cabinet) {
        match act {
            Act::Start => {
                self.wait_for(Awaited::New(Tower::Fresh), cabinet);
            }
            Act::Daily => {
                let today = Tower::Daily(cabinet.seeds.today.clone());
                self.wait_for(Awaited::New(today), cabinet);
            }
            Act::Continue => self.wait_for(Awaited::Left, cabinet),
            Act::Resume => self.resume(cabinet),
            Act::EndRun => self.end_run(cabinet),
            Act::LastFlight => self.show_last_flight(cabinet),
            Act::Photo => self.take_photo(cabinet),
            Act::KeepPhoto => {
                self.director.moment(Moment::Accept);
                cabinet.requests.push(Request::KeepPicture);
            }
            Act::ToTitle => {
                self.curtain = CURTAIN_SHUT;
                self.go(Screen::Title, Moment::Title, cabinet);
            }
            Act::Visit(screen) => self.visit(screen, Moment::Accept, cabinet),
            Act::Back => self.go_back(cabinet),
            Act::HandOver(extra) => {
                self.director.moment(Moment::Accept);
                cabinet.requests.push(Request::HandOver(extra));
            }
            Act::Leave => cabinet.requests.push(Request::Leave),
            Act::Turn(setting) => self.turn(setting, 1, cabinet),
        }
    }

    /// Turns a setting `by` one step, 1 for up and -1 for down.
    fn turn(&mut self, setting: Setting, by: i32, cabinet: &mut Cabinet) {
        let settings = setting.turned(cabinet.memory.settings(), by);
        cabinet.memory.set_settings(settings);
        self.obey(settings);
        self.director.moment(Moment::MenuMove);
        self.read_out_choice(cabinet);
    }

    /// Puts the settings into effect where they are not simply read as needed.
    pub(super) fn obey(&mut self, settings: Settings) {
        self.director.set_sound_volume(settings.sound);
        self.director.set_music_volume(settings.music);
        self.deck.dress(settings.plumage);
        self.show.hud.dress(settings.plumage);
        self.show.dress_player(&Theme::of(settings.plumage).feathers);
    }
}
