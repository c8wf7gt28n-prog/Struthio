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
mod round;
mod strength;

use super::Layout;
use super::layout::HUD_ROWS;
use super::palette::{CREAM, GOLD, LAVA, LAVA_PALE, WHITE};
use super::signs;
use super::theme::Theme;
use crate::art::riders::{Move, Pose, Rider};
use crate::art::rings::Rings;
use crate::gfx::colour::mix;
use crate::gfx::text::grouped;
use crate::gfx::{Align, Rect, Stamp, Surface, Typeface};
use crate::host::FRAME_WIDTH;
use crate::save::Plumage;
use crate::sim::State;
use crate::sim::event::Event;
use crate::sim::rules::WING_MAX;
use crate::sim::state::{Flap, Side};
use altimeter::Altimeter;
use round::{Motion, RINGS_IN_A_ROUND, Round};
use strength::{Pulse, Strength};

/// Large figures, and smaller ones for a score that has grown too long for
/// them.
static FIGURES: [Typeface; 2] = [Typeface::heavy(40), Typeface::heavy(30)];

/// The middle of the moon, and the row through the middle of the stripes
/// beneath it.
const MOON: (i32, i32) = (FRAME_WIDTH as i32 / 2, 36);
const STRIPES_AT: i32 = 71;
/// From either edge of the strip to the figures there, and the row they begin
/// on.
const MARGIN: i32 = 16;
const FIGURES_AT: i32 = 8;
/// Between a picture and the figures that belong to it.
const APART: i32 = 10;
/// The jouster beside the lives: how large it is beside those in the tower, how
/// far the middle of its feet is from the lives, and the row it stands on.
const JOUSTER_SHARE: f32 = 0.75;
const JOUSTER_AHEAD: i32 = 50;
const JOUSTER_AT: i32 = 56;
/// The button to pause with, and where a finger presses for it: more than it
/// covers, and right into the corner.
const PAUSE: (i32, i32) = (708, 5);
const PAUSE_SPOT: Rect = Rect::new(676, 0, 92, HUD_ROWS);
/// The lives end here where there is a button.
const BEFORE_THE_BUTTON: i32 = 690;

/// Fewer lives than this and their number turns the colour of lava.
const FEW_LIVES: i64 = 3;
/// With less than this share of its strength a wing is tired, and shows the
/// colour of lava too.
const TIRED: f32 = 0.25;

/// Ticks for which a change is seen: a life lost or won, points won.
const LIFE_TICKS: u32 = 45;
const POINTS_TICKS: u32 = 24;
/// The jouster reels from a lost life for so many of them, and then finds its
/// feet.
const REELING_TICKS: u32 = 15;
/// A lost life shakes what counts them by so much, from side to side as its
/// news grows older by so much.
const SHAKES_BY: i32 = 4;
const SHAKE: u32 = 17;
/// The score counts up to what it is: so much of the way with every tick.
const COUNTING: i64 = 7;
/// Spent strength glows on for a moment: what it loses each tick, in parts of a
/// whole wing.
const SPENT_FADE: f32 = 0.012;

/// What the HUD shows besides the run itself.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Notes {
    /// The music's beat, 1 as it lands.
    pub beat: f32,
    /// How far the moon in the sky has turned, in turns.
    pub moon_turn: f32,
    /// Crystal may glint and the gold ring may turn: the player has not asked
    /// for less motion.
    pub lively: bool,
    /// A finger plays: there is a button to pause with.
    pub touch: bool,
    /// The bird is in the air: there is something to pause.
    pub pausable: bool,
    /// The best score on record, nought for none, if this one may go on record
    /// too.
    pub to_beat: Option<i64>,
}

/// The HUD's pictures, and what it remembers of the run so that a change is
/// seen as it happens.
pub struct Hud {
    plumage: Plumage,
    theme: Theme,
    altimeter: Altimeter,
    round: Round,
    /// The player's own bird and rider, made small.
    jouster: Rider,
    pause: Surface,
    /// Ticks this HUD has seen.
    age: u32,
    /// The run as it was last seen, and the score as far as it has been counted
    /// up.
    seen: Seen,
    counted: i64,
    /// How much of the strength spent still glows, in parts of a whole wing.
    spent: f32,
    life_lost: bool,
    since: Since,
}

/// What the HUD shows of a run.
#[derive(Clone, Copy, PartialEq)]
struct Seen {
    score: i64,
    lives: i64,
    ring_mask: i64,
    /// The strength in the player's wings, 0 to 1.
    strength: f32,
}

impl Seen {
    fn of(state: &State) -> Seen {
        Seen {
            score: state.score,
            lives: state.lives,
            ring_mask: state.climb.ring_mask,
            strength: state.player.wing.clamp(0, WING_MAX) as f32
                / WING_MAX as f32,
        }
    }
}

/// Ticks since something last changed.
#[derive(Clone, Copy)]
struct Since {
    /// The left wing beat, and the right.
    beats: [u32; 2],
    points: u32,
    life: u32,
    rings: [u32; RINGS_IN_A_ROUND],
}

const LONG_AGO: Since = Since {
    beats: [999; 2],
    points: 999,
    life: 999,
    rings: [999; RINGS_IN_A_ROUND],
};

/// Where a finger presses to pause, when the HUD shows it.
pub fn pause_spot(layout: &Layout) -> Rect {
    PAUSE_SPOT.moved(layout.hud.x, layout.hud.y)
}

impl Hud {
    pub fn new(plumage: Plumage, rings: &Rings) -> Hud {
        let theme = Theme::of(plumage);
        Hud {
            plumage,
            theme,
            altimeter: Altimeter::new(&theme),
            round: Round::new(rings),
            jouster: Rider::of_the_player(&theme.feathers, JOUSTER_SHARE),
            pause: signs::pause(),
            age: 0,
            seen: Seen { score: 0, lives: 0, ring_mask: 0, strength: 1.0 },
            counted: 0,
            spent: 0.0,
            life_lost: false,
            since: LONG_AGO,
        }
    }

    /// Changes the plumage, if it is another.
    pub fn dress(&mut self, plumage: Plumage) {
        if plumage != self.plumage {
            let theme = Theme::of(plumage);
            (self.plumage, self.theme) = (plumage, theme);
            self.altimeter = Altimeter::new(&theme);
            self.jouster = Rider::of_the_player(&theme.feathers, JOUSTER_SHARE);
        }
    }

    /// A run, or a replay of one, begins: how it stands is no news.
    pub fn begin(&mut self, state: &State) {
        self.seen = Seen::of(state);
        self.counted = state.score;
        self.spent = 0.0;
        self.since = LONG_AGO;
    }

    /// A tick has passed, leaving `state`.
    pub fn tick(&mut self, state: &State, events: &[Event]) {
        let (before, now, since) =
            (self.seen, Seen::of(state), &mut self.since);
        let Since { beats, points, life, rings } = since;
        for (beat, other) in beats.iter_mut().zip([Flap::Right, Flap::Left]) {
            let beats_now = |event: &Event| match event {
                Event::Flap(flap) => *flap != other,
                Event::FlapChord => true,
                _ => false,
            };
            note(beat, events.iter().any(beats_now));
        }
        note(points, now.score != before.score);
        note(life, now.lives != before.lives);
        for (ring, since) in rings.iter_mut().enumerate() {
            note(since, now.ring_mask & !before.ring_mask & (1 << ring) != 0);
        }
        if now.lives != before.lives {
            self.life_lost = now.lives < before.lives;
        }
        let spent = (before.strength - now.strength).max(0.0);
        self.spent =
            (self.spent + spent - SPENT_FADE).clamp(0.0, 1.0 - now.strength);
        self.counted += (now.score - self.counted + COUNTING) / (COUNTING + 1);
        self.seen = now;
        self.age = self.age.wrapping_add(1);
    }

    /// Draws the altimeter over the world, with the bird of `state` on it and
    /// the `ghost`'s, if one flies.
    pub fn draw_altimeter(
        &self,
        frame: &mut Surface,
        playfield: Rect,
        state: &State,
        ghost: Option<&State>,
    ) {
        self.altimeter.draw(frame, playfield, state, ghost);
    }

    /// Draws the HUD for a run as it stands.
    pub fn draw(
        &self,
        frame: &mut Surface,
        layout: &Layout,
        state: &State,
        notes: &Notes,
    ) {
        let strip = layout.hud;
        let left = self.seen.strength;
        let strength =
            Strength { left, spent: self.spent, tired: left < TIRED };
        let pulse = Pulse { beat: notes.beat, flaps: self.since.beats };
        strength::draw(
            frame,
            &self.theme,
            (strip.x + MOON.0, strip.y + STRIPES_AT),
            &strength,
            &pulse,
        );

        let motion = Motion {
            moon_turn: notes.moon_turn,
            beat: notes.beat,
            age: if notes.lively { self.age } else { 0 },
            taken: &self.since.rings,
        };
        self.round.draw(
            frame,
            (strip.x + MOON.0, strip.y + MOON.1),
            &state.climb,
            &motion,
        );
        self.draw_score(frame, strip, state, notes);
        self.draw_tally(frame, strip, state, notes);
    }

    /// How the jouster holds itself: it stands at rest, unless a life was just
    /// won, when it lands with its wings thrown up, or lost, when it reels
    /// before it does.
    fn bearing(&self) -> Pose {
        let reeling = if self.life_lost { REELING_TICKS } else { 0 };
        let share = |ticks: u32, of: u32| f64::from(ticks) / f64::from(of);
        match self.since.life {
            since if since < reeling => Move::Hit.at(share(since, reeling)),
            since if since < LIFE_TICKS => {
                Move::Touchdown.at(share(since - reeling, LIFE_TICKS - reeling))
            }
            _ => Pose::IDLE,
        }
    }

    /// The score: the colour of cream, and gold once it is the best on record.
    fn draw_score(
        &self,
        frame: &mut Surface,
        strip: Rect,
        state: &State,
        notes: &Notes,
    ) {
        let score = grouped(self.counted);
        let room = MOON.0 - round::REACH - MARGIN - APART / 2;
        let figures = Typeface::that_fits(&FIGURES, &score, room);
        let level =
            strip.y + FIGURES_AT + FIGURES[0].height() - figures.height();
        let is_the_best =
            notes.to_beat.is_some_and(|best| best > 0 && state.score >= best);
        let resting = if is_the_best { GOLD } else { CREAM };
        let ink = mix(resting, WHITE, fresh(self.since.points, POINTS_TICKS));
        frame.write(&score, strip.x + MARGIN, level, Align::Left, figures, ink);
    }

    /// The lives that are left, beside the jouster they belong to, and the
    /// button to pause.
    fn draw_tally(
        &self,
        frame: &mut Surface,
        strip: Rect,
        state: &State,
        notes: &Notes,
    ) {
        let right = strip.x
            + if notes.touch { BEFORE_THE_BUTTON } else { strip.w - MARGIN };
        let throb = (notes.beat.clamp(0.0, 1.0) * 255.0) as u32;
        let resting = if state.lives < FEW_LIVES {
            mix(LAVA, LAVA_PALE, throb)
        } else {
            CREAM
        };
        let news = fresh(self.since.life, LIFE_TICKS);
        let shake =
            if self.life_lost && news / SHAKE % 2 == 1 { SHAKES_BY } else { 0 };
        let ink = mix(resting, if self.life_lost { LAVA } else { GOLD }, news);
        let (lives, [figures, _]) = (state.lives.to_string(), &FIGURES);
        let left = right - figures.width(&lives) + shake;
        frame.write(
            &lives,
            left,
            strip.y + FIGURES_AT,
            Align::Left,
            figures,
            ink,
        );
        let jouster = self.jouster.picture(self.bearing());
        let (x, y) = jouster
            .corner((left - JOUSTER_AHEAD, strip.y + JOUSTER_AT), Side::Right);
        frame.lay(jouster.cutout(), x, y, Stamp::OVER, strip);
        if notes.touch {
            let light = if notes.pausable { 255 } else { 70 };
            let button = Stamp::OVER.inked(CREAM).faded(light);
            frame.stamp(
                &self.pause,
                strip.x + PAUSE.0,
                strip.y + PAUSE.1,
                button,
            );
        }
    }
}

/// How fresh the news of a change is `since` ticks after it, of 255: nothing
/// once `ticks` have passed.
fn fresh(since: u32, ticks: u32) -> u32 {
    ticks.saturating_sub(since) * 255 / ticks
}

/// Another tick `since` something changed, or none if it changes now.
fn note(since: &mut u32, changes: bool) {
    *since = if changes { 0 } else { since.saturating_add(1) };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;
    use round::RING_TICKS;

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

    fn drawn(hud: &Hud, state: &State, notes: &Notes) -> Surface {
        let mut frame = Surface::filled(FRAME_WIDTH, 1264, BLACK);
        hud.draw(&mut frame, &Layout::fit(390.0, 600.0, false), state, notes);
        frame
    }

    /// The HUD of a run that stands so from its beginning.
    fn at_once(hud: &mut Hud, state: &State, notes: &Notes) -> Surface {
        hud.begin(state);
        drawn(hud, state, notes)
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
            let frame = drawn(&hud, &state, &notes());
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
    fn the_score_counts_up_to_what_was_won_and_does_not_overshoot() {
        let (mut hud, mut state) = (hud(Plumage::Azure), State::new(7));
        hud.begin(&state);
        state.score = 1750;
        let counts: Vec<i64> = std::iter::repeat_with(|| {
            hud.tick(&state, &[]);
            hud.counted
        })
        .take(60)
        .collect();
        assert!(counts[0] > 0 && counts[0] < 1750 && counts.is_sorted());
        assert_eq!(counts[59], 1750, "within a second");
        state.score += 5;
        hud.begin(&state);
        assert_eq!(
            hud.counted, 1755,
            "a run that is taken up again begins with what it has"
        );
    }

    #[test]
    fn nothing_on_the_hud_moves_by_itself_for_a_player_who_wants_it_calm() {
        let (mut hud, mut state) = (hud(Plumage::Azure), State::new(7));
        (state.score, state.climb.ring_mask) = (9500, 0b11_1111);
        hud.begin(&state);
        let mut frames = |lively| {
            let notes = Notes { lively, ..notes() };
            let first = drawn(&hud, &state, &notes);
            (0..32).for_each(|_| hud.tick(&state, &[]));
            (first, drawn(&hud, &state, &notes))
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
    fn a_ring_taken_is_news_for_a_moment_and_a_run_begun_is_none() {
        let (mut hud, mut state) = (hud(Plumage::Azure), State::new(7));
        state.climb.ring_mask = 0b11;
        hud.begin(&state);
        assert!(hud.since.rings.iter().all(|age| *age > RING_TICKS));
        state.climb.ring_mask = 0b111;
        hud.tick(&state, &[]);
        assert_eq!(hud.since.rings[2], 0);
        assert!(hud.since.rings[1] > RING_TICKS);
        assert_ne!(drawn(&hud, &state, &notes()), {
            (0..RING_TICKS).for_each(|_| hud.tick(&state, &[]));
            drawn(&hud, &state, &notes())
        });
    }

    #[test]
    fn a_life_lost_shakes_and_the_last_lives_are_red() {
        let (mut hud, mut state) = (hud(Plumage::Azure), State::new(7));
        let lives = Rect::new(560, 0, 140, JOUSTER_AT);
        state.lives = 6;
        hud.begin(&state);
        state.lives = 5;
        hud.tick(&state, &[]);
        let news: Vec<Surface> = std::iter::repeat_with(|| {
            hud.tick(&state, &[]);
            drawn(&hud, &state, &notes()).part(lives)
        })
        .take(LIFE_TICKS as usize + 1)
        .collect();
        let quiet = at_once(&mut hud, &state, &notes()).part(lives);
        assert!(news[0] != quiet && news[LIFE_TICKS as usize] == quiet);
        let reds = |lives_left| {
            let state = State { lives: lives_left, ..state.clone() };
            let shown = at_once(
                &mut self::hud(Plumage::Azure),
                &state,
                &Notes { beat: 0.0, ..notes() },
            )
            .part(lives);
            shown.pixels().iter().filter(|pixel| **pixel == LAVA).count()
        };
        assert!(reds(FEW_LIVES) == 0 && reds(FEW_LIVES - 1) > 100);
    }

    #[test]
    fn the_jouster_reels_from_a_life_lost_lands_with_one_won_and_then_stands_still()
     {
        let (mut hud, mut state) = (hud(Plumage::Azure), State::new(7));
        state.lives = 6;
        hud.begin(&state);
        assert_eq!(hud.bearing(), Pose::IDLE);
        for (lives, at_first) in [(5, Move::Hit), (6, Move::Touchdown)] {
            state.lives = lives;
            let poses: Vec<Pose> = std::iter::repeat_with(|| {
                hud.tick(&state, &[]);
                hud.bearing()
            })
            .take(LIFE_TICKS as usize + 1)
            .collect();
            assert_eq!(Move::of(poses[0]), at_first);
            assert_eq!(
                poses[LIFE_TICKS as usize - 1],
                Move::Touchdown.at(1.0),
                "on its feet"
            );
            assert_eq!(poses[LIFE_TICKS as usize], Pose::IDLE);
        }
    }

    #[test]
    fn spent_strength_glows_and_goes_out() {
        let (mut hud, mut state) = (hud(Plumage::Azure), State::new(7));
        hud.begin(&state);
        state.player.wing = WING_MAX / 2;
        hud.tick(&state, &[]);
        assert!(hud.spent > 0.4);
        (0..60).for_each(|_| hud.tick(&state, &[]));
        assert_eq!((hud.spent, hud.seen.strength), (0.0, 0.5));
    }

    #[test]
    fn a_new_plumage_colours_the_whole_hud_at_once() {
        let frames = Plumage::ALL.map(|plumage| {
            let mut dressed = hud(Plumage::Azure);
            dressed.dress(plumage);
            let frame = drawn(&dressed, &State::new(7), &notes());
            assert_eq!(
                frame,
                drawn(&hud(plumage), &State::new(7), &notes()),
                "as if it had always worn it"
            );
            frame
        });
        assert!((1..frames.len()).all(|n| !frames[..n].contains(&frames[n])));
    }

    #[test]
    fn a_finger_pauses_where_the_button_is_and_nowhere_near_the_moon() {
        let layout = Layout::fit(390.0, 844.0, true);
        let spot = pause_spot(&layout);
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
