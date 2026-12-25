//! The screens of the game and what is on each one's card: the words, the
//! choices, and what picking a choice does.
use crate::gfx::text::grouped;
use crate::ui::card::{Card, Choice, Mood, Tone};

/// Where the player is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Screen {
    Title,
    Flying,
    Paused,
    /// The run has ended.
    Over,
}

/// What picking a choice does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Act {
    /// A new run on a tower nobody has seen.
    Start,
    /// A new run on today's tower: the same for everyone, all day.
    Daily,
    Resume,
    /// Give the run up and see how it ended.
    EndRun,
    ToTitle,
}

/// What a card needs to know about the run and the records.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Facts {
    pub score: i64,
    pub round: i64,
    /// The best score before this run.
    pub best: i64,
    pub daily: bool,
    /// Keys or a pad are in use: say which key does what.
    pub keys: bool,
}

/// A screen's card, the act of each of its choices, and what Back does.
pub struct Menu {
    pub card: Card,
    pub acts: Vec<Act>,
    pub back: Option<Act>,
}

impl Screen {
    /// The menu this screen shows; none while the bird is flying.
    pub fn menu(self, facts: &Facts) -> Option<Menu> {
        let (card, acts, back) = match self {
            Screen::Flying => return None,
            Screen::Title => (title(facts), vec![Act::Start, Act::Daily], None),
            Screen::Paused => (paused(facts), vec![Act::Resume, Act::EndRun], Some(Act::Resume)),
            Screen::Over => {
                (over(facts), vec![if facts.daily { Act::Daily } else { Act::Start }, Act::ToTitle], Some(Act::ToTitle))
            }
        };
        Some(Menu { card, acts, back })
    }
}

fn title(facts: &Facts) -> Card {
    Card {
        choices: vec![Choice::new("START"), Choice::new("DAILY TOWER")],
        lines: if facts.best > 0 { vec![(format!("HI {}", grouped(facts.best)), Tone::Gold)] } else { Vec::new() },
        note: if facts.keys {
            "ARROWS FLAP · UP FLAPS HARD · DOWN DARTS".into()
        } else {
            "TAP A SIDE TO FLAP THAT WAY · BOTH TO RISE".into()
        },
        ..Card::default()
    }
}

fn paused(facts: &Facts) -> Card {
    Card {
        heading: "PAUSED".into(),
        lines: vec![
            (format!("SCORE {}", grouped(facts.score)), Tone::Plain),
            (format!("ROUND {}", facts.round), Tone::Quiet),
        ],
        choices: vec![Choice::new("RESUME"), Choice::new("END RUN")],
        note: if facts.keys { "LEFT ← → RIGHT · UP FLAP · DOWN DART · ESC PAUSE".into() } else { String::new() },
        ..Card::default()
    }
}

fn over(facts: &Facts) -> Card {
    let record = facts.score > facts.best && facts.score > 0;
    let standing = if record {
        ("NEW HIGH SCORE".to_string(), Tone::Gold)
    } else {
        (format!("HI {}", grouped(facts.best)), Tone::Quiet)
    };
    Card {
        heading: "GAME OVER".into(),
        mood: Mood::Grave,
        lines: vec![
            (format!("FINAL {}", grouped(facts.score)), Tone::Plain),
            standing,
            (format!("REACHED ROUND {}", facts.round), Tone::Cyan),
        ],
        choices: vec![Choice::new(if facts.daily { "DAILY TOWER AGAIN" } else { "NEW RUN" }), Choice::new("TITLE")],
        ..Card::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_menu_has_an_act_for_each_choice() {
        for screen in [Screen::Title, Screen::Paused, Screen::Over] {
            let menu = screen.menu(&Facts::default()).expect("a screen that is not flying has a menu");
            assert_eq!(menu.card.choices.len(), menu.acts.len(), "{screen:?}");
        }
        assert!(Screen::Flying.menu(&Facts::default()).is_none());
    }

    #[test]
    fn a_record_is_a_score_that_beats_the_best_and_is_not_nothing() {
        let says = |score, best| over(&Facts { score, best, ..Facts::default() }).lines[1].0.clone();
        assert_eq!(says(500, 400), "NEW HIGH SCORE");
        assert_eq!(says(400, 400), "HI 400");
        assert_eq!(says(0, 0), "HI 0");
    }

    #[test]
    fn a_daily_run_ends_with_the_daily_tower_again() {
        let menu = Screen::Over.menu(&Facts { daily: true, ..Facts::default() }).expect("the end of a run has a menu");
        assert_eq!(menu.acts[0], Act::Daily);
    }
}
