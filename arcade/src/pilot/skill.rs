//! How well a pilot flies: four skills, and the habits that tell them apart.
//!
//! Every pilot flies the same way. What changes with skill is how often it
//! looks at the screen, how cleanly its wings keep time, how soon it moves the
//! stick again, how well it judges a rival's height, how often its mind
//! wanders, and whether it has learned the uppercut.

/// How good the pilot is, from a first coin to a cabinet's best player.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Skill {
    /// Slow to see, late on the wing, often wrong about who is higher, and
    /// yet to learn the uppercut.
    Clumsy,
    /// A regular: it knows the game, and loses jousts by being a moment late.
    Steady,
    /// Quick and accurate: it wins far more jousts than it loses.
    Keen,
    /// As good as a person gets: it still blinks, but rarely.
    Expert,
}

/// What a skill comes down to when flying.
#[derive(Clone, Debug)]
pub(super) struct Habits {
    /// At least so many ticks go by from one look at the screen to the next.
    pub reaction_ticks: i64,
    /// After a beat its wings rest up to this many ticks longer than they must.
    pub late_ticks: i64,
    /// Once the stick is pushed a way, it stays there at least this long.
    pub grip_ticks: i64,
    /// A rival's height is read wrong by up to this many pixels.
    pub misjudgement_px: i64,
    /// Looks in a hundred after which the mind wanders, and the next is late.
    pub lapses_percent: i64,
    /// With a rival coming down on it, it stops dead and rises straight up. A
    /// pilot that has not learned this gives way.
    pub uppercuts: bool,
}

impl Skill {
    pub const ALL: [Skill; 4] =
        [Skill::Clumsy, Skill::Steady, Skill::Keen, Skill::Expert];

    pub(super) fn habits(self) -> Habits {
        let of = |by_skill: [i64; 4]| by_skill[self as usize];
        Habits {
            reaction_ticks: of([20, 14, 10, 7]),
            late_ticks: of([6, 4, 2, 1]),
            grip_ticks: of([10, 7, 5, 3]),
            misjudgement_px: of([8, 5, 3, 1]),
            lapses_percent: of([25, 12, 5, 1]),
            uppercuts: self != Skill::Clumsy,
        }
    }
}
