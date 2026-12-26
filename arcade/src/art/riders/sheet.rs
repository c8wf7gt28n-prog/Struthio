//! The sheet as it was painted, made ready for the liveries.
//!
//! `jousters.webp` is a grid of 16 by 12 cells, 96 pixels square: 192 poses
//! of one bird and its rider, facing right. It is cut-out art: a pixel is
//! wholly there or not there at all. Three things are done to it once,
//! before any livery is put on:
//!
//! - The outline is seen to. The painter worked in dots of two pixels by two
//!   and drew a line of dark ink round every bird. The old game took that line
//!   off. This one keeps it, for a bird must stand out from a bright city, and
//!   cuts the corners of the dots, so that every edge is twice as fine.
//! - The plumage is marked. It is painted a dark blue that no livery keeps,
//!   so each of its pixels is noted as plumage, with how bright it was.
//! - Each cell is cut down to what is inked. The sheet draws every pose
//!   twice over, so the cuts are shared: 192 poses, half as many pictures.
use super::pose::Pose;
use crate::art::decode;
use crate::art::look::Look;

/// The side of a pose's cell, in pixels: 32 of the world's, three to each.
pub const CELL: usize = 96;
/// The side of one of the painter's dots, in pixels, and how many of them a cell is across.
const DOT: usize = 2;
const DOTS: usize = CELL / DOT;
const COLUMNS: usize = 16;
const ROWS: usize = Pose::COUNT / COLUMNS;

/// A pixel with at least this much alpha is inked.
const INKED_ALPHA: u8 = 128;
/// Paint no channel of which is brighter than this is ink.
const OUTLINE_DARKEST: u8 = 17;
/// The old game took ink off where the sheet is clear this many pixels away,
/// straight up, down, left or right.
const OUTLINE_REACH: isize = 2;

/// Plumage is bluer than it is red by more than this...
const PLUMAGE_BLUE_OVER_RED: u8 = 20;
/// ...no greener than four fifths of its blue, and its brightest channel is
/// within these bounds: darker is shadow, brighter is the rider's blue trim.
const PLUMAGE_GREEN_FIFTHS: u16 = 4;
const PLUMAGE_BRIGHTNESS: std::ops::RangeInclusive<u8> = 38..=158;
/// Plumage shades run from this for the darkest blue to 255 for the brightest...
const SHADE_DARKEST: f64 = 40.0;
/// ...which are a brightness of this and that, in parts of one.
const SHADE_FROM: f64 = 0.10;
const SHADE_OVER: f64 = 0.35;

/// What one pixel of the sheet is, to a livery.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Patch {
    /// Nothing is painted here.
    Clear,
    /// The painter's outline.
    Ink,
    /// Plumage, from 40 for its darkest shade to 255 for its brightest.
    Plumage { shade: u8 },
    /// Any other paint: red, green, blue.
    Paint([u8; 3]),
}

/// One pose cut out of its cell: the patches inside the smallest box that
/// holds all its ink, and where that box sits in the cell.
#[derive(PartialEq, Eq, Debug)]
pub struct Cut {
    pub left: usize,
    pub top: usize,
    pub width: usize,
    pub height: usize,
    /// Row after row, `width` to the row.
    pub patches: Vec<Patch>,
}

impl Cut {
    /// A cell cut down to its ink.
    fn of(cell: &[Patch]) -> Cut {
        let inked = |x: usize, y: usize| cell[y * CELL + x] != Patch::Clear;
        let columns: Vec<usize> = (0..CELL).filter(|&x| (0..CELL).any(|y| inked(x, y))).collect();
        let rows: Vec<usize> = (0..CELL).filter(|&y| (0..CELL).any(|x| inked(x, y))).collect();
        let (Some(&left), Some(&right), Some(&top), Some(&bottom)) =
            (columns.first(), columns.last(), rows.first(), rows.last())
        else {
            return Cut { left: 0, top: 0, width: 0, height: 0, patches: Vec::new() };
        };
        let (width, height) = (right - left + 1, bottom - top + 1);
        let patches = (0..width * height).map(|at| cell[(top + at / width) * CELL + left + at % width]).collect();
        Cut { left, top, width, height, patches }
    }
}

/// Every pose, cut out and shared.
pub struct Sheet {
    /// The cuts, each different from the rest.
    pub cuts: Vec<Cut>,
    /// Which cut each pose is, by the pose's number.
    pub cut_of: [u8; Pose::COUNT],
}

impl Sheet {
    /// Reads the sheet built into the game, for birds in this look. It is checked by the tests, so a
    /// sheet of the wrong shape is a broken build, not something to recover from.
    pub fn read(look: Look) -> Sheet {
        let painted = Painted::decode(include_bytes!("../../../art/jousters.webp"));
        let mut sheet = Sheet { cuts: Vec::new(), cut_of: [0; Pose::COUNT] };
        for pose in Pose::all() {
            let cut = Cut::of(&painted.cell(pose, look));
            let shared = sheet.cuts.iter().position(|earlier| *earlier == cut).unwrap_or_else(|| {
                sheet.cuts.push(cut);
                sheet.cuts.len() - 1
            });
            sheet.cut_of[pose.number()] = shared as u8;
        }
        sheet
    }
}

/// The sheet, pixel by pixel, as the painter left it.
struct Painted {
    width: usize,
    height: usize,
    /// Red, green, blue, alpha, the colour not multiplied by the alpha.
    rgba: Vec<u8>,
}

impl Painted {
    fn decode(webp: &[u8]) -> Painted {
        let surface = decode(webp);
        let (width, height) = (surface.width(), surface.height());
        assert_eq!((width, height), (COLUMNS * CELL, ROWS * CELL), "the sheet is 16 by 12 cells of 96 pixels");
        Painted { width, height, rgba: surface.to_rgba() }
    }

    fn paint(&self, x: usize, y: usize) -> [u8; 4] {
        let at = (y * self.width + x) * 4;
        [self.rgba[at], self.rgba[at + 1], self.rgba[at + 2], self.rgba[at + 3]]
    }

    /// Nothing is inked here, or here is off the sheet.
    fn clear(&self, x: isize, y: isize) -> bool {
        let on_the_sheet = (0..self.width as isize).contains(&x) && (0..self.height as isize).contains(&y);
        !on_the_sheet || self.paint(x as usize, y as usize)[3] < INKED_ALPHA
    }

    /// The sheet is clear a little way off, straight up, down, left or right.
    fn near_the_edge(&self, x: usize, y: usize) -> bool {
        let (x, y, reach) = (x as isize, y as isize, OUTLINE_REACH);
        [(reach, 0), (-reach, 0), (0, reach), (0, -reach)].iter().any(|(dx, dy)| self.clear(x + dx, y + dy))
    }

    /// What is painted on a pixel. All ink is ink here, wherever it is.
    fn patch(&self, x: usize, y: usize) -> Patch {
        let [red, green, blue, alpha] = self.paint(x, y);
        let brightest = red.max(green).max(blue);
        if alpha < INKED_ALPHA {
            Patch::Clear
        } else if brightest <= OUTLINE_DARKEST {
            Patch::Ink
        } else if is_plumage(red, green, blue) {
            Patch::Plumage { shade: plumage_shade(brightest) }
        } else {
            Patch::Paint([red, green, blue])
        }
    }

    /// A pose's cell, row after row, made ready for a look.
    fn cell(&self, pose: Pose, look: Look) -> Vec<Patch> {
        let (left, top) = (pose.number() % COLUMNS * CELL, pose.number() / COLUMNS * CELL);
        let pixels = (0..CELL * CELL).map(|at| (at % CELL, at / CELL));
        match look {
            Look::Painted => pixels.map(|(x, y)| self.without_outline(left + x, top + y)).collect(),
            Look::Shown => {
                let dots: Vec<Patch> =
                    (0..DOTS * DOTS).map(|at| self.patch(left + at % DOTS * DOT, top + at / DOTS * DOT)).collect();
                let dot = |[x, y]: [isize; 2]| {
                    let on_the_cell = [x, y].iter().all(|place| (0..DOTS as isize).contains(place));
                    if on_the_cell { dots[y as usize * DOTS + x as usize] } else { Patch::Clear }
                };
                pixels.map(|(x, y)| cornered(dot, x, y)).collect()
            }
        }
    }

    /// What the old game made of a pixel: ink on the outer edge is taken off, and any other is dark paint.
    fn without_outline(&self, x: usize, y: usize) -> Patch {
        match self.patch(x, y) {
            Patch::Ink if self.near_the_edge(x, y) => Patch::Clear,
            Patch::Ink => {
                let [red, green, blue, _] = self.paint(x, y);
                Patch::Paint([red, green, blue])
            }
            patch => patch,
        }
    }
}

/// What is on a pixel once the corners of the dots are cut: a pixel in the corner of its dot takes the paint of the
/// two dots it touches, if they are the same and a line steps aside here. (It is the Scale2x of the arcade emulators.)
fn cornered(dot: impl Fn([isize; 2]) -> Patch, x: usize, y: usize) -> Patch {
    let [column, row] = [x, y].map(|place| (place / DOT) as isize);
    // Which way out of the dot this pixel lies, across and down.
    let [across, down] = [x, y].map(|place| if place % DOT == 0 { -1 } else { 1 });
    let (beside, over) = (dot([column + across, row]), dot([column, row + down]));
    let steps_aside = beside == over && beside != dot([column - across, row]) && over != dot([column, row - down]);
    if steps_aside { beside } else { dot([column, row]) }
}

fn is_plumage(red: u8, green: u8, blue: u8) -> bool {
    let brightest = red.max(green).max(blue);
    let blue_leads = u16::from(red) + u16::from(PLUMAGE_BLUE_OVER_RED) < u16::from(blue);
    let little_green = u16::from(green) * 5 <= u16::from(blue) * PLUMAGE_GREEN_FIFTHS;
    blue_leads && little_green && PLUMAGE_BRIGHTNESS.contains(&brightest)
}

/// How bright a pixel of plumage was painted, as a shade for the plume colour.
fn plumage_shade(brightest: u8) -> u8 {
    let t = ((f64::from(brightest) / 255.0 - SHADE_FROM) / SHADE_OVER).clamp(0.0, 1.0);
    let eased = t * t * (3.0 - 2.0 * t);
    (SHADE_DARKEST + (255.0 - SHADE_DARKEST) * eased).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOOKS: [Look; 2] = [Look::Painted, Look::Shown];

    #[test]
    fn the_sheet_is_cut_out_art_with_no_pixel_half_there() {
        let painted = Painted::decode(include_bytes!("../../../art/jousters.webp"));
        assert!(painted.rgba.as_chunks::<4>().0.iter().all(|paint| paint[3] == 0 || paint[3] == 255));
    }

    #[test]
    fn the_painter_worked_in_dots_of_two_pixels_by_two() {
        let painted = Painted::decode(include_bytes!("../../../art/jousters.webp"));
        for (y, x) in (0..ROWS * CELL).flat_map(|y| (0..COLUMNS * CELL).map(move |x| (y, x))) {
            assert_eq!(painted.paint(x, y), painted.paint(x / DOT * DOT, y / DOT * DOT), "({x}, {y})");
        }
    }

    #[test]
    fn every_pose_is_drawn_twice_so_the_cuts_are_shared() {
        for look in LOOKS {
            let sheet = Sheet::read(look);
            assert_eq!(sheet.cuts.len(), Pose::COUNT / 2);
            for pose in Pose::all() {
                assert_eq!(usize::from(sheet.cut_of[pose.number()]), pose.number() / 2);
            }
        }
    }

    #[test]
    fn a_cut_is_as_small_as_its_ink_allows() {
        for cut in LOOKS.into_iter().flat_map(|look| Sheet::read(look).cuts) {
            assert_eq!(cut.patches.len(), cut.width * cut.height);
            assert!(cut.width > 0 && cut.left + cut.width <= CELL && cut.top + cut.height <= CELL);
            let inked = |x: usize, y: usize| cut.patches[y * cut.width + x] != Patch::Clear;
            let (right, bottom) = (cut.width - 1, cut.height - 1);
            assert!((0..cut.width).any(|x| inked(x, 0)) && (0..cut.width).any(|x| inked(x, bottom)));
            assert!((0..cut.height).any(|y| inked(0, y)) && (0..cut.height).any(|y| inked(right, y)));
        }
    }

    #[test]
    fn the_old_game_took_the_outline_off_all_round_the_bird() {
        // As painted, the bird at rest fills columns 14 to 87 and rows 24 to 91 of its cell.
        let sheet = Sheet::read(Look::Painted);
        let idle = &sheet.cuts[usize::from(sheet.cut_of[Pose::IDLE.number()])];
        let cut_box = (idle.left, idle.top, idle.width, idle.height);
        assert_eq!(cut_box, (16, 26, 70, 64), "two pixels of outline are gone from every side");
        assert!(sheet.cuts.iter().all(|cut| !cut.patches.contains(&Patch::Ink)), "what ink is left is paint");
    }

    #[test]
    fn as_the_game_shows_it_a_bird_has_ink_all_round_it() {
        let painted_right_to_its_edge = |cut: &Cut| {
            let at = |x: isize, y: isize| {
                let inside = (0..cut.width as isize).contains(&x) && (0..cut.height as isize).contains(&y);
                if inside { cut.patches[y as usize * cut.width + x as usize] } else { Patch::Clear }
            };
            let pixels = (0..cut.height as isize).flat_map(|y| (0..cut.width as isize).map(move |x| (x, y)));
            let painted = pixels.filter(|&(x, y)| !matches!(at(x, y), Patch::Clear | Patch::Ink));
            let beside = |(x, y): (isize, isize)| [at(x - 1, y), at(x + 1, y), at(x, y - 1), at(x, y + 1)];
            painted.filter(|&pixel| beside(pixel).contains(&Patch::Clear)).count()
        };
        // The painter left the ink off here and there, at the tip of a lance or a wing.
        assert!(Sheet::read(Look::Shown).cuts.iter().all(|cut| painted_right_to_its_edge(cut) < 40));
    }

    #[test]
    fn a_line_of_dots_that_steps_aside_has_its_corners_cut() {
        let ink = |[x, y]: [isize; 2]| if x == y { Patch::Ink } else { Patch::Clear };
        let shown: Vec<String> = (0..6)
            .map(|y| (0..6).map(|x| if cornered(ink, x, y) == Patch::Ink { '#' } else { '.' }).collect())
            .collect();
        assert_eq!(shown, ["##....", "###...", ".###..", "..###.", "...###", "....##"], "a slope and no stair");
        let block = |[x, y]: [isize; 2]| if x < 1 && y < 1 { Patch::Ink } else { Patch::Clear };
        assert_eq!(cornered(block, 0, 0), Patch::Ink);
    }

    #[test]
    fn the_plumage_is_marked_and_no_dark_blue_is_left_as_paint() {
        let sheet = Sheet::read(Look::Painted);
        for cut in &sheet.cuts {
            let plumage = cut.patches.iter().filter(|patch| matches!(patch, Patch::Plumage { .. })).count();
            assert!(plumage > 400, "wings, back and tail are plumage: {plumage}");
            let unmarked =
                |patch: &&Patch| matches!(patch, Patch::Paint([red, green, blue]) if is_plumage(*red, *green, *blue));
            assert_eq!(cut.patches.iter().filter(unmarked).count(), 0);
        }
    }

    #[test]
    fn plumage_shades_run_from_dark_to_full() {
        assert_eq!(plumage_shade(*PLUMAGE_BRIGHTNESS.start()), 51);
        assert_eq!(plumage_shade(*PLUMAGE_BRIGHTNESS.end()), 255);
        assert!(is_plumage(20, 40, 120) && !is_plumage(120, 40, 20) && !is_plumage(20, 110, 120));
    }
}
