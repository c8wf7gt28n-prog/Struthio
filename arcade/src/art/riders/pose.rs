//! The poses: every way in which a bird and its rider can hold still.
//!
//! What a bird does is an action, and an action is a run of poses, played from
//! the first to the last.

/// One way to hold still: so many steps into something that a bird does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Pose {
    pub action: Action,
    pub step: i64,
}

impl Pose {
    /// Standing at rest: the pose for a bird that is doing nothing at all.
    pub const IDLE: Pose = Pose { action: Action::Rest, step: 0 };

    /// The pose of a bird that rises straight up: it has reared so many steps
    /// out of level flight, of `UPRIGHT`, and its wings last beat so many ticks
    /// ago.
    pub fn rising(reared: i64, beat_age: i64) -> Pose {
        let tick = if beat_age < SOARS_FROM {
            beat_age.max(0)
        } else {
            SOARS_FROM + (beat_age - SOARS_FROM) % (RISE_TICKS - SOARS_FROM)
        };
        let step = (reared.clamp(1, UPRIGHT) - 1) * RISE_TICKS + tick;
        Pose { action: Action::Rise, step }
    }

    /// The pose of a bird in level flight whose wings began to beat so many
    /// ticks ago, unless the beat is over.
    pub(super) fn beating(mut age: i64) -> Option<Pose> {
        for stage in WING_BEAT {
            if let Some(pose) = stage.after(age) {
                return Some(pose);
            }
            age -= stage.poses();
        }
        None
    }

    /// How many steps a bird has reared in this pose, and how many ticks it is
    /// into a wing beat. It has reared none in any pose but those of `rising`.
    pub(super) fn risen(self) -> (i64, i64) {
        match self.action {
            Action::Rise => {
                (self.step / RISE_TICKS + 1, self.step % RISE_TICKS)
            }
            _ => (0, 0),
        }
    }

    /// Every pose, action after action.
    pub fn all() -> impl Iterator<Item = Pose> {
        Action::ALL.into_iter().flat_map(|action| {
            (0..action.poses()).map(move |step| Pose { action, step })
        })
    }
}

/// A wing beat in level flight, from stage to stage.
const WING_BEAT: [Action; 3] =
    [Action::Downstroke, Action::Upstroke, Action::Settle];

/// A bird rears up out of level flight in so many steps, until it stands
/// upright in the air.
pub const UPRIGHT: i64 = 8;
/// At each of them it has a pose for so many ticks of a wing beat...
const RISE_TICKS: i64 = 24;
/// ...and those from here on come round again for as long as it soars.
const SOARS_FROM: i64 = 16;

/// Once through the poses of a run is so many pixels of ground, in four strides,
/// and every pixel has its pose.
pub const RUN_PIXELS: i64 = 80;

/// Cloth swings once in so many poses, whatever the bird does.
pub const SWING_POSES: i64 = 8;

/// Something that a bird does.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Action {
    /// Standing, and shifting its weight.
    Rest,
    Run,
    /// Turning round on its feet.
    Turn,
    /// Off the ground by its own power.
    Leap,
    /// Over the edge of an island.
    StepOff,
    /// The wing driven down: the first ticks of a beat.
    Downstroke,
    /// The wing coming back up.
    Upstroke,
    /// The wing settling after a beat, on the way back to a glide.
    Settle,
    Glide,
    Climb,
    Fall,
    BankLeft,
    BankRight,
    /// Slowing down above an island, feet first.
    Flare,
    /// The feet have touched, and the legs take the weight.
    Land,
    /// Falling fast, lance first.
    Dive,
    /// Lance levelled at an enemy.
    Charge,
    /// Knocked back by a clash of lances.
    Reel,
    /// Tumbling in the lava.
    Sink,
    /// Straight up: a wing beat for every step that the bird has reared. See
    /// `Pose::rising`.
    Rise,
}

impl Action {
    pub const ALL: [Action; 20] = {
        use Action::*;
        [
            Rest, Run, Turn, Leap, StepOff, Downstroke, Upstroke, Settle,
            Glide, Climb, Fall, BankLeft, BankRight, Flare, Land, Dive, Charge,
            Reel, Sink, Rise,
        ]
    };

    /// How many poses it has.
    pub fn poses(self) -> i64 {
        use Action::*;
        match self {
            // What is soon over has one for every tick that it lasts.
            Downstroke => 4,
            Settle | Turn => 6,
            Upstroke | StepOff => 8,
            Leap | BankLeft | BankRight | Land => 10,
            Reel => 12,
            // What comes round to its beginning has as many as the cloth takes
            // to swing once.
            Rest | Glide | Dive | Charge | Sink => SWING_POSES,
            // These go by how fast a bird rises or falls, and by how near the
            // ground is.
            Climb | Fall | Flare => 10,
            Run => RUN_PIXELS,
            Rise => UPRIGHT * RISE_TICKS,
        }
    }

    /// The pose so many ticks after it began, unless it is over.
    pub fn after(self, ticks: i64) -> Option<Pose> {
        (ticks < self.poses()).then_some(Pose { action: self, step: ticks })
    }

    /// The pose so many steps on, if the first follows upon the last.
    pub fn coming_round(self, steps: i64) -> Pose {
        Pose { action: self, step: steps.rem_euclid(self.poses()) }
    }

    /// The pose when so much of the `whole` is behind it: the first at nothing,
    /// and the last from just under the whole on.
    pub fn at(self, part: i64, whole: i64) -> Pose {
        let step = part * self.poses() / whole;
        Pose { action: self, step: step.clamp(0, self.poses() - 1) }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_actions_cover_the_poses_without_a_gap_or_an_overlap() {
        let mut poses = Pose::all();
        for (number, action) in Action::ALL.into_iter().enumerate() {
            assert_eq!(
                action as usize, number,
                "the actions are listed in their own order"
            );
            for step in 0..action.poses() {
                assert_eq!(
                    poses.next(),
                    Some(Pose { action, step }),
                    "{action:?} starts where the action before it ends"
                );
            }
        }
        assert_eq!(poses.next(), None);
    }

    #[test]
    fn an_action_plays_from_its_first_pose_to_its_last() {
        for action in Action::ALL {
            let poses = action.poses();
            let pose = |step| Pose { action, step };
            for step in 0..poses {
                assert_eq!(action.after(step), Some(pose(step)));
                assert_eq!(action.coming_round(step), pose(step));
                assert_eq!(action.at(step, poses), pose(step));
            }
            assert_eq!(action.after(poses), None, "then it is over,");
            assert_eq!(action.coming_round(poses), pose(0), "begins again");
            assert_eq!(action.at(poses, poses), pose(poses - 1), "or stays");
            assert_eq!(action.at(-1, 1), pose(0), "nobody is before it");
        }
    }

    #[test]
    fn a_bird_that_rises_straight_up_has_a_pose_for_every_step_and_every_tick()
    {
        let poses = (1..=UPRIGHT)
            .flat_map(|reared| (0..RISE_TICKS).map(move |age| (reared, age)));
        let all: Vec<_> =
            Pose::all().filter(|pose| pose.action == Action::Rise).collect();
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
        const SOARING_TICKS: i64 = RISE_TICKS - SOARS_FROM;
        let soaring = |from: i64| {
            (from..from + SOARING_TICKS)
                .map(|age| Pose::rising(UPRIGHT, age))
                .collect::<Vec<_>>()
        };
        assert_eq!(soaring(RISE_TICKS), soaring(SOARS_FROM));
        assert_eq!(
            soaring(RISE_TICKS + 5 * SOARING_TICKS),
            soaring(RISE_TICKS)
        );
        assert_eq!(
            Pose::rising(UPRIGHT, i64::MAX).action,
            Action::Rise,
            "nobody saw its wings beat"
        );
        assert_eq!(Pose::rising(0, -1), Pose::rising(1, 0));
    }

    #[test]
    fn every_pose_is_a_step_of_its_action() {
        assert!(Pose::all().all(|pose| pose.step < pose.action.poses()));
        assert_eq!(Pose::IDLE.action, Action::Rest);
        assert_eq!(Pose::all().next(), Some(Pose::IDLE));
        assert_eq!(Pose::all().count(), 426);
    }
}
