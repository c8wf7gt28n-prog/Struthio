//! The HUD: the strip above the playfield that says how the run stands, made as the front of a cabinet.
//!
//! In its middle hangs the gold ring of the round, with a gem in its band for each of the six rings to take. From
//! it the bird's two wings spread to the edges, a feather for each part of their strength, which go out from the
//! tips as it is spent. To the left are the reels of the score and the record to beat; to the right a helmet for
//! the lives that are left and crossed lances for the rivals unseated.
mod pictures;
mod reels;

use std::f32::consts::{FRAC_PI_2, TAU};

use super::Layout;
use super::palette::{CYAN, DIM, GOLD, GOLD_DEEP, GOLD_PALE, INK, LAVA, LAVA_PALE, NIGHT, WHITE};
use super::theme::Theme;
use super::trim;
use crate::gfx::colour::{BLACK, mix, scaled};
use crate::gfx::shape::glow;
use crate::gfx::{Align, Lettering, Pixel, Rect, Stamp, Surface};
use crate::host::FRAME_WIDTH;
use crate::save::Plumage;
use crate::sim::State;
use crate::sim::rules::{MAX_LIVES, WING_MAX};
use pictures::{GEM_SIDE, GEMS_AT, MEDALLION_SIDE, SCALE};
use reels::Reels;

const RINGS_IN_A_ROUND: usize = 6;
/// Fewer Joust Marks than this and the count turns the colour of lava.
const FEW_LIVES: i64 = 3;

/// The middle of the medallion. It hangs a little over the playfield.
const MEDALLION: (i32, i32) = (FRAME_WIDTH as i32 / 2, 70);
/// The plates: the score's, and what is counted, which makes room for a plate to pause with where a finger plays.
const SCORE_PLATE: Rect = Rect::new(8, 8, 296, 74);
const TALLY_PLATE: Rect = Rect::new(464, 8, 222, 74);
const PAUSE_PLATE: Rect = Rect::new(692, 8, 68, 74);
const WIDE_TALLY_PLATE: Rect = Rect::new(464, 8, 296, 74);
/// Rows from the top of the strip to its labels, and to the middle of its figures.
const LABELS: i32 = 16;
const FIGURES: i32 = 55;

/// A wing has this many feathers, each this wide with its gap, beginning this far from the middle of the strip.
const FEATHERS: i32 = 20;
const FEATHER_STEP: i32 = 15;
const FEATHER_WIDTH: i32 = 12;
const WING_ROOT: i32 = 72;
/// The rows of the wings: so many of the art's pixels, below this row of the strip.
const WING_TOP: i32 = 88;
const WING_ROWS: i32 = 5;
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
    theme: Theme,
    /// The medallion, and the medallion ablaze.
    medallions: [Surface; 2],
    /// An empty setting, and the gem that a taken ring puts there.
    gems: [Surface; 2],
    helmet: Surface,
    lances: Surface,
    crown: Surface,
    light: Surface,
    reels: Reels,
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
    points: u32,
    life: u32,
    round: u32,
    rival: u32,
    rings: [u32; RINGS_IN_A_ROUND],
}

const LONG_AGO: Since = Since { points: 999, life: 999, round: 999, rival: 999, rings: [999; RINGS_IN_A_ROUND] };

/// Where a finger presses to pause, when the HUD shows it.
pub fn pause_spot(layout: &Layout) -> Rect {
    PAUSE_PLATE.grown(8).moved(layout.hud.x, layout.hud.y)
}

impl Hud {
    pub fn new(plumage: Plumage) -> Hud {
        Hud {
            plumage,
            theme: Theme::of(plumage),
            medallions: [false, true].map(pictures::medallion),
            gems: [false, true].map(pictures::gem),
            helmet: pictures::helmet(),
            lances: pictures::lances(),
            crown: pictures::crown(),
            light: glow(96),
            reels: Reels::new(),
            seen: Seen { score: 0, lives: 0, round: 0, ring_mask: 0, rivals: 0, strength: 1.0 },
            spent: 0.0,
            life_lost: false,
            since: LONG_AGO,
        }
    }

    /// Feathers the wings in a plumage.
    pub fn dress(&mut self, plumage: Plumage) {
        if plumage != self.plumage {
            (self.plumage, self.theme) = (plumage, Theme::of(plumage));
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
    pub fn tick(&mut self, state: &State) {
        let (before, now, since) = (self.seen, Seen::of(state), &mut self.since);
        let Since { points, life, round, rival, rings } = since;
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
    }

    /// Draws the HUD for a run as it stands.
    pub fn draw(&self, frame: &mut Surface, layout: &Layout, state: &State, notes: &Notes) {
        let strip = layout.hud;
        trim::draw_panel(frame, strip);
        self.draw_score(frame, strip, state, notes);
        self.draw_tally(frame, strip, state, notes);
        self.draw_wings(frame, strip, notes);
        trim::draw_rail(frame, Rect::new(strip.x, strip.bottom() - 6, strip.w, 6));
        self.draw_medallion(frame, strip, state, notes);
    }

    /// The reels of the score, and over them the record to beat, or the score once it is the record.
    fn draw_score(&self, frame: &mut Surface, strip: Rect, state: &State, notes: &Notes) {
        let plate = SCORE_PLATE.moved(strip.x, strip.y);
        draw_plate(frame, plate);
        let (left, right) = (plate.x + (plate.w - reels::WIDTH) / 2, plate.x + (plate.w + reels::WIDTH) / 2);
        frame.write(notes.flight, left, strip.y + LABELS, Align::Left, &Lettering::plain(2, DIM));

        let leads = notes.counts && state.score >= notes.best;
        let record = if leads { state.score } else { notes.best };
        if record > 0 {
            let (words, record) = (Lettering::plain(2, if leads { GOLD } else { DIM }), record.to_string());
            frame.write(&record, right, strip.y + LABELS, Align::Right, &words);
            let crown = right - words.width(&record) - 8 - self.crown.width() as i32;
            frame.stamp(&self.crown, crown, strip.y + LABELS, Stamp::OVER.faded(if leads { 255 } else { 120 }));
        }

        let flash = fresh(self.since.points, POINTS_TICKS) * POINTS_LIGHT / 255;
        self.reels.draw(frame, left, strip.y + FIGURES - reels::HEIGHT / 2, flash as u8);
    }

    /// The lives that are left and the rivals unseated, and the plate to pause with.
    fn draw_tally(&self, frame: &mut Surface, strip: Rect, state: &State, notes: &Notes) {
        let plate = if notes.touch { TALLY_PLATE } else { WIDE_TALLY_PLATE }.moved(strip.x, strip.y);
        draw_plate(frame, plate);
        let half = plate.w / 2;
        let news = fresh(self.since.life, LIFE_TICKS);
        let throb = (notes.beat.clamp(0.0, 1.0) * 255.0) as u32;
        let resting = if state.lives < FEW_LIVES { mix(LAVA, LAVA_PALE, throb) } else { WHITE };
        let lives = mix(resting, if self.life_lost { LAVA } else { GOLD_PALE }, news);
        // A life lost shakes the count.
        let shake = if self.life_lost && news > 0 && (self.since.life / 3).is_multiple_of(2) { SCALE } else { 0 };
        let rivals = mix(WHITE, GOLD, fresh(self.since.rival, RIVAL_TICKS));
        let counts = [
            ("JOUSTS", &self.helmet, state.lives.clamp(0, MAX_LIVES), lives, shake),
            ("RIVALS", &self.lances, state.climb.kills, rivals, 0),
        ];
        for ((name, picture, count, colour, aside), column) in counts.into_iter().zip(0..) {
            let middle = plate.x + half * column + half / 2;
            frame.write(name, middle, strip.y + LABELS, Align::Centre, &Lettering::plain(2, DIM));
            let (figure, words) = (Lettering::plain(4, colour), format!("{count:02}"));
            let width = picture.width() as i32 + 8 + figure.width(&words);
            let left = middle - width / 2 + aside;
            frame.stamp(picture, left, strip.y + FIGURES - picture.height() as i32 / 2, Stamp::OVER);
            frame.write(&words, left + width, strip.y + FIGURES - figure.height() / 2, Align::Right, &figure);
        }
        if notes.touch {
            let plate = PAUSE_PLATE.moved(strip.x, strip.y);
            draw_plate(frame, plate);
            let bars = if notes.pausable { WHITE } else { scaled(DIM, 90) };
            for left in [plate.x + plate.w / 2 - 15, plate.x + plate.w / 2 + 5] {
                frame.fill(Rect::new(left, plate.y + (plate.h - 32) / 2, 10, 32), bars);
            }
        }
    }

    /// Both wings, spread from the medallion: what is left of their strength, and the glow of what was just spent.
    fn draw_wings(&self, frame: &mut Surface, strip: Rect, notes: &Notes) {
        let strength = self.seen.strength;
        let feathers = strength * FEATHERS as f32;
        let glowing = (strength + self.spent) * FEATHERS as f32;
        let tired = strength < TIRED;
        let throb = (notes.beat.clamp(0.0, 1.0) * 160.0) as u32;
        let bare = mix(NIGHT, DIM, 50);
        for feather in 0..FEATHERS {
            let share = |of: f32| ((of - feather as f32).clamp(0.0, 1.0) * 255.0) as u32;
            let plume = if tired { mix(LAVA, LAVA_PALE, throb) } else { self.plume(feather) };
            let colour = mix(mix(bare, WHITE, share(glowing) * 2 / 3), plume, share(feathers));
            for row in 0..WING_ROWS {
                // The tips are swept up and out; each feather is lit from above.
                let out = WING_ROOT + feather * FEATHER_STEP + (WING_ROWS - 1 - row) * SCALE;
                let colour = match row {
                    0 => mix(colour, WHITE, share(feathers) / 3),
                    row if row == WING_ROWS - 1 => mix(colour, BLACK, 90),
                    _ => colour,
                };
                let level = strip.y + WING_TOP + row * SCALE;
                let middle = strip.x + strip.w / 2;
                for left in [middle - out - FEATHER_WIDTH, middle + out] {
                    frame.fill(Rect::new(left, level, FEATHER_WIDTH, SCALE), colour);
                }
            }
        }
    }

    /// The colour of a feather: deep at the root of the wing, pale at its tip.
    fn plume(&self, feather: i32) -> Pixel {
        let [palest, pale, deep, deepest] = self.theme.feathers;
        let along = feather * 3 * 255 / (FEATHERS - 1);
        match along / 256 {
            0 => mix(deepest, deep, along as u32),
            1 => mix(deep, pale, (along - 256) as u32),
            _ => mix(pale, palest, (along - 512).min(255) as u32),
        }
    }

    /// The gold ring of the round, the six gems in its band, and the round's number inside it.
    fn draw_medallion(&self, frame: &mut Surface, strip: Rect, state: &State, notes: &Notes) {
        let (x, y) = (strip.x + MEDALLION.0, strip.y + MEDALLION.1);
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

/// How fresh the news of a change is `since` ticks after it, of 255: nothing once `ticks` have passed.
fn fresh(since: u32, ticks: u32) -> u32 {
    ticks.saturating_sub(since) * 255 / ticks
}

/// Another tick `since` something changed, or none if it changes now.
fn note(since: &mut u32, changes: bool) {
    *since = if changes { 0 } else { since.saturating_add(1) };
}

/// A plate let into the strip: night behind glass, in a rim of gold.
fn draw_plate(frame: &mut Surface, spot: Rect) {
    trim::draw_plate(frame, spot, mix(GOLD, INK, 40), mix(GOLD_DEEP, INK, 120));
    trim::draw_plate(frame, spot.grown(-2), INK, INK);
    trim::draw_plate(frame, spot.grown(-4), mix(NIGHT, DIM, 34), INK);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notes() -> Notes {
        Notes { beat: 0.5, touch: true, pausable: true, flight: "SCORE", best: 9000, counts: true }
    }

    fn drawn(hud: &Hud, state: &State, notes: &Notes) -> Surface {
        let mut frame = Surface::filled(FRAME_WIDTH, 1264, BLACK);
        hud.draw(&mut frame, &Layout::fit(390.0, 600.0, false), state, notes);
        frame
    }

    #[test]
    fn the_hud_keeps_to_its_strip_but_for_the_medallion() {
        let frame = drawn(&Hud::new(Plumage::Blue), &State::new(7), &notes());
        let foot = MEDALLION.1 + (GEMS_AT as i32 + GEM_SIDE / 2 + 1) * SCALE;
        for (row, pixels) in frame.rows().enumerate().skip(112) {
            let painted: Vec<usize> = (0..FRAME_WIDTH).filter(|x| pixels[*x] != BLACK).collect();
            let hangs = painted.iter().all(|x| x.abs_diff(FRAME_WIDTH / 2) <= 68);
            assert!(hangs && (painted.is_empty() || row as i32 <= foot), "row {row}");
        }
    }

    #[test]
    fn the_record_is_the_score_once_it_is_beaten() {
        let mut state = State::new(7);
        let hud = Hud::new(Plumage::Blue);
        let shown = |state: &State, best| drawn(&hud, state, &Notes { best, ..notes() });
        state.score = 9500;
        assert_eq!(shown(&state, 9000), shown(&state, 9500), "a crown in gold over the score itself");
        assert_ne!(shown(&state, 9500), shown(&state, 9501));
        let practice = |best| drawn(&hud, &state, &Notes { best, counts: false, ..notes() });
        assert_ne!(practice(9000), practice(9500), "a flight that does not count beats nothing");
    }

    #[test]
    fn a_ring_taken_is_news_for_a_moment_and_a_run_begun_is_none() {
        let (mut hud, mut state) = (Hud::new(Plumage::Blue), State::new(7));
        state.climb.ring_mask = 0b11;
        hud.begin(&state);
        assert!(hud.since.rings.iter().all(|age| *age > RING_TICKS));
        state.climb.ring_mask = 0b111;
        hud.tick(&state);
        assert_eq!(hud.since.rings[2], 0);
        assert!(hud.since.rings[1] > RING_TICKS);
        assert_ne!(drawn(&hud, &state, &notes()), {
            (0..RING_TICKS).for_each(|_| hud.tick(&state));
            drawn(&hud, &state, &notes())
        });
    }

    #[test]
    fn spent_strength_glows_and_goes_out() {
        let (mut hud, mut state) = (Hud::new(Plumage::Blue), State::new(7));
        hud.begin(&state);
        state.player.wing = WING_MAX / 2;
        hud.tick(&state);
        assert!(hud.spent > 0.4);
        (0..60).for_each(|_| hud.tick(&state));
        assert_eq!((hud.spent, hud.seen.strength), (0.0, 0.5));
    }

    #[test]
    fn every_plumage_feathers_the_wings_its_own_way() {
        let feathers = Plumage::ALL.map(|plumage| Hud::new(plumage).plume(FEATHERS - 1));
        assert!((1..feathers.len()).all(|n| !feathers[..n].contains(&feathers[n])));
    }

    #[test]
    fn a_finger_pauses_where_the_plate_is_and_nowhere_near_the_medallion() {
        let layout = Layout::fit(390.0, 844.0, true);
        let spot = pause_spot(&layout);
        assert!(spot.contains(726, 45) && !spot.contains(600, 45));
        assert!(spot.bottom() <= layout.playfield.y);
    }
}
