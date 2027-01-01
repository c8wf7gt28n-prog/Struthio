//! The dance: the posture of every pose.
//!
//! A move is a run of poses. Here each is told how the jouster holds itself so
//! far through the move: a wing beat that drives down and folds on its way up,
//! feet that reach for the ground and take the weight, a neck that keeps the
//! head level when the body tilts.
use super::SCALE;
use super::gait::{RUN_GROUND, wing_beat};
use super::pose::{Move, Pose, UPRIGHT};
use super::posture::{Leg, Posture, Wing};
use super::puppet::FOOT_HEIGHT;
use crate::gfx::ease;
use std::f32::consts::TAU;

/// The wing through one beat: thrown up, driving down through the middle,
/// spent, folding on its way up.
const UP: Wing = Wing::new([290.0, 112.0], [120.0, 206.0]);
const DRIVING: Wing = Wing::new([288.0, 144.0], [120.0, 238.0]);
const LEVEL: Wing = Wing::new([272.0, 180.0], [112.0, 264.0]);
const DOWN: Wing = Wing::new([240.0, 226.0], [114.0, 162.0]);
const FOLDING: Wing = Wing::new([196.0, 212.0], [90.0, 176.0]);
const RISING: Wing = Wing::new([200.0, 178.0], [88.0, 256.0]);
/// The wing at rest in the air, and at the bird's side.
const SPREAD: Wing = Wing::new([284.0, 154.0], [124.0, 246.0]);
const FOLDED: Wing = Wing::new([188.0, 179.0], [80.0, 262.0]);
/// The wing swept back in a dive.
const SWEPT: Wing = Wing::new([276.0, 168.0], [96.0, 256.0]);

/// Legs that trail in flight, that hang, that reach for the ground, and that
/// stand on it: the near one and the far one.
const TRAILING: [Leg; 2] =
    [Leg::new(-128.0, 84.0, -138.0), Leg::new(-104.0, 60.0, -128.0)];

const HANGING: [Leg; 2] =
    [Leg::new(-74.0, 26.0, -104.0), Leg::new(-34.0, 24.0, -92.0)];

const REACHING: [Leg; 2] =
    [Leg::new(46.0, 14.0, 24.0), Leg::new(0.0, 24.0, 4.0)];

const STANDING: [Leg; 2] =
    [Leg::new(-12.0, 0.0, 0.0), Leg::new(36.0, 0.0, 0.0)];

/// Flying level.
const GLIDING: Posture = Posture {
    body: [0.0, 0.0],
    tilt: 2.0,
    neck: 0.0,
    head: 0.0,
    tail: 0.0,
    turned: 0.0,
    near_wing: SPREAD,
    far_wing: SPREAD,
    near_leg: TRAILING[0],
    far_leg: TRAILING[1],
    lean: 0.0,
    lance: 14.0,
    cape: 0.0,
    ribbons: 0.0,
    wind: 1.0,
    flutter: 0.0,
};

/// Standing.
const RESTING: Posture = Posture {
    tilt: 0.0,
    near_wing: FOLDED,
    far_wing: FOLDED,
    near_leg: STANDING[0],
    far_leg: STANDING[1],
    lance: 24.0,
    cape: 34.0,
    ribbons: 28.0,
    wind: 0.45,
    ..GLIDING
};

/// About to leave the ground, or taking the weight of a landing.
const CROUCHING: Posture = Posture {
    body: [6.0, -30.0],
    tilt: -5.0,
    neck: 10.0,
    lean: -5.0,
    ..RESTING
};

/// Slowing down to land.
const FLARING: Posture = Posture {
    tilt: 16.0,
    neck: -8.0,
    near_wing: UP,
    far_wing: UP,
    near_leg: REACHING[0],
    far_leg: REACHING[1],
    lean: -4.0,
    lance: 8.0,
    cape: 12.0,
    ribbons: 10.0,
    ..GLIDING
};

/// Diving, lance first.
const DIVING: Posture = Posture {
    tilt: -36.0,
    neck: -12.0,
    tail: 6.0,
    near_wing: SWEPT,
    far_wing: SWEPT,
    near_leg: Leg::new(-104.0, 146.0, -176.0),
    far_leg: Leg::new(-80.0, 132.0, -170.0),
    lean: -6.0,
    lance: 6.0,
    cape: -8.0,
    ribbons: -10.0,
    wind: 1.6,
    ..GLIDING
};

/// At an enemy, lance levelled.
const CHARGING: Posture = Posture {
    tilt: -4.0,
    neck: -12.0,
    lean: -10.0,
    lance: 27.0,
    cape: -4.0,
    wind: 1.5,
    ..GLIDING
};

/// How a jouster holds itself in a pose.
pub fn posture(pose: Pose) -> Posture {
    let one = Move::of(pose);
    let (first, last) = one.span();
    let step = pose.number() as f32 - f32::from(first);
    let count = f32::from(last - first) + 1.0;
    // A move that comes round to its beginning is so many turns through, and
    // any other so much of the way.
    let (turn, share) = (step / count, step / (count - 1.0));
    let posture = match one {
        Move::Neutral => resting(turn),
        Move::Run => running(turn),
        Move::Impulse => beating(DRIVEN_DOWN * turn),
        Move::Flap => beating(DRIVEN_DOWN + (1.0 - DRIVEN_DOWN) * turn),
        Move::AirTransition => beating(1.0).towards(GLIDING, share),
        Move::Glide => gliding(turn),
        Move::Climb => climbing(share),
        Move::Descent => falling(share),
        Move::BankLeft => banking(share, -1.0),
        Move::BankRight => banking(share, 1.0),
        Move::Takeoff => leaping(share),
        Move::Landing => falling(0.5).towards(FLARING, (1.6 * share).min(1.0)),
        Move::Touchdown => touching_down(share),
        Move::Turn => CROUCHING.towards(RESTING, share),
        Move::StepOff => stepping_off(share),
        Move::Dart => DIVING,
        Move::Charge => CHARGING,
        Move::Hit => reeling(share),
        Move::Death => sinking(turn),
        Move::VerticalAscent => ascending(pose.risen()),
    };
    Posture { flutter: step / 8.0, ..posture }
}

/// The wing has been driven down this far through a beat.
const DRIVEN_DOWN: f32 = 0.3;

/// A wing so many turns through a beat.
fn wing(turn: f32) -> Wing {
    /// When in the beat the wing is where. It turns over at the bottom, and is
    /// seen from beneath until it folds.
    const BEAT: [(f32, Wing); 9] = [
        (0.0, UP),
        (0.08, DRIVING),
        (0.17, LEVEL),
        (0.1701, DOWN),
        (0.38, DOWN),
        (0.55, FOLDING),
        (0.5501, RISING),
        (0.80, SPREAD),
        (1.0, UP),
    ];
    let after = BEAT
        .iter()
        .position(|(when, _)| *when > turn)
        .unwrap_or(BEAT.len() - 1);
    let ((from, wing), (to, next)) = (BEAT[after - 1], BEAT[after]);
    wing.towards(next, ((turn - from) / (to - from)).clamp(0.0, 1.0))
}

/// The far wing beats a little ahead of the near one, as it is seen.
const FAR_WING_AHEAD: f32 = -8.0;

fn beating(turn: f32) -> Posture {
    let lift = (TAU * (turn - 0.1)).sin();
    Posture {
        body: [0.0, 10.0 * lift],
        tilt: 6.0 + 4.0 * lift,
        neck: -5.0 * lift,
        near_wing: wing(turn),
        far_wing: wing(turn).swung(FAR_WING_AHEAD),
        near_leg: TRAILING[0].towards(HANGING[0], 0.3 + 0.2 * lift),
        far_leg: TRAILING[1].towards(HANGING[1], 0.3 + 0.2 * lift),
        lance: 11.0 - 5.0 * lift,
        ..GLIDING
    }
}

fn resting(turn: f32) -> Posture {
    let breath = (TAU * turn).sin();
    Posture {
        body: [0.0, 3.0 * breath],
        neck: 2.5 * breath,
        near_wing: FOLDED.swung(1.5 * breath),
        ..RESTING
    }
}

fn gliding(turn: f32) -> Posture {
    let breath = (TAU * turn).sin();
    Posture {
        body: [0.0, 3.0 * breath],
        near_wing: SPREAD.swung(-4.0 * breath),
        far_wing: SPREAD.swung(FAR_WING_AHEAD - 4.0 * breath),
        ..GLIDING
    }
}

fn climbing(steep: f32) -> Posture {
    let tilt = 8.0 + 16.0 * steep;
    Posture {
        tilt,
        neck: -0.4 * tilt,
        near_wing: LEVEL.towards(DRIVING, steep),
        far_wing: LEVEL.towards(DRIVING, steep).swung(FAR_WING_AHEAD),
        near_leg: TRAILING[0].towards(HANGING[0], steep),
        far_leg: TRAILING[1].towards(HANGING[1], steep),
        lance: 12.0,
        ..GLIDING
    }
}

fn falling(steep: f32) -> Posture {
    let wing = SPREAD.towards(UP, 0.4 + 0.5 * steep);
    Posture {
        tilt: 4.0 - 12.0 * steep,
        near_wing: wing,
        far_wing: wing.swung(FAR_WING_AHEAD),
        near_leg: HANGING[0].towards(REACHING[0], 0.2),
        far_leg: HANGING[1].towards(REACHING[1], 0.2),
        ribbons: -14.0 * steep,
        cape: -14.0 * steep,
        ..GLIDING
    }
}

fn banking(share: f32, side: f32) -> Posture {
    let roll = (TAU / 2.0 * share).sin();
    Posture {
        tilt: 2.0 + 6.0 * roll * side,
        near_wing: SPREAD.swung(24.0 * roll),
        far_wing: SPREAD.swung(FAR_WING_AHEAD - 24.0 * roll),
        lean: -5.0 * roll,
        ..GLIDING
    }
}

/// The strides in one round of the poses of a run, and how much of each a foot
/// is on the ground.
const STRIDES: f32 = 4.0;
const ON_THE_GROUND: f32 = 0.42;
/// A foot comes down so far ahead of where it stands at rest and leaves the
/// ground as far behind it. In between the ground goes by beneath the bird
/// exactly as fast, so the foot stays where it came down.
const STEP: f32 = RUN_GROUND / SCALE / STRIDES * ON_THE_GROUND / 2.0;

fn running(turn: f32) -> Posture {
    let stride = turn * STRIDES % 1.0;
    let bob = (2.0 * TAU * (stride + 0.1)).cos();
    Posture {
        body: [0.0, -14.0 + 7.0 * bob],
        tilt: -5.0 + 1.5 * bob,
        neck: 4.0 - 5.0 * bob,
        near_wing: FOLDED.swung(4.0 * bob),
        near_leg: striding(stride),
        far_leg: striding((stride + 0.5) % 1.0),
        lance: 18.0 - 2.0 * bob,
        cape: 10.0,
        ribbons: 6.0,
        wind: 1.0,
        ..RESTING
    }
}

/// A leg so many turns through its stride: on the ground it goes back as fast
/// as the bird goes ahead, and then it is thrown forward.
fn striding(turn: f32) -> Leg {
    /// The toes point so far down as they push off, and the heel has begun to
    /// rise this far through the step.
    const PUSHING_OFF: f32 = -46.0;
    const HEEL_RISES: f32 = 0.55;
    if turn < ON_THE_GROUND {
        let along = turn / ON_THE_GROUND;
        let toes =
            PUSHING_OFF * ((along - HEEL_RISES) / (1.0 - HEEL_RISES)).max(0.0);
        Leg::new(STEP * (1.0 - 2.0 * along), on_tiptoe(toes), toes)
    } else {
        let along = (turn - ON_THE_GROUND) / (1.0 - ON_THE_GROUND);
        let (thrown, ahead) = (TAU / 2.0 * along).sin_cos();
        let toes = PUSHING_OFF * (1.0 - along);
        Leg::new(
            -STEP * ahead,
            on_tiptoe(toes) + 50.0 * thrown,
            toes - 70.0 * thrown,
        )
    }
}

/// How high a foot is lifted whose toes touch the ground and point so far down.
fn on_tiptoe(toes: f32) -> f32 {
    /// From the ankle of a foot flat on the ground to the end of its toes,
    /// ahead and down.
    const TOES: [f32; 2] = [57.0, FOOT_HEIGHT];
    let (down, ahead) = (-toes).to_radians().sin_cos();
    TOES[0] * down + TOES[1] * (ahead - 1.0)
}

fn leaping(share: f32) -> Posture {
    /// The feet leave the ground this far through the leap.
    const OFF_THE_GROUND: f32 = 0.35;
    let pushing = [Leg::new(-52.0, 0.0, -40.0), Leg::new(-14.0, 0.0, -34.0)];
    let wing = wing(0.45 * share);
    let sprung = share / OFF_THE_GROUND;
    let leapt =
        Posture { near_leg: pushing[0], far_leg: pushing[1], ..climbing(0.7) };
    let posture = if sprung < 1.0 {
        CROUCHING.towards(leapt, sprung)
    } else {
        leapt.towards(climbing(0.7), sprung - 1.0)
    };
    Posture { near_wing: wing, far_wing: wing.swung(FAR_WING_AHEAD), ..posture }
}

/// The feet are on the ground: the legs give, the wings fold, and the bird
/// rises again.
fn touching_down(share: f32) -> Posture {
    let down = Posture { near_wing: UP, far_wing: UP, ..CROUCHING };
    let given = Posture {
        near_leg: STANDING[0],
        far_leg: STANDING[1],
        body: [0.0, -8.0],
        ..FLARING
    };
    if share < 0.3 {
        given.towards(down, share / 0.3)
    } else {
        down.towards(RESTING, (share - 0.3) / 0.7)
    }
}

fn stepping_off(share: f32) -> Posture {
    let falling = falling(0.3);
    Posture { near_leg: STANDING[0], far_leg: STANDING[1], ..RESTING }
        .towards(falling, (2.0 * share).min(1.0))
}

fn reeling(share: f32) -> Posture {
    let struck = Posture {
        body: [-14.0, 6.0],
        tilt: 26.0,
        neck: 18.0,
        near_wing: UP,
        far_wing: DRIVING,
        near_leg: REACHING[0],
        far_leg: HANGING[1],
        lean: 22.0,
        lance: 36.0,
        ..GLIDING
    };
    struck.towards(GLIDING, ease(0.0, 1.0, share))
}

fn sinking(turn: f32) -> Posture {
    let flail = (TAU * turn).sin();
    Posture {
        tilt: 16.0 + 10.0 * flail,
        neck: 16.0,
        near_wing: UP.swung(18.0 * flail),
        far_wing: UP.swung(-18.0 * flail),
        lean: 10.0 * flail,
        lance: 42.0,
        ..FLARING
    }
}

/// Rising straight up: so many steps out of level flight, so many ticks after
/// the wings began to beat.
fn ascending((steps, beat_age): (i64, i64)) -> Posture {
    let reared = steps as f32 / UPRIGHT as f32;
    let level = wing_beat(beat_age)
        .map_or(falling(0.0), |(one, phase)| posture(one.at(phase)));
    let upright = upright(beat_age as f32);
    let posture = level.towards(upright, reared);
    // The bird turns its back as it rears: the far wing comes over to the other
    // side, wherever the body points.
    let turned = |of: fn(&Posture) -> Wing| {
        let [from, to] =
            [level, upright].map(|posture| of(&posture).swung(posture.tilt));
        from.turned_over(to, reared).swung(-posture.tilt)
    };
    let (near_wing, far_wing) = (
        turned(|posture| posture.near_wing),
        turned(|posture| posture.far_wing),
    );
    Posture { near_wing, far_wing, ..posture }
}

/// Upright in the air: the neck, the beak and the lance point to the sky, and a
/// wing beats on either side.
fn upright(beat_age: f32) -> Posture {
    /// The wings go through a beat in so many ticks, but stop on their way up
    /// and are held there.
    const BEAT_TICKS: f32 = 15.0;
    const HELD_FROM: f32 = 0.85;
    const TILT: f32 = 78.0;
    let turn = (beat_age / BEAT_TICKS).min(HELD_FROM);
    let wing = wing(turn);
    let lift = (TAU * (turn - 0.1)).sin();
    Posture {
        body: [24.0, 40.0 + 10.0 * lift],
        tilt: TILT,
        neck: -60.0,
        head: 54.0,
        tail: 0.0,
        turned: 1.0,
        near_wing: wing.swung(-TILT),
        far_wing: wing.mirrored().swung(-TILT),
        near_leg: Leg::new(-34.0, -14.0, -88.0),
        far_leg: Leg::new(-20.0, -30.0, -92.0),
        lean: -60.0,
        lance: 90.5,
        cape: 0.0,
        ribbons: 60.0,
        wind: 1.0,
        flutter: 0.0,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where the lance points in the painting.
    const LANCE_ON_THE_BOX: f32 = -18.5;

    /// The postures of a move, one after the other.
    fn danced(one: Move) -> Vec<Posture> {
        Pose::all().filter(|pose| Move::of(*pose) == one).map(posture).collect()
    }

    /// Nothing is further from one of these postures to the next than a bird
    /// can move in a tick.
    fn flows(postures: &[Posture], what: &str) {
        for (n, pair) in postures.windows(2).enumerate() {
            let far =
                |of: fn(&Posture) -> f32| (of(&pair[1]) - of(&pair[0])).abs();
            assert!(far(|posture| posture.tilt) < 10.0, "{what} {n}: the body");
            assert!(far(|posture| posture.neck) < 8.0, "{what} {n}: the neck");
            assert!(far(|posture| posture.head) < 8.0, "{what} {n}: the head");
            assert!(
                far(|posture| posture.lance) < 16.0,
                "{what} {n}: the lance"
            );
            assert!(
                far(|posture| posture.lean) < 10.0,
                "{what} {n}: the rider"
            );
            assert!(
                far(|posture| posture.body[1]) < 26.0,
                "{what} {n}: its height"
            );
        }
    }

    #[test]
    fn nothing_jumps_from_one_pose_of_a_move_to_the_next() {
        for one in
            Move::ALL.into_iter().filter(|one| *one != Move::VerticalAscent)
        {
            flows(&danced(one), &format!("{one:?}"));
        }
    }

    #[test]
    fn a_bird_rises_upright_and_sinks_back_without_a_jump() {
        let rising = |poses: Vec<(i64, i64)>| {
            poses
                .into_iter()
                .map(|(reared, age)| posture(Pose::rising(reared, age)))
                .collect::<Vec<_>>()
        };
        for reared in 1..=UPRIGHT {
            flows(
                &rising((0..40).map(|age| (reared, age)).collect()),
                &format!("a beat {reared} steps up"),
            );
        }
        let sinking = rising((1..=UPRIGHT).rev().zip(16..).collect());
        flows(&[sinking, vec![falling(0.0)]].concat(), "sinking back");
        let level = posture(Move::Impulse.at(0.0));
        assert!(
            (posture(Pose::rising(1, 0)).tilt - level.tilt).abs() < 10.0,
            "it rears out of the beat it flies with"
        );
    }

    #[test]
    fn an_upright_bird_points_to_the_sky_and_has_a_wing_on_either_side() {
        for age in 0..24 {
            let bird = posture(Pose::rising(UPRIGHT, age));
            let lance = LANCE_ON_THE_BOX + bird.tilt + bird.lean + bird.lance;
            assert!((lance - 90.0).abs() < 1.0, "the lance is at {lance}");
            let [near, far] = [bird.near_wing, bird.far_wing]
                .map(|wing| wing.swung(bird.tilt).span.end());
            assert!(
                near[0] < -80.0 && far[0] > 80.0,
                "{age}: {near:?} and {far:?}"
            );
            assert!(
                (near[0] + far[0]).abs() < 1.0
                    && (near[1] - far[1]).abs() < 1.0,
                "{age}: they beat together"
            );
        }
    }

    #[test]
    fn a_beat_begins_with_the_wing_thrown_up_and_ends_as_it_began() {
        assert_eq!((wing(0.0), wing(1.0)), (UP, UP));
        let way = |turn: f32| wing(turn).span.way;
        assert!(
            way(0.0) < 120.0 && way(0.15) > 170.0,
            "it is driven down in the first of the beat"
        );
        assert!(
            (0..100).map(|n| way(n as f32 / 100.0)).fold(0.0, f32::max) > 220.0,
            "and goes well below the body"
        );
    }

    #[test]
    fn a_foot_on_the_ground_stays_where_it_came_down() {
        for tenth in 0..=10 {
            let turn = ON_THE_GROUND * tenth as f32 / 10.0;
            let gone_by = turn * RUN_GROUND / SCALE / STRIDES;
            let foot = striding(turn).foot;
            assert!(
                (foot[0] + gone_by - STEP).abs() < 0.01,
                "it slips to {foot:?}"
            );
        }
    }

    #[test]
    fn a_run_comes_round_to_its_beginning() {
        let poses = danced(Move::Run);
        let feet =
            |posture: &Posture| [posture.near_leg.foot, posture.far_leg.foot];
        let near = |a: &Posture, b: &Posture| {
            feet(a)
                .iter()
                .flatten()
                .zip(feet(b).iter().flatten())
                .all(|(a, b)| (a - b).abs() < 0.1)
        };
        assert!(
            near(&poses[0], &poses[20]) && near(&poses[0], &poses[40]),
            "three strides, all alike"
        );
    }

    #[test]
    fn whoever_lands_is_at_rest_in_the_end() {
        for one in [Move::Touchdown, Move::Turn] {
            let last = *danced(one).last().unwrap();
            assert_eq!(Posture { flutter: 0.0, ..last }, RESTING, "{one:?}");
        }
    }
}
