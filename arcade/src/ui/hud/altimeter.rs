//! The altimeter: the whole tower as a line of gold at the edge of the playfield, from the lava at its foot to the
//! moon. The rings still to take hang on it at their heights, and an arrow climbs it with the player's bird.
use super::pictures::{CYANS, GOLDS, SCALE};
use crate::gfx::colour::{mix, rgb};
use crate::gfx::pixel_art::painted;
use crate::gfx::{Pixel, Rect, Stamp, Surface};
use crate::sim::State;
use crate::sim::rules::BIRD;
use crate::sim::tower::altitude;
use crate::ui::palette::{INK, LAVA};
use crate::ui::theme::Theme;

/// From the right edge of the playfield to the middle of the line, and the line's rows below its top edge.
const INSET: i32 = 15;
const TOP: i32 = 236;
const ROWS: i32 = 600;
/// The tower is so many storeys tall, with a mark at every one.
const STOREYS: i32 = 8;
/// From the top of a bird's box to the middle of the bird, in pixels of the rules.
const MIDDLE_OF_A_BIRD: i64 = (BIRD.top + BIRD.bottom) / 2;

const MOON: [&str; 9] = [
    "  kkkkk  ",
    " kWWWWMk ",
    "kWWWMWWMk",
    "kWMWWWMMk",
    "kWWWWMWmk",
    "kWWMWWMmk",
    "kMWWWMmmk",
    " kMMmmmk ",
    "  kkkkk  ",
];

const RING: [&str; 7] = [" kkkkk ", "kkWCCkk", "kWkkkCk", "kCkkkCk", "kCkkkDk", "kkCDDkk", " kkkkk "];

const ARROW: [&str; 9] =
    ["kkk     ", "kWWkk   ", "kAWWWkk ", "kkAAWWWk", " kBAAAWW", "kkBBAAAk", "kBBBBkk ", "kCCkk   ", "kkk     "];

pub struct Altimeter {
    /// The line, with the moon at its head and the lava at its foot.
    line: Surface,
    /// A ring still to take, one taken, and the gold ring.
    rings: [Surface; 3],
    arrow: Surface,
}

impl Altimeter {
    pub fn new(theme: &Theme) -> Altimeter {
        let ring = |[light, plain, shade]: [Pixel; 3]| {
            painted(&RING, SCALE, |ink| match ink {
                b'W' => light,
                b'C' => plain,
                b'D' => shade,
                _ => INK,
            })
        };
        Altimeter {
            line: line(theme),
            rings: [
                ring([CYANS[0], CYANS[2], CYANS[3]]),
                ring([rgb(0x31507A), rgb(0x1E3558), rgb(0x12223E)]),
                ring([GOLDS[0], GOLDS[1], GOLDS[2]]),
            ],
            arrow: painted(&ARROW, SCALE, |ink| match ink {
                b'W' => theme.feathers[0],
                b'A' => theme.feathers[1],
                b'B' => theme.feathers[2],
                b'C' => theme.feathers[3],
                _ => INK,
            }),
        }
    }

    /// Draws the altimeter on a playfield, with the bird of this run on it and, if one flies, the `ghost`'s.
    pub fn draw(&self, frame: &mut Surface, playfield: Rect, state: &State, ghost: Option<&State>) {
        let middle = playfield.right() - INSET;
        let row = |height: f64| playfield.y + TOP + ROWS - (height * f64::from(ROWS)) as i32;
        let centred =
            |picture: &Surface, level: i32| (middle - picture.width() as i32 / 2, level - picture.height() as i32 / 2);
        frame.stamp(&self.line, middle - self.line.width() as i32 / 2, playfield.y + TOP - LINE_ABOVE, Stamp::OVER);
        for (order, [_, y]) in state.rules().rings.iter().enumerate() {
            let picture = &self.rings[usize::from(state.climb.ring_mask >> order & 1 == 1)];
            let (x, y) = centred(picture, row(altitude(*y)));
            frame.stamp(picture, x, y, Stamp::OVER);
        }
        if state.climb.gold_open() {
            let (x, y) = centred(&self.rings[2], row(1.0) - LINE_ABOVE + 14);
            frame.stamp(&self.rings[2], x, y, Stamp::OVER);
        }
        for (flight, how) in [(ghost, Stamp::OVER.faded(110)), (Some(state), Stamp::OVER)] {
            if let Some(flight) = flight.filter(|flight| flight.player.active()) {
                let level = row(altitude(flight.player.body.y / 256 + MIDDLE_OF_A_BIRD));
                let left = middle - 9 - self.arrow.width() as i32;
                frame.stamp(&self.arrow, left, level - self.arrow.height() as i32 / 2, how);
            }
        }
    }
}

/// Rows of the line's picture above the summit, for the moon, and below the ground, for the lava.
const LINE_ABOVE: i32 = 36;
const LINE_BELOW: i32 = 12;

fn line(theme: &Theme) -> Surface {
    let moon = painted(&MOON, SCALE, |ink| match ink {
        b'W' => rgb(0xF4F7FF),
        b'M' => rgb(0xC2D0E8),
        b'm' => rgb(0x7F93B8),
        _ => INK,
    });
    let across = moon.width() as i32;
    let mut line = Surface::new(across as usize, (LINE_ABOVE + ROWS + LINE_BELOW) as usize);
    let middle = across / 2;
    line.fill(Rect::new(middle - 6, 18, 12, LINE_ABOVE + ROWS + LINE_BELOW - 18), INK);
    for storey in 0..=STOREYS {
        let level = LINE_ABOVE + ROWS * storey / STOREYS;
        line.fill(Rect::new(middle - 10, level - 3, 20, 6), INK);
        line.fill(Rect::new(middle - 7, level - 1, 14, 3), GOLDS[3]);
    }
    let rail = Rect::new(middle - 3, 21, 6, LINE_ABOVE + ROWS - 21);
    line.fill(rail, GOLDS[3]);
    line.fill(Rect { w: 3, ..rail }, GOLDS[1]);
    let foot = Rect::new(middle - 9, LINE_ABOVE + ROWS, 18, LINE_BELOW - 3);
    line.fill(foot.grown(3), INK);
    line.shade(foot, mix(theme.stripes[0], LAVA, 60), theme.stripes[3]);
    line.stamp(&moon, 0, 0, Stamp::OVER);
    line
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gfx::colour::BLACK;
    use crate::save::Plumage;
    use crate::sim::tower::{GROUND_Y, TOP_Y};

    const PLAYFIELD: Rect = Rect::new(0, 0, 768, 1152);

    fn drawn(state: &State, ghost: Option<&State>) -> Surface {
        let mut frame = Surface::filled(768, 1152, BLACK);
        Altimeter::new(&Theme::of(Plumage::Blue)).draw(&mut frame, PLAYFIELD, state, ghost);
        frame
    }

    /// A run whose bird has its middle on a level of the tower.
    fn flying_at(level: i64) -> State {
        let mut state = State::new(7);
        state.player.body.y = (level - MIDDLE_OF_A_BIRD) * 256;
        state
    }

    /// The rows of the frame where arrows are: only they stand so far left of the line.
    fn arrow_rows(frame: &Surface) -> Vec<i32> {
        let column = PLAYFIELD.right() - INSET - 9 - 8 * SCALE;
        (0..1152).filter(|y| (0..6).any(|x| frame.at((column + x) as usize, *y as usize) != BLACK)).collect()
    }

    #[test]
    fn the_arrow_climbs_from_the_lava_to_the_moon_with_the_bird() {
        let middle = |level| {
            let rows = arrow_rows(&drawn(&flying_at(level), None));
            (rows[0] + rows[rows.len() - 1]) / 2
        };
        let (foot, halfway, head) = (middle(GROUND_Y), middle((GROUND_Y + TOP_Y) / 2), middle(TOP_Y));
        assert!((foot - (TOP + ROWS)).abs() <= SCALE, "{foot}");
        assert!((halfway - (TOP + ROWS / 2)).abs() <= SCALE, "{halfway}");
        assert!((head - TOP).abs() <= SCALE, "{head}");
    }

    #[test]
    fn the_ghost_has_an_arrow_of_its_own_and_a_fainter_one() {
        let (low, high) = (flying_at(GROUND_Y), flying_at(TOP_Y));
        let (alone, together) = (drawn(&low, None), drawn(&low, Some(&high)));
        assert_eq!(arrow_rows(&together).len(), 2 * arrow_rows(&alone).len());
        let brightest = |rows: std::ops::Range<usize>| {
            let left = (PLAYFIELD.right() - INSET - 9 - 8 * SCALE) as usize;
            rows.flat_map(|y| (left..left + 24).map(move |x| (x, y))).map(|(x, y)| together.at(x, y) & 0xFF).max()
        };
        assert!(brightest(TOP as usize - 15..TOP as usize + 15) < brightest(TOP as usize + ROWS as usize - 15..1000));
    }

    #[test]
    fn a_ring_taken_goes_dark_and_the_gold_ring_comes_out_at_the_moon() {
        let mut state = flying_at(GROUND_Y);
        let before = drawn(&state, None);
        state.climb.ring_mask = 1;
        let taken = drawn(&state, None);
        let changed = |a: &Surface, b: &Surface| {
            let rows: Vec<usize> = (0..1152).filter(|y| a.row(*y) != b.row(*y)).collect();
            (rows[0] as i32, rows[rows.len() - 1] as i32)
        };
        let (first, last) = changed(&before, &taken);
        let ring = TOP + ROWS - (altitude(state.rules().rings[0][1]) * f64::from(ROWS)) as i32;
        assert!(first < ring && ring < last && last - first < 7 * SCALE);
        state.climb.ring_mask = 0b11_1111;
        assert!(state.climb.gold_open());
        assert!(changed(&taken, &drawn(&state, None)).0 < TOP);
    }
}
