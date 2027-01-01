//! How well a pilot flies: four skills, and the habits that tell them apart.
//!
//! Every pilot flies the same way. What changes with skill is how quickly it
//! takes in the screen, how cleanly its wings keep time, how well it judges a
//! rival's height, how often its mind wanders, and whether it has learned the
//! uppercut.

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

impl Skill {
    pub const ALL: [Skill; 4] =
        [Skill::Clumsy, Skill::Steady, Skill::Keen, Skill::Expert];

    pub fn name(self) -> &'static str {
        match self {
            Skill::Clumsy => "clumsy",
            Skill::Steady => "steady",
            Skill::Keen => "keen",
            Skill::Expert => "expert",
        }
    }

    pub(super) fn habits(self) -> &'static Habits {
        &HABITS[self as usize]
    }
}

/// What a skill comes down to when flying.
#[derive(Debug)]
pub(super) struct Habits {
    /// Ticks between one look at the screen and the next.
    pub reaction_ticks: i64,
    /// A wing beat comes up to this many ticks after it was wanted.
    pub late_ticks: u32,
    /// Once the stick is pushed a way, it stays there at least this long.
    pub grip_ticks: i64,
    /// A rival's height is read wrong by up to this many pixels.
    pub misjudgement_px: u32,
    /// Looks in a hundred after which the mind wanders, and the next come late.
    pub lapses_percent: u32,
    /// With a rival coming down on it, it stops dead and rises straight up,
    /// which always wins. A pilot that has not learned this gives way.
    pub uppercuts: bool,
}

/// In the order of `Skill`.
static HABITS: [Habits; 4] = [
    Habits {
        reaction_ticks: 20,
        late_ticks: 6,
        grip_ticks: 10,
        misjudgement_px: 8,
        lapses_percent: 25,
        uppercuts: false,
    },
    Habits {
        reaction_ticks: 14,
        late_ticks: 4,
        grip_ticks: 7,
        misjudgement_px: 5,
        lapses_percent: 12,
        uppercuts: true,
    },
    Habits {
        reaction_ticks: 10,
        late_ticks: 2,
        grip_ticks: 5,
        misjudgement_px: 3,
        lapses_percent: 5,
        uppercuts: true,
    },
    Habits {
        reaction_ticks: 7,
        late_ticks: 1,
        grip_ticks: 3,
        misjudgement_px: 1,
        lapses_percent: 1,
        uppercuts: true,
    },
];
