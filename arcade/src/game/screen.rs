//! The screens of the game and what is on each one's card: the words, the
//! choices, and what picking a choice does.
use crate::gfx::text::grouped;
use crate::save::{Run as Entry, Settings};
use crate::ui::card::{Card, Choice, Mood, Tone};
use crate::ui::climb;

/// Where the player is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Title,
    /// Nobody came to the title for a while, and the cabinet plays to itself.
    Demo,
    Records,
    Settings,
    /// At the desk: a new run waits for the key that begins it.
    Ready,
    Flying,
    Paused,
    /// The run has ended and its last moments are being shown again.
    LastFlight,
    /// The run has ended.
    Over,
    /// The run has ended, and here is its photograph.
    Photo,
}

/// What picking a choice does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// A new run on a tower nobody has seen.
    Start,
    /// A new run on today's tower.
    Daily,
    /// The saved run, from where it was left.
    Continue,
    Resume,
    /// Give the run up and see how it ended.
    EndRun,
    /// Watch the end of the run again, and perhaps take the wings back.
    LastFlight,
    /// See the whole of the run in one photograph.
    Photo,
    KeepPhoto,
    ToTitle,
    ToRecords,
    ToSettings,
    /// Back to the screen the player came from.
    Back,
    Turn(Setting),
}

/// Something the player can set.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Setting {
    Sound,
    Music,
    Shake,
    Flashes,
    Scanlines,
    Ghost,
    Vibration,
    Plumage,
}

impl Setting {
    const ALL: [Setting; 8] = [
        Setting::Sound,
        Setting::Music,
        Setting::Shake,
        Setting::Flashes,
        Setting::Scanlines,
        Setting::Ghost,
        Setting::Vibration,
        Setting::Plumage,
    ];

    /// The plumage is the wings', which only show themselves to a player who touches them.
    fn offered(self, facts: &Facts) -> bool {
        self != Setting::Plumage || !facts.keys
    }

    fn name(self) -> &'static str {
        match self {
            Setting::Sound => "SOUND",
            Setting::Music => "MUSIC",
            Setting::Shake => "SCREEN SHAKE",
            Setting::Flashes => "FLASHES",
            Setting::Scanlines => "SCANLINES",
            Setting::Ghost => "GHOST OF YOUR BEST",
            Setting::Vibration => "VIBRATION",
            Setting::Plumage => "WINGS",
        }
    }

    fn shown(self, settings: &Settings) -> String {
        let switch = |on: bool| if on { "ON" } else { "OFF" }.to_string();
        match self {
            Setting::Sound => settings.sound.level().to_string(),
            Setting::Music => settings.music.level().to_string(),
            Setting::Shake => switch(settings.shake),
            Setting::Flashes => switch(!settings.reduced_flashing),
            Setting::Scanlines => switch(settings.scanlines),
            Setting::Ghost => switch(settings.ghost),
            Setting::Vibration => switch(settings.vibration),
            Setting::Plumage => settings.plumage.name().to_string(),
        }
    }

    /// The settings with this one turned: a volume a step `up` or down, a switch thrown.
    pub fn turned(self, mut settings: Settings, up: bool) -> Settings {
        let stepped = |volume: crate::save::Volume| if up { volume.louder() } else { volume.quieter() };
        match self {
            Setting::Sound => settings.sound = stepped(settings.sound),
            Setting::Music => settings.music = stepped(settings.music),
            Setting::Shake => settings.shake ^= true,
            Setting::Flashes => settings.reduced_flashing ^= true,
            Setting::Scanlines => settings.scanlines ^= true,
            Setting::Ghost => settings.ghost ^= true,
            Setting::Vibration => settings.vibration ^= true,
            Setting::Plumage => {
                settings.plumage = if up { settings.plumage.next() } else { settings.plumage.previous() };
            }
        }
        settings
    }
}

/// How a run that is over stands.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Ending {
    /// It did not beat the best.
    #[default]
    Plain,
    NewHighScore,
    /// It was a second chance: it counts for nothing.
    Practice,
}

/// What the cards need to know.
#[derive(Clone, PartialEq, Debug, Default)]
pub struct Facts {
    pub score: i64,
    pub round: i64,
    /// The best score on record.
    pub best: i64,
    pub ending: Ending,
    pub daily: bool,
    /// Keys or a pad are in use: say which key does what.
    pub keys: bool,
    /// The game is played at the desk, which has no title.
    pub desk: bool,
    /// The round of a saved run that can be continued.
    pub saved_round: Option<i64>,
    /// There is an end of the run to watch again.
    pub last_flight: bool,
    /// The run was long enough to have something to show: its climb, and its photograph.
    pub flown: bool,
    /// The host can keep a picture for the player.
    pub keeps_pictures: bool,
    /// Nothing can be stored here: records last only as long as the visit.
    pub forgetful: bool,
    pub settings: Settings,
    pub table: Vec<Entry>,
}

/// A screen's card, the act of each of its choices, and what Back does.
pub struct Menu {
    pub card: Card,
    pub acts: Vec<Act>,
    pub back: Option<Act>,
}

impl Screen {
    /// The menu this screen shows; none while a bird is in the air.
    pub fn menu(self, facts: &Facts) -> Option<Menu> {
        let (card, acts, back) = match self {
            Screen::Demo | Screen::Flying | Screen::LastFlight => return None,
            Screen::Title => title(facts),
            Screen::Records => (records(facts), vec![Act::Back], Some(Act::Back)),
            Screen::Settings => settings(facts),
            Screen::Ready => ready(facts),
            Screen::Paused => (paused(facts), vec![Act::Resume, Act::ToSettings, Act::EndRun], Some(Act::Resume)),
            Screen::Over => over(facts),
            Screen::Photo => photo(facts),
        };
        Some(Menu { card, acts, back })
    }

    /// What the screen is called for someone who cannot see it: its heading, or what it shows instead of one.
    pub fn name(self, card: &Card) -> &str {
        match self {
            Screen::Title => "STRUTHIO",
            Screen::Photo => "FLIGHT PHOTO",
            _ => &card.heading,
        }
    }
}

type Laid = (Card, Vec<Act>, Option<Act>);

/// A card of `choices`, each with its act.
fn chosen_from(card: Card, choices: impl IntoIterator<Item = (Choice, Act)>, back: Option<Act>) -> Laid {
    let (choices, acts): (Vec<Choice>, Vec<Act>) = choices.into_iter().unzip();
    (Card { choices, ..card }, acts, back)
}

fn title(facts: &Facts) -> Laid {
    // Whoever has a score to beat knows how to fly.
    let note = match (facts.best, facts.keys) {
        _ if facts.forgetful => small_print("SAVES ARE OFF HERE"),
        (1.., _) => Some((format!("HI {}", grouped(facts.best)), Tone::Gold)),
        (_, true) => small_print("ARROWS FLAP · UP FLAPS STRAIGHT · DOWN DARTS"),
        (_, false) => small_print("TAP A SIDE TO FLAP THAT WAY · BOTH TO RISE"),
    };
    let first = match facts.saved_round {
        Some(round) => vec![
            (Choice::grand(format!("CONTINUE · ROUND {round}")), Act::Continue),
            (Choice::small("NEW RUN"), Act::Start),
        ],
        None => vec![(Choice::grand("START"), Act::Start)],
    };
    let others = [
        (Choice::small("DAILY"), Act::Daily),
        (Choice::small("RECORDS"), Act::ToRecords),
        (Choice::small("SETTINGS"), Act::ToSettings),
    ];
    chosen_from(Card { note, ..Card::default() }, first.into_iter().chain(others), None)
}

/// The desk's title: the keys, over the tower that waits.
fn ready(facts: &Facts) -> Laid {
    let keys = ["← → FLAP LEFT AND RIGHT", "↑ FLAP STRAIGHT UP", "↓ DART", "ESC PAUSE"];
    let another = if facts.daily {
        (Choice::small("FRESH TOWER"), Act::Start)
    } else {
        (Choice::small("DAILY TOWER"), Act::Daily)
    };
    let card = Card {
        heading: "STRUTHIO".into(),
        lines: keys.map(|line| (line.to_string(), Tone::Plain)).to_vec(),
        note: small_print("ANY WING KEY STARTS, AND IS THE FIRST FLAP"),
        ..Card::default()
    };
    let choices = [
        (Choice::grand("START"), Act::Resume),
        another,
        (Choice::small("RECORDS"), Act::ToRecords),
        (Choice::small("SETTINGS"), Act::ToSettings),
    ];
    chosen_from(card, choices, None)
}

/// Quiet words for the foot of a card.
fn small_print(words: &str) -> Option<(String, Tone)> {
    Some((words.to_string(), Tone::Quiet))
}

fn records(facts: &Facts) -> Card {
    let mut lines: Vec<(String, Tone)> = facts
        .table
        .iter()
        .zip(1..)
        .map(|(run, place)| {
            let tower = if run.daily { " · DAILY" } else { "" };
            let tone = if place == 1 { Tone::Gold } else { Tone::Plain };
            (format!("{place:>2}  {:>9}  ROUND {:<2}{tower}", grouped(run.score), run.round), tone)
        })
        .collect();
    if lines.is_empty() {
        lines.push(("NO FLIGHTS ON RECORD YET".to_string(), Tone::Quiet));
    }
    Card { heading: "RECORDS".into(), lines, choices: vec![Choice::new("BACK")], ..Card::default() }
}

fn settings(facts: &Facts) -> Laid {
    let (mut choices, mut acts): (Vec<Choice>, Vec<Act>) = Setting::ALL
        .into_iter()
        .filter(|setting| setting.offered(facts))
        .map(|setting| (Choice::set_to(setting.name(), setting.shown(&facts.settings)), Act::Turn(setting)))
        .unzip();
    choices.push(Choice::new("BACK"));
    acts.push(Act::Back);
    let note = if facts.keys { "LEFT AND RIGHT CHANGE A SETTING" } else { "TAP A SETTING TO CHANGE IT" };
    let card = Card { heading: "SETTINGS".into(), choices, note: small_print(note), ..Card::default() };
    (card, acts, Some(Act::Back))
}

fn paused(facts: &Facts) -> Card {
    Card {
        heading: "PAUSED".into(),
        lines: vec![
            (format!("SCORE {}", grouped(facts.score)), Tone::Plain),
            (format!("ROUND {}", facts.round), Tone::Quiet),
        ],
        choices: vec![Choice::new("RESUME"), Choice::new("SETTINGS"), Choice::new("END RUN")],
        note: facts.keys.then(|| small_print("LEFT ← → RIGHT · UP FLAP · DOWN DART · ESC PAUSE")).flatten(),
        ..Card::default()
    }
}

fn over(facts: &Facts) -> Laid {
    let standing = match facts.ending {
        Ending::NewHighScore => Some(("NEW HIGH SCORE".to_string(), Tone::Gold)),
        Ending::Practice => Some(("SECOND CHANCE · NOT RANKED".to_string(), Tone::Quiet)),
        Ending::Plain => (facts.best > 0).then(|| (format!("HI {}", grouped(facts.best)), Tone::Quiet)),
    };
    let final_score = (format!("FINAL {}", grouped(facts.score)), Tone::Plain);
    let reached = (format!("REACHED ROUND {}", facts.round), Tone::Cyan);
    let card = Card {
        heading: "GAME OVER".into(),
        mood: Mood::Grave,
        lines: [Some(final_score), standing, Some(reached)].into_iter().flatten().collect(),
        exhibit_rows: if facts.flown { climb::HEIGHT } else { 0 },
        note: facts
            .last_flight
            .then(|| small_print("LAST FLIGHT: WATCH THE END AGAIN, AND TAKE THE WINGS BACK"))
            .flatten(),
        ..Card::default()
    };
    let again = if facts.daily {
        (Choice::grand("DAILY TOWER AGAIN"), Act::Daily)
    } else {
        (Choice::grand("NEW RUN"), Act::Start)
    };
    let others = [
        (facts.last_flight, "LAST FLIGHT", Act::LastFlight),
        (facts.flown, "PHOTO", Act::Photo),
        (!facts.desk, "TITLE", Act::ToTitle),
    ];
    let others = others.into_iter().filter(|(offered, ..)| *offered).map(|(_, label, act)| (Choice::small(label), act));
    chosen_from(card, [again].into_iter().chain(others), (!facts.desk).then_some(Act::ToTitle))
}

/// What is beneath the photograph once it has developed.
fn photo(facts: &Facts) -> Laid {
    let words = if facts.keeps_pictures {
        "THE WHOLE RUN IN ONE LONG EXPOSURE"
    } else {
        "ONE LONG EXPOSURE · A SCREENSHOT KEEPS IT"
    };
    let card = Card { lines: vec![(words.to_string(), Tone::Quiet)], ..Card::default() };
    let save = facts.keeps_pictures.then(|| (Choice::small("SAVE PICTURE"), Act::KeepPhoto));
    let back = (Choice::small("BACK"), Act::Back);
    chosen_from(card, save.into_iter().chain([back]), Some(Act::Back))
}

#[cfg(test)]
mod tests {
    use super::*;

    const WITH_A_MENU: [Screen; 7] =
        [Screen::Title, Screen::Records, Screen::Settings, Screen::Ready, Screen::Paused, Screen::Over, Screen::Photo];

    #[test]
    fn every_menu_has_an_act_for_each_choice() {
        let busy = Facts { saved_round: Some(3), last_flight: true, flown: true, ..Facts::default() };
        for facts in [Facts::default(), busy] {
            for screen in WITH_A_MENU {
                let menu = screen.menu(&facts).expect("a screen with nothing in the air has a menu");
                assert_eq!(menu.card.choices.len(), menu.acts.len(), "{screen:?}");
            }
        }
        assert!(
            Screen::Flying.menu(&Facts::default()).is_none() && Screen::LastFlight.menu(&Facts::default()).is_none()
        );
    }

    #[test]
    fn a_saved_run_is_offered_first() {
        let menu =
            Screen::Title.menu(&Facts { saved_round: Some(4), ..Facts::default() }).expect("the title has a menu");
        assert_eq!(menu.card.choices[0].label, "CONTINUE · ROUND 4");
        assert_eq!(menu.acts[..2], [Act::Continue, Act::Start]);
    }

    #[test]
    fn the_end_of_a_run_says_how_it_stands() {
        let says = |ending| over(&Facts { score: 500, best: 900, ending, ..Facts::default() }).0.lines[1].0.clone();
        assert_eq!(says(Ending::Plain), "HI 900");
        assert_eq!(says(Ending::NewHighScore), "NEW HIGH SCORE");
        assert_eq!(says(Ending::Practice), "SECOND CHANCE · NOT RANKED");
        assert_eq!(over(&Facts::default()).0.lines.len(), 2, "no score to beat, no word of one");
    }

    #[test]
    fn a_daily_run_ends_with_the_daily_tower_again() {
        let menu = Screen::Over.menu(&Facts { daily: true, ..Facts::default() }).expect("the end of a run has a menu");
        assert_eq!(menu.acts[0], Act::Daily);
    }

    #[test]
    fn a_photograph_is_offered_of_a_run_worth_one_and_kept_where_pictures_can_be() {
        let acts = |screen: Screen, facts| screen.menu(&facts).expect("the run is over").acts;
        assert!(acts(Screen::Over, Facts { flown: true, ..Facts::default() }).contains(&Act::Photo));
        assert!(!acts(Screen::Over, Facts::default()).contains(&Act::Photo));
        assert_eq!(acts(Screen::Photo, Facts::default()), [Act::Back]);
        let kept = acts(Screen::Photo, Facts { keeps_pictures: true, ..Facts::default() });
        assert_eq!(kept, [Act::KeepPhoto, Act::Back]);
    }

    #[test]
    fn nothing_at_the_desk_leads_to_a_title() {
        let facts = Facts { desk: true, last_flight: true, flown: true, ..Facts::default() };
        for screen in WITH_A_MENU.into_iter().filter(|screen| *screen != Screen::Title) {
            let menu = screen.menu(&facts).expect("a screen with nothing in the air has a menu");
            assert!(!menu.acts.contains(&Act::ToTitle) && menu.back != Some(Act::ToTitle), "{screen:?}");
        }
    }

    #[test]
    fn every_setting_can_be_turned_and_turned_back() {
        let made = Settings::default();
        for setting in Setting::ALL {
            let turned = setting.turned(made, false);
            assert_ne!(turned, made, "{setting:?}");
            assert_eq!(setting.turned(turned, true), made, "{setting:?}");
            assert_ne!(setting.shown(&turned), setting.shown(&made), "{setting:?}");
        }
    }

    #[test]
    fn the_wings_are_dressed_only_by_those_who_touch_them() {
        let offers = |keys| {
            let menu = Screen::Settings.menu(&Facts { keys, ..Facts::default() }).expect("the settings are a menu");
            menu.acts.contains(&Act::Turn(Setting::Plumage))
        };
        assert!(offers(false) && !offers(true));
    }

    #[test]
    fn the_records_list_the_table_best_first() {
        let run =
            |score| Entry { score, round: 2, rivals: 5, deaths: 1, date: "2026-12-25".into(), daily: score == 700 };
        let card = records(&Facts { table: vec![run(900), run(700)], ..Facts::default() });
        assert!(card.lines[0].0.contains("900") && card.lines[0].1 == Tone::Gold);
        assert!(card.lines[1].0.ends_with("· DAILY"));
        assert_eq!(records(&Facts::default()).lines[0].0, "NO FLIGHTS ON RECORD YET");
    }
}
