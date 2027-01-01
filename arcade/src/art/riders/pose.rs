//! The poses of the bird and its rider, and the moves they make up. A move is
//! a run of poses, played from first to last; the poses are numbered through,
//! move after move.

/// One way to hold still, by its number.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
pub struct Pose(u16);

impl Pose {
    /// How many poses there are.
    pub const COUNT: usize = FIRST[Move::ALL.len()] as usize;
    /// Standing at rest: the pose for a bird that is doing nothing at all.
    pub const IDLE: Pose = Pose(0);

    /// The pose with this number, if there is one.
    pub fn new(number: usize) -> Option<Pose> {
        (number < Pose::COUNT).then_some(Pose(number as u16))
    }

    /// Its number, from 0.
    pub fn number(self) -> usize {
        usize::from(self.0)
    }

    /// The pose of a bird that rises straight up: it has reared so many steps
    /// out of level flight, of `UPRIGHT`, and its wings last beat so many ticks
    /// ago.
    pub fn rising(reared: i64, beat_age: i64) -> Pose {
        let soared = beat_age - ASCENT_TICKS;
        let tick = if soared < 0 {
            beat_age.max(0)
        } else {
            ASCENT_TICKS - SOARING_TICKS + soared % SOARING_TICKS
        };
        Pose(
            Move::VerticalAscent.span().0
                + ((reared.clamp(1, UPRIGHT) - 1) * ASCENT_TICKS + tick) as u16,
        )
    }

    /// How many steps a bird has reared in this pose, and how many ticks it is
    /// into a wing beat. It has reared none in any pose but those of `rising`.
    pub(super) fn risen(self) -> (i64, i64) {
        let step = i64::from(self.0) - i64::from(Move::VerticalAscent.span().0);
        if Move::of(self) == Move::VerticalAscent {
            (step / ASCENT_TICKS + 1, step % ASCENT_TICKS)
        } else {
            (0, 0)
        }
    }

    /// Every pose, in the order of their numbers.
    pub fn all() -> impl Iterator<Item = Pose> {
        (0..Pose::COUNT as u16).map(Pose)
    }
}

/// The steps in which a bird rears up out of level flight, until it stands
/// upright in the air.
pub const UPRIGHT: i64 = 8;
/// In each of them it has a pose for so many ticks of a wing beat...
const ASCENT_TICKS: i64 = 24;
/// ...the last of which come round again for as long as it soars.
const SOARING_TICKS: i64 = 8;

/// Something a bird does, as a run of poses.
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
    /// Coming down on an island, feet first.
    Landing,
    /// The wing settling after a beat, on the way back to a glide.
    AirTransition,
    /// Stepping off an edge.
    StepOff,
    /// The dive, lance first.
    Dart,
    /// Knocked back by a clash of lances.
    Hit,
    /// Tumbling in the lava.
    Death,
    /// Rising straight up: a wing beat for every step that the bird has reared.
    /// See `Pose::rising`.
    VerticalAscent,
    /// Taking the weight of a landing.
    Touchdown,
    /// Turning round on the ground.
    Turn,
    /// Lance levelled at an enemy.
    Charge,
}

impl Move {
    pub const ALL: [Move; 20] = [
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
        Move::StepOff,
        Move::Dart,
        Move::Hit,
        Move::Death,
        Move::VerticalAscent,
        Move::Touchdown,
        Move::Turn,
        Move::Charge,
    ];

    /// How many poses it has.
    const fn poses(self) -> u16 {
        match self {
            Move::Neutral | Move::Death => 8,
            Move::Flap => 24,
            Move::Impulse | Move::StepOff | Move::Turn => 12,
            // Four strides, and as many poses to each as tell one tick of a run
            // from the next.
            Move::Run => 80,
            Move::AirTransition => 16,
            Move::Hit => 6,
            Move::VerticalAscent => (UPRIGHT * ASCENT_TICKS) as u16,
            _ => 10,
        }
    }

    /// The numbers of its first and last pose.
    pub const fn span(self) -> (u16, u16) {
        (FIRST[self as usize], FIRST[self as usize + 1] - 1)
    }

    /// The pose a share of the way through the move: 0 is its first pose and
    /// anything from just under 1 its last.
    pub fn at(self, phase: f64) -> Pose {
        let (first, last) = self.span();
        let count = last - first + 1;
        let step =
            (phase.clamp(0.0, LAST_PHASE) * f64::from(count)).floor() as u16;
        Pose(first + step.min(count - 1))
    }

    /// The move a pose belongs to.
    pub fn of(pose: Pose) -> Move {
        let holds = |candidate: &Move| candidate.span().1 >= pose.0;
        Move::ALL.into_iter().find(holds).expect("every pose is part of a move")
    }
}

/// The number of the first pose of each move, in the order of `Move::ALL`, and
/// where the last one ends.
const FIRST: [u16; Move::ALL.len() + 1] = {
    let mut first = [0; Move::ALL.len() + 1];
    let mut number = 0;
    while number < Move::ALL.len() {
        first[number + 1] = first[number] + Move::ALL[number].poses();
        number += 1;
    }
    first
};

/// A phase is held just short of 1, so that the end of a move is its last
/// pose and not the first pose of the next.
const LAST_PHASE: f64 = 0.999999;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_moves_cover_the_poses_without_a_gap_or_an_overlap() {
        let mut next = 0;
        for (number, one) in Move::ALL.into_iter().enumerate() {
            assert_eq!(
                one as usize, number,
                "the moves are listed in their own order"
            );
            let (first, last) = one.span();
            assert_eq!(
                usize::from(first),
                next,
                "{one:?} starts where the move before it ends"
            );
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
            assert_eq!(
                one.at(-3.0).number(),
                usize::from(first),
                "before the start is the start"
            );
            assert_eq!(
                one.at(7.5).number(),
                usize::from(last),
                "after the end is the end"
            );
            assert_eq!(
                one.at(f64::NAN).number(),
                usize::from(first),
                "nonsense is the start"
            );
        }
        assert_eq!(
            Move::Run.at(0.5).number(),
            usize::from(Move::Run.span().0) + 40
        );
    }

    #[test]
    fn a_bird_that_rises_straight_up_has_a_pose_for_every_step_and_every_tick()
    {
        let poses = (1..=UPRIGHT)
            .flat_map(|reared| (0..ASCENT_TICKS).map(move |age| (reared, age)));
        let all: Vec<_> = Pose::all()
            .filter(|pose| Move::of(*pose) == Move::VerticalAscent)
            .collect();
        assert_eq!(
            poses
                .clone()
                .map(|(reared, age)| Pose::rising(reared, age))
                .collect::<Vec<_>>(),
            all
        );
        assert!(poses.zip(&all).all(|(risen, pose)| pose.risen() == risen));
        assert_eq!(Pose::IDLE.risen(), (0, 0));
    }

    #[test]
    fn a_bird_that_soars_goes_through_its_last_poses_again_and_again() {
        let soaring = |from: i64| {
            (from..from + SOARING_TICKS)
                .map(|age| Pose::rising(UPRIGHT, age))
                .collect::<Vec<_>>()
        };
        assert_eq!(
            soaring(ASCENT_TICKS),
            soaring(ASCENT_TICKS - SOARING_TICKS)
        );
        assert_eq!(
            soaring(ASCENT_TICKS + 5 * SOARING_TICKS),
            soaring(ASCENT_TICKS)
        );
        assert_eq!(
            Move::of(Pose::rising(UPRIGHT, i64::MAX)),
            Move::VerticalAscent,
            "nobody saw its wings beat"
        );
        assert_eq!(Pose::rising(0, -1), Pose::rising(1, 0));
    }

    #[test]
    fn every_pose_belongs_to_the_move_that_spans_it() {
        for pose in Pose::all() {
            let (first, last) = Move::of(pose).span();
            assert!(
                (usize::from(first)..=usize::from(last))
                    .contains(&pose.number())
            );
        }
        assert_eq!(Move::of(Pose::IDLE), Move::Neutral);
        assert_eq!(
            Pose::new(Pose::COUNT - 1).map(Move::of),
            Some(Move::Charge)
        );
        assert_eq!(Pose::new(Pose::COUNT), None);
    }
}
