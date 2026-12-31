//! The story as it is told: six films, and a word from each boss before its
//! duel. The rules read the same two files for how long a shot lasts and
//! nothing more; this is what the screens show of them.
mod panels;

pub use panels::{Panel, Panels};

use crate::{game::FILMS, sim::MILESTONES};
use macroquad::math::Rect;
use serde::Deserialize;
use std::collections::HashMap;

/// The flock by name, in the order of its roles: Pidgin, the three rivals of
/// the rooms, the five bosses, and the Messenger.
pub const NAMES: [&str; 10] = [
    "Pidgin",
    "Bounder",
    "Hunter",
    "Shadow",
    "The Lot Watcher",
    "The Cart Corral King",
    "The Doorkeeper",
    "The Aisle Captain",
    "The Seed Veteran",
    "Messenger",
];
/// The five bosses, by stage.
pub const RIVALS: [&str; 5] = {
    let [_, _, _, _, bosses @ .., _] = NAMES;
    bosses
};

pub struct Story {
    films: [Film; 6],
    taunts: [String; 5],
}
impl Story {
    /// The story as shipped.
    pub fn authored() -> Self {
        let mut shots: Vec<Shot> = read(include_str!("../assets/shots.json"));
        let StoryFile {
            story_strings: mut words,
        } = read(include_str!("../assets/story.json"));
        shots.sort_by_key(|shot| shot.shot_index);
        let films = FILMS.map(|id| Film {
            card: words.cards.remove(id).expect("a card for every film"),
            shots: shots.extract_if(.., |shot| shot.film_id == id).collect(),
        });
        let taunts = MILESTONES.map(|level| {
            let said = words.lines.remove(&format!("BOSS_{level}"));
            said.expect("a word from every boss")
        });
        Self { films, taunts }
    }
    /// The films, in the order the Cinema lists them.
    pub fn films(&self) -> &[Film] {
        &self.films
    }
    /// A film by the name a flight keeps for it.
    pub fn film(&self, id: &str) -> &Film {
        let listed = FILMS.iter().position(|&film| film == id);
        &self.films[listed.expect("a film of the Cinema")]
    }
    /// What the boss of a level says as its duel begins.
    pub fn taunt(&self, milestone: i64) -> &str {
        let boss = MILESTONES.iter().position(|&level| level == milestone);
        boss.map_or("", |boss| &self.taunts[boss])
    }
}
fn read<'a, T: Deserialize<'a>>(text: &'a str) -> T {
    serde_json::from_str(text).expect("the authored story")
}

#[derive(Deserialize)]
struct StoryFile {
    story_strings: Words,
}
#[derive(Deserialize)]
struct Words {
    #[serde(rename = "CINEMA_TITLES")]
    cards: HashMap<String, Card>,
    /// Every other entry is a line of its own, the bosses' among them.
    #[serde(flatten)]
    lines: HashMap<String, String>,
}

/// One film: its card in the Cinema, and its shots in the order they play.
pub struct Film {
    pub card: Card,
    pub shots: Vec<Shot>,
}
impl Film {
    /// The panel that stands for the film in the Cinema: the one it opens on.
    pub fn cover(&self) -> Panel {
        self.shots[0].staging.poses[0].panel
    }
}

/// What the Cinema prints of a film.
#[derive(Deserialize)]
pub struct Card {
    /// Its place among the five flights down, in Roman figures.
    pub numeral: String,
    pub title: String,
    /// The boss it leads to. The prologue leads to none.
    pub boss: String,
    /// Where the flight goes next.
    pub route: String,
    /// Its colour, as 0xRRGGBB.
    pub accent: u32,
}

/// One shot: a panel or a few in turn, the camera's path across them, and
/// the line beneath.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Shot {
    film_id: String,
    shot_index: usize,
    /// How long it holds, in ticks.
    #[serde(rename = "durationTicks")]
    length: f32,
    caption: Caption,
    #[serde(rename = "presentation")]
    staging: Staging,
}
#[derive(Deserialize)]
struct Caption {
    who: Voice,
    text: String,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Staging {
    /// The panels of the shot, each from the tick it comes on.
    poses: Vec<Pose>,
    /// Where the camera begins and ends: left, top, width and height on a
    /// panel drawn `DRAWN` wide.
    crop_from: [f32; 4],
    crop_to: [f32; 4],
    beat: Beat,
    transition: Wipe,
    /// How many ticks the wipe takes.
    cut_frames: i64,
    /// How many ticks the line takes to come in.
    reveal_frames: f32,
    /// The speaker's face, among the faces painted for each bird.
    expression: usize,
}
#[derive(Deserialize)]
struct Pose {
    at: i64,
    #[serde(rename = "rect")]
    panel: Panel,
}
/// The width of a panel in the units the crops are written in.
const DRAWN: f32 = 256.;

impl Shot {
    /// How far through the shot a tick is, from nought to one.
    pub fn progress(&self, tick: i64) -> f32 {
        (tick as f32 / self.length).clamp(0., 1.)
    }
    /// The panel on the screen at a tick, and the part of it the camera has
    /// reached. Held `still`, the camera stays where the shot began.
    pub fn view(&self, tick: i64, still: bool) -> (Panel, Rect) {
        let Staging {
            poses,
            crop_from,
            crop_to,
            beat,
            ..
        } = &self.staging;
        let pose = poses
            .iter()
            .rev()
            .find(|pose| pose.at <= tick)
            .unwrap_or(&poses[0]);
        let travelled = beat.travel(if still { 0. } else { self.progress(tick) });
        let (width, height) = (panels::WIDTH as f32, panels::HEIGHT as f32);
        let axis = |i: usize| {
            let drawn = (1. - travelled) * crop_from[i] + travelled * crop_to[i];
            width / DRAWN * drawn
        };
        let x = axis(0).clamp(0., width - 2.);
        let y = axis(1).clamp(0., height - 2.);
        // Half a pixel in on every side, so that no edge blends with what
        // lies beyond it.
        let part = Rect::new(
            x + 0.5,
            y + 0.5,
            axis(2).min(width - x) - 1.,
            axis(3).min(height - y) - 1.,
        );
        (pose.panel, part)
    }
    /// The wipe that brings the shot in, and how much of the picture it
    /// still covers, from one to nought. Nothing once the shot is in.
    pub fn wipe(&self, tick: i64, still: bool) -> Option<(Wipe, f32)> {
        let Staging {
            transition,
            cut_frames,
            ..
        } = self.staging;
        let covered = || (1. - (tick as f32 + 1.) / cut_frames as f32).powi(2);
        (!still && (0..cut_frames).contains(&tick)).then(|| (transition, covered()))
    }
    /// Whose line the shot carries.
    pub fn voice(&self) -> Voice {
        self.caption.who
    }
    pub fn line(&self) -> &str {
        &self.caption.text
    }
    /// How far the line has come in, from nought to one.
    pub fn spoken(&self, tick: i64, still: bool) -> f32 {
        if still {
            return 1.;
        }
        (tick as f32 / self.staging.reveal_frames.max(1.)).clamp(0., 1.)
    }
    /// The speaker's face at a tick: at rest for a moment, then as the shot
    /// has it.
    pub fn face(&self, tick: i64, still: bool) -> usize {
        if still || tick < 10 {
            return 0;
        }
        self.staging.expression
    }
}

/// What a shot does in its film, which sets how the camera travels.
#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "UPPERCASE")]
enum Beat {
    Arrive,
    Turn,
    Disrupt,
    Punch,
    React,
    Release,
}
impl Beat {
    /// How far the camera has come when the shot is `f` of the way through.
    fn travel(self, f: f32) -> f32 {
        let ease = f * f * (3. - 2. * f);
        match self {
            Beat::Punch | Beat::Disrupt => 1. - (1. - f).powi(3),
            Beat::Release => ease,
            Beat::Arrive | Beat::Turn | Beat::React => 0.35 * f + 0.65 * ease,
        }
    }
}

/// How a shot comes in over the one before it.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Wipe {
    Cut,
    /// A sheet drawn off downwards.
    Receipt,
    /// A blade across from the left.
    BlueKnife,
    /// Two halves that part.
    PanelCollide,
}

/// Whose line a shot carries.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "UPPERCASE")]
pub enum Voice {
    /// No one's: the film tells it.
    #[serde(rename = "")]
    Narrator,
    Pidgin,
    Messenger,
}
impl Voice {
    /// The speaker's name, and their place among the ten birds.
    pub fn speaker(self) -> Option<(&'static str, usize)> {
        match self {
            Voice::Narrator => None,
            Voice::Pidgin => Some(("PIDGIN", 0)),
            Voice::Messenger => Some(("MESSENGER", 9)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Campaign;

    #[test]
    fn the_films_are_cut_as_the_rules_cut_them() {
        let (story, rules) = (Story::authored(), Campaign::authored());
        for (film, id) in story.films().iter().zip(FILMS) {
            let lengths = |shots: &[Shot]| {
                shots
                    .iter()
                    .map(|shot| shot.length as i64)
                    .collect::<Vec<_>>()
            };
            let ruled: Vec<_> = rules
                .film(id)
                .iter()
                .map(|shot| shot.duration_ticks)
                .collect();
            assert_eq!(lengths(&film.shots), ruled, "{id}");
            let numbered = film
                .shots
                .iter()
                .enumerate()
                .all(|(at, shot)| shot.shot_index == at);
            assert!(numbered && std::ptr::eq(story.film(id), film), "{id}");
        }
        let shots: usize = story.films().iter().map(|film| film.shots.len()).sum();
        assert_eq!(shots, 64, "every shot belongs to a film of the Cinema");
    }
    #[test]
    fn a_new_sentence_in_a_line_begins_with_a_capital() {
        for shot in Story::authored()
            .films()
            .iter()
            .flat_map(|film| &film.shots)
        {
            let letters: Vec<char> = shot.line().chars().collect();
            for at in letters.windows(3) {
                let begins = matches!(at[0], '.' | '!' | '?') && at[1] == ' ';
                assert!(!(begins && at[2].is_lowercase()), "{}", shot.line());
            }
        }
    }
    #[test]
    fn the_five_bosses_are_named_in_the_order_of_their_stages() {
        assert_eq!(RIVALS[0], "The Lot Watcher");
        assert_eq!(RIVALS[4], "The Seed Veteran");
        assert_eq!(NAMES[4..9], RIVALS);
    }
    #[test]
    fn every_boss_has_a_word_and_no_one_else() {
        let story = Story::authored();
        assert_eq!(story.taunt(5), "LET'S SEE THOSE WINGS, LITTLE BIRD.");
        assert_eq!(story.taunt(29), "ONE LAST FLIGHT. MAKE THE FLOCK PROUD.");
        assert!(MILESTONES
            .iter()
            .all(|&level| !story.taunt(level).is_empty()));
        assert_eq!(story.taunt(6), "");
    }
    /// Every view of every shot, moving and still, as 6.0 worked them out
    /// from the same data.
    #[test]
    fn the_camera_moves_as_it_did_in_6_0() {
        let mut sum = crc32fast::Hasher::new();
        let mut views = 0;
        for shot in Story::authored()
            .films()
            .iter()
            .flat_map(|film| &film.shots)
        {
            for still in [false, true] {
                for tick in 0..=shot.length as i64 + 3 {
                    let (panel, part) = shot.view(tick, still);
                    let (x, y) = panel.corner();
                    sum.update(&(x as u32).to_le_bytes());
                    sum.update(&(y as u32).to_le_bytes());
                    for edge in [part.x, part.y, part.w, part.h] {
                        sum.update(&edge.to_bits().to_le_bytes());
                    }
                    views += 1;
                }
            }
        }
        assert_eq!((views, sum.finalize()), (12200, 0xf0eb59b9));
    }
    #[test]
    fn a_wipe_covers_less_each_tick_and_is_gone_on_time() {
        let story = Story::authored();
        let mut wiped = 0;
        for shot in story.films().iter().flat_map(|film| &film.shots) {
            let ticks = shot.staging.cut_frames;
            let covered: Vec<f32> = (0..ticks)
                .map(|tick| shot.wipe(tick, false).unwrap().1)
                .collect();
            assert!(
                covered.windows(2).all(|pair| pair[1] < pair[0])
                    && covered.last().is_none_or(|&end| end == 0.)
            );
            assert!(shot.wipe(ticks, false).is_none() && shot.wipe(0, true).is_none());
            assert_eq!(shot.staging.transition == Wipe::Cut, ticks == 0);
            wiped += usize::from(ticks > 0);
        }
        assert_eq!(wiped, 22);
    }
    #[test]
    fn a_line_comes_in_once_and_a_still_film_shows_it_whole() {
        for shot in Story::authored()
            .films()
            .iter()
            .flat_map(|film| &film.shots)
        {
            assert_eq!((shot.spoken(0, false), shot.spoken(0, true)), (0., 1.));
            assert_eq!(shot.spoken(shot.staging.reveal_frames as i64, false), 1.);
            assert_eq!((shot.face(9, false), shot.face(10, true)), (0, 0));
            assert_eq!(shot.face(10, false), shot.staging.expression);
            assert_eq!(
                shot.voice().speaker().is_none(),
                shot.voice() == Voice::Narrator
            );
        }
    }
}
