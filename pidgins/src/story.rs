//! The story as it is told: six films, and a word from each boss before its
//! duel. The rules read the same two files for how long a shot lasts and
//! nothing more; this is what the screens show of them.
mod panels;

pub use panels::{Panel, Panels, Shown};

use crate::{game::FILMS, sim::MILESTONES};
use macroquad::math::Rect;
use serde::Deserialize;
use std::collections::HashMap;

/// The flock by name, in the order of its roles: Pidgin, the three rivals of
/// the rooms, the five bosses, and the Messenger.
pub const NAMES: [&str; 10] = [
    "Pidgin",
    "Crumb",
    "Pepper",
    "Dusk",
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
    /// A film's place on the Cinema's shelf, by the name a flight keeps for
    /// it.
    pub fn place(id: &str) -> usize {
        let listed = FILMS.iter().position(|&film| film == id);
        listed.expect("a film of the Cinema")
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
/// The ticks a panel takes to come on over the one before it in its shot.
const DISSOLVE: f32 = 10.;
/// The ticks a shot takes to come on over the shot before it where the film
/// cuts to it, and where it cuts to a blow or a break.
const SOFT_CUT: f32 = 12.;
const HARD_CUT: f32 = 5.;
/// The ticks a speaker's face stays at rest, and the ticks it then takes to
/// change.
const REST: f32 = 10.;
const CHANGE: f32 = 6.;

/// What a shot shows at a moment.
pub struct Picture {
    /// The panel that is on, and the part of it the camera has reached.
    pub panel: Panel,
    pub part: Rect,
    /// While that panel is still coming on: the one before it in the shot,
    /// and how much of it still shows, from one to nought.
    pub under: Option<(Panel, f32)>,
    /// The panel that comes on after it in the shot.
    pub next: Option<Panel>,
}

/// A change that sets out gently and arrives gently.
pub fn eased(f: f32) -> f32 {
    f * f * (3. - 2. * f)
}

impl Shot {
    /// How far through the shot a moment is, from nought to one. A moment is
    /// counted in ticks and may fall between two of them.
    pub fn progress(&self, time: f32) -> f32 {
        (time / self.length).clamp(0., 1.)
    }
    /// What the shot shows at a moment: the panel that is on, and the part
    /// of it the camera has reached. A panel comes on over the one before
    /// it, and is wholly on before the next one begins to come. Held
    /// `still`, it is on at once and the camera stays where the shot began.
    pub fn picture(&self, time: f32, still: bool) -> Picture {
        let poses = &self.staging.poses;
        let on = self.on(time);
        let since = time - poses[on].at as f32;
        let next = poses.get(on + 1);
        let lasts = next.map_or(DISSOLVE, |next| {
            DISSOLVE.min((next.at - poses[on].at) as f32)
        });
        let coming = on > 0 && !still && since < lasts;
        Picture {
            panel: poses[on].panel,
            part: self.framed(time, still),
            under: coming.then(|| (poses[on - 1].panel, 1. - eased(since / lasts))),
            next: next.map(|pose| pose.panel),
        }
    }
    /// The panel the shot opens on.
    pub fn opens(&self) -> Panel {
        self.staging.poses[0].panel
    }
    /// Which of the shot's panels is on at a moment.
    fn on(&self, time: f32) -> usize {
        let poses = &self.staging.poses;
        let on = poses.iter().rposition(|pose| pose.at as f32 <= time);
        on.unwrap_or(0)
    }
    /// The part of its panel the camera has reached at a moment.
    fn framed(&self, time: f32, still: bool) -> Rect {
        let Staging {
            crop_from,
            crop_to,
            beat,
            ..
        } = &self.staging;
        let travelled = beat.travel(if still { 0. } else { self.progress(time) });
        let (width, height) = (panels::WIDTH as f32, panels::HEIGHT as f32);
        let axis = |i: usize| {
            let drawn = (1. - travelled) * crop_from[i] + travelled * crop_to[i];
            width / DRAWN * drawn
        };
        let x = axis(0).clamp(0., width - 2.);
        let y = axis(1).clamp(0., height - 2.);
        // Half a pixel in on every side, so that no edge blends with what
        // lies beyond it.
        Rect::new(
            x + 0.5,
            y + 0.5,
            axis(2).min(width - x) - 1.,
            axis(3).min(height - y) - 1.,
        )
    }
    /// The ticks the shot takes to come on over the shot before it: the
    /// length of its wipe, or of the dissolve that softens a cut. It is on
    /// before its second panel comes.
    pub fn arrival(&self) -> f32 {
        let Staging {
            poses,
            beat,
            transition,
            cut_frames,
            ..
        } = &self.staging;
        let takes = match (transition, beat) {
            (Wipe::Cut, Beat::Punch | Beat::Disrupt) => HARD_CUT,
            (Wipe::Cut, _) => SOFT_CUT,
            _ => *cut_frames as f32,
        };
        poses
            .get(1)
            .map_or(takes, |second| takes.min(second.at as f32))
    }
    /// How the shot comes on over the one before it, and how far it has
    /// come, from nought to one. Nothing once it is on, and a film held
    /// `still` has every shot on at once.
    pub fn coming(&self, time: f32, still: bool) -> Option<(Wipe, f32)> {
        let arrival = self.arrival();
        (!still && time < arrival).then(|| (self.staging.transition, time / arrival))
    }
    /// Whose line the shot carries.
    pub fn voice(&self) -> Voice {
        self.caption.who
    }
    pub fn line(&self) -> &str {
        &self.caption.text
    }
    /// How far the line has come in, from nought to one.
    pub fn spoken(&self, time: f32, still: bool) -> f32 {
        if still {
            return 1.;
        }
        (time / self.staging.reveal_frames.max(1.)).clamp(0., 1.)
    }
    /// The face the speaker makes in the shot, among the faces painted for
    /// each bird.
    pub fn expression(&self) -> usize {
        self.staging.expression
    }
    /// How far the speaker's face has changed to it, from nought to one: as
    /// it was for a moment, and then the one changes into the other.
    pub fn expressed(&self, time: f32, still: bool) -> f32 {
        let changed = if still { 0. } else { (time - REST) / CHANGE };
        eased(changed.clamp(0., 1.))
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
        match self {
            Beat::Punch | Beat::Disrupt => 1. - (1. - f).powi(3),
            Beat::Release => eased(f),
            Beat::Arrive | Beat::Turn | Beat::React => 0.35 * f + 0.65 * eased(f),
        }
    }
}

/// How a shot comes in over the one before it.
#[derive(Clone, Copy, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Wipe {
    /// A cut, softened: the shot dissolves in over a few ticks.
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
            let listed = &story.films()[Story::place(id)];
            assert!(numbered && std::ptr::eq(listed, film), "{id}");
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
                    let Picture { panel, part, .. } = shot.picture(tick as f32, still);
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
    fn a_panel_comes_on_over_the_one_before_and_is_on_before_the_next() {
        let story = Story::authored();
        let (mut dissolves, mut shortest) = (0, f32::MAX);
        for shot in story.films().iter().flat_map(|film| &film.shots) {
            let poses = &shot.staging.poses;
            assert_eq!(shot.opens(), poses[0].panel);
            assert!(shot.picture(0., false).under.is_none());
            for (at, pair) in poses.windows(2).enumerate() {
                let came = pair[1].at as f32;
                // Until it comes, the panel before is on alone and this one
                // is the next.
                let waiting = shot.picture(came - 0.25, false);
                assert_eq!(
                    (waiting.panel, waiting.next),
                    (pair[0].panel, Some(pair[1].panel))
                );
                // It comes on over the whole of the one before,
                assert_eq!(shot.picture(came, false).under, Some((pair[0].panel, 1.)));
                assert!(shot.picture(came, true).under.is_none());
                // less of which shows with every quarter of a tick,
                let ends = poses
                    .get(at + 2)
                    .map_or(came + DISSOLVE, |next| next.at as f32);
                let lasts = (ends - came).min(DISSOLVE);
                let mut shows = 1.;
                for quarter in 1..(lasts * 4.) as i64 {
                    let (under, still_shows) = shot
                        .picture(came + quarter as f32 / 4., false)
                        .under
                        .expect("a panel still coming on");
                    assert!(under == pair[0].panel && still_shows < shows);
                    shows = still_shows;
                }
                // and it is wholly on when the next one comes.
                assert!(shot.picture(came + lasts, false).under.is_none());
                dissolves += 1;
                shortest = lasts.min(shortest);
            }
        }
        assert_eq!((dissolves, shortest), (57, DISSOLVE));
    }
    #[test]
    fn a_shot_is_on_before_its_second_panel_comes() {
        let story = Story::authored();
        let mut lengths = std::collections::BTreeMap::new();
        for shot in story.films().iter().flat_map(|film| &film.shots) {
            let Staging {
                poses,
                transition,
                cut_frames,
                ..
            } = &shot.staging;
            let arrival = shot.arrival();
            assert!(arrival > 0. && arrival < shot.length);
            assert!(poses
                .get(1)
                .is_none_or(|second| arrival <= second.at as f32));
            if *transition != Wipe::Cut {
                assert!(arrival <= *cut_frames as f32);
            }
            *lengths.entry(arrival as i64).or_insert(0) += 1;
        }
        // A blow is cut to in five ticks, most shots in twelve, a wipe takes
        // what it takes, and a few make way for a second panel.
        assert_eq!(
            lengths.into_iter().collect::<Vec<_>>(),
            [(5, 10), (8, 6), (10, 9), (11, 2), (12, 31), (13, 6)]
        );
    }
    #[test]
    fn a_shot_comes_on_from_nothing_and_is_on_on_time() {
        let story = Story::authored();
        let mut wiped = 0;
        for shot in story.films().iter().flat_map(|film| &film.shots) {
            let (wipe, arrival) = (shot.staging.transition, shot.arrival());
            assert_eq!(shot.coming(0., false), Some((wipe, 0.)));
            let mut come = 0.;
            for quarter in 1..(arrival * 4.) as i64 {
                let (as_before, further) = shot.coming(quarter as f32 / 4., false).unwrap();
                assert!(as_before == wipe && further > come && further < 1.);
                come = further;
            }
            assert!(shot.coming(arrival, false).is_none() && shot.coming(0., true).is_none());
            assert_eq!(wipe == Wipe::Cut, shot.staging.cut_frames == 0);
            wiped += usize::from(wipe != Wipe::Cut);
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
            assert_eq!((shot.spoken(0., false), shot.spoken(0., true)), (0., 1.));
            assert_eq!(shot.spoken(shot.staging.reveal_frames, false), 1.);
            // The face is as it was for a moment, changes, and stays
            // changed; a still film never changes it.
            assert_eq!(
                (shot.expressed(REST, false), shot.expressed(99., true)),
                (0., 0.)
            );
            assert_eq!(shot.expressed(REST + CHANGE / 2., false), 0.5);
            assert_eq!(shot.expressed(REST + CHANGE, false), 1.);
            assert_eq!(
                shot.voice().speaker().is_none(),
                shot.voice() == Voice::Narrator
            );
        }
    }
}
