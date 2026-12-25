//! The poses: 192 drawings of one bird and its rider, and the moves they
//! make up. A move is a run of poses on the sheet, played from first to last.

/// One of the drawings on the sheet, by its number.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Pose(u8);

impl Pose {
    /// How many poses the sheet holds.
    pub const COUNT: usize = 192;
    /// Standing at rest: the pose for a bird that is doing nothing at all.
    pub const IDLE: Pose = Pose(0);

    /// The pose with this number, if the sheet has one.
    pub fn new(number: usize) -> Option<Pose> {
        (number < Pose::COUNT).then_some(Pose(number as u8))
    }

    /// Its number on the sheet, from 0.
    pub fn number(self) -> usize {
        usize::from(self.0)
    }

    /// Every pose, in the order of the sheet.
    pub fn all() -> impl Iterator<Item = Pose> {
        (0..Pose::COUNT as u8).map(Pose)
    }
}

/// Something a bird does, drawn as a run of poses.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Move {
    /// Standing, shifting its weight.
    Neutral,
    /// The wing coming back up after a beat.
    Flap,
    /// The wing driving down: the first ticks of a beat.
    Impulse,
    Glide,
    Climb,
    Descent,
    BankLeft,
    BankRight,
    Run,
    Takeoff,
    Landing,
    /// The wing settling after a beat, on the way back to a glide.
    AirTransition,
    /// Turning round on the ground, and stepping off an edge.
    GroundAir,
    /// The dive, lance first.
    Dart,
    /// Knocked back by a clash of lances.
    Hit,
    /// Tumbling in the lava.
    Death,
    /// Rising straight up.
    VerticalAscent,
}

impl Move {
    pub const ALL: [Move; 17] = [
        Move::Neutral,
        Move::Flap,
        Move::Impulse,
        Move::Glide,
        Move::Climb,
        Move::Descent,
        Move::BankLeft,
        Move::BankRight,
        Move::Run,
        Move::Takeoff,
        Move::Landing,
        Move::AirTransition,
        Move::GroundAir,
        Move::Dart,
        Move::Hit,
        Move::Death,
        Move::VerticalAscent,
    ];

    /// The numbers of its first and last pose on the sheet.
    pub const fn span(self) -> (u8, u8) {
        match self {
            Move::Neutral => (0, 7),
            Move::Flap => (8, 31),
            Move::Impulse => (32, 43),
            Move::Glide => (44, 53),
            Move::Climb => (54, 63),
            Move::Descent => (64, 73),
            Move::BankLeft => (74, 83),
            Move::BankRight => (84, 93),
            Move::Run => (94, 113),
            Move::Takeoff => (114, 123),
            Move::Landing => (124, 133),
            Move::AirTransition => (134, 149),
            Move::GroundAir => (150, 161),
            Move::Dart => (162, 171),
            Move::Hit => (172, 177),
            Move::Death => (178, 185),
            Move::VerticalAscent => (186, 191),
        }
    }

    /// The pose a share of the way through the move: 0 is its first pose and
    /// anything from just under 1 its last.
    pub fn at(self, phase: f64) -> Pose {
        let (first, last) = self.span();
        let count = last - first + 1;
        let step = (phase.clamp(0.0, LAST_PHASE) * f64::from(count)).floor() as u8;
        Pose(first + step.min(count - 1))
    }

    /// The move a pose belongs to.
    pub fn of(pose: Pose) -> Move {
        let holds = |candidate: &Move| candidate.span().1 >= pose.0;
        Move::ALL.into_iter().find(holds).expect("the moves cover the sheet from its first pose to its last")
    }
}

/// A phase is held just short of 1, so that the end of a move is its last
/// pose and not the first pose of the next.
const LAST_PHASE: f64 = 0.999999;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_moves_cover_the_sheet_without_a_gap_or_an_overlap() {
        let mut next = 0;
        for one in Move::ALL {
            let (first, last) = one.span();
            assert_eq!(usize::from(first), next, "{one:?} starts where the move before it ends");
            assert!(last >= first);
            next = usize::from(last) + 1;
        }
        assert_eq!(next, Pose::COUNT);
    }

    #[test]
    fn a_move_plays_from_its_first_pose_to_its_last() {
        for one in Move::ALL {
            let (first, last) = one.span();
            assert_eq!(one.at(0.0).number(), usize::from(first));
            assert_eq!(one.at(1.0).number(), usize::from(last));
            assert_eq!(one.at(-3.0).number(), usize::from(first), "before the start is the start");
            assert_eq!(one.at(7.5).number(), usize::from(last), "after the end is the end");
            assert_eq!(one.at(f64::NAN).number(), usize::from(first), "nonsense is the start");
        }
        assert_eq!(Move::Run.at(0.5).number(), 104);
    }

    #[test]
    fn every_pose_belongs_to_the_move_that_spans_it() {
        for pose in Pose::all() {
            let (first, last) = Move::of(pose).span();
            assert!((usize::from(first)..=usize::from(last)).contains(&pose.number()));
        }
        assert_eq!(Move::of(Pose::IDLE), Move::Neutral);
        assert_eq!(Pose::new(191).map(Move::of), Some(Move::VerticalAscent));
        assert_eq!(Pose::new(192), None);
    }
}
