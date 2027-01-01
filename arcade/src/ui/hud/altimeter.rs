//! The altimeter: the whole tower as a line of gold at the edge of the
//! playfield, from the lava at its foot to the moon. The rings still to take
//! hang on it at their heights, and the head of a lance climbs it with the
//! player's bird.
use crate::gfx::colour::{mix, rgb, scaled};
use crate::gfx::plane::length_of;
use crate::gfx::{Pixel, Point, Rect, Stamp, Surface};
use crate::sim::State;
use crate::sim::rules::BIRD;
use crate::sim::tower::altitude;
use crate::ui::medal::{EDGE, Head, Medal};
use crate::ui::palette::{INK, LAVA};
use crate::ui::signs::hoop;
use crate::ui::theme::Theme;

/// From the right edge of the playfield to the middle of the line, and the
/// line's rows below its top edge.
const INSET: i32 = 15;
const TOP: i32 = 236;
const ROWS: i32 = 600;
/// The tower is so many storeys tall, with a mark at every one.
const STOREYS: i32 = 8;
/// From the top of a bird's box to the middle of the bird, in pixels of the
/// rules.
const MIDDLE_OF_A_BIRD: i64 = (BIRD.top + BIRD.bottom) / 2;

/// Half the thickness of the line, how far to each side its shadow reaches, and
/// how dark that is, of 255.
const LINE_HALF: f32 = 1.7;
const SHADOW: f32 = 9.0;
const SHADE: f32 = 120.0;
/// Half the length and half the breadth of the mark at a storey, and of the
/// embers at the foot.
const STOREY: [f32; 2] = [7.0, 1.7];
const EMBERS: [f32; 2] = [11.0, 3.4];
/// The moon stands so many rows above the summit, and is so large.
const MOON_ABOVE: i32 = 20;
const MOON: f32 = 8.5;

/// From the middle of a hoop to the middle of its band, and half of that. The
/// gold ring goes round the moon.
const RING: [f32; 2] = [6.6, 1.9];
const GOLD_RING: [f32; 2] = [12.0, 1.5];
/// The inks of a hoop, from the light on it to its shade: a ring still to take,
/// and one taken.
const CYANS: [Pixel; 3] = [rgb(0xD8FCFF), rgb(0x40D6E8), rgb(0x168CB4)];
const TAKEN: [Pixel; 3] = [rgb(0x3C5E8C), rgb(0x24406A), rgb(0x142846)];

/// The head of a lance that shows how high the bird is, and how far its tip
/// keeps from the middle of the line.
const HEAD: Head = Head { barbs: 20.0, notch: 14.0, half: 8.0 };
const HEAD_GAP: i32 = 5;

pub struct Altimeter {
    /// The line, with the moon at its head and the embers at its foot.
    line: Surface,
    /// A ring still to take, one taken, and the gold ring.
    rings: [Surface; 3],
    head: Surface,
}

impl Altimeter {
    pub fn new(theme: &Theme) -> Altimeter {
        let ring = |[radius, half]: [f32; 2], inks: [Pixel; 3]| {
            hoop(radius, half, inks)
        };
        Altimeter {
            line: line(theme),
            rings: [
                ring(RING, CYANS),
                ring(RING, TAKEN),
                ring(GOLD_RING, theme.metal),
            ],
            head: lance_head(theme),
        }
    }

    /// Draws the altimeter on a playfield, with the bird of this run on it and,
    /// if one flies, the `ghost`'s.
    pub fn draw(
        &self,
        frame: &mut Surface,
        playfield: Rect,
        state: &State,
        ghost: Option<&State>,
    ) {
        let middle = playfield.right() - INSET;
        let row = |height: f64| {
            playfield.y + TOP + ROWS - (height * f64::from(ROWS)) as i32
        };
        let mut centred = |picture: &Surface, level: i32, how: Stamp| {
            frame.stamp(
                picture,
                middle - picture.width() as i32 / 2,
                level - picture.height() as i32 / 2,
                how,
            );
        };
        centred(&self.line, row(0.5), Stamp::OVER);
        for (order, [_, y]) in state.rules().rings.iter().enumerate() {
            let taken = state.climb.ring_mask >> order & 1 == 1;
            centred(
                &self.rings[usize::from(taken)],
                row(altitude(*y)),
                Stamp::OVER,
            );
        }
        if state.climb.gold_open() {
            centred(&self.rings[2], row(1.0) - MOON_ABOVE, Stamp::OVER);
        }
        for (flight, how) in
            [(ghost, Stamp::OVER.faded(110)), (Some(state), Stamp::OVER)]
        {
            if let Some(flight) = flight.filter(|flight| flight.player.active())
            {
                centred(
                    &self.head,
                    row(altitude(
                        flight.player.body.y / 256 + MIDDLE_OF_A_BIRD,
                    )),
                    how,
                );
            }
        }
    }
}

/// The line from the ground to the summit, which are equally far from its
/// middle.
fn line(theme: &Theme) -> Surface {
    const HALF: i32 = ROWS / 2 + MOON_ABOVE + 12;
    const SUMMIT: f32 = -ROWS as f32 / 2.0;
    const GROUND: f32 = -SUMMIT;
    let mut line = Medal::new(2 * EMBERS[0] as i32 + 6, 2 * HALF);
    let moon: Point = [0.0, SUMMIT - MOON_ABOVE as f32];
    let ends = [[0.0, moon[1]], [0.0, GROUND]];

    // Its shadow parts it from whatever is painted behind it.
    let shadow = |[x, _]: Point| {
        scaled(INK, (SHADE * (1.0 - x.abs() / SHADOW).max(0.0)) as u32)
    };
    line.paint(
        ends,
        SHADOW,
        |[x, y]| (x.abs() - SHADOW).max(moon[1] - y).max(y - GROUND),
        shadow,
    );
    let [pale, plain, shaded] = theme.metal;
    let beside =
        |[x, y]: Point| (x.abs() - LINE_HALF).max(moon[1] - y).max(y - GROUND);
    line.paint(ends, LINE_HALF + EDGE + 1.0, |at| beside(at) - EDGE, |_| INK);
    line.paint(ends, LINE_HALF + 1.0, beside, |[x, _]| {
        if x < 0.0 { mix(pale, plain, 120) } else { shaded }
    });
    for storey in 1..=STOREYS {
        let level = GROUND - (ROWS * storey) as f32 / STOREYS as f32;
        line.paint_point([0.0, level], [1.0, 0.0], STOREY, &theme.metal);
    }
    line.paint_point(
        [0.0, GROUND],
        [1.0, 0.0],
        EMBERS,
        &[theme.stripes[0], theme.stripes[1], LAVA],
    );

    let room = [[-MOON, moon[1] - MOON], [MOON, moon[1] + MOON]];
    let from_the_moon = |[x, y]: Point| [x, y - moon[1]];
    line.paint(
        room,
        EDGE + 1.0,
        |at| length_of(from_the_moon(at)) - MOON - EDGE,
        |_| INK,
    );
    line.paint(
        room,
        1.0,
        |at| length_of(from_the_moon(at)) - MOON,
        |at| {
            // A ball with the light above it, on the left.
            let [x, y] = from_the_moon(at);
            let shade = (length_of([x + 0.35 * MOON, y + 0.45 * MOON])
                / (1.6 * MOON))
                .min(1.0);
            mix(rgb(0xF4F9FF), rgb(0x2E78B8), (shade * shade * 255.0) as u32)
        },
    );
    line.picture
}

/// The head of a lance, in a picture as wide to one side of the line as to the
/// other.
fn lance_head(theme: &Theme) -> Surface {
    let reach = HEAD_GAP + HEAD.barbs as i32 + 3;
    let mut head = Medal::new(2 * reach, 2 * (HEAD.half as i32 + 3));
    let [bright, plain, shaded, _] = theme.feathers;
    head.paint_head(
        [-HEAD_GAP as f32, 0.0],
        [1.0, 0.0],
        &HEAD,
        [bright, plain, shaded],
    );
    head.picture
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
        Altimeter::new(&Theme::of(Plumage::Azure))
            .draw(&mut frame, PLAYFIELD, state, ghost);
        frame
    }

    /// A run whose bird has its middle on a level of the tower.
    fn flying_at(level: i64) -> State {
        let mut state = State::new(7);
        state.player.body.y = (level - MIDDLE_OF_A_BIRD) * 256;
        state
    }

    /// The columns where only the heads of lances are.
    const BESIDE_THE_LINE: [i32; 2] = [768 - INSET - 24, 768 - INSET - 14];

    /// The rows of the frame where the heads of lances are.
    fn head_rows(frame: &Surface) -> Vec<i32> {
        let [first, end] = BESIDE_THE_LINE;
        (0..1152)
            .filter(|y| {
                (first..end).any(|x| frame.at(x as usize, *y as usize) != BLACK)
            })
            .collect()
    }

    #[test]
    fn the_lance_climbs_from_the_lava_to_the_moon_with_the_bird() {
        let middle = |level| {
            let rows = head_rows(&drawn(&flying_at(level), None));
            (rows[0] + rows[rows.len() - 1]) / 2
        };
        let (foot, halfway, head) =
            (middle(GROUND_Y), middle((GROUND_Y + TOP_Y) / 2), middle(TOP_Y));
        assert!((foot - (TOP + ROWS)).abs() <= 2, "{foot}");
        assert!((halfway - (TOP + ROWS / 2)).abs() <= 2, "{halfway}");
        assert!((head - TOP).abs() <= 2, "{head}");
    }

    #[test]
    fn the_ghost_has_a_lance_of_its_own_and_a_fainter_one() {
        let (low, high) = (flying_at(GROUND_Y), flying_at(TOP_Y));
        let (alone, together) = (drawn(&low, None), drawn(&low, Some(&high)));
        assert!(head_rows(&together).len() > 3 * head_rows(&alone).len() / 2);
        let brightest = |rows: std::ops::Range<usize>| {
            let places = rows.flat_map(|y| {
                (BESIDE_THE_LINE[0]..BESIDE_THE_LINE[1])
                    .map(move |x| (x as usize, y))
            });
            places.map(|(x, y)| together.at(x, y) & 0xFF).max()
        };
        assert!(
            brightest(TOP as usize - 15..TOP as usize + 15)
                < brightest(TOP as usize + ROWS as usize - 15..1000)
        );
    }

    #[test]
    fn a_ring_taken_goes_dark_and_the_gold_ring_comes_out_at_the_moon() {
        let mut state = flying_at(GROUND_Y);
        let before = drawn(&state, None);
        state.climb.ring_mask = 1;
        let taken = drawn(&state, None);
        let changed = |a: &Surface, b: &Surface| {
            let rows: Vec<usize> =
                (0..1152).filter(|y| a.row(*y) != b.row(*y)).collect();
            (rows[0] as i32, rows[rows.len() - 1] as i32)
        };
        let (first, last) = changed(&before, &taken);
        let ring = TOP + ROWS
            - (altitude(state.rules().rings[0][1]) * f64::from(ROWS)) as i32;
        assert!(first < ring && ring < last && last - first < 20);
        state.climb.ring_mask = 0b11_1111;
        assert!(state.climb.gold_open());
        assert!(changed(&taken, &drawn(&state, None)).0 < TOP);
    }
}
