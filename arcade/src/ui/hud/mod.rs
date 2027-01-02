//! The HUD: what says how the run stands, over the top of the sky. It speaks
//! the language of the box, and without a word: large flat figures the colour
//! of cream, pictures, and the four stripes.
//!
//! In its middle is the moon, turning with the one in the sky, with the six
//! rings of the round beside it. On the left is the score, which is gold once
//! it is the best on record; on the right are the lives that are left, counted
//! by the player's own jouster on its struthio. The stripes beneath them are
//! the strength of the player's wings, spread to either side of the moon: they
//! go dark from their tips inwards as that is spent. At the edge of the
//! playfield stands the altimeter.
//!
//! What changes shows for a moment that it does, and then the HUD is quiet
//! again. What a run is called, how far it has come and what it has to beat is
//! told where there is time to read: as a round begins, and when the run is
//! over.
mod altimeter;
mod lives;
mod round;
mod score;
mod strength;

use super::layout::HUD_ROWS;
use super::signs;
use super::theme::Theme;
use crate::art::rings::Rings;
use crate::gfx::{Rect, Stamp, Surface, Typeface};
use crate::host::FRAME_WIDTH;
use crate::save::Plumage;
use crate::sim::State;
use crate::sim::event::Event;
use altimeter::Altimeter;
use lives::Lives;
use round::Round;
use score::Score;
use strength::Strength;
pub use strength::TIRED;

/// The middle of the moon, and the row through the middle of the stripes
/// beneath it.
const MOON: (i32, i32) = (FRAME_WIDTH as i32 / 2, 36);
const STRIPES_AT: i32 = 71;
/// From either edge of the frame to the figures there, and the row they begin
/// on.
const MARGIN: i32 = 16;
const FIGURES_AT: i32 = 8;
/// Large figures, and smaller ones for a score that has grown too long for
/// them.
static FIGURES: [Typeface; 2] = [Typeface::heavy(40), Typeface::heavy(30)];
/// The corner of the button to pause with, and where a finger presses for it:
/// more than it covers, and right into the corner of the frame.
const PAUSE: (i32, i32) = (708, 5);
pub const PAUSE_SPOT: Rect = Rect::new(676, 0, 92, HUD_ROWS);
/// How much of the button there is, of 255, while there is nothing to pause.
const PAUSE_IDLE: u32 = 70;

/// What the HUD shows besides the run itself.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Notes {
    /// The music's beat, 1 as it lands.
    pub beat: f32,
    /// How far the moon in the sky has turned, in turns.
    pub moon_turn: f32,
    /// The gold ring may turn: the player has not asked for less motion.
    pub lively: bool,
    /// A finger plays: there is a button to pause with.
    pub touch: bool,
    /// The bird is in the air: there is something to pause.
    pub pausable: bool,
    /// The best score on record, nought for none, if this one may go on record
    /// too.
    pub to_beat: Option<i64>,
}

/// The instruments. Each remembers what it has seen of the run, so that a
/// change shows as it happens.
pub struct Hud {
    plumage: Plumage,
    score: Score,
    lives: Lives,
    round: Round,
    strength: Strength,
    pause: Surface,
    /// It stands on the playfield, and is drawn by itself.
    pub altimeter: Altimeter,
}

impl Hud {
    pub fn new(plumage: Plumage, rings: &Rings) -> Hud {
        let theme = Theme::of(plumage);
        Hud {
            plumage,
            score: Score::new(0),
            lives: Lives::new(&theme),
            round: Round::new(rings),
            strength: Strength::new(&theme),
            pause: signs::pause(),
            altimeter: Altimeter::new(&theme),
        }
    }

    /// Changes the plumage, if it is another.
    pub fn dress(&mut self, plumage: Plumage) {
        if plumage != self.plumage {
            let theme = Theme::of(plumage);
            self.plumage = plumage;
            self.lives.dress(&theme);
            self.strength.dress(&theme);
            self.altimeter = Altimeter::new(&theme);
        }
    }

    /// A run, or a replay of one, begins: how it stands is no news.
    pub fn begin(&mut self, state: &State) {
        self.score = Score::new(state.score);
        self.lives.begin(state.lives);
        self.round.begin(state.climb);
        self.strength.begin(state.player.wing);
    }

    /// A tick has passed, leaving `state`.
    pub fn tick(&mut self, state: &State, events: &[Event]) {
        self.score.tick(state.score);
        self.lives.tick(state.lives);
        self.round.tick(state.climb);
        self.strength.tick(state.player.wing, events);
    }

    /// Draws the HUD over the top of the frame, for the run as it was last
    /// seen.
    pub fn draw(&self, frame: &mut Surface, notes: &Notes) {
        self.strength.draw(frame, (MOON.0, STRIPES_AT), notes.beat);
        self.round.draw(frame, MOON, notes);
        self.score.draw(frame, notes.to_beat);
        self.lives.draw(frame, notes);
        if notes.touch {
            let light = if notes.pausable { 255 } else { PAUSE_IDLE };
            frame.stamp(&self.pause, PAUSE, Stamp::OVER.faded(light));
        }
    }
}

/// Ticks since something happened.
#[derive(Clone, Copy)]
struct Since(u32);

impl Since {
    const LONG_AGO: Since = Since(u32::MAX);

    /// A tick passes, in which it happens or does not.
    fn tick(&mut self, happens: bool) {
        self.0 = if happens { 0 } else { self.0.saturating_add(1) };
    }

    /// How fresh the news of it is, of 255: nothing once `ticks` have passed.
    fn fresh(self, ticks: u32) -> u32 {
        ticks.saturating_sub(self.0) * 255 / ticks
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;
    use crate::sim::rules::WING_MAX;
    use crate::sim::state::Flap;
    use crate::ui::Layout;
    use crate::ui::palette::{CREAM, GOLD};

    fn hud(plumage: Plumage) -> Hud {
        Hud::new(plumage, &Rings::load())
    }

    fn notes() -> Notes {
        Notes {
            beat: 0.5,
            moon_turn: 0.2,
            lively: true,
            touch: true,
            pausable: true,
            to_beat: Some(9000),
        }
    }

    fn drawn(hud: &Hud, notes: &Notes) -> Surface {
        let mut frame = Surface::filled(FRAME_WIDTH, 1264, BLACK);
        hud.draw(&mut frame, notes);
        frame
    }

    /// The HUD of a run that stands so from its beginning.
    fn at_once(hud: &mut Hud, state: &State, notes: &Notes) -> Surface {
        hud.begin(state);
        drawn(hud, notes)
    }

    /// Whether two pictures differ anywhere in a part of them.
    fn differ(a: &Surface, b: &Surface, area: Rect) -> bool {
        a.part(area) != b.part(area)
    }

    #[test]
    fn the_hud_keeps_to_its_strip() {
        let (mut hud, state) = (hud(Plumage::Azure), State::new(7));
        for flapped in 0..20 {
            hud.tick(
                &state,
                if flapped == 0 { &[Event::Flap(Flap::Straight)] } else { &[] },
            );
            let frame = drawn(&hud, &notes());
            let below = &frame.pixels()[HUD_ROWS as usize * FRAME_WIDTH..];
            assert!(
                below.iter().all(|pixel| *pixel == BLACK),
                "{flapped} ticks after a flap"
            );
        }
    }

    #[test]
    fn the_stripes_go_dark_as_the_wings_tire() {
        let (mut hud, mut state) = (hud(Plumage::Azure), State::new(7));
        let still = Notes { beat: 0.0, lively: false, ..notes() };
        let mut stripes = |wing| {
            state.player.wing = wing;
            at_once(&mut hud, &state, &still).part(Rect::new(
                0,
                STRIPES_AT - 15,
                280,
                30,
            ))
        };
        let light = |picture: &Surface| {
            picture
                .pixels()
                .iter()
                .map(|pixel| u64::from(pixel & 0xFF))
                .sum::<u64>()
        };
        let lights = [WING_MAX, WING_MAX * 3 / 4, WING_MAX / 2, 0]
            .map(|wing| light(&stripes(wing)));
        assert!(lights.is_sorted_by(|more, less| more > less), "{lights:?}");
    }

    #[test]
    fn the_score_is_gold_once_it_is_the_best_on_record() {
        let (mut hud, mut state) = (hud(Plumage::Azure), State::new(7));
        let figures = Rect::new(
            0,
            0,
            MOON.0 - round::REACH,
            FIGURES_AT + FIGURES[0].height(),
        );
        let mut golds = |score, to_beat| {
            state.score = score;
            let shown =
                at_once(&mut hud, &state, &Notes { to_beat, ..notes() })
                    .part(figures);
            (shown.pixels().contains(&GOLD), shown.pixels().contains(&CREAM))
        };
        assert_eq!(golds(8999, Some(9000)), (false, true), "the record stands");
        assert_eq!(golds(9000, Some(9000)), (true, false), "it has fallen");
        assert_eq!(golds(9600, Some(9000)), (true, false), "and stays fallen");
        assert_eq!(
            golds(9600, Some(0)),
            (false, true),
            "the first run of all has none to beat"
        );
        assert_eq!(
            golds(9600, None),
            (false, true),
            "a flight that does not count beats nothing"
        );
    }

    #[test]
    fn however_much_there_is_to_count_the_rings_are_left_alone() {
        let (mut hud, mut state) = (hud(Plumage::Azure), State::new(7));
        let clear = at_once(&mut hud, &state, &notes());
        let rings = Rect::new(
            MOON.0 - round::REACH,
            0,
            2 * round::REACH,
            FIGURES_AT + FIGURES[0].height(),
        );
        state.lives = 88;
        for score in [888_888, 8_888_888, 88_888_888] {
            state.score = score;
            let frame = at_once(
                &mut hud,
                &state,
                &Notes { to_beat: Some(score + 1), ..notes() },
            );
            assert!(!differ(&clear, &frame, rings), "{score}");
        }
    }

    #[test]
    fn the_hud_is_figures_and_pictures_over_the_stripes_and_nothing_under_them()
    {
        let (mut hud, mut state) = (hud(Plumage::Azure), State::new(7));
        // No comma hangs down from a score as short as this.
        (state.score, state.lives, state.climb.round, state.climb.kills) =
            (482, 6, 12, 104);
        let frame = at_once(&mut hud, &state, &notes());
        let untouched = |part: Rect| {
            frame.part(part).pixels().iter().all(|pixel| *pixel == BLACK)
        };
        // Under the stripes there is only the light of the moon.
        let (under, moonlight) = (STRIPES_AT + 12, round::HALO as i32);
        let beside = [0, MOON.0 + moonlight]
            .map(|x| Rect::new(x, under, MOON.0 - moonlight, HUD_ROWS - under));
        assert!(
            beside.into_iter().all(untouched),
            "the stripes are its last rows"
        );
        // Nor is anything between the figures and the stripes, where words once
        // stood.
        assert!(untouched(Rect::new(0, 53, 240, 6)));
    }

    #[test]
    fn nothing_on_the_hud_moves_by_itself_for_a_player_who_wants_it_calm() {
        let (mut hud, mut state) = (hud(Plumage::Azure), State::new(7));
        (state.score, state.climb.ring_mask) = (9500, 0b11_1111);
        hud.begin(&state);
        let mut frames = |lively| {
            let notes = Notes { lively, ..notes() };
            let first = drawn(&hud, &notes);
            (0..32).for_each(|_| hud.tick(&state, &[]));
            (first, drawn(&hud, &notes))
        };
        let (before, after) = frames(false);
        assert_eq!(
            before, after,
            "the record is beaten and the gold ring is out, and all of it keeps still"
        );
        let (before, after) = frames(true);
        assert_ne!(before, after);
    }

    #[test]
    fn a_new_plumage_colours_the_whole_hud_at_once() {
        let frames = Plumage::ALL.map(|plumage| {
            let mut dressed = hud(Plumage::Azure);
            dressed.dress(plumage);
            let state = State::new(7);
            let frame = at_once(&mut dressed, &state, &notes());
            assert_eq!(
                frame,
                at_once(&mut hud(plumage), &state, &notes()),
                "as if it had always worn it"
            );
            frame
        });
        assert!((1..frames.len()).all(|n| !frames[..n].contains(&frames[n])));
    }

    #[test]
    fn a_finger_pauses_where_the_button_is_and_nowhere_near_the_moon() {
        let layout = Layout::fit(390.0, 844.0, true);
        let spot = PAUSE_SPOT;
        assert!(
            spot.contains(PAUSE.0 + 23, PAUSE.1 + 23)
                && !spot.contains(600, 45)
        );
        assert!(
            spot.w >= 88 && spot.h >= 88,
            "as large as a fingertip on a phone"
        );
        assert!(spot.bottom() <= layout.playfield.y);
    }
}
