//! The climb: the profile of a run drawn as a line of light between the floor
//! of the tower and the moon, with a mark wherever a ring was taken or the bird
//! fell. A row under it counts the marks and so says what they are.
use super::card::WIDEST;

use super::palette::{
    CREAM, CYAN, GOLD, GOLD_PALE, INK, LAVA, NIGHT, QUIET, WHITE,
};

use super::signs::{cross, hoop};
use super::theme::Theme;
use crate::flight::{Mark, Profile};
use crate::gfx::colour::{mix, scaled};
use crate::gfx::plane::{direction, dot, length_of};
use crate::gfx::{Align, Pixel, Point, Rect, Stamp, Surface, Typeface};

static SMALL: Typeface = Typeface::light(18);
static COUNTS: Typeface = Typeface::light(21);

/// The size of the chart.
const WIDTH: i32 = 594;
const ROWS: i32 = 180;
/// The chart is this far below the top of its area; the counts are this far
/// below the chart.
const HEAD_ROWS: i32 = 32;
const COUNTS_GAP: i32 = 24;
/// The rows of the frame it takes in all.
pub const HEIGHT: i32 = HEAD_ROWS + ROWS + COUNTS_GAP + 21;
/// How strong the light under the line is right below it, of 255. At the floor
/// there is none left.
const WASH: i32 = 96;
/// Columns between two counts, and between a mark and its count.
const COUNT_GAP: i32 = 40;
const MARK_GAP: i32 = 12;
/// Half the thickness of the climb's line, and how long its bright tip is while
/// it is being drawn.
const LINE_HALF: f32 = 1.5;
const TIP: i32 = 18;
/// Each column of the line leans on so many to each side of it, so that the
/// beat of the wings does not fray it.
const EVENED: usize = 2;
/// The lines of the moon's height and of the floor's, how thick they are, the
/// dashes of the moon's and the gaps between them, and how far from the chart
/// their names are.
const LINES: [Pixel; 2] = [mix(NIGHT, CREAM, 90), mix(NIGHT, CREAM, 130)];
const LINE_ROWS: i32 = 2;
const DASH: i32 = 5;
const DASHES_APART: i32 = 12;
const NAME_GAP: i32 = 12;
/// The rules count sixty ticks to the second.
const TICKS_PER_SECOND: usize = 60;

/// From the middle of a ring's hoop to the middle of its band, half of that,
/// and the reach of a fall's cross.
const RING: [f32; 2] = [6.6, 1.9];
const CROSS: f32 = 8.0;

pub struct Climb {
    ring: Surface,
    gold: Surface,
    fall: Surface,
}

impl Default for Climb {
    fn default() -> Climb {
        let ring = |ink: Pixel| {
            hoop(
                RING[0],
                RING[1],
                [mix(ink, WHITE, 170), ink, mix(ink, INK, 70)],
            )
        };
        Climb { ring: ring(CYAN), gold: ring(GOLD), fall: cross(CROSS, LAVA) }
    }
}

impl Climb {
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
        let chart = Rect::new(
            middle + WIDEST / 2 - WIDTH,
            area.y + HEAD_ROWS,
            WIDTH,
            ROWS,
        );
        frame.write("YOUR CLIMB", chart.x, area.y, Align::Left, &SMALL, QUIET);
        frame.write(
            &clock_time(profile.ticks()),
            chart.right(),
            area.y,
            Align::Right,
            &SMALL,
            QUIET,
        );
        // The heights that everything is measured against: the moon's, in
        // dashes, and the floor's.
        for x in (chart.x..chart.right()).step_by(DASHES_APART as usize) {
            frame.fill(Rect::new(x, chart.y, DASH, LINE_ROWS), LINES[0]);
        }
        frame.fill(
            Rect::new(chart.x, chart.bottom(), chart.w, LINE_ROWS),
            LINES[1],
        );
        for (name, level) in [("MOON", chart.y), ("FLOOR", chart.bottom())] {
            frame.write(
                name,
                chart.x - NAME_GAP,
                level - SMALL.height() / 2 + 1,
                Align::Right,
                &SMALL,
                QUIET,
            );
        }
        draw_line(frame, chart, profile, theme, shown);
        for (moment, height, mark) in
            profile.marks().take_while(|(moment, ..)| *moment <= shown)
        {
            let picture = self.picture(mark);
            let (x, y) = (
                chart.x + (moment * chart.w as f32) as i32,
                level_of(chart, height).round() as i32,
            );
            frame.stamp(
                picture,
                x - picture.width() as i32 / 2,
                y - picture.height() as i32 / 2,
                Stamp::OVER,
            );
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
            picture.width() as i32 + MARK_GAP + COUNTS.width(words)
        };
        let mut left =
            middle - (counts.iter().map(wide).sum::<i32>() + 2 * COUNT_GAP) / 2;
        for count in &counts {
            let (picture, words) = count;
            frame.stamp(picture, left, top, Stamp::OVER);
            frame.write(
                words,
                left + picture.width() as i32 + MARK_GAP,
                top,
                Align::Left,
                &COUNTS,
                CREAM,
            );
            left += wide(count) + COUNT_GAP;
        }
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
    let levels = levels(chart, profile);
    let point =
        |column: usize| [chart.x as f32 + column as f32 + 0.5, levels[column]];
    let drawn = (shown.clamp(0.0, 1.0) * levels.len() as f32) as usize;
    for column in 0..drawn {
        // Only the line between its nearest neighbours comes near a column.
        let near = column.saturating_sub(2)..=(column + 2).min(drawn - 1);
        let (top, foot) = near
            .clone()
            .map(|near| levels[near])
            .fold((f32::MAX, f32::MIN), |(top, foot), level| {
                (top.min(level), foot.max(level))
            });
        let x = chart.x + column as i32;
        let floor = Rect::new(
            x,
            levels[column] as i32,
            1,
            chart.bottom() - levels[column] as i32,
        );
        let wash = WASH * floor.h / chart.h;
        frame.shade(floor, scaled(deep, wash.max(0) as u32), scaled(deep, 0));
        let from_the_line = |at: Point| {
            let ends = near
                .clone()
                .zip(near.clone().skip(1))
                .map(|(from, to)| [point(from), point(to)]);
            ends.map(|ends| away(at, ends)).fold(
                length_of([at[0] - point(column)[0], at[1] - point(column)[1]]),
                f32::min,
            )
        };
        let tip = drawn < levels.len() && drawn - column < TIP as usize;
        let ink = if tip {
            mix(palest, GOLD_PALE, 128)
        } else {
            mix(pale, palest, 90)
        };
        let room = Rect::new(x, top as i32 - 3, 1, (foot - top) as i32 + 7);
        frame.brush(room, |at| from_the_line(at) - LINE_HALF, |_| ink);
    }
}

/// How far a point is from the nearest one between two others.
fn away(at: Point, [from, to]: [Point; 2]) -> f32 {
    let (way, length) = direction(from, to);
    let off = [at[0] - from[0], at[1] - from[1]];
    let nearest = dot(off, way).clamp(0.0, length);
    length_of([off[0] - way[0] * nearest, off[1] - way[1] * nearest])
}

/// The row of the frame at which the line is in every column of the chart.
fn levels(chart: Rect, profile: &Profile) -> Vec<f32> {
    let wide = chart.w as usize;
    let level = |column: usize| {
        let (lowest, highest) = profile.reach(
            column as f32 / wide as f32..(column + 1) as f32 / wide as f32,
        );
        level_of(chart, (lowest + highest) / 2.0)
    };
    let levels: Vec<f32> = (0..wide).map(level).collect();
    let evened = |column: usize| {
        let near = &levels
            [column.saturating_sub(EVENED)..(column + EVENED + 1).min(wide)];
        near.iter().sum::<f32>() / near.len() as f32
    };
    (0..wide).map(evened).collect()
}

/// The row of the frame at which a height is drawn.
fn level_of(chart: Rect, height: f32) -> f32 {
    chart.y as f32 + (1.0 - height.clamp(0.0, 1.0)) * chart.h as f32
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
        Climb::default().draw(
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
