//! The darkroom: the photograph of a run is exposed in it before the player's
//! eyes, and then enlarged for them to keep.
use super::cards::Ending;
use super::run::{Run, Standing};
use crate::flight::{Mark, Profile};
use crate::gfx::colour::BLACK;
use crate::gfx::{Rect, Stamp, Surface, ease};
use crate::host::{FRAME_WIDTH, Request};
use crate::photo::{Caption, Photograph, Scene, mount};
use crate::sim::rules::TICKS_PER_SECOND;
use crate::ui::climb::{clock_time, plural};
use crate::ui::theme::Theme;
use crate::ui::title;
use crate::view::world::World;

/// The light of a flight takes this many ticks to climb, and one more for every
/// second flown, up to a point.
const SHORTEST_CLIMB_TICKS: usize = 150;
const LONGEST_CLIMB_TICKS: usize = 420;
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

pub struct Darkroom {
    flight: Profile,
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
        let day = run.tower.day(today);
        Darkroom {
            flight: run.profile.clone(),
            caption: caption(run, ending, day),
            name: format!("struthio-{day}-{}.png", run.state.score),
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
    pub fn exposed(&self) -> bool {
        self.ready() && self.lit >= self.flight.ticks()
    }

    /// There is nothing left to do: the flight is on the film, and a print to
    /// keep is made if one is wanted.
    pub fn developed(&self, to_keep: bool) -> bool {
        self.exposed() && (self.enlarged || !to_keep)
    }

    /// Sets up the camera for a print that fits a frame of `rows`, unless there
    /// is one, with as much on its film as there was.
    pub fn set_up(&mut self, world: &World, rows: i32) {
        let area = print_area(rows);
        let fits = |photograph: &Photograph| {
            photograph.print().width() == area.w as usize
        };
        if self.dark && !self.photograph.as_ref().is_some_and(fits) {
            let cover = mount(area.w as usize, area.h as usize);
            self.photograph = Some(self.photographed(world, cover, self.lit));
        }
    }

    /// A tick passes with the shutter open, or if the player will not wait all
    /// of them do. Answers where the rings are that came into the picture: how
    /// far across it, and how high in the tower, 0 to 1.
    pub fn expose(&mut self, hurried: bool) -> Vec<[f32; 2]> {
        let Some(photograph) = &mut self.photograph else { return Vec::new() };
        self.open = if hurried { LONGEST_CLIMB_TICKS } else { self.open + 1 };
        self.lit = on_film(self.flight.ticks(), self.open);
        photograph.expose(&self.flight, self.lit)
    }

    /// Makes a print for the host to keep, large enough for a phone or a wall.
    pub fn enlarge(&mut self, world: &World) -> Request {
        self.enlarged = true;
        let rows =
            (KEPT_WIDTH * title::BOX_FOOT as usize).div_ceil(FRAME_WIDTH);
        let cover = mount(KEPT_WIDTH, rows);
        let whole = self.photographed(world, cover, self.flight.ticks());
        Request::Picture {
            name: self.name.clone(),
            picture: whole.into_print(),
        }
    }

    /// A photograph in this `cover` with so many ticks of the flight on its
    /// film.
    fn photographed(
        &self,
        world: &World,
        cover: Surface,
        lit: usize,
    ) -> Photograph {
        let scene = Scene {
            islands: world.islands(),
            moon: &world.moon(),
            theme: &self.theme,
        };
        let ticks = self.flight.ticks();
        let mut photograph =
            Photograph::of(ticks, &scene, cover, &self.caption);
        photograph.expose(&self.flight, lit);
        photograph
    }

    /// Draws the print on a dark frame, and over it the lamp, if it is still
    /// drawing.
    pub fn draw(&mut self, frame: &mut Surface) {
        self.dark = true;
        frame.fill(frame.bounds(), BLACK);
        let Some(photograph) = &self.photograph else { return };
        let left =
            (frame.width() as i32 - photograph.print().width() as i32) / 2;
        frame.stamp(photograph.print(), (left, 0), Stamp::REPLACE);
        if let Some((light, (x, y))) = photograph.lamp()
            && !self.exposed()
        {
            frame.stamp_centred(light, (left + x, y), Stamp::LIGHT);
        }
    }
}

/// How many of a flight's `ticks` are on the film when the shutter has been open
/// for so many: in the end all of them, and a run that was left waiting for days
/// has more than an `f32` can count.
fn on_film(ticks: usize, open: usize) -> usize {
    let climb = (SHORTEST_CLIMB_TICKS + ticks / TICKS_PER_SECOND as usize)
        .min(LONGEST_CLIMB_TICKS);
    let share = ease(0.0, climb as f32, open as f32);
    (f64::from(share) * ticks as f64) as usize
}

/// What the print of a run says of it. Its time is that of the exposure, and
/// its rings are those in the picture.
fn caption(run: &Run, ending: Ending, day: &str) -> Caption {
    let flight = &run.profile;
    let rings = flight.count(Mark::Ring) + flight.count(Mark::Gold);
    let honours = [
        (ending == Ending::NewHighScore).then_some("NEW HIGH SCORE"),
        (run.standing == Standing::Practice).then_some("SECOND CHANCE"),
        run.tower.is_daily().then_some("DAILY TOWER"),
    ];
    let honours: Vec<&str> = honours.into_iter().flatten().collect();
    Caption {
        score: run.state.score,
        facts: format!(
            "ROUND {} · {} · {}",
            run.state.climb.round,
            plural(rings, "RING"),
            clock_time(flight.ticks())
        ),
        honour: honours.join(" · "),
        date: day
            .get(2..)
            .map(|short| format!("'{}", short.replace('-', " ")))
            .unwrap_or_default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::seeds::Tower;
    use crate::sim::Input;

    #[test]
    fn a_flight_is_on_the_film_in_the_end_however_long_it_was() {
        const DAY: usize = 24 * 60 * 60 * TICKS_PER_SECOND as usize;
        for ticks in [0, 1, 3600, DAY, 7 * DAY + 1, 365 * DAY + 1] {
            assert_eq!(on_film(ticks, LONGEST_CLIMB_TICKS), ticks);
        }
    }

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
        let christmas = Tower::Daily("2026-12-25".into());
        let mut run = Run::new(7, christmas, None);
        (0..75 * TICKS_PER_SECOND as usize)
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
