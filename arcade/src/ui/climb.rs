//! The climb: the profile of a run drawn as a line of light between the floor of the tower and the moon, with a
//! mark wherever a ring was taken or the bird fell. A row under it counts the marks and so says what they are.
use super::card::WIDEST;
use super::palette::{CREAM, CYAN, GOLD, GOLD_PALE, INK, LAVA, NIGHT, QUIET};
use super::theme::Theme;
use crate::flight::{Mark, Profile};
use crate::gfx::colour::{mix, scaled};
use crate::gfx::pixel_art::painted;
use crate::gfx::{Align, Pixel, Rect, Stamp, Surface, Typeface};

static SMALL: Typeface = Typeface::light(18);
static COUNTS: Typeface = Typeface::light(21);

/// Frame pixels to a pixel of the chart, and the chart's size in those.
const SCALE: i32 = 3;
const COLUMNS: i32 = 198;
const ROWS: i32 = 60;
/// The chart is this far below the top of its area; the counts are this far below the chart.
const HEAD_ROWS: i32 = 32;
const COUNTS_GAP: i32 = 24;
/// The rows of the frame it takes in all.
pub const HEIGHT: i32 = HEAD_ROWS + ROWS * SCALE + COUNTS_GAP + 21;
/// How strong the light under the line is right below it, of 255. At the floor there is none left.
const WASH: i32 = 96;
/// Columns between two counts, and between a mark and its count.
const COUNT_GAP: i32 = 40;
const MARK_GAP: i32 = 12;
/// The lines of the moon's height and of the floor's, and how far from the chart their names are.
const LINES: [Pixel; 2] = [mix(NIGHT, CREAM, 90), mix(NIGHT, CREAM, 130)];
const NAME_GAP: i32 = 12;
/// The rules count sixty ticks to the second.
const TICKS_PER_SECOND: usize = 60;

/// A ring and a cross, with a dark edge that keeps them apart from the line and from each other.
const RING: [&str; 7] = [" kkkkk ", "kkXXXkk", "kXkkkXk", "kXk kXk", "kXkkkXk", "kkXXXkk", " kkkkk "];
const CROSS: [&str; 7] = ["kkk kkk", "kXXkXXk", "kXXXXXk", " kXXXk ", "kXXXXXk", "kXXkXXk", "kkk kkk"];

pub struct Climb {
    ring: Surface,
    gold: Surface,
    fall: Surface,
}

impl Default for Climb {
    fn default() -> Climb {
        let mark = |art: &[&str], colour: Pixel| painted(art, SCALE, |ink| if ink == b'X' { colour } else { INK });
        Climb { ring: mark(&RING, CYAN), gold: mark(&RING, GOLD), fall: mark(&CROSS, LAVA) }
    }
}

impl Climb {
    /// Draws a profile at the top of `area` in the colours of `theme`, the first `shown` of it, from 0 to 1.
    pub fn draw(&self, frame: &mut Surface, area: Rect, profile: &Profile, theme: &Theme, shown: f32) {
        // The chart ends where the plates of a card do, and the names of its two heights begin where they do.
        let (middle, width) = (area.x + area.w / 2, COLUMNS * SCALE);
        let chart = Rect::new(middle + WIDEST / 2 - width, area.y + HEAD_ROWS, width, ROWS * SCALE);
        frame.write("YOUR CLIMB", chart.x, area.y, Align::Left, &SMALL, QUIET);
        frame.write(&clock_time(profile.ticks()), chart.right(), area.y, Align::Right, &SMALL, QUIET);
        // The heights that everything is measured against: the moon's, dotted, and the floor's.
        for column in (0..COLUMNS).step_by(4) {
            frame.fill(Rect::new(chart.x + column * SCALE, chart.y, SCALE, SCALE), LINES[0]);
        }
        frame.fill(Rect::new(chart.x, chart.bottom(), chart.w, SCALE), LINES[1]);
        for (name, level) in [("MOON", chart.y), ("FLOOR", chart.bottom())] {
            frame.write(name, chart.x - NAME_GAP, level - SMALL.height() / 2 + 1, Align::Right, &SMALL, QUIET);
        }
        draw_line(frame, chart, profile, theme, shown);
        for (moment, height, mark) in profile.marks().take_while(|(moment, ..)| *moment <= shown) {
            let picture = self.picture(mark);
            let (x, y) = (chart.x + (moment * chart.w as f32) as i32, level_of(chart, height));
            frame.stamp(picture, x - picture.width() as i32 / 2, y - picture.height() as i32 / 2, Stamp::OVER);
        }
        self.draw_counts(frame, (middle, chart.bottom() + COUNTS_GAP), profile);
    }

    fn picture(&self, mark: Mark) -> &Surface {
        match mark {
            Mark::Ring => &self.ring,
            Mark::Gold => &self.gold,
            Mark::Fall => &self.fall,
        }
    }

    /// How many of each mark there are, with the mark itself before the words: a row around `middle`, its top at `top`.
    fn draw_counts(&self, frame: &mut Surface, (middle, top): (i32, i32), profile: &Profile) {
        let counts = [(Mark::Ring, "RING"), (Mark::Gold, "ROUND"), (Mark::Fall, "FALL")]
            .map(|(mark, name)| (self.picture(mark), plural(profile.count(mark), name)));
        let wide = |(picture, words): &(&Surface, String)| picture.width() as i32 + MARK_GAP + COUNTS.width(words);
        let mut left = middle - (counts.iter().map(wide).sum::<i32>() + 2 * COUNT_GAP) / 2;
        for count in &counts {
            let (picture, words) = count;
            frame.stamp(picture, left, top, Stamp::OVER);
            frame.write(words, left + picture.width() as i32 + MARK_GAP, top, Align::Left, &COUNTS, CREAM);
            left += wide(count) + COUNT_GAP;
        }
    }
}

/// The line itself, brightest where it is now, and the light that falls from it to the floor.
fn draw_line(frame: &mut Surface, chart: Rect, profile: &Profile, theme: &Theme, shown: f32) {
    let [palest, pale, deep, _] = theme.feathers;
    let drawn = (shown.clamp(0.0, 1.0) * COLUMNS as f32) as i32;
    let mut before = None;
    for column in 0..drawn {
        let moments = column as f32 / COLUMNS as f32..(column + 1) as f32 / COLUMNS as f32;
        let (lowest, highest) = profile.reach(moments);
        let [mut foot, mut top] = [lowest, highest].map(|height| (level_of(chart, height) - chart.y) / SCALE);
        // The line never breaks: a column reaches to where the one before it ended.
        if let Some((last_top, last_foot)) = before.replace((top, foot)) {
            (top, foot) = (top.min(last_foot), foot.max(last_top));
        }
        let x = chart.x + column * SCALE;
        let under = Rect::new(x, chart.y + (foot + 1) * SCALE, SCALE, chart.bottom() - chart.y - (foot + 1) * SCALE);
        let wash = WASH * (ROWS - foot) / ROWS;
        frame.shade(under, scaled(deep, wash.max(0) as u32), scaled(deep, 0));
        let tip = drawn < COLUMNS && drawn - column < 6;
        let colour = if tip { mix(palest, GOLD_PALE, 128) } else { mix(pale, palest, 90) };
        frame.fill(Rect::new(x, chart.y + top * SCALE, SCALE, (foot - top + 1) * SCALE), colour);
    }
}

/// The row of the frame at which a height is drawn, on the grid of the chart's pixels.
fn level_of(chart: Rect, height: f32) -> i32 {
    chart.y + ((1.0 - height.clamp(0.0, 1.0)) * (ROWS - 1) as f32).round() as i32 * SCALE
}

fn plural(count: usize, name: &str) -> String {
    format!("{count} {name}{}", if count == 1 { "" } else { "S" })
}

/// Ticks as minutes and seconds.
fn clock_time(ticks: usize) -> String {
    let seconds = ticks / TICKS_PER_SECOND;
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;
    use crate::pilot::{Pilot, Skill};
    use crate::save::Plumage;
    use crate::sim::{State, step};

    const AREA: Rect = Rect::new(0, 40, 768, HEIGHT);

    fn flown(ticks: usize) -> Profile {
        let (mut state, mut pilot, mut profile) = (State::new(3), Pilot::new(Skill::Keen, 3), Profile::default());
        for _ in 0..ticks {
            let input = pilot.fly(&state);
            let events = step(&mut state, &input);
            profile.note(&state, &events);
        }
        profile
    }

    fn drawn(profile: &Profile, shown: f32) -> Surface {
        let mut frame = Surface::filled(768, 400, BLACK);
        Climb::default().draw(&mut frame, AREA, profile, &Theme::of(Plumage::Blue), shown);
        frame
    }

    #[test]
    fn the_climb_stays_in_its_area_and_unfolds_from_the_left() {
        let profile = flown(4000);
        let (begun, whole) = (drawn(&profile, 0.3), drawn(&profile, 1.0));
        assert_ne!(begun, whole);
        for frame in [&begun, &whole] {
            let painted = |row: usize| frame.row(row).iter().any(|pixel| *pixel != BLACK);
            assert!((0..400).filter(|row| painted(*row)).all(|row| (38..40 + HEIGHT as usize + 2).contains(&row)));
        }
        let differs = |x: usize| (0..400).any(|y| begun.at(x, y) != whole.at(x, y));
        let first = (0..768).find(|x| differs(*x)).expect("they differ somewhere");
        assert!(first >= 138 + 594 * 3 / 10 - 40, "what was drawn already stays: column {first}");
    }

    #[test]
    fn a_climb_of_any_length_can_be_drawn() {
        for ticks in [0, 1, 7, 90] {
            drawn(&flown(ticks), 1.0);
        }
    }

    #[test]
    fn time_and_counts_read_as_people_say_them() {
        assert_eq!([0, 59 * 60, 372 * 60].map(clock_time), ["0:00", "0:59", "6:12"]);
        assert_eq!((plural(1, "FALL"), plural(24, "RING")), ("1 FALL".into(), "24 RINGS".into()));
    }
}
