//! The screens of the game and what is on each one's card: the words, the
//! choices, and what picking a choice does.
use crate::gfx::grouped;
use crate::host::Extra;
use crate::save::{Entry, Settings};
use crate::ui::card::{Accent, Card, Choice, Row};
use crate::ui::climb;

/// Where the player is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    /// Whom the game is made for. It comes before the title, once a visit.
    MadeFor,
    Title,
    /// A choice of the title is on its way: something that an earlier visit
    /// left has yet to be flown again.
    Waiting,
    /// Nobody came to the title for a while, and the cabinet plays to itself.
    Demo,
    Records,
    /// Those who made Joust, whom this game has to thank. It lies behind the
    /// records.
    Thanks,
    Settings,
    /// What comes with the game, to keep.
    Extras,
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
    ToThanks,
    ToSettings,
    ToExtras,
    HandOver(Extra),
    /// Back to the screen the player came from.
    Back,
    /// Out of the game, where whatever runs it lets the player go.
    Leave,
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

    fn name(self) -> &'static str {
        match self {
            Setting::Sound => "SOUND",
            Setting::Music => "MUSIC",
            Setting::Shake => "SCREEN SHAKE",
            Setting::Flashes => "FLASHES",
            Setting::Scanlines => "SCANLINES",
            Setting::Ghost => "GHOST OF YOUR BEST",
            Setting::Vibration => "VIBRATION",
            Setting::Plumage => "PLUMAGE",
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

    /// The settings with this one turned: a volume a step `up` or down, a
    /// switch thrown.
    pub fn turned(self, mut settings: Settings, up: bool) -> Settings {
        let stepped = |volume: crate::save::Volume| {
            if up { volume.louder() } else { volume.quieter() }
        };
        match self {
            Setting::Sound => settings.sound = stepped(settings.sound),
            Setting::Music => settings.music = stepped(settings.music),
            Setting::Shake => settings.shake ^= true,
            Setting::Flashes => settings.reduced_flashing ^= true,
            Setting::Scanlines => settings.scanlines ^= true,
            Setting::Ghost => settings.ghost ^= true,
            Setting::Vibration => settings.vibration ^= true,
            Setting::Plumage => {
                settings.plumage = if up {
                    settings.plumage.next()
                } else {
                    settings.plumage.previous()
                };
            }
        }
        settings
    }
}

/// Which key does what, on the cards for those who play with keys.
const KEYS: &str = "← → FLAP · ↑ RISE · ↓ DART";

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
#[derive(Clone, PartialEq, Eq, Debug, Default)]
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
    /// The run was long enough to have something to show: its climb, and its
    /// photograph.
    pub flown: bool,
    /// The host can keep a picture for the player.
    pub keeps_pictures: bool,
    /// The host has what comes with the game.
    pub has_extras: bool,
    /// Nothing can be stored here: records last only as long as the visit.
    pub forgetful: bool,
    /// The run as it was last saved lasts only as long as the visit.
    pub at_risk: bool,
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
    /// The menu this screen shows; none while a bird is in the air, or on its
    /// way.
    pub fn menu(self, facts: &Facts) -> Option<Menu> {
        let (card, acts, back) = match self {
            Screen::MadeFor
            | Screen::Waiting
            | Screen::Demo
            | Screen::Flying
            | Screen::LastFlight => return None,
            Screen::Title => title(facts),
            Screen::Records => (
                records(facts),
                vec![Act::ToThanks, Act::Back],
                Some(Act::Back),
            ),
            Screen::Thanks => {
                (thanks(), vec![Act::ToRecords], Some(Act::ToRecords))
            }
            Screen::Settings => settings(facts),
            Screen::Extras => extras(),
            Screen::Ready => ready(facts),
            Screen::Paused => (
                paused(facts),
                vec![Act::Resume, Act::ToSettings, Act::EndRun],
                Some(Act::Resume),
            ),
            Screen::Over => over(facts),
            Screen::Photo => photo(facts),
        };
        Some(Menu { card, acts, back })
    }

    /// What the screen is called for someone who cannot see it: its heading, or
    /// what it shows instead of one.
    pub fn name(self, card: &Card) -> &str {
        match self {
            Screen::Title => "STRUTHIO",
            Screen::Photo => "FLIGHT PHOTO",
            _ => &card.heading,
        }
    }
}

/// Whom the game is made for.
pub fn made_for() -> Card {
    Card {
        heading: "GEORGE A. SKELLY".into(),
        lines: vec![("GAS PROJECT".into(), Accent::Gold)],
        ..Card::default()
    }
}

type Laid = (Card, Vec<Act>, Option<Act>);

/// A card of `choices`, each with its act.
fn chosen_from(
    card: Card,
    choices: impl IntoIterator<Item = (Choice, Act)>,
    back: Option<Act>,
) -> Laid {
    let (choices, acts): (Vec<Choice>, Vec<Act>) = choices.into_iter().unzip();
    (Card { choices, ..card }, acts, back)
}

fn title(facts: &Facts) -> Laid {
    // Whoever has a score to beat knows how to fly.
    let note = match (facts.best, facts.keys) {
        _ if facts.forgetful => small_print("SAVES ARE OFF HERE"),
        (1.., _) => {
            Some((format!("BEST {}", grouped(facts.best)), Accent::Gold))
        }
        (_, true) => small_print(KEYS),
        (_, false) => small_print("TAP A SIDE TO FLAP · BOTH TO RISE"),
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
    chosen_from(
        Card { note, ..Card::default() },
        first.into_iter().chain(others),
        Some(Act::Leave),
    )
}

/// The desk's title: the keys, over the tower that waits.
fn ready(facts: &Facts) -> Laid {
    let another = if facts.daily {
        (Choice::small("FRESH TOWER"), Act::Start)
    } else {
        (Choice::small("DAILY TOWER"), Act::Daily)
    };
    let card = Card {
        heading: "STRUTHIO".into(),
        lines: vec![
            (KEYS.into(), Accent::Plain),
            ("ESC PAUSES".into(), Accent::Quiet),
        ],
        note: small_print("ANY WING KEY IS THE FIRST FLAP"),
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
fn small_print(words: &str) -> Option<(String, Accent)> {
    Some((words.to_string(), Accent::Quiet))
}

fn records(facts: &Facts) -> Card {
    let row = |run: &Entry| {
        let tower = if run.daily { "DAILY " } else { "" };
        let remark =
            format!("{tower}{}", day_of(&run.date).unwrap_or_default());
        Row {
            number: grouped(run.score),
            detail: format!("ROUND {}", run.round),
            remark: remark.trim_end().into(),
        }
    };
    let table: Vec<Row> = facts.table.iter().map(row).collect();
    let nothing = table
        .is_empty()
        .then(|| ("NO FLIGHTS ON RECORD YET".to_string(), Accent::Quiet));
    let choices = vec![Choice::new("THE 1982 TEAM"), Choice::new("BACK")];
    Card {
        heading: "RECORDS".into(),
        lines: nothing.into_iter().collect(),
        table,
        choices,
        ..Card::default()
    }
}

/// A rider on a great bird, and the higher lance wins: that was theirs first.
fn thanks() -> Card {
    let team = super::words::TEAM_OF_1982
        .into_iter()
        .map(|name| (name.to_string(), Accent::Plain));
    Card {
        heading: "WITH THANKS".into(),
        lines: [("THE TEAM OF JOUST, 1982".to_string(), Accent::Gold)]
            .into_iter()
            .chain(team)
            .collect(),
        exhibit_rows: 44,
        choices: vec![Choice::new("BACK")],
        note: small_print("NOT CONNECTED WITH JOUST'S OWNERS"),
        ..Card::default()
    }
}

/// The day of a date such as `2026-12-25`, as it is said: `25 DEC`. None if it
/// is no date.
fn day_of(date: &str) -> Option<String> {
    const MONTHS: [&str; 12] = [
        "JAN", "FEB", "MAR", "APR", "MAY", "JUN", "JUL", "AUG", "SEP", "OCT",
        "NOV", "DEC",
    ];
    let mut parts = date.split('-').map(|part| part.parse::<usize>().ok());
    let (_, month, day) = (parts.next()??, parts.next()??, parts.next()??);
    let name = MONTHS.get(month.checked_sub(1)?)?;
    (1..=31).contains(&day).then(|| format!("{day} {name}"))
}

fn settings(facts: &Facts) -> Laid {
    let (mut choices, mut acts): (Vec<Choice>, Vec<Act>) = Setting::ALL
        .into_iter()
        .map(|setting| {
            (
                Choice::set_to(setting.name(), setting.shown(&facts.settings)),
                Act::Turn(setting),
            )
        })
        .unzip();
    if facts.has_extras {
        choices.push(Choice::new("BOOK AND STENCIL"));
        acts.push(Act::ToExtras);
    }
    choices.push(Choice::new("BACK"));
    acts.push(Act::Back);
    let note = if facts.keys {
        "← → CHANGE A SETTING"
    } else {
        "TAP A SETTING TO CHANGE IT"
    };
    let card = Card {
        heading: "SETTINGS".into(),
        choices,
        note: small_print(note),
        ..Card::default()
    };
    (card, acts, Some(Act::Back))
}

/// What comes with the game where it is sold.
fn extras() -> Laid {
    let card = Card {
        heading: "EXTRAS".into(),
        lines: vec![
            ("THEY COME WITH THE GAME".into(), Accent::Cyan),
            ("YOURS TO READ AND TO MAKE".into(), Accent::Plain),
        ],
        note: small_print("SAVED TO DOWNLOADS, IN STRUTHIO"),
        ..Card::default()
    };
    let choices = [
        (Choice::new("SAVE THE SOURCE BOOK"), Act::HandOver(Extra::Book)),
        (Choice::new("SAVE THE STENCIL KIT"), Act::HandOver(Extra::Stencil)),
        (Choice::new("BACK"), Act::ToSettings),
    ];
    chosen_from(card, choices, Some(Act::ToSettings))
}

fn paused(facts: &Facts) -> Card {
    Card {
        heading: "PAUSED".into(),
        lines: vec![(
            format!("SCORE {} · ROUND {}", grouped(facts.score), facts.round),
            Accent::Plain,
        )],
        choices: vec![
            Choice::new("RESUME"),
            Choice::new("SETTINGS"),
            Choice::new("END RUN"),
        ],
        note: match (facts.at_risk, facts.keys) {
            (true, _) => small_print("NOT SAVED: KEEP STRUTHIO OPEN"),
            (false, true) => small_print(KEYS),
            (false, false) => None,
        },
        ..Card::default()
    }
}

fn over(facts: &Facts) -> Laid {
    let standing = match facts.ending {
        Ending::NewHighScore => {
            Some(("NEW HIGH SCORE".to_string(), Accent::Gold))
        }
        Ending::Practice => {
            Some(("SECOND CHANCE · NOT RANKED".to_string(), Accent::Quiet))
        }
        Ending::Plain => (facts.best > 0)
            .then(|| (format!("BEST {}", grouped(facts.best)), Accent::Quiet)),
    };
    let score = (grouped(facts.score), Accent::Loud);
    let reached = (format!("REACHED ROUND {}", facts.round), Accent::Cyan);
    let card = Card {
        heading: "GAME OVER".into(),
        grave: true,
        lines: [Some(score), Some(reached), standing]
            .into_iter()
            .flatten()
            .collect(),
        exhibit_rows: if facts.flown { climb::HEIGHT } else { 0 },
        note: facts
            .last_flight
            .then(|| small_print("LAST FLIGHT: TAKE THE WINGS BACK"))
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
    let others = others
        .into_iter()
        .filter(|(offered, ..)| *offered)
        .map(|(_, label, act)| (Choice::small(label), act));
    chosen_from(
        card,
        [again].into_iter().chain(others),
        (!facts.desk).then_some(Act::ToTitle),
    )
}

/// What is beneath the photograph once it has developed.
fn photo(facts: &Facts) -> Laid {
    let words = if facts.keeps_pictures {
        "THE WHOLE RUN IN ONE LONG EXPOSURE"
    } else {
        "A SCREENSHOT KEEPS IT"
    };
    let card = Card {
        lines: vec![(words.to_string(), Accent::Quiet)],
        ..Card::default()
    };
    let save = facts
        .keeps_pictures
        .then(|| (Choice::small("SAVE PICTURE"), Act::KeepPhoto));
    let back = (Choice::small("BACK"), Act::Back);
    chosen_from(card, save.into_iter().chain([back]), Some(Act::Back))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ui::Layout;

    const WITH_A_MENU: [Screen; 9] = [
        Screen::Title,
        Screen::Records,
        Screen::Thanks,
        Screen::Settings,
        Screen::Extras,
        Screen::Ready,
        Screen::Paused,
        Screen::Over,
        Screen::Photo,
    ];

    #[test]
    fn every_menu_has_an_act_for_each_choice() {
        let busy = Facts {
            saved_round: Some(3),
            last_flight: true,
            flown: true,
            ..Facts::default()
        };
        for facts in [Facts::default(), busy] {
            for screen in WITH_A_MENU {
                let menu = screen
                    .menu(&facts)
                    .expect("a screen with nothing in the air has a menu");
                assert_eq!(
                    menu.card.choices.len(),
                    menu.acts.len(),
                    "{screen:?}"
                );
            }
        }
        assert!(
            Screen::Flying.menu(&Facts::default()).is_none()
                && Screen::LastFlight.menu(&Facts::default()).is_none()
        );
    }

    #[test]
    fn the_words_of_every_card_fit_whatever_there_is_to_say() {
        let run = |daily| Entry {
            score: 8_888_888,
            round: 88,
            rivals: 888,
            deaths: 88,
            date: "2026-12-28".into(),
            daily,
        };
        let busy = Facts {
            score: 8_888_888,
            round: 88,
            best: 8_888_888,
            saved_round: Some(88),
            last_flight: true,
            flown: true,
            table: (0..10).map(|place| run(place % 2 == 0)).collect(),
            ..Facts::default()
        };
        let endings = [Ending::Plain, Ending::NewHighScore, Ending::Practice];
        let layouts = [
            Layout::fit(390.0, 844.0, true),
            Layout::fit(1280.0, 800.0, false),
        ];
        for facts in [Facts::default(), busy] {
            for (which, ending) in
                (0..64).flat_map(|which| endings.map(|ending| (which, ending)))
            {
                let [daily, keys, desk, keeps_pictures, forgetful, has_extras] =
                    [1, 2, 4, 8, 16, 32].map(|bit| which & bit != 0);
                let at_risk = forgetful;
                let facts = Facts {
                    ending,
                    daily,
                    keys,
                    desk,
                    keeps_pictures,
                    has_extras,
                    forgetful,
                    at_risk,
                    ..facts.clone()
                };
                for (screen, layout) in WITH_A_MENU
                    .into_iter()
                    .flat_map(|screen| layouts.map(|layout| (screen, layout)))
                {
                    let card = screen
                        .menu(&facts)
                        .expect("a screen with nothing in the air has a menu")
                        .card;
                    assert_eq!(
                        card.outgrown(layout.playfield),
                        [""; 0],
                        "{screen:?}"
                    );
                }
            }
        }
    }

    #[test]
    fn every_word_a_setting_can_be_set_to_fits() {
        // More turns each way than any setting has steps.
        for (setting, up) in Setting::ALL
            .into_iter()
            .flat_map(|setting| [(setting, false), (setting, true)])
        {
            let turn =
                |settings: &Settings| Some(setting.turned(*settings, up));
            for settings in
                std::iter::successors(Some(Settings::default()), turn).take(24)
            {
                let card = Screen::Settings
                    .menu(&Facts { settings, ..Facts::default() })
                    .expect("a menu")
                    .card;
                assert_eq!(card.outgrown(Layout::default().playfield), [""; 0]);
            }
        }
    }

    #[test]
    fn a_paused_run_that_is_not_saved_says_so_rather_than_which_key_does_what()
    {
        let note = |at_risk, keys| {
            paused(&Facts { at_risk, keys, ..Facts::default() })
                .note
                .map(|(words, _)| words)
        };
        assert_eq!(
            [note(false, false), note(false, true)],
            [None, Some(KEYS.to_string())]
        );
        assert_eq!(
            note(true, false).as_deref(),
            Some("NOT SAVED: KEEP STRUTHIO OPEN")
        );
        assert_eq!(note(true, false), note(true, true));
    }

    #[test]
    fn a_saved_run_is_offered_first() {
        let menu = Screen::Title
            .menu(&Facts { saved_round: Some(4), ..Facts::default() })
            .expect("the title has a menu");
        assert_eq!(menu.card.choices[0].label, "CONTINUE · ROUND 4");
        assert_eq!(menu.acts[..2], [Act::Continue, Act::Start]);
    }

    #[test]
    fn the_end_of_a_run_says_how_it_stands() {
        let says = |ending| {
            over(&Facts { score: 500, best: 900, ending, ..Facts::default() })
                .0
                .lines[2]
                .0
                .clone()
        };
        assert_eq!(says(Ending::Plain), "BEST 900");
        assert_eq!(says(Ending::NewHighScore), "NEW HIGH SCORE");
        assert_eq!(says(Ending::Practice), "SECOND CHANCE · NOT RANKED");
        assert_eq!(
            over(&Facts::default()).0.lines.len(),
            2,
            "no score to beat, no word of one"
        );
    }

    #[test]
    fn a_daily_run_ends_with_the_daily_tower_again() {
        let menu = Screen::Over
            .menu(&Facts { daily: true, ..Facts::default() })
            .expect("the end of a run has a menu");
        assert_eq!(menu.acts[0], Act::Daily);
    }

    #[test]
    fn a_photograph_is_offered_of_a_run_worth_one_and_kept_where_pictures_can_be()
     {
        let acts = |screen: Screen, facts| {
            screen.menu(&facts).expect("the run is over").acts
        };
        assert!(
            acts(Screen::Over, Facts { flown: true, ..Facts::default() })
                .contains(&Act::Photo)
        );
        assert!(!acts(Screen::Over, Facts::default()).contains(&Act::Photo));
        assert_eq!(acts(Screen::Photo, Facts::default()), [Act::Back]);
        let kept = acts(
            Screen::Photo,
            Facts { keeps_pictures: true, ..Facts::default() },
        );
        assert_eq!(kept, [Act::KeepPhoto, Act::Back]);
    }

    #[test]
    fn the_extras_are_offered_only_where_there_are_any() {
        let acts = |has_extras| {
            Screen::Settings
                .menu(&Facts { has_extras, ..Facts::default() })
                .expect("the settings are a menu")
                .acts
        };
        assert!(acts(true).contains(&Act::ToExtras));
        assert!(!acts(false).contains(&Act::ToExtras));
    }

    #[test]
    fn nothing_at_the_desk_leads_to_a_title() {
        let facts = Facts {
            desk: true,
            last_flight: true,
            flown: true,
            ..Facts::default()
        };
        for screen in
            WITH_A_MENU.into_iter().filter(|screen| *screen != Screen::Title)
        {
            let menu = screen
                .menu(&facts)
                .expect("a screen with nothing in the air has a menu");
            assert!(
                !menu.acts.contains(&Act::ToTitle)
                    && menu.back != Some(Act::ToTitle),
                "{screen:?}"
            );
        }
    }

    #[test]
    fn every_setting_can_be_turned_and_turned_back() {
        let made = Settings::default();
        for setting in Setting::ALL {
            let turned = setting.turned(made, false);
            assert_ne!(turned, made, "{setting:?}");
            assert_eq!(setting.turned(turned, true), made, "{setting:?}");
            assert_ne!(
                setting.shown(&turned),
                setting.shown(&made),
                "{setting:?}"
            );
        }
    }

    #[test]
    fn every_setting_is_offered_to_every_player() {
        for keys in [false, true] {
            let menu = Screen::Settings
                .menu(&Facts { keys, ..Facts::default() })
                .expect("the settings are a menu");
            let acts: Vec<Act> = Setting::ALL
                .into_iter()
                .map(Act::Turn)
                .chain([Act::Back])
                .collect();
            assert_eq!(menu.acts, acts);
        }
    }

    #[test]
    fn the_records_list_the_table_best_first() {
        let run = |score| Entry {
            score,
            round: 2,
            rivals: 5,
            deaths: 1,
            date: "2026-12-25".into(),
            daily: score == 700,
        };
        let card = records(&Facts {
            table: vec![run(900), run(700)],
            ..Facts::default()
        });
        assert_eq!(
            card.table
                .iter()
                .map(|row| row.number.as_str())
                .collect::<Vec<_>>(),
            ["900", "700"]
        );
        assert_eq!(
            [&card.table[0].remark, &card.table[1].remark],
            ["25 DEC", "DAILY 25 DEC"]
        );
        assert!(card.lines.is_empty());
        assert_eq!(
            records(&Facts::default()).lines[0].0,
            "NO FLIGHTS ON RECORD YET"
        );
    }

    #[test]
    fn a_day_is_said_only_if_it_is_one() {
        assert_eq!(day_of("2027-01-05").as_deref(), Some("5 JAN"));
        for nonsense in [
            "",
            "yesterday",
            "2027-13-05",
            "2027-00-05",
            "2027-01-32",
            "2027-01",
        ] {
            assert_eq!(day_of(nonsense), None, "{nonsense:?}");
        }
    }
}
