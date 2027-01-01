//! The films' illustrations. Each panel is a picture of its own in
//! `film.bin`, so none borrows colour from its neighbour, and only the two
//! the screen has in hand are decoded.
use super::Story;
use ::image::{
    imageops::{resize, FilterType},
    RgbaImage,
};
use macroquad::prelude::*;
use serde::{de::Error, Deserialize, Deserializer};
use std::cell::Cell;

/// A panel as it is kept and shown, in pixels.
pub const WIDTH: usize = 768;
pub const HEIGHT: usize = 438;
/// A film's cover in the Cinema.
const COVER: (u32, u32) = (240, 137);

/// One illustration, by its place on the sheet the films were painted on:
/// eight to a row, fourteen rows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Panel(usize);

const COLUMNS: usize = 8;
const CELLS: usize = COLUMNS * 14;
/// The size of a panel on that sheet, in which the shots name their panels.
/// The panels have since been enlarged; their names have not changed.
const SHEET: (usize, usize) = (384, 219);
/// A table of where each cell's picture begins, and the pictures after it.
const FILM: &[u8] = include_bytes!("../../assets/film.bin");

impl<'de> Deserialize<'de> for Panel {
    /// A shot names a panel by its rectangle on the sheet.
    fn deserialize<D: Deserializer<'de>>(rect: D) -> Result<Self, D::Error> {
        let [x, y, w, h] = <[usize; 4]>::deserialize(rect)?;
        let cell = y / SHEET.1 * COLUMNS + x / SHEET.0;
        let whole = (w, h) == SHEET && (x % SHEET.0, y % SHEET.1) == (0, 0);
        let panel = (whole && x < SHEET.0 * COLUMNS && cell < CELLS).then_some(Panel(cell));
        panel.ok_or_else(|| D::Error::custom("a film rectangle that is no panel of the sheet"))
    }
}
impl Panel {
    /// The picture as it is kept. A cell no shot shows keeps none.
    fn kept(self) -> &'static [u8] {
        &FILM[begins(self.0)..begins(self.0 + 1)]
    }
    fn decoded(self) -> RgbaImage {
        let picture = ::image::load_from_memory(self.kept());
        picture.expect("a film illustration").into_rgba8()
    }
    /// The panel's corner on the sheet, as the shots name it.
    #[cfg(test)]
    pub fn corner(self) -> (usize, usize) {
        (self.0 % COLUMNS * SHEET.0, self.0 / COLUMNS * SHEET.1)
    }
}
/// Where a cell's picture begins in the film. One entry past the last cell
/// tells where the film ends.
fn begins(cell: usize) -> usize {
    u32::from_le_bytes(FILM[4 * cell..][..4].try_into().unwrap()) as usize
}

/// The pictures the Cinema has in hand: a cover for each film, and two
/// plates for the film that is playing. The plate in front has the panel
/// that is on. The one behind has the panel it came on over, or else the
/// next to come, ready before its time.
pub struct Panels {
    covers: Vec<Texture2D>,
    plates: [Plate; 2],
    front: Cell<usize>,
    /// What was last shown, for the next shot to come on over.
    pub seen: Seen,
}
impl Panels {
    pub fn load(story: &Story) -> Self {
        let cover = |panel: Panel| {
            let small = resize(&panel.decoded(), COVER.0, COVER.1, FilterType::Lanczos3);
            Texture2D::from_rgba8(COVER.0 as u16, COVER.1 as u16, &small)
        };
        Self {
            covers: story
                .films()
                .iter()
                .map(|film| cover(film.cover()))
                .collect(),
            plates: [(); 2].map(|()| Plate::blank()),
            front: Cell::new(0),
            seen: Seen::default(),
        }
    }
    /// The cover of a film, by its place in the Cinema.
    pub fn cover(&self, film: usize) -> &Texture2D {
        &self.covers[film]
    }
    /// The picture of the panel that is on. If the plate in front has
    /// another, the one behind comes forward: with the panel ready on it, or
    /// to take it now.
    pub fn frame(&self, panel: Panel) -> &Texture2D {
        if self.plates[self.front.get()].holds.get() != Some(panel) {
            self.front.set(1 - self.front.get());
        }
        self.plates[self.front.get()].show(panel)
    }
    /// The picture of a panel other than the one that is on: the one it came
    /// on over, or the one to come next.
    pub fn behind(&self, panel: Panel) -> &Texture2D {
        let front = &self.plates[self.front.get()];
        if front.holds.get() == Some(panel) {
            return &front.picture;
        }
        self.plates[1 - self.front.get()].show(panel)
    }
}

/// A picture in hand, and the panel it is of.
struct Plate {
    picture: Texture2D,
    holds: Cell<Option<Panel>>,
}
impl Plate {
    fn blank() -> Self {
        let blank = vec![255; WIDTH * HEIGHT * 4];
        let picture = Texture2D::from_rgba8(WIDTH as u16, HEIGHT as u16, &blank);
        picture.set_filter(FilterMode::Linear);
        Self {
            picture,
            holds: Cell::new(None),
        }
    }
    /// The picture of a panel, decoded if the plate had another.
    fn show(&self, panel: Panel) -> &Texture2D {
        if self.holds.replace(Some(panel)) != Some(panel) {
            self.picture
                .update_from_bytes(WIDTH as u32, HEIGHT as u32, &panel.decoded());
        }
        &self.picture
    }
}

/// A picture as the screen showed it: the shot it was of, by its film's
/// place on the shelf and its own place in the film; the panel, and the part
/// of it in the frame; and how large the frame stood.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    pub shot: (usize, usize),
    pub panel: Panel,
    pub part: Rect,
    pub size: Vec2,
}

/// What the screen showed a frame ago, and the last it showed of the shot
/// before that one: what a shot comes on over.
#[derive(Default)]
pub struct Seen {
    last: Cell<Option<Shown>>,
    before: Cell<Option<Shown>>,
}
impl Seen {
    /// The last that was shown of the shot before this one. There is none
    /// unless the film ran on from that shot into this one.
    pub fn before(&self, shot: (usize, usize)) -> Option<Shown> {
        match self.last.get() {
            Some(last) if last.shot == shot => {}
            Some(last) if (last.shot.0, last.shot.1 + 1) == shot => self.before.set(Some(last)),
            _ => self.before.set(None),
        }
        self.before.get()
    }
    /// Takes note of what the screen shows now.
    pub fn show(&self, now: Shown) {
        self.last.set(Some(now))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    #[test]
    fn every_pose_has_its_picture_and_no_picture_goes_unseen() {
        assert_eq!((begins(0), begins(CELLS)), ((CELLS + 1) * 4, FILM.len()));
        let story = Story::authored();
        let shots = story.films().iter().flat_map(|film| &film.shots);
        let poses = shots.flat_map(|shot| &shot.staging.poses);
        let seen: HashSet<Panel> = poses.map(|pose| pose.panel).collect();
        assert_eq!(seen.len(), 96);
        for panel in (0..CELLS).map(Panel) {
            assert_eq!(seen.contains(&panel), !panel.kept().is_empty(), "{panel:?}");
        }
        for panel in seen {
            // A picture says how long it is, for readers that ask.
            let said = u32::from_le_bytes(panel.kept()[4..8].try_into().unwrap());
            assert_eq!(said as usize + 8, panel.kept().len(), "{panel:?}");
            assert_eq!(
                panel.decoded().dimensions(),
                (WIDTH as u32, HEIGHT as u32),
                "{panel:?}"
            );
        }
    }
    #[test]
    fn a_shot_comes_on_over_the_last_that_was_shown_of_the_one_before() {
        let seen = Seen::default();
        let shown = |film: usize, shot: usize, part: f32| Shown {
            shot: (film, shot),
            panel: Panel(shot),
            part: Rect::new(part, 0., 100., 50.),
            size: vec2(368., 184.),
        };
        // A film begins over nothing, however long its first shot plays.
        assert_eq!(seen.before((2, 0)), None);
        seen.show(shown(2, 0, 1.));
        assert_eq!(seen.before((2, 0)), None);
        seen.show(shown(2, 0, 2.));
        // The next shot comes on over the last that was shown of the first,
        // and keeps it while it plays.
        for part in [3., 4.] {
            assert_eq!(seen.before((2, 1)), Some(shown(2, 0, 2.)));
            seen.show(shown(2, 1, part));
        }
        assert_eq!(seen.before((2, 2)), Some(shown(2, 1, 4.)));
        seen.show(shown(2, 2, 5.));
        // Another film, the same film begun again, and a shot that does not
        // follow the last one shown all begin over nothing.
        for elsewhere in [(3, 3), (2, 0), (2, 4), (2, 1)] {
            assert_eq!(seen.before(elsewhere), None, "{elsewhere:?}");
            seen.show(shown(2, 2, 5.));
        }
    }
    #[test]
    fn a_rectangle_that_is_no_panel_is_refused() {
        let panel = |rect: &str| serde_json::from_str::<Panel>(rect);
        assert_eq!(panel("[2688, 2847, 384, 219]").unwrap(), Panel(CELLS - 1));
        assert_eq!(Panel(CELLS - 1).corner(), (2688, 2847));
        for rect in [
            "[3072, 0, 384, 219]",
            "[0, 3066, 384, 219]",
            "[1, 0, 384, 219]",
            "[0, 0, 768, 438]",
        ] {
            assert!(panel(rect).is_err(), "{rect}");
        }
    }
}
