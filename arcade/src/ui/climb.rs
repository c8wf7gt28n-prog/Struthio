//! The climb: the profile of a run drawn as a line of light between the floor
//! of the tower and the moon, with a mark wherever a ring was taken or the bird
//! fell. A row under it counts the marks and so says what they are.
use super::card::{LINE, LINE_HEIGHT, WIDEST};
use super::palette::{
    CREAM, CYAN, GOLD, GOLD_PALE, INK, LAVA, NIGHT, QUIET, STARLIGHT,
};
use super::signs::{SMALL_RING, cross, hoop};
use super::theme::Theme;
use crate::flight::{Mark, Marked, Profile};
use crate::gfx::colour::{CLEAR, mix, scaled};
use crate::gfx::plane::{distance_to_line, from_to, length_of};
use crate::gfx::{Pixel, Point, Rect, Stamp, Surface, Typeface};
use crate::sim::rules::TICKS_PER_SECOND;

static SMALL: Typeface = Typeface::light(18);

/// The size of the chart.
const WIDTH: i32 = 594;
const ROWS: i32 = 180;
/// The chart is this far below the top of its area; the counts are this far
/// below the chart.
const HEAD_ROWS: i32 = 32;
const COUNTS_GAP: i32 = 24;
/// The rows of the frame it takes in all.
pub const HEIGHT: i32 = HEAD_ROWS + ROWS + COUNTS_GAP + LINE_HEIGHT;
/// Columns between two counts, and between a mark and its count.
const COUNT_GAP: i32 = 40;
const MARK_GAP: i32 = 12;
/// The lines of the moon's height and of the floor's, how thick they are, the
/// dashes of the moon's and the gaps between them, and how far from the chart
/// their names are.
const LINES: [Pixel; 2] = [mix(NIGHT, CREAM, 90), mix(NIGHT, CREAM, 130)];
const LINE_THICK: i32 = 2;
const DASH: i32 = 5;
const DASHES_APART: usize = 12;
const NAME_GAP: i32 = 12;
/// Half the thickness of the climb's line, and how many columns of it are a
/// bright tip while it is being drawn.
const CLIMB_HALF: f32 = 1.5;
const TIP: usize = 18;
/// How strong the light under the line is right below it, of 255, where that is
/// as high as the moon. At the floor there is none left.
const WASH: i32 = 96;
/// How far the arms of a fall's cross reach.
const CROSS: f32 = 8.0;

/// The marks of the chart.
pub struct ClimbChart {
    ring: Surface,
    gold: Surface,
    fall: Surface,
}

impl Default for ClimbChart {
    fn default() -> ClimbChart {
        let ring = |ink: Pixel| {
            hoop(SMALL_RING, [mix(ink, STARLIGHT, 170), ink, mix(ink, INK, 70)])
        };
        let fall = cross(CROSS, LAVA);
        ClimbChart { ring: ring(CYAN), gold: ring(GOLD), fall }
    }
}

impl ClimbChart {
    /// Draws a profile at the top of `area` in the colours of `theme`, the
    /// first `shown` of it, from 0 to 1.
    pub fn draw(
        &self,
        frame: &mut Surface,
        area: Rect,
        profile: &Profile,
        theme: &Theme,
        shown: f32,
    ) {
        // The chart ends where the plates of a card do, and the names of its
        // two heights begin where they do.
        let middle = area.x + area.w / 2;
        let (left, top) = (middle + WIDEST / 2 - WIDTH, area.y + HEAD_ROWS);
        let chart = Rect::new(left, top, WIDTH, ROWS);
        frame.write("YOUR CLIMB", (chart.x, area.y), SMALL.left(QUIET));
        let time = clock_time(profile.ticks());
        frame.write(&time, (chart.right(), area.y), SMALL.right(QUIET));
        draw_heights(frame, chart);
        draw_line(frame, chart, profile, theme, shown);
        for Marked { moment, height, mark } in
            profile.marks().take_while(|marked| marked.moment <= shown)
        {
            let x = chart.x + (moment * chart.w as f32) as i32;
            let y = level_of(chart, height).round() as i32;
            frame.stamp_centred(self.picture(mark), (x, y), Stamp::OVER);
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

    /// How many of each mark there are, with the mark itself before the words:
    /// a row around `middle`, its top at `top`.
    fn draw_counts(
        &self,
        frame: &mut Surface,
        (middle, top): (i32, i32),
        profile: &Profile,
    ) {
        let counts =
            [(Mark::Ring, "RING"), (Mark::Gold, "ROUND"), (Mark::Fall, "FALL")]
                .map(|(mark, name)| {
                    (self.picture(mark), plural(profile.count(mark), name))
                });
        let wide = |(picture, words): &(&Surface, String)| {
            picture.width() as i32 + MARK_GAP + LINE.width(words)
        };
        let mut left =
            middle - (counts.iter().map(wide).sum::<i32>() + 2 * COUNT_GAP) / 2;
        for count in &counts {
            let (picture, words) = count;
            frame.stamp(picture, (left, top), Stamp::OVER);
            left += wide(count);
            frame.write(words, (left, top), LINE.right(CREAM));
            left += COUNT_GAP;
        }
    }
}

/// The heights that everything is measured against, with their names: the
/// moon's, in dashes, and the floor's.
fn draw_heights(frame: &mut Surface, chart: Rect) {
    for x in (chart.x..chart.right()).step_by(DASHES_APART) {
        frame.fill(Rect::new(x, chart.y, DASH, LINE_THICK), LINES[0]);
    }
    let floor = Rect::new(chart.x, chart.bottom(), chart.w, LINE_THICK);
    frame.fill(floor, LINES[1]);
    for (name, level) in [("MOON", chart.y), ("FLOOR", chart.bottom())] {
        let at = (chart.x - NAME_GAP, level - SMALL.height() / 2 + 1);
        frame.write(name, at, SMALL.right(QUIET));
    }
}

/// The line itself, brightest where it is now, and the light that falls from it
/// to the floor.
fn draw_line(
    frame: &mut Surface,
    chart: Rect,
    profile: &Profile,
    theme: &Theme,
    shown: f32,
) {
    let [palest, pale, deep, _] = theme.feathers;
    let whole: Vec<Point> = (chart.x..)
        .zip(levels(chart, profile))
        .map(|(x, level)| [x as f32 + 0.5, level])
        .collect();
    let line = &whole[..(shown * whole.len() as f32) as usize];
    for (column, [_, level]) in line.iter().enumerate() {
        let (x, top) = (chart.x + column as i32, *level as i32);
        let below = Rect::new(x, top, 1, chart.bottom() - top);
        let wash = WASH * below.h / chart.h;
        frame.shade(below, scaled(deep, wash as u32), CLEAR);

        // Only the line between its nearest neighbours comes near a column.
        let near = neighbours(line, column);
        let outside = |at: Point| {
            near.windows(2)
                .map(|ends| distance_to_line(at, [ends[0], ends[1]]))
                .fold(length_of(from_to(line[column], at)), f32::min)
                - CLIMB_HALF
        };
        let tip = line.len() < whole.len() && line.len() - column < TIP;
        let ink = if tip {
            mix(palest, GOLD_PALE, 128)
        } else {
            mix(pale, palest, 90)
        };
        let within = Rect { x, w: 1, ..Rect::around(near, CLIMB_HALF) };
        frame.brush(within, outside, |_| ink);
    }
}

/// The row of the frame at which the line is in every column of the chart. Each
/// leans on its neighbours, so that the beat of the wings does not fray it.
fn levels(chart: Rect, profile: &Profile) -> Vec<f32> {
    let share = |column: i32| column as f32 / chart.w as f32;
    let level = |column: i32| {
        let (lowest, highest) = profile.reach(share(column)..share(column + 1));
        level_of(chart, (lowest + highest) / 2.0)
    };
    let levels: Vec<f32> = (0..chart.w).map(level).collect();
    let evened = |column: usize| {
        let near = neighbours(&levels, column);
        near.iter().sum::<f32>() / near.len() as f32
    };
    (0..levels.len()).map(evened).collect()
}

/// A column, and up to two more on each side of it.
fn neighbours<T>(columns: &[T], column: usize) -> &[T] {
    &columns[column.saturating_sub(2)..(column + 3).min(columns.len())]
}

/// The row of the frame at which a height is drawn, 0 on the floor and 1 at the
/// moon.
fn level_of(chart: Rect, height: f32) -> f32 {
    chart.y as f32 + (1.0 - height) * chart.h as f32
}

/// So many of a thing.
pub fn plural(count: usize, name: &str) -> String {
    format!("{count} {name}{}", if count == 1 { "" } else { "S" })
}

/// Ticks as minutes and seconds.
pub fn clock_time(ticks: usize) -> String {
    let seconds = ticks / TICKS_PER_SECOND as usize;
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
        let (mut state, mut pilot, mut profile) =
            (State::new(3), Pilot::new(Skill::Keen, 3), Profile::default());
        for _ in 0..ticks {
            let input = pilot.fly(&state);
            let events = step(&mut state, &input);
            profile.note(&state, &events);
        }
        profile
    }

    fn drawn(profile: &Profile, shown: f32) -> Surface {
        let mut frame = Surface::filled(768, 400, BLACK);
        ClimbChart::default().draw(
            &mut frame,
            AREA,
            profile,
            &Theme::of(Plumage::Azure),
            shown,
        );
        frame
    }

    #[test]
    fn the_climb_stays_in_its_area_and_unfolds_from_the_left() {
        let profile = flown(4000);
        let (begun, whole) = (drawn(&profile, 0.3), drawn(&profile, 1.0));
        assert_ne!(begun, whole);
        for frame in [&begun, &whole] {
            let painted =
                |row: usize| frame.row(row).iter().any(|pixel| *pixel != BLACK);
            assert!(
                (0..400)
                    .filter(|row| painted(*row))
                    .all(|row| (38..40 + HEIGHT as usize + 2).contains(&row))
            );
        }
        let differs =
            |x: usize| (0..400).any(|y| begun.at(x, y) != whole.at(x, y));
        let first =
            (0..768).find(|x| differs(*x)).expect("they differ somewhere");
        assert!(
            first >= 138 + 594 * 3 / 10 - 40,
            "what was drawn already stays: column {first}"
        );
    }

    #[test]
    fn a_climb_of_any_length_can_be_drawn() {
        for ticks in [0, 1, 7, 90] {
            drawn(&flown(ticks), 1.0);
        }
    }

    #[test]
    fn time_and_counts_read_as_people_say_them() {
        assert_eq!(
            [0, 59 * 60, 372 * 60].map(clock_time),
            ["0:00", "0:59", "6:12"]
        );
        assert_eq!(
            (plural(1, "FALL"), plural(24, "RING")),
            ("1 FALL".into(), "24 RINGS".into())
        );
    }
}
