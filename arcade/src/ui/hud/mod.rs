//! The HUD: the strip above the playfield that says how the run stands. It is an island of the tower hanging over
//! the player, and everything on it is made of what the tower is made of.
//!
//! In its middle, on wings that beat with the player's, is the gold ring of the round, with a gem in its band for
//! each of the six rings to take. Once they are, rays turn behind it: the gold ring hangs at the moon. The crystal
//! under the island is the strength of the player's wings: it goes dark from the edges inwards as that is spent. On
//! the left are the reels of the score and the record to beat, and lights that run round them once it is beaten; on
//! the right what is counted, with a lamp for every life and for every rival about. At the edge of the playfield
//! stands the altimeter.
mod altimeter;
mod crystals;
mod front;
mod marquee;
mod pictures;
mod rays;
mod reels;
mod tally;
mod wings;

use std::f32::consts::{FRAC_PI_2, TAU};

use super::Layout;
use super::layout::HUD_ROWS;
use super::masonry::{EAVES_ROWS, Masonry};
use super::palette::{CYAN, DIM, GOLD, GOLD_PALE, INK, WHITE};
use super::theme::Theme;
use crate::gfx::colour::{mix, scaled};
use crate::gfx::shape::glow;
use crate::gfx::{Align, Lettering, Pixel, Rect, Stamp, Surface};
use crate::host::FRAME_WIDTH;
use crate::save::Plumage;
use crate::sim::State;
use crate::sim::event::Event;
use crate::sim::rules::WING_MAX;
use crate::sim::state::Flap;
use altimeter::Altimeter;
use crystals::{Crystals, Pulse, Strength};
use front::FRAME_COLUMNS;
use marquee::Marquee;
use pictures::{GEM_SIDE, GEMS_AT, MEDALLION_SIDE, SCALE};
use rays::Rays;
use reels::Reels;
use tally::{News, Tally};
use wings::Wings;

const RINGS_IN_A_ROUND: usize = 6;

/// Rows at the top of the playfield that the HUD's crystal hangs over: nothing that must be read belongs there.
pub const OVERHANG: i32 = front::LIP + EAVES_ROWS - HUD_ROWS;

/// The middle of the medallion. It hangs a little over the playfield.
const MEDALLION: (i32, i32) = (FRAME_WIDTH as i32 / 2, 70);
/// The plates: the score's, and what is counted, which makes room for a plate to pause with where a finger plays.
const SCORE_PLATE: Rect = Rect::new(6, 6, 297, 72);
const TALLY_PLATE: Rect = Rect::new(465, 6, 222, 72);
const PAUSE_PLATE: Rect = Rect::new(693, 6, 69, 72);
const WIDE_TALLY_PLATE: Rect = Rect::new(465, 6, 297, 72);
/// Rows from the top of the strip to the names in the frames of the plates, and to the middle of its figures.
const NAMES: i32 = 5;
const FIGURES: i32 = 45;

/// With less than this share of its strength a wing is tired, and shows the colour of lava.
const TIRED: f32 = 0.25;

/// Ticks for which a change is seen: a ring taken, a life lost or won, a round begun, a rival unseated, points won.
const RING_TICKS: u32 = 40;
const LIFE_TICKS: u32 = 45;
const ROUND_TICKS: u32 = 60;
const RIVAL_TICKS: u32 = 30;
const POINTS_TICKS: u32 = 20;
/// How much brighter the reels are as points are won, of 255.
const POINTS_LIGHT: u32 = 120;
/// Spent strength glows on for a moment: what it loses each tick, in parts of a whole wing.
const SPENT_FADE: f32 = 0.012;

/// What the HUD shows besides the run itself.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Notes {
    /// The music's beat, 1 as it lands.
    pub beat: f32,
    /// Crystal may glint and rays may turn: the player has not asked for less motion.
    pub lively: bool,
    /// A finger plays: there is a plate to pause with.
    pub touch: bool,
    /// The bird is in the air: there is something to pause.
    pub pausable: bool,
    /// The name over the score: SCORE, or the kind of flight this is.
    pub flight: &'static str,
    /// The best score on record, and whether this one may go on record too.
    pub best: i64,
    pub counts: bool,
}

/// The HUD's pictures, and what it remembers of the run so that a change is seen as it happens.
pub struct Hud {
    plumage: Plumage,
    /// The front with the wide plate for the tally, and with room beside it for a plate to pause with.
    fronts: [Surface; 2],
    crystals: Crystals,
    wings: Wings,
    altimeter: Altimeter,
    /// The medallion, and the medallion ablaze.
    medallions: [Surface; 2],
    /// An empty setting, and the gem that a taken ring puts there.
    gems: [Surface; 2],
    rays: Rays,
    crown: Surface,
    light: Surface,
    reels: Reels,
    marquee: Marquee,
    tally: Tally,
    /// Ticks this HUD has seen.
    age: u32,
    /// The run as it was last seen.
    seen: Seen,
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
    round: i64,
    ring_mask: i64,
    rivals: i64,
    /// The strength in the player's wings, 0 to 1.
    strength: f32,
}

impl Seen {
    fn of(state: &State) -> Seen {
        let climb = &state.climb;
        Seen {
            score: state.score,
            lives: state.lives,
            round: climb.round,
            ring_mask: climb.ring_mask,
            rivals: climb.kills,
            strength: state.player.wing.clamp(0, WING_MAX) as f32 / WING_MAX as f32,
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
    round: u32,
    rival: u32,
    rings: [u32; RINGS_IN_A_ROUND],
}

const LONG_AGO: Since =
    Since { beats: [999; 2], points: 999, life: 999, round: 999, rival: 999, rings: [999; RINGS_IN_A_ROUND] };

/// Where a finger presses to pause, when the HUD shows it.
pub fn pause_spot(layout: &Layout) -> Rect {
    PAUSE_PLATE.grown(8).moved(layout.hud.x, layout.hud.y)
}

impl Hud {
    pub fn new(plumage: Plumage, masonry: &Masonry) -> Hud {
        let theme = Theme::of(plumage);
        Hud {
            plumage,
            fronts: fronts(masonry, &theme),
            crystals: Crystals::new(masonry, &theme),
            wings: Wings::new(&theme),
            altimeter: Altimeter::new(&theme),
            medallions: [false, true].map(pictures::medallion),
            gems: [false, true].map(pictures::gem),
            rays: Rays::new(),
            crown: pictures::crown(),
            light: glow(96),
            reels: Reels::new(),
            marquee: Marquee::around(SCORE_PLATE),
            tally: Tally::new(),
            age: 0,
            seen: Seen { score: 0, lives: 0, round: 0, ring_mask: 0, rivals: 0, strength: 1.0 },
            spent: 0.0,
            life_lost: false,
            since: LONG_AGO,
        }
    }

    /// Changes the plumage, if it is another.
    pub fn dress(&mut self, plumage: Plumage, masonry: &Masonry) {
        if plumage != self.plumage {
            let theme = Theme::of(plumage);
            self.plumage = plumage;
            self.fronts = fronts(masonry, &theme);
            self.crystals = Crystals::new(masonry, &theme);
            self.wings = Wings::new(&theme);
            self.altimeter = Altimeter::new(&theme);
        }
    }

    /// A run, or a replay of one, begins: how it stands is no news.
    pub fn begin(&mut self, state: &State) {
        self.reels.set(state.score);
        self.seen = Seen::of(state);
        self.spent = 0.0;
        self.since = LONG_AGO;
    }

    /// A tick has passed, leaving `state`.
    pub fn tick(&mut self, state: &State, events: &[Event]) {
        let (before, now, since) = (self.seen, Seen::of(state), &mut self.since);
        let Since { beats, points, life, round, rival, rings } = since;
        for (beat, other) in beats.iter_mut().zip([Flap::Right, Flap::Left]) {
            note(beat, events.iter().any(|event| matches!(event, Event::Flap(flap) if *flap != other)));
        }
        note(points, now.score != before.score);
        note(life, now.lives != before.lives);
        note(round, now.round != before.round);
        note(rival, now.rivals > before.rivals);
        for (ring, since) in rings.iter_mut().enumerate() {
            note(since, now.ring_mask & !before.ring_mask & (1 << ring) != 0);
        }
        if now.lives != before.lives {
            self.life_lost = now.lives < before.lives;
        }
        let spent = (before.strength - now.strength).max(0.0);
        self.spent = (self.spent + spent - SPENT_FADE).clamp(0.0, 1.0 - now.strength);
        self.reels.roll(now.score);
        self.seen = now;
        self.age = self.age.wrapping_add(1);
    }

    /// Draws the altimeter over the world, with the bird of `state` on it and the `ghost`'s, if one flies.
    pub fn draw_altimeter(&self, frame: &mut Surface, playfield: Rect, state: &State, ghost: Option<&State>) {
        self.altimeter.draw(frame, playfield, state, ghost);
    }

    /// Draws the HUD for a run as it stands.
    pub fn draw(&self, frame: &mut Surface, layout: &Layout, state: &State, notes: &Notes) {
        let strip = layout.hud;
        frame.stamp(&self.fronts[usize::from(notes.touch)], strip.x, strip.y, Stamp::REPLACE);
        self.draw_score(frame, strip, state, notes);
        self.draw_tally(frame, strip, state, notes);
        let left = self.seen.strength;
        let strength = Strength { left, spent: self.spent, tired: left < TIRED };
        let age = self.moving(notes);
        let pulse = Pulse { beat: notes.beat, flaps: self.since.beats, age };
        let middle = (strip.x + MEDALLION.0, strip.y + MEDALLION.1);
        if state.climb.gold_open() {
            self.rays.draw(frame, middle, age.unwrap_or(0), notes.beat);
        }
        self.crystals.draw(frame, (strip.x, strip.y), &strength, &pulse);
        self.wings.draw(frame, middle, self.since.beats);
        self.draw_medallion(frame, middle, state, notes);
    }

    /// The ticks by which whatever is never still has moved; none if it is to keep still.
    fn moving(&self, notes: &Notes) -> Option<u32> {
        notes.lively.then_some(self.age)
    }

    /// The reels of the score, and over them the record to beat, or the score once it is the record.
    fn draw_score(&self, frame: &mut Surface, strip: Rect, state: &State, notes: &Notes) {
        let plate = SCORE_PLATE.moved(strip.x, strip.y);
        let (left, right) = (plate.x + (plate.w - reels::WIDTH) / 2, plate.x + (plate.w + reels::WIDTH) / 2);
        let level = strip.y + NAMES;
        let leads = notes.counts && state.score >= notes.best;
        if leads && notes.best > 0 {
            self.marquee.draw(frame, (strip.x, strip.y), self.moving(notes));
        }
        write_name(frame, notes.flight, left + 2, level, GOLD_PALE);

        let record = if leads { state.score } else { notes.best };
        if record > 0 {
            let (record, colour) = (record.to_string(), if leads { GOLD } else { DIM });
            let from = right - 2 - Lettering::plain(2, colour).width(&record);
            write_name(frame, &record, from, level, colour);
            // The crown stays away where the name of the flight needs its place.
            let crown = Rect::of(&self.crown).moved(from - 8 - self.crown.width() as i32, level);
            if crown.x - 6 > left + 2 + Lettering::plain(2, colour).width(notes.flight) + 6 {
                frame.fill(Rect::new(crown.x - 6, level - 3, crown.w + 8, 20), INK);
                frame.stamp(&self.crown, crown.x, crown.y, Stamp::OVER.faded(if leads { 255 } else { 150 }));
            }
        }

        let flash = fresh(self.since.points, POINTS_TICKS) * POINTS_LIGHT / 255;
        self.reels.draw(frame, left, strip.y + FIGURES - reels::HEIGHT / 2, flash as u8);
    }

    /// The lives that are left and the rivals unseated, and the plate to pause with.
    fn draw_tally(&self, frame: &mut Surface, strip: Rect, state: &State, notes: &Notes) {
        let plate = if notes.touch { TALLY_PLATE } else { WIDE_TALLY_PLATE };
        let glass = plate.grown(-FRAME_COLUMNS).moved(strip.x, strip.y);
        let news = News {
            life: fresh(self.since.life, LIFE_TICKS),
            lost: self.life_lost,
            rival: fresh(self.since.rival, RIVAL_TICKS),
        };
        self.tally.draw(frame, glass, strip.y + NAMES, state, notes.beat, &news);
        if notes.touch {
            let plate = PAUSE_PLATE.moved(strip.x, strip.y);
            let bars = if notes.pausable { GOLD } else { scaled(DIM, 90) };
            for left in [plate.x + plate.w / 2 - 14, plate.x + plate.w / 2 + 5] {
                let bar = Rect::new(left, plate.y + (plate.h - 33) / 2, 9, 33);
                frame.fill(bar.moved(SCALE, SCALE), INK);
                frame.shade(bar, mix(bars, WHITE, 150), bars);
            }
        }
    }

    /// The gold ring of the round, the six gems in its band, and the round's number inside it.
    fn draw_medallion(&self, frame: &mut Surface, (x, y): (i32, i32), state: &State, notes: &Notes) {
        let beat = notes.beat.clamp(0.0, 1.0);
        let open = state.climb.gold_open();
        let mut shine = |x: i32, y: i32, colour: u32, strength: f32| {
            let reach = self.light.width() as i32 / 2;
            frame.stamp(&self.light, x - reach, y - reach, Stamp::LIGHT.tinted(colour, strength as u8));
        };
        if open {
            shine(x, y, 0xFFB030, 110.0 + 130.0 * beat);
        }
        let side = MEDALLION_SIDE * SCALE;
        frame.stamp(&self.medallions[usize::from(open)], x - side / 2, y - side / 2, Stamp::OVER);

        let news = fresh(self.since.round, ROUND_TICKS);
        frame.write("ROUND", x, y - 31, Align::Centre, &Lettering::plain(2, if open { GOLD_PALE } else { DIM }));
        let number = Lettering::plain(6, CYAN).chiselled();
        let number = if open {
            number.shaded(GOLD_PALE, GOLD)
        } else {
            number.shaded(mix(0xFFFF_FFC8, WHITE, news), mix(CYAN, WHITE, news))
        };
        frame.write(&format!("{:02}", state.climb.round), x, y - 9, Align::Centre, &number);

        for ring in 0..RINGS_IN_A_ROUND {
            let turn = ring as f32 / RINGS_IN_A_ROUND as f32 * TAU - FRAC_PI_2;
            let [x, y] =
                [x as f32 + turn.cos() * GEMS_AT * SCALE as f32, y as f32 + turn.sin() * GEMS_AT * SCALE as f32]
                    .map(|at| at.round() as i32);
            let taken = state.climb.ring_mask >> ring & 1 == 1;
            let half = GEM_SIDE * SCALE / 2;
            frame.stamp(&self.gems[usize::from(taken)], x - half, y - half, Stamp::OVER);
            let news = fresh(self.since.rings[ring], RING_TICKS);
            if news > 0 {
                let reach = self.light.width() as i32 / 2;
                frame.stamp(&self.light, x - reach, y - reach, Stamp::LIGHT.tinted(0x40D6E8, news as u8));
            }
        }
    }
}

/// The front with the wide plate for the tally, and with room beside it for a plate to pause with.
fn fronts(masonry: &Masonry, theme: &Theme) -> [Surface; 2] {
    let plates: [&[Rect]; 2] = [&[SCORE_PLATE, WIDE_TALLY_PLATE], &[SCORE_PLATE, TALLY_PLATE, PAUSE_PLATE]];
    plates.map(|plates| front::front(masonry, theme, plates))
}

/// How fresh the news of a change is `since` ticks after it, of 255: nothing once `ticks` have passed.
fn fresh(since: u32, ticks: u32) -> u32 {
    ticks.saturating_sub(since) * 255 / ticks
}

/// Another tick `since` something changed, or none if it changes now.
fn note(since: &mut u32, changes: bool) {
    *since = if changes { 0 } else { since.saturating_add(1) };
}

/// Writes a name into the frame of a plate, which breaks off for it, from column `left` on.
fn write_name(frame: &mut Surface, name: &str, left: i32, level: i32, colour: Pixel) {
    let words = Lettering::plain(2, colour);
    frame.fill(Rect::new(left - 6, level - 3, words.width(name) + 12, words.height() + 6), INK);
    frame.write(name, left, level, Align::Left, &words);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;

    fn hud(plumage: Plumage) -> Hud {
        Hud::new(plumage, &Masonry::plain())
    }

    fn notes() -> Notes {
        Notes { beat: 0.5, lively: true, touch: true, pausable: true, flight: "SCORE", best: 9000, counts: true }
    }

    fn drawn(hud: &Hud, state: &State, notes: &Notes) -> Surface {
        let mut frame = Surface::filled(FRAME_WIDTH, 1264, BLACK);
        hud.draw(&mut frame, &Layout::fit(390.0, 600.0, false), state, notes);
        frame
    }

    #[test]
    fn nothing_hangs_from_the_hud_further_than_its_eaves() {
        let (mut hud, state) = (hud(Plumage::Blue), State::new(7));
        for flapped in 0..20 {
            hud.tick(&state, if flapped == 0 { &[Event::Flap(Flap::Straight)] } else { &[] });
            let frame = drawn(&hud, &state, &notes());
            let below = &frame.pixels()[(HUD_ROWS + OVERHANG) as usize * FRAME_WIDTH..];
            assert!(below.iter().all(|pixel| *pixel == BLACK), "{flapped} ticks after a flap");
        }
    }

    #[test]
    fn crystal_is_lit_as_far_out_as_the_wings_are_strong() {
        let (mut hud, mut state) = (hud(Plumage::Blue), State::new(7));
        let mut row_of_crystal = |wing| {
            state.player.wing = wing;
            hud.begin(&state);
            let frame = drawn(&hud, &state, &Notes { beat: 0.0, ..notes() });
            let row = front::LIP as usize + 30;
            frame.pixels()[row * FRAME_WIDTH..][..FRAME_WIDTH / 2].to_vec()
        };
        let dark = row_of_crystal(0)[0];
        let mut lit = |wing| row_of_crystal(wing).into_iter().filter(|pixel| *pixel != dark).count();
        let columns = [WING_MAX, WING_MAX * 3 / 4, WING_MAX / 2].map(&mut lit);
        assert_eq!(columns[0], FRAME_WIDTH / 2, "fresh wings light all of it");
        assert!(columns.is_sorted_by(|more, less| more > less), "{columns:?}");
    }

    #[test]
    fn the_wings_of_the_medallion_beat_with_the_thumbs() {
        let (mut hud, state) = (hud(Plumage::Blue), State::new(7));
        hud.begin(&state);
        let calm = Notes { lively: false, ..notes() };
        let at_rest = drawn(&hud, &state, &calm);
        hud.tick(&state, &[Event::Flap(Flap::Left)]);
        let beating = drawn(&hud, &state, &calm);
        let changed = |columns: std::ops::Range<usize>| {
            (80..160).any(|y| columns.clone().any(|x| at_rest.at(x, y) != beating.at(x, y)))
        };
        assert!(changed(200..320) && !changed(450..570), "the left thumb beats the left wing");
        (0..20).for_each(|_| hud.tick(&state, &[]));
        assert_eq!(drawn(&hud, &state, &calm), at_rest);
    }

    #[test]
    fn the_record_is_the_score_once_it_is_beaten() {
        let mut state = State::new(7);
        let hud = hud(Plumage::Blue);
        let shown = |state: &State, best| drawn(&hud, state, &Notes { best, ..notes() });
        state.score = 9500;
        assert_eq!(shown(&state, 9000), shown(&state, 9500), "a crown in gold over the score itself");
        assert_ne!(shown(&state, 9500), shown(&state, 9501));
        let practice = |best| drawn(&hud, &state, &Notes { best, counts: false, ..notes() });
        assert_ne!(practice(9000), practice(9500), "a flight that does not count beats nothing");
    }

    #[test]
    fn nothing_on_the_hud_moves_by_itself_for_a_player_who_wants_it_calm() {
        let (mut hud, mut state) = (hud(Plumage::Blue), State::new(7));
        (state.score, state.climb.ring_mask) = (9500, 0b111111);
        hud.begin(&state);
        let mut frames = |lively| {
            let notes = Notes { lively, ..notes() };
            let first = drawn(&hud, &state, &notes);
            (0..30).for_each(|_| hud.tick(&state, &[]));
            (first, drawn(&hud, &state, &notes))
        };
        let (before, after) = frames(false);
        assert_eq!(before, after, "the record is beaten and the gold ring is out, and all of it keeps still");
        let (before, after) = frames(true);
        assert_ne!(before, after);
    }

    #[test]
    fn a_ring_taken_is_news_for_a_moment_and_a_run_begun_is_none() {
        let (mut hud, mut state) = (hud(Plumage::Blue), State::new(7));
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
    fn spent_strength_glows_and_goes_out() {
        let (mut hud, mut state) = (hud(Plumage::Blue), State::new(7));
        hud.begin(&state);
        state.player.wing = WING_MAX / 2;
        hud.tick(&state, &[]);
        assert!(hud.spent > 0.4);
        (0..60).for_each(|_| hud.tick(&state, &[]));
        assert_eq!((hud.spent, hud.seen.strength), (0.0, 0.5));
    }

    #[test]
    fn a_new_plumage_colours_the_whole_hud_at_once() {
        let masonry = Masonry::plain();
        let frames = Plumage::ALL.map(|plumage| {
            let mut dressed = hud(Plumage::Blue);
            dressed.dress(plumage, &masonry);
            let frame = drawn(&dressed, &State::new(7), &notes());
            assert_eq!(frame, drawn(&hud(plumage), &State::new(7), &notes()), "as if it had always worn it");
            frame
        });
        assert!((1..frames.len()).all(|n| !frames[..n].contains(&frames[n])));
    }

    #[test]
    fn a_finger_pauses_where_the_plate_is_and_nowhere_near_the_medallion() {
        let layout = Layout::fit(390.0, 844.0, true);
        let spot = pause_spot(&layout);
        assert!(spot.contains(726, 45) && !spot.contains(600, 45));
        assert!(spot.bottom() <= layout.playfield.y);
    }
}
