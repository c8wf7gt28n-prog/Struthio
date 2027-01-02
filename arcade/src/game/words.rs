//! The words that appear over the playfield while a bird is in the air: how
//! a round begins, the news of the run, the frame of LAST FLIGHT, and what
//! the demonstration has to say.
use crate::gfx::colour::{BLACK, mix};
use crate::gfx::{Pixel, Rect, Surface, Typeface};
use crate::sim::State;
use crate::sim::event::Event;
use crate::sim::state::Shell;
use crate::ui::Layout;
use crate::ui::banner::Banner;
use crate::ui::card::{LINE, draw_ruled};
use crate::ui::dusk;
use crate::ui::palette::{CREAM, CYAN, GOLD, LAVA, NIGHT, QUIET};

static TITLE: Typeface = Typeface::heavy(84);
static CALL: Typeface = Typeface::heavy(52);
static NAME: Typeface = Typeface::heavy(34);

/// Those who made Joust in 1982, one line for each of the six rings.
pub const TEAM_OF_1982: [&str; 6] = [
    "JOHN NEWCOMER",
    "BILL PFUTZENREUTER",
    "JAN HENDRICKS · PYTHON ANGHELO",
    "KEN LANTZ · CARY KOLKER",
    "TIM MURPHY · JOHN KOTLARIK",
    "GREG WEPNER · LEO LUDZIA",
];

/// Whom the gold ring is for, as the game is.
pub const DOC: &str = "GEORGE A. SKELLY";

/// How long those that a ring is named for stay.
const RING_NEWS_TICKS: u32 = 110;
/// How long the news of a round stays, and the news of one more life.
const ROUND_NEWS_TICKS: u32 = 150;
const LIFE_NEWS_TICKS: u32 = 100;
/// The rows of dusk above and below the middle of words.
const DUSK_ROWS: i32 = 150;
/// How far into the playfield the two bars reach that frame LAST FLIGHT: the
/// one at the foot no further than to the crystal under the tower's ground.
const TOP_BAR_ROWS: i32 = 72;
const FOOT_BAR_ROWS: i32 = 96;
/// What stands in the bar at the top, from the left: a red light, as on
/// anything that records, its size, and the words.
const LIGHT_AT: i32 = 32;
const LIGHT_SIZE: i32 = 20;
const WORDS_AT: i32 = 68;
/// The line at the foot of that bar that shows how much has been seen: its
/// rows, and its colour for what is still to come.
const PROGRESS_ROWS: i32 = 4;
const TO_COME: Pixel = mix(NIGHT, CREAM, 72);
/// Words that blink are shown for the first part of every such stretch of
/// ticks.
const BLINK_TICKS: u64 = 48;
const BLINK_SHOWN_TICKS: u64 = 32;

/// The news an event brings, if it is news.
pub fn banner_for(event: &Event) -> Option<Banner> {
    match *event {
        Event::ExtraLife { .. } => {
            Some(Banner::new("EXTRA JOUST MARK", LIFE_NEWS_TICKS))
        }
        Event::Ring { order, .. } => Some(Banner::credit(
            TEAM_OF_1982[order as usize - 1],
            RING_NEWS_TICKS,
        )),
        Event::GoldRingOpen { .. } => Some(Banner::new(
            "6/6 · DOC'S GOLD RING IS AT THE MOON",
            ROUND_NEWS_TICKS,
        )),
        Event::GoldRing => Some(Banner::gold(DOC, RING_NEWS_TICKS)),
        Event::RoundClear { round, clean, .. } => {
            let unbeaten = if clean { " · NO LOSSES" } else { "" };
            Some(Banner::new(
                format!("ROUND {round} CLEAR{unbeaten}"),
                ROUND_NEWS_TICKS,
            ))
        }
        _ => None,
    }
}

/// The news of a second chance taken.
pub fn second_chance() -> Banner {
    Banner::new("YOUR WINGS · SECOND CHANCE", ROUND_NEWS_TICKS)
}

/// Draws what the moment of a run calls for: how the round begins, or that the
/// rider is on the way back. Each line has its row, from the middle of the
/// playfield.
pub fn draw_for_run(frame: &mut Surface, playfield: Rect, state: &State) {
    let (centre, middle) = playfield.middle();
    if !state.climb.go {
        draw_dusk(frame, playfield, middle - 50);
        frame.write(
            &format!("ROUND {}", state.climb.round),
            (centre, middle - 146),
            TITLE.centred(CREAM),
        );
        draw_ruled(frame, "FIND 6 RINGS", centre, middle - 32, CYAN);
        frame.write(
            "THEN DOC'S GOLD RING AT THE MOON",
            (centre, middle + 6),
            LINE.centred(GOLD),
        );
    } else if state.shell == Shell::Play && !state.player.active() {
        frame.write("READY", (centre, middle - 40), CALL.centred(CREAM));
    }
}

/// What the words around LAST FLIGHT depend on.
pub struct LastFlightNotes {
    /// How far through the replay is, 0 to 1.
    pub progress: f32,
    /// The wings can be taken back now.
    pub open: bool,
    /// Ticks on the cabinet's clock, for what blinks.
    pub age: u64,
    /// Keys are in use: say which one skips.
    pub keys: bool,
}

/// Puts LAST FLIGHT between two bars, which say what it is, how much of it has
/// been seen, and what a flap will do.
pub fn draw_for_last_flight(
    frame: &mut Surface,
    layout: &Layout,
    notes: &LastFlightNotes,
) {
    let (whole, playfield) = (frame.bounds(), layout.playfield);
    let top = Rect { h: playfield.y + TOP_BAR_ROWS, ..whole };
    let sill = playfield.bottom() - FOOT_BAR_ROWS + layout.room_below();
    frame.fill(top, BLACK);
    frame.fill(Rect { y: sill, h: whole.h - sill, ..whole }, BLACK);

    let level = playfield.y + (TOP_BAR_ROWS - PROGRESS_ROWS) / 2;
    let blinking = blinks(notes.age);
    if blinking {
        let radius = LIGHT_SIZE / 2;
        frame.fill_rounded(
            Rect::new(LIGHT_AT, level - radius, LIGHT_SIZE, LIGHT_SIZE),
            radius,
            LAVA,
            BLACK,
        );
    }
    frame.write(
        "LAST FLIGHT",
        (WORDS_AT, level - NAME.height() / 2),
        NAME.left(CREAM),
    );
    let all = Rect { y: top.h - PROGRESS_ROWS, h: PROGRESS_ROWS, ..whole };
    let seen = (notes.progress * whole.w as f32) as i32;
    frame.fill(all, TO_COME);
    frame.fill(Rect { w: seen, ..all }, GOLD);

    let (centre, _) = whole.middle();
    if notes.open && blinking {
        let call = "FLAP TO TAKE OVER";
        frame.write(call, (centre, sill + 14), NAME.centred(CREAM));
    }
    let skip = if notes.keys { "ESC SKIPS" } else { "PAUSE SKIPS" };
    frame.write(skip, (centre, sill + 62), LINE.centred(QUIET));
}

/// Draws the words of the demonstration over the foot of the playfield: a
/// `tip`, and the `call` to play, which blinks by the cabinet's clock.
pub fn draw_for_demo(
    frame: &mut Surface,
    playfield: Rect,
    tip: &str,
    call: &str,
    age: u64,
) {
    let (centre, _) = playfield.middle();
    let foot = playfield.bottom();
    draw_dusk(frame, playfield, foot - 210);
    frame.write(tip, (centre, foot - 254), LINE.centred(CREAM));
    if blinks(age) {
        frame.write(call, (centre, foot - 208), CALL.centred(CREAM));
    }
}

/// Whether words fit across a playfield as a line of small print: whoever
/// writes a tip makes sure they do.
#[cfg(test)]
pub(super) fn fit_a_line(words: &str) -> bool {
    LINE.width(words) <= crate::host::FRAME_WIDTH as i32 - 48
}

/// Whether words that blink are to be seen now.
fn blinks(age: u64) -> bool {
    age % BLINK_TICKS < BLINK_SHOWN_TICKS
}

/// Dusk behind words, darkest at row `level`, so that they read over any
/// scenery.
fn draw_dusk(frame: &mut Surface, playfield: Rect, level: i32) {
    let area = Rect { y: level - DUSK_ROWS, h: 2 * DUSK_ROWS, ..playfield };
    dusk::draw_behind_words(frame, area, 255);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::state::Class;

    #[test]
    fn a_round_cleared_without_a_loss_says_so() {
        let news = |clean| {
            banner_for(&Event::RoundClear { round: 3, blasted: 4, clean })
                .map(|banner| banner.words().to_string())
        };
        assert_eq!(news(false).as_deref(), Some("ROUND 3 CLEAR"));
        assert_eq!(news(true).as_deref(), Some("ROUND 3 CLEAR · NO LOSSES"));
        assert!(
            banner_for(&Event::JoustWin {
                rival: 1,
                class: Class::Hunter,
                x: 0,
                y: 0
            })
            .is_none()
        );
    }

    #[test]
    fn all_the_news_there_is_leaves_room_for_the_stripes() {
        let cleared = Event::RoundClear { round: 88, blasted: 4, clean: true };
        let news = [
            Event::ExtraLife { lives: 4 },
            Event::GoldRingOpen { round: 88 },
            Event::GoldRing,
            cleared,
        ];
        let banners = news
            .iter()
            .filter_map(banner_for)
            .chain((1..=6).filter_map(|order| {
                banner_for(&Event::Ring { order, count: 6 })
            }))
            .chain([second_chance()]);
        assert_eq!(
            banners
                .inspect(|banner| assert!(
                    !banner.outgrown(768),
                    "{:?}",
                    banner.words()
                ))
                .count(),
            11
        );
    }

    #[test]
    fn the_words_fit_a_playfield_of_any_height() {
        let notes =
            LastFlightNotes { progress: 0.4, open: true, age: 3, keys: true };
        for rows in [60, 400, 1152] {
            let mut frame = Surface::new(768, rows as usize);
            let playfield = Rect::new(0, 0, 768, rows);
            draw_for_run(&mut frame, playfield, &State::new(7));
            draw_for_demo(
                &mut frame,
                playfield,
                "FIND THE SIX RINGS",
                "TAP TO PLAY",
                0,
            );
        }
        for (across, down) in [(390.0, 844.0), (393.0, 659.0), (844.0, 390.0)] {
            let layout = Layout::fit(across, down, true);
            draw_for_last_flight(
                &mut Surface::new(768, layout.height),
                &layout,
                &notes,
            );
        }
    }

    #[test]
    fn last_flight_shows_the_ground_and_clears_the_wings() {
        let notes =
            LastFlightNotes { progress: 0.4, open: true, age: 0, keys: false };
        for (across, down) in [(390.0, 844.0), (390.0, 787.0), (393.0, 659.0)] {
            let layout = Layout::fit(across, down, true);
            let mut frame = Surface::new(768, layout.height);
            draw_for_last_flight(&mut frame, &layout, &notes);
            let ground =
                (layout.playfield.y + 1008 + layout.room_below()) as usize;
            assert!(
                frame.row(ground + 12).iter().all(|pixel| *pixel == 0),
                "{down}: nothing covers the ground"
            );
            let words = |row: &&[Pixel]| {
                row.iter().any(|pixel| *pixel != 0 && *pixel != BLACK)
            };
            let written = frame.rows().skip(ground).filter(words).count();
            assert!(written > 30, "{down}: it says what a flap will do");
            let (across, down) = layout.both_centre();
            let beside_both = frame
                .rows()
                .skip(down as usize - 40)
                .map(|row| row[across as usize]);
            assert!(
                beside_both.into_iter().all(|pixel| pixel == BLACK),
                "and leaves the controls their place"
            );
        }
    }
}
