//! The films' illustrations. Each panel is a picture of its own in
//! `film.bin`, so none borrows colour from its neighbour, and only the one
//! on the screen is decoded.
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

/// The pictures the Cinema has in hand: a cover for each film, and the one
/// panel now on the screen.
pub struct Panels {
    covers: Vec<Texture2D>,
    screen: Texture2D,
    shown: Cell<Option<Panel>>,
}
impl Panels {
    pub fn load(story: &Story) -> Self {
        let cover = |panel: Panel| {
            let small = resize(&panel.decoded(), COVER.0, COVER.1, FilterType::Lanczos3);
            Texture2D::from_rgba8(COVER.0 as u16, COVER.1 as u16, &small)
        };
        let blank = vec![255; WIDTH * HEIGHT * 4];
        let screen = Texture2D::from_rgba8(WIDTH as u16, HEIGHT as u16, &blank);
        screen.set_filter(FilterMode::Linear);
        Self {
            covers: story
                .films()
                .iter()
                .map(|film| cover(film.cover()))
                .collect(),
            screen,
            shown: Cell::new(None),
        }
    }
    /// The cover of a film, by its place in the Cinema.
    pub fn cover(&self, film: usize) -> &Texture2D {
        &self.covers[film]
    }
    /// A panel's picture, decoded as it comes on.
    pub fn frame(&self, panel: Panel) -> &Texture2D {
        if self.shown.replace(Some(panel)) != Some(panel) {
            self.screen
                .update_from_bytes(WIDTH as u32, HEIGHT as u32, &panel.decoded());
        }
        &self.screen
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
