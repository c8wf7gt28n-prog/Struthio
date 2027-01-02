//! The cards: what each of them says, word for word, and what picking each of
//! its choices does.
use super::screen::{Act, Screen};
use super::setting::Setting;
use super::words::{DOC, TEAM_OF_1982};
use crate::gfx::grouped;
use crate::host::Extra;
use crate::save::{Entry, Settings};
use crate::ui::card::{Accent, Card, Choice, Row};
use crate::ui::climb;

/// What the cards need to know.
#[derive(Clone, Default)]
pub struct Facts<'a> {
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
    /// What the host can hand over.
    pub extras: &'a [Extra],
    /// Nothing can be stored here: records last only as long as the visit.
    pub forgetful: bool,
    /// The run as it was last saved lasts only as long as the visit.
    pub at_risk: bool,
    pub settings: Settings,
    /// The best runs on record, the best first.
    pub table: &'a [Entry],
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

/// A screen's card, the act of each of its choices, and what Back does.
pub struct Menu {
    pub card: Card,
    pub acts: Vec<Act>,
    pub back: Option<Act>,
}

impl Menu {
    /// A card of `choices`, each beside its act.
    fn of(
        card: Card,
        choices: impl IntoIterator<Item = (Choice, Act)>,
        back: Option<Act>,
    ) -> Menu {
        let (choices, acts) = choices.into_iter().unzip();
        Menu { card: Card { choices, ..card }, acts, back }
    }
}

impl Screen {
    /// The menu this screen shows; none while a bird is in the air, or on its
    /// way.
    pub fn menu(self, facts: &Facts) -> Option<Menu> {
        Some(match self {
            Screen::MadeFor => made_for(),
            Screen::Title => title(facts),
            Screen::Ready => ready(facts),
            Screen::Paused => paused(facts),
            Screen::Over => over(facts),
            Screen::Photo => photo(facts),
            Screen::Records => records(facts),
            Screen::Thanks => thanks(),
            Screen::Settings => settings(facts),
            Screen::Extras => extras(),
            Screen::Waiting
            | Screen::Demo
            | Screen::Flying
            | Screen::LastFlight => return None,
        })
    }

    /// Its `card` for someone who cannot see it: what the screen is called, by
    /// its heading or by the picture it shows instead of one, and every word.
    pub fn read_out(self, card: &Card) -> String {
        let name = match self {
            Screen::Title => "STRUTHIO",
            Screen::Photo => "FLIGHT PHOTO",
            _ => &card.heading,
        };
        let words = [name.to_string()].into_iter().chain(card.words());
        words.collect::<Vec<String>>().join(". ")
    }
}

/// Which key does what, for those who play with keys.
const KEYS: &str = "← → FLAP · ↑ RISE · ↓ DART";

/// A line that does not ask for attention.
fn quiet(words: impl Into<String>) -> (String, Accent) {
    (words.into(), Accent::Quiet)
}

/// Whom the game is made for.
fn made_for() -> Menu {
    let card = Card {
        heading: DOC.into(),
        lines: vec![("GAS PROJECT".into(), Accent::Gold)],
        ..Card::default()
    };
    Menu::of(card, [], None)
}

fn title(facts: &Facts) -> Menu {
    // Whoever has a score to beat knows how to fly.
    let note = match (facts.best, facts.keys) {
        _ if facts.forgetful => quiet("SAVES ARE OFF HERE"),
        (1.., _) => (format!("BEST {}", grouped(facts.best)), Accent::Gold),
        (_, true) => quiet(KEYS),
        (_, false) => quiet("TAP A SIDE TO FLAP · BOTH TO RISE"),
    };
    let mut choices = match facts.saved_round {
        Some(round) => vec![
            (Choice::grand(format!("CONTINUE · ROUND {round}")), Act::Continue),
            (Choice::small("NEW RUN"), Act::Start),
        ],
        None => vec![(Choice::grand("START"), Act::Start)],
    };
    choices.extend([
        (Choice::small("DAILY"), Act::Daily),
        (Choice::small("RECORDS"), Act::Visit(Screen::Records)),
        (Choice::small("SETTINGS"), Act::Visit(Screen::Settings)),
    ]);
    let card = Card { note: Some(note), ..Card::default() };
    Menu::of(card, choices, Some(Act::Leave))
}

/// The desk's title: the keys, over the tower that waits.
fn ready(facts: &Facts) -> Menu {
    let card = Card {
        heading: "STRUTHIO".into(),
        lines: vec![(KEYS.into(), Accent::Plain), quiet("ESC PAUSES")],
        note: Some(quiet("ANY WING KEY IS THE FIRST FLAP")),
        ..Card::default()
    };
    let another = if facts.daily {
        (Choice::small("FRESH TOWER"), Act::Start)
    } else {
        (Choice::small("DAILY TOWER"), Act::Daily)
    };
    let choices = [
        (Choice::grand("START"), Act::Resume),
        another,
        (Choice::small("RECORDS"), Act::Visit(Screen::Records)),
        (Choice::small("SETTINGS"), Act::Visit(Screen::Settings)),
    ];
    Menu::of(card, choices, None)
}

fn paused(facts: &Facts) -> Menu {
    let (score, round) = (grouped(facts.score), facts.round);
    let card = Card {
        heading: "PAUSED".into(),
        lines: vec![(format!("SCORE {score} · ROUND {round}"), Accent::Plain)],
        note: match (facts.at_risk, facts.keys) {
            (true, _) => Some(quiet("NOT SAVED: KEEP STRUTHIO OPEN")),
            (false, true) => Some(quiet(KEYS)),
            (false, false) => None,
        },
        ..Card::default()
    };
    let choices = [
        (Choice::new("RESUME"), Act::Resume),
        (Choice::new("SETTINGS"), Act::Visit(Screen::Settings)),
        (Choice::new("END RUN"), Act::EndRun),
    ];
    Menu::of(card, choices, Some(Act::Resume))
}

fn over(facts: &Facts) -> Menu {
    let mut lines = vec![
        (grouped(facts.score), Accent::Loud),
        (format!("REACHED ROUND {}", facts.round), Accent::Cyan),
    ];
    match facts.ending {
        Ending::NewHighScore => {
            lines.push(("NEW HIGH SCORE".into(), Accent::Gold))
        }
        Ending::Practice => lines.push(quiet("SECOND CHANCE · NOT RANKED")),
        Ending::Plain if facts.best > 0 => {
            lines.push(quiet(format!("BEST {}", grouped(facts.best))))
        }
        Ending::Plain => {}
    }
    let card = Card {
        heading: "GAME OVER".into(),
        grave: true,
        lines,
        exhibit_rows: if facts.flown { climb::HEIGHT } else { 0 },
        note: facts
            .last_flight
            .then(|| quiet("LAST FLIGHT: TAKE THE WINGS BACK")),
        ..Card::default()
    };

    let mut choices = vec![if facts.daily {
        (Choice::grand("DAILY TOWER AGAIN"), Act::Daily)
    } else {
        (Choice::grand("NEW RUN"), Act::Start)
    }];
    if facts.last_flight {
        choices.push((Choice::small("LAST FLIGHT"), Act::LastFlight));
    }
    if facts.flown {
        choices.push((Choice::small("PHOTO"), Act::Photo));
    }
    if facts.desk {
        return Menu::of(card, choices, None);
    }
    choices.push((Choice::small("TITLE"), Act::ToTitle));
    Menu::of(card, choices, Some(Act::ToTitle))
}

/// What is beneath the photograph once it has developed.
fn photo(facts: &Facts) -> Menu {
    let back = (Choice::small("BACK"), Act::Back);
    let (words, choices) = if facts.keeps_pictures {
        let save = (Choice::small("SAVE PICTURE"), Act::KeepPhoto);
        ("THE WHOLE RUN IN ONE LONG EXPOSURE", vec![save, back])
    } else {
        ("A SCREENSHOT KEEPS IT", vec![back])
    };
    let card = Card { lines: vec![quiet(words)], ..Card::default() };
    Menu::of(card, choices, Some(Act::Back))
}

fn records(facts: &Facts) -> Menu {
    let row = |run: &Entry| {
        let tower = if run.daily { "DAILY " } else { "" };
        let day = day_of(&run.date).unwrap_or_default();
        Row {
            number: grouped(run.score),
            detail: format!("ROUND {}", run.round),
            remark: format!("{tower}{day}").trim_end().into(),
        }
    };
    let card = Card {
        heading: "RECORDS".into(),
        lines: if facts.table.is_empty() {
            vec![quiet("NO FLIGHTS ON RECORD YET")]
        } else {
            Vec::new()
        },
        table: facts.table.iter().map(row).collect(),
        ..Card::default()
    };
    let choices = [
        (Choice::new("THE 1982 TEAM"), Act::Visit(Screen::Thanks)),
        (Choice::new("BACK"), Act::Back),
    ];
    Menu::of(card, choices, Some(Act::Back))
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

/// A rider on a great bird, and the higher lance wins: that was theirs first.
fn thanks() -> Menu {
    /// Room for a row of six rings.
    const RING_ROWS: i32 = 44;
    let mut lines = vec![("THE TEAM OF JOUST, 1982".into(), Accent::Gold)];
    lines.extend(TEAM_OF_1982.map(|name| (name.into(), Accent::Plain)));
    let card = Card {
        heading: "WITH THANKS".into(),
        lines,
        exhibit_rows: RING_ROWS,
        note: Some(quiet("NOT CONNECTED WITH JOUST'S OWNERS")),
        ..Card::default()
    };
    Menu::of(card, [(Choice::new("BACK"), Act::Back)], Some(Act::Back))
}

fn settings(facts: &Facts) -> Menu {
    let mut choices = Setting::ALL
        .map(|setting| {
            let (name, value) = setting.shown(&facts.settings);
            (Choice::set_to(name, value), Act::Turn(setting))
        })
        .to_vec();
    let has = |extra| facts.extras.contains(&extra);
    if has(Extra::Book) && has(Extra::Stencil) {
        let extras = Act::Visit(Screen::Extras);
        choices.push((Choice::new("BOOK AND STENCIL"), extras));
    }
    if has(Extra::Licences) {
        let licences = Act::HandOver(Extra::Licences);
        choices.push((Choice::new("SAVE THE LICENCES"), licences));
    }
    choices.push((Choice::new("BACK"), Act::Back));
    let note = if facts.keys {
        "← → CHANGE A SETTING"
    } else {
        "TAP A SETTING TO CHANGE IT"
    };
    let card = Card {
        heading: "SETTINGS".into(),
        note: Some(quiet(note)),
        ..Card::default()
    };
    Menu::of(card, choices, Some(Act::Back))
}

/// What comes with the game where it is sold.
fn extras() -> Menu {
    let card = Card {
        heading: "EXTRAS".into(),
        lines: vec![
            ("THEY COME WITH THE GAME".into(), Accent::Cyan),
            ("YOURS TO READ AND TO MAKE".into(), Accent::Plain),
        ],
        note: Some(quiet("SAVED TO DOWNLOADS, IN STRUTHIO")),
        ..Card::default()
    };
    let choices = [
        (Choice::new("SAVE THE SOURCE BOOK"), Act::HandOver(Extra::Book)),
        (Choice::new("SAVE THE STENCIL KIT"), Act::HandOver(Extra::Stencil)),
        (Choice::new("BACK"), Act::Back),
    ];
    Menu::of(card, choices, Some(Act::Back))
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
        let table: Vec<Entry> =
            (0..10).map(|place| run(place % 2 == 0)).collect();
        let busy = Facts {
            score: 8_888_888,
            round: 88,
            best: 8_888_888,
            saved_round: Some(88),
            last_flight: true,
            flown: true,
            table: &table,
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
                let [daily, keys, desk, keeps_pictures, forgetful, sold] =
                    [1, 2, 4, 8, 16, 32].map(|bit| which & bit != 0);
                let at_risk = forgetful;
                let facts = Facts {
                    ending,
                    daily,
                    keys,
                    desk,
                    keeps_pictures,
                    extras: if sold { &Extra::ALL } else { &[] },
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
        for (setting, by) in Setting::ALL
            .into_iter()
            .flat_map(|setting| [(setting, -1), (setting, 1)])
        {
            let turn =
                |settings: &Settings| Some(setting.turned(*settings, by));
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
                .card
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
                .card
                .lines[2]
                .0
                .clone()
        };
        assert_eq!(says(Ending::Plain), "BEST 900");
        assert_eq!(says(Ending::NewHighScore), "NEW HIGH SCORE");
        assert_eq!(says(Ending::Practice), "SECOND CHANCE · NOT RANKED");
        assert_eq!(
            over(&Facts::default()).card.lines.len(),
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
    fn what_the_host_can_hand_over_is_offered_and_nothing_else() {
        let offers = |extras: &[Extra]| {
            let facts = Facts { extras, ..Facts::default() };
            let menu = Screen::Settings.menu(&facts).expect("a menu");
            [Act::Visit(Screen::Extras), Act::HandOver(Extra::Licences)]
                .map(|act| menu.acts.contains(&act))
        };
        assert_eq!(offers(&[]), [false, false]);
        assert_eq!(offers(&[Extra::Licences]), [false, true]);
        assert_eq!(offers(&Extra::ALL), [true, true]);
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
        let table = [run(900), run(700)];
        let card = records(&Facts { table: &table, ..Facts::default() }).card;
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
            records(&Facts::default()).card.lines[0].0,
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
