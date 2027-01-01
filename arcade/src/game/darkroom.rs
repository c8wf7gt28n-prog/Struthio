//! The darkroom: the photograph of a run is exposed in it before the player's
//! eyes, and then enlarged for them to keep.
use super::run::{Run, Standing, Tower};
use super::screen::Ending;
use crate::flight::{Mark, Profile};
use crate::gfx::colour::BLACK;
use crate::gfx::{Rect, Stamp, Surface};
use crate::host::FRAME_WIDTH;
use crate::photo::{Caption, Photograph, Scene, mount};
use crate::ui::theme::Theme;
use crate::ui::title;
use crate::view::world::World;

/// The light of a flight takes this many ticks to climb, and one more for every
/// second flown, up to a point.
const SHORTEST_CLIMB_TICKS: usize = 150;
const LONGEST_CLIMB_TICKS: usize = 420;
const TICKS_PER_SECOND: usize = 60;
/// Rows of the frame kept clear beneath the print, for its words and the
/// choices.
const ROWS_BENEATH: i32 = 150;
/// The print to keep is this wide.
const KEPT_WIDTH: usize = 1080;

/// Where the print is on a frame of `rows`: as large as the frame allows, in
/// the shape of the box.
pub fn print_area(rows: i32) -> Rect {
    let width = (rows - ROWS_BENEATH) * FRAME_WIDTH as i32 / title::BOX_FOOT;
    let width = width.clamp(1, FRAME_WIDTH as i32);
    Rect::new(
        (FRAME_WIDTH as i32 - width) / 2,
        0,
        width,
        width * title::BOX_FOOT / FRAME_WIDTH as i32,
    )
}

/// What a photograph is taken of.
pub struct Subject<'a> {
    pub flight: &'a Profile,
    pub world: &'a World,
}

pub struct Darkroom {
    caption: Caption,
    /// What the picture is called when it is kept.
    name: String,
    theme: Theme,
    photograph: Option<Photograph>,
    /// The frame has been seen dark, so the camera may be set up, which takes a
    /// moment.
    dark: bool,
    /// For how many ticks the shutter has been open, and how many of the
    /// flight's are on the film.
    open: usize,
    lit: usize,
    enlarged: bool,
}

impl Darkroom {
    /// Loads the camera for a run that ended today.
    pub fn of(
        run: &Run,
        ending: Ending,
        today: &str,
        theme: Theme,
    ) -> Darkroom {
        Darkroom {
            caption: caption(run, ending, today),
            name: format!("struthio-{today}-{}.png", run.state.score),
            theme,
            photograph: None,
            dark: false,
            open: 0,
            lit: 0,
            enlarged: false,
        }
    }

    /// The camera is set up, and there is something to be seen.
    pub fn ready(&self) -> bool {
        self.photograph.is_some()
    }

    /// The whole flight is on the film.
    pub fn exposed(&self, flight: &Profile) -> bool {
        self.ready() && self.lit >= flight.ticks()
    }

    /// There is nothing left to do: the flight is on the film, and a print to
    /// keep is made if one is wanted.
    pub fn developed(&self, flight: &Profile, to_keep: bool) -> bool {
        self.exposed(flight) && (self.enlarged || !to_keep)
    }

    /// Sets up the camera for a print that fits a frame of `rows`, unless there
    /// is one, with as much on its film as there was.
    pub fn set_up(&mut self, subject: &Subject, rows: i32) {
        let area = print_area(rows);
        let fits = |photograph: &Photograph| {
            photograph.print().width() == area.w as usize
        };
        if self.dark && !self.photograph.as_ref().is_some_and(fits) {
            let cover = mount(area.w as usize, area.h as usize);
            self.photograph = Some(self.photographed(subject, cover, self.lit));
        }
    }

    /// A tick passes with the shutter open, or if the player will not wait all
    /// of them do. Answers where the rings are that came into the picture: how
    /// far across it, and how high in the tower, 0 to 1.
    pub fn expose(&mut self, flight: &Profile, hurried: bool) -> Vec<[f32; 2]> {
        let Some(photograph) = &mut self.photograph else { return Vec::new() };
        let climb = (SHORTEST_CLIMB_TICKS + flight.ticks() / TICKS_PER_SECOND)
            .min(LONGEST_CLIMB_TICKS);
        self.open = if hurried { climb } else { self.open + 1 };
        let share = (self.open as f32 / climb as f32).min(1.0);
        self.lit = (share * share * (3.0 - 2.0 * share) * flight.ticks() as f32)
            as usize;
        photograph.expose(flight, self.lit)
    }

    /// Makes a print to keep, large enough for a phone or a wall. Answers what
    /// it is called, and the print.
    pub fn enlarge(&mut self, subject: &Subject) -> (String, Surface) {
        self.enlarged = true;
        let cover = mount(
            KEPT_WIDTH,
            (KEPT_WIDTH * title::BOX_FOOT as usize).div_ceil(FRAME_WIDTH),
        );
        (
            self.name.clone(),
            self.photographed(subject, cover, subject.flight.ticks())
                .into_print(),
        )
    }

    fn photographed(
        &self,
        subject: &Subject,
        cover: Surface,
        lit: usize,
    ) -> Photograph {
        let scene = Scene {
            islands: subject.world.islands(),
            moon: &subject.world.moon(),
            theme: &self.theme,
        };
        let mut photograph = Photograph::of(
            subject.flight.ticks(),
            &scene,
            cover,
            &self.caption,
        );
        photograph.expose(subject.flight, lit);
        photograph
    }

    /// Draws the print on a dark frame, and over it the lamp, if it is still
    /// drawing.
    pub fn draw(&mut self, frame: &mut Surface, flight: &Profile) {
        self.dark = true;
        frame.fill(Rect::of(frame), BLACK);
        let Some(photograph) = &self.photograph else { return };
        let left =
            (frame.width() as i32 - photograph.print().width() as i32) / 2;
        frame.stamp(photograph.print(), left, 0, Stamp::REPLACE);
        if let (Some((light, [x, y])), false) =
            (photograph.lamp(), self.exposed(flight))
        {
            let reach = light.width() as i32 / 2;
            frame.stamp(light, left + x - reach, y - reach, Stamp::LIGHT);
        }
    }
}

/// What the print of a run says of it. Its time is that of the exposure, and
/// its rings are those in the picture.
fn caption(run: &Run, ending: Ending, today: &str) -> Caption {
    let (flight, seconds) =
        (&run.profile, run.profile.ticks() / TICKS_PER_SECOND);
    let rings = match flight.count(Mark::Ring) + flight.count(Mark::Gold) {
        1 => "1 RING".to_string(),
        rings => format!("{rings} RINGS"),
    };
    let honours = [
        (ending == Ending::NewHighScore, "NEW HIGH SCORE"),
        (run.standing == Standing::Practice, "SECOND CHANCE"),
        (run.tower == Tower::Daily, "DAILY TOWER"),
    ];
    let honours: Vec<&str> = honours
        .into_iter()
        .filter(|(due, _)| *due)
        .map(|(_, honour)| honour)
        .collect();
    Caption {
        score: run.state.score,
        facts: format!(
            "ROUND {} · {rings} · {}:{:02}",
            run.state.climb.round,
            seconds / 60,
            seconds % 60
        ),
        honour: honours.join(" · "),
        date: today
            .get(2..)
            .map(|short| format!("'{}", short.replace('-', " ")))
            .unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sim::Input;

    #[test]
    fn the_print_is_as_large_as_leaves_room_for_the_choices() {
        assert_eq!(
            print_area(1662),
            Rect::new(0, 0, 768, title::BOX_FOOT),
            "on a tall phone, the whole width"
        );
        for rows in 1152..=1664 {
            let area = print_area(rows);
            assert!(
                area.w == 768 || rows - area.bottom() - ROWS_BENEATH < 4,
                "{rows}: {area:?}"
            );
            assert!(
                area.bottom() + ROWS_BENEATH <= rows
                    && (area.x - (768 - area.right())).abs() <= 1
            );
        }
    }

    #[test]
    fn the_caption_says_what_is_in_the_picture_and_what_to_be_proud_of() {
        let mut run = Run::new(7, Tower::Daily, None);
        (0..75 * TICKS_PER_SECOND)
            .for_each(|_| drop(run.fly(&Input::default())));
        let caption = caption(&run, Ending::NewHighScore, "2026-12-25");
        assert_eq!(caption.facts, "ROUND 1 · 0 RINGS · 1:15");
        assert_eq!(caption.honour, "NEW HIGH SCORE · DAILY TOWER");
        assert_eq!(caption.date, "'26 12 25");
        assert_eq!(
            super::caption(&run, Ending::Plain, "").date,
            "",
            "a host that does not know the date"
        );
    }
}
