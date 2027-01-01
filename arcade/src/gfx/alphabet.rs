//! The alphabet of the box, as skeletons.
//!
//! On the cover HOME VIDEO GAME stands in heavy capitals and ARCADE ADVENTURE
//! below it in light ones, and both are one alphabet: round backs, round
//! shoulders, ends cut off flat. A letter is therefore kept as the way a pen
//! goes, and [`Pen`](super::pen::Pen) draws it as heavy and as large as it is
//! wanted.
//!
//! The middle of the pen goes from 0 at the top of a letter to [`FOOT`] at its
//! foot, and from 0 to the letter's width across. Where it goes on beyond that,
//! the stroke is cut off where the letter ends. A curve lies inside the corner
//! it rounds, and the sharper the corner, the further: the peak of an A is
//! given well above the top, to be level with it.

/// How far down the middle of the pen goes. The unit of all these numbers is a
/// sixteenth of that way.
pub const FOOT: f32 = 16.0;

/// A letter, a figure or a mark.
pub struct Letter {
    pub character: char,
    /// How far across the middle of the pen goes.
    pub width: f32,
    /// Whether it hangs below the line, as a comma does.
    pub hangs: bool,
    pub strokes: Strokes,
}

/// The ways of the pen, one after another, that make up a letter.
type Strokes = &'static [&'static [Turn]];

/// A place the pen passes, and how round it turns there.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Turn {
    pub at: [f32; 2],
    pub radius: f32,
}

const fn letter(character: char, width: f32, strokes: Strokes) -> Letter {
    Letter { character, width, hangs: false, strokes }
}

/// A place where a stroke begins or ends.
const fn at(x: f32, y: f32) -> Turn {
    Turn { at: [x, y], radius: 0.0 }
}

/// A corner of its way, which it rounds in a curve.
const fn bend(x: f32, y: f32, radius: f32) -> Turn {
    Turn { at: [x, y], radius }
}

/// A stem down the left side of a letter, from top to foot.
const STEM: &[Turn] = &[at(0.0, -3.0), at(0.0, 19.0)];
/// A dot, as wide as it is high, which stands on the foot of the letters.
const STOP: &[Turn] = &[at(0.0, 16.0)];
/// The O, which is also the Q without its tail.
#[rustfmt::skip]
const RING: &[Turn] = &[
    at(0.0, 8.0), bend(0.0, 0.0, 6.2), bend(13.0, 0.0, 6.2),
    bend(13.0, 16.0, 6.2), bend(0.0, 16.0, 6.2), at(0.0, 8.0),
];

/// Every letter, figure and mark the game can write. Set by hand, a stroke to a
/// line, or to two: the one half of it above the other.
#[rustfmt::skip]
pub const LETTERS: [Letter; 51] = [
    letter('A', 13.0, &[
        &[at(-0.7, 21.0), bend(6.5, -2.6, 1.0), at(13.7, 21.0)],
        &[at(2.4, 11.2), at(10.6, 11.2)],
    ]),
    letter('B', 11.5, &[
        STEM,
        &[at(0.0, 0.0), bend(10.6, 0.0, 3.8),
          bend(10.6, 7.6, 3.8), at(0.0, 7.6)],
        &[at(0.0, 7.6), bend(11.5, 7.6, 4.2),
          bend(11.5, 16.0, 4.2), at(0.0, 16.0)],
    ]),
    letter('C', 11.0, &[
        &[at(14.0, 0.0), bend(0.0, 0.0, 5.5),
          bend(0.0, 16.0, 5.5), at(14.0, 16.0)],
    ]),
    letter('D', 12.5, &[
        STEM,
        &[at(0.0, 0.0), bend(12.5, 0.0, 6.2),
          bend(12.5, 16.0, 6.2), at(0.0, 16.0)],
    ]),
    letter('E', 10.0, &[
        &[at(13.0, 0.0), bend(0.0, 0.0, 5.5),
          bend(0.0, 16.0, 5.5), at(13.0, 16.0)],
        &[at(0.0, 8.0), at(13.0, 8.0)],
    ]),
    letter('F', 10.0, &[
        &[at(13.0, 0.0), bend(0.0, 0.0, 5.5), at(0.0, 19.0)],
        &[at(0.0, 8.0), at(9.6, 8.0)],
    ]),
    letter('G', 12.0, &[
        &[at(15.0, 0.0), bend(0.0, 0.0, 5.5), bend(0.0, 16.0, 5.5),
          bend(12.0, 16.0, 1.6), bend(12.0, 8.4, 1.0), at(6.6, 8.4)],
    ]),
    letter('H', 11.5, &[
        STEM,
        &[at(11.5, -3.0), at(11.5, 19.0)],
        &[at(0.0, 8.0), at(11.5, 8.0)],
    ]),
    letter('I', 0.0, &[STEM]),
    letter('J', 9.0, &[&[at(9.0, -3.0), bend(9.0, 16.0, 5.5), at(-3.0, 16.0)]]),
    letter('K', 11.5, &[
        STEM,
        &[at(0.6, 9.8), at(13.1, -5.0)],
        &[at(4.0, 6.9), at(12.9, 21.0)],
    ]),
    letter('L', 9.5, &[&[at(0.0, -3.0), bend(0.0, 16.0, 5.5), at(13.0, 16.0)]]),
    letter('M', 15.0, &[
        &[at(0.0, 19.0), bend(0.0, -3.5, 0.7), bend(7.5, 17.7, 0.7),
          bend(15.0, -3.5, 0.7), at(15.0, 19.0)],
    ]),
    letter('N', 12.0, &[
        &[at(0.0, 19.0), bend(0.0, -2.1, 0.7),
          bend(12.0, 18.1, 0.7), at(12.0, -3.0)],
    ]),
    letter('O', 13.0, &[RING]),
    letter('P', 11.5, &[
        STEM,
        &[at(0.0, 0.0), bend(11.5, 0.0, 4.6),
          bend(11.5, 9.4, 4.6), at(0.0, 9.4)],
    ]),
    letter('Q', 13.0, &[RING, &[at(8.6, 12.2), at(14.6, 21.0)]]),
    letter('R', 11.5, &[
        STEM,
        &[at(0.0, 0.0), bend(11.2, 0.0, 4.4),
          bend(11.2, 8.9, 4.4), at(0.0, 8.9)],
        &[at(5.6, 8.9), at(12.8, 21.0)],
    ]),
    letter('S', 11.0, &[
        &[at(14.0, 0.0), bend(0.0, 0.0, 3.9), bend(0.0, 7.9, 3.9),
          bend(11.0, 7.9, 4.0), bend(11.0, 16.0, 4.0), at(-3.0, 16.0)],
    ]),
    letter('T', 11.5, &[
        &[at(-3.0, 0.0), at(15.0, 0.0)],
        &[at(5.75, 0.0), at(5.75, 19.0)],
    ]),
    letter('U', 12.0, &[
        &[at(0.0, -3.0), bend(0.0, 16.0, 6.0),
          bend(12.0, 16.0, 6.0), at(12.0, -3.0)],
    ]),
    letter('V', 12.5, &[
        &[at(-0.7, -5.0), bend(6.25, 18.8, 1.0), at(13.2, -5.0)],
    ]),
    letter('W', 18.0, &[
        &[at(-0.5, -5.0), bend(4.7, 18.5, 0.7), bend(9.0, 0.6, 0.7),
          bend(13.3, 18.5, 0.7), at(18.5, -5.0)],
    ]),
    letter('X', 12.0, &[
        &[at(-1.2, -5.0), at(13.2, 21.0)],
        &[at(13.2, -5.0), at(-1.2, 21.0)],
    ]),
    letter('Y', 12.0, &[
        &[at(-1.2, -5.0), bend(6.0, 8.6, 0.8), at(13.2, -5.0)],
        &[at(6.0, 8.6), at(6.0, 19.0)],
    ]),
    letter('Z', 11.0, &[
        &[at(-3.0, 0.0), bend(11.7, 0.0, 0.8),
          bend(-0.7, 16.0, 0.8), at(14.0, 16.0)],
    ]),
    // Every figure takes the same room, so that a changing number keeps still.
    letter('0', 11.0, &[
        &[at(0.0, 8.0), bend(0.0, 0.0, 5.4), bend(11.0, 0.0, 5.4),
          bend(11.0, 16.0, 5.4), bend(0.0, 16.0, 5.4), at(0.0, 8.0)],
    ]),
    letter('1', 11.0, &[
        &[at(6.0, 19.0), bend(6.0, -0.5, 0.4), at(0.8, 3.4)],
        &[at(1.0, 16.0), at(11.0, 16.0)],
    ]),
    letter('2', 11.0, &[
        &[at(-3.0, 0.0), bend(11.0, 0.0, 4.4), bend(11.0, 7.4, 3.0),
          bend(-0.5, 16.0, 0.6), at(14.0, 16.0)],
    ]),
    letter('3', 11.0, &[
        &[at(-3.0, 0.0), bend(10.4, 0.0, 3.8),
          bend(10.4, 7.8, 3.8), at(3.0, 7.8)],
        &[at(3.0, 7.8), bend(11.0, 7.8, 4.0),
          bend(11.0, 16.0, 4.0), at(-3.0, 16.0)],
    ]),
    letter('4', 11.0, &[
        &[at(8.2, 19.0), bend(8.2, -1.6, 0.6),
          bend(-0.6, 11.4, 0.6), at(14.0, 11.4)],
    ]),
    letter('5', 11.0, &[
        &[at(14.0, 0.0), bend(0.4, 0.0, 0.6), bend(0.4, 6.8, 0.4),
          bend(11.0, 6.8, 4.6), bend(11.0, 16.0, 4.6), at(-3.0, 16.0)],
    ]),
    letter('6', 11.0, &[
        &[at(14.0, 0.0), bend(0.0, 0.0, 5.4), bend(0.0, 16.0, 5.0),
          bend(11.0, 16.0, 4.5), bend(11.0, 6.9, 4.5), at(0.0, 6.9)],
    ]),
    letter('7', 11.0, &[&[at(-3.0, 0.0), bend(11.6, 0.0, 0.8), at(2.8, 21.0)]]),
    letter('8', 11.0, &[
        &[at(5.5, 0.0), bend(10.4, 0.0, 3.7), bend(10.4, 7.7, 3.7),
          bend(0.6, 7.7, 3.7), bend(0.6, 0.0, 3.7), at(5.5, 0.0)],
        &[at(5.5, 7.7), bend(11.0, 7.7, 4.0), bend(11.0, 16.0, 4.0),
          bend(0.0, 16.0, 4.0), bend(0.0, 7.7, 4.0), at(5.5, 7.7)],
    ]),
    letter('9', 11.0, &[
        &[at(-3.0, 16.0), bend(11.0, 16.0, 5.4), bend(11.0, 0.0, 5.0),
          bend(0.0, 0.0, 4.5), bend(0.0, 9.1, 4.5), at(11.0, 9.1)],
    ]),
    letter('.', 0.0, &[STOP]),
    Letter { hangs: true, ..letter(',', 1.0, &[
        &[at(1.1, 14.9), at(0.0, 20.4)],
    ]) },
    letter(':', 0.0, &[&[at(0.0, 3.6)], &[at(0.0, 12.4)]]),
    letter('·', 0.0, &[&[at(0.0, 8.0)]]),
    letter('\'', 0.0, &[&[at(0.0, -3.0), at(-0.4, 3.6)]]),
    letter('!', 0.0, &[&[at(0.0, -3.0), at(0.0, 10.6)], STOP]),
    letter('?', 10.0, &[
        &[at(-3.0, 0.0), bend(10.0, 0.0, 3.7), bend(10.0, 7.4, 3.7),
          bend(5.0, 7.4, 0.8), at(5.0, 10.6)],
        &[at(5.0, 16.0)],
    ]),
    letter('-', 5.0, &[&[at(-3.0, 8.0), at(8.0, 8.0)]]),
    letter('+', 8.0, &[
        &[at(-3.0, 8.0), at(11.0, 8.0)],
        &[at(4.0, 2.2), at(4.0, 13.8)],
    ]),
    letter('/', 6.0, &[&[at(-0.7, 21.0), at(6.7, -5.0)]]),
    letter('←', 12.0, &[
        &[at(0.4, 8.0), at(15.0, 8.0)],
        &[at(5.0, 2.6), bend(-0.4, 8.0, 0.4), at(5.0, 13.4)],
    ]),
    letter('→', 12.0, &[
        &[at(-3.0, 8.0), at(11.6, 8.0)],
        &[at(7.0, 2.6), bend(12.4, 8.0, 0.4), at(7.0, 13.4)],
    ]),
    letter('↑', 10.0, &[
        &[at(5.0, 0.4), at(5.0, 16.0)],
        &[at(-0.4, 5.4), bend(5.0, 0.0, 0.4), at(10.4, 5.4)],
    ]),
    letter('↓', 10.0, &[
        &[at(5.0, 0.0), at(5.0, 15.6)],
        &[at(-0.4, 10.6), bend(5.0, 16.0, 0.4), at(10.4, 10.6)],
    ]),
    letter('…', 12.0, &[STOP, &[at(6.0, 16.0)], &[at(12.0, 16.0)]]),
];

/// Where a character stands among the letters. A small letter is written as its
/// capital.
pub fn place_of(character: char) -> Option<usize> {
    let capital = character.to_ascii_uppercase();
    LETTERS.iter().position(|letter| letter.character == capital)
}

/// How much further apart than others two letters stand to look evenly spaced,
/// in units of the skeleton. Where one letter leaves room the other one is let
/// in.
pub fn apart(left: char, right: char) -> f32 {
    match (Flank::right(left), Flank::left(right)) {
        (Flank::RoomAbove, Flank::RoomBelow)
        | (Flank::RoomBelow, Flank::RoomAbove) => -3.0,
        (ends, begins) => ends.room() + begins.room(),
    }
}

/// What a letter is like on one side, to the letter beside it.
enum Flank {
    Upright,
    Round,
    /// It leaves room above, as an A does, or below, as a V does.
    RoomAbove,
    RoomBelow,
    /// Figures and marks take the same room everywhere.
    Other,
}

impl Flank {
    /// The right side of a letter.
    fn right(letter: char) -> Flank {
        match letter.to_ascii_uppercase() {
            'H' | 'I' | 'J' | 'M' | 'N' | 'U' => Flank::Upright,
            'B' | 'C' | 'D' | 'E' | 'G' | 'K' | 'O' | 'Q' | 'R' | 'S' | 'X'
            | 'Z' => Flank::Round,
            'A' | 'L' => Flank::RoomAbove,
            'F' | 'P' | 'T' | 'V' | 'W' | 'Y' => Flank::RoomBelow,
            _ => Flank::Other,
        }
    }

    /// The left side of a letter.
    fn left(letter: char) -> Flank {
        match letter.to_ascii_uppercase() {
            'B' | 'D' | 'F' | 'H' | 'I' | 'K' | 'L' | 'M' | 'N' | 'P' | 'R'
            | 'U' => Flank::Upright,
            'C' | 'E' | 'G' | 'O' | 'Q' | 'S' | 'X' | 'Z' => Flank::Round,
            'A' | 'J' => Flank::RoomAbove,
            'T' | 'V' | 'W' | 'Y' => Flank::RoomBelow,
            _ => Flank::Other,
        }
    }

    /// Its half of the room between two letters, more than others get or less.
    /// Two upright strokes need the most.
    fn room(self) -> f32 {
        match self {
            Flank::Upright => 0.5,
            Flank::Round => -0.2,
            Flank::RoomAbove | Flank::RoomBelow => -0.25,
            Flank::Other => 0.0,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn no_character_is_drawn_twice() {
        assert!(
            (0..LETTERS.len())
                .all(|place| place_of(LETTERS[place].character) == Some(place))
        );
        assert_eq!((place_of('r'), place_of('@')), (place_of('R'), None));
    }

    #[test]
    fn a_curve_leaves_room_for_the_next_one() {
        for Letter { character, strokes, .. } in &LETTERS {
            for stroke in *strokes {
                for pair in stroke.windows(2) {
                    let [across, down] = [0, 1].map(|axis| {
                        (pair[1].at[axis] - pair[0].at[axis]).abs()
                    });
                    // Between two square turns a curve takes as much of the way
                    // as its radius.
                    if across.min(down) == 0.0 {
                        let taken = pair[0].radius + pair[1].radius;
                        assert!(
                            taken <= across + down + 0.01,
                            "{character}: {taken} of {}",
                            across + down
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn all_figures_take_the_same_room() {
        let widths: Vec<f32> = ('0'..='9')
            .filter_map(place_of)
            .map(|place| LETTERS[place].width)
            .collect();
        assert_eq!(widths, [11.0; 10]);
        for (left, right) in ('0'..='9')
            .flat_map(|left| ('0'..='9').map(move |right| (left, right)))
        {
            assert_eq!(
                [apart(left, right), apart(left, 'A') - apart('0', 'A')],
                [0.0; 2]
            );
        }
    }

    #[test]
    fn letters_that_leave_room_for_each_other_stand_closer() {
        assert!(
            apart('H', 'I') > apart('O', 'C'),
            "two upright strokes need more room than two round ones"
        );
        for (left, right) in [('A', 'V'), ('L', 'T'), ('T', 'A'), ('p', 'a')] {
            assert!(
                apart(left, right) < apart('O', 'C') - 1.0,
                "{left}{right}"
            );
        }
    }
}
