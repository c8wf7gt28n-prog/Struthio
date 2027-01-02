//! The dance: the posture of every pose.
//!
//! Here each action is told: how the jouster holds itself so far through it. A
//! wing beat drives down and folds on its way up, feet reach for the ground and
//! take the weight, and a neck takes back some of what the body tilts.
use super::SCALE;
use super::pose::{Action, Pose, RUN_PIXELS, UPRIGHT};
use super::posture::{Leg, Partway, Posture, Wing};
use super::puppet::FOOT_HEIGHT;
use crate::gfx::ease;
use crate::view::camera::ACROSS;
use std::f32::consts::TAU;

/// How a jouster holds itself in a pose.
pub fn posture(pose: Pose) -> Posture {
    let step = f32::from(pose.step);
    let poses = f32::from(pose.action.poses());
    // An action that goes on after its last pose, round to its beginning or
    // over into another, is so many turns through, and any other so much of the
    // way.
    let (turn, share) = (step / poses, step / (poses - 1.0));
    let posture = match pose.action {
        Action::Rest => resting(turn),
        Action::Run => running(turn),
        Action::Turn => CROUCHING.towards(RESTING, share),
        Action::Leap => leaping(turn),
        Action::StepOff => {
            RESTING.towards(falling(0.3), (2.0 * share).min(1.0))
        }
        Action::Downstroke => beating(DRIVEN_DOWN * turn),
        Action::Upstroke => beating(DRIVEN_DOWN + (1.0 - DRIVEN_DOWN) * turn),
        Action::Settle => beating(1.0).towards(GLIDING, share),
        Action::Glide => gliding(turn),
        Action::Climb => climbing(share),
        Action::Fall => falling(share),
        Action::BankLeft => banking(share, -1.0),
        Action::BankRight => banking(share, 1.0),
        Action::Flare => falling(0.5).towards(FLARING, (1.6 * share).min(1.0)),
        Action::Land => landing(share),
        Action::Dive => DIVING,
        Action::Charge => CHARGING,
        Action::Reel => reeling(share),
        Action::Sink => sinking(turn),
        Action::Rise => rising(pose.risen()),
    };
    // Cloth swings once in eight poses, whatever the bird does.
    Posture { flutter: step / 8.0, ..posture }
}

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

/// When in a beat the wing is where. It turns over at the bottom, and is seen
/// from beneath until it folds.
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
/// The wing has been driven down this far through a beat.
const DRIVEN_DOWN: f32 = 0.3;

/// The wing so many turns through a beat.
fn stroke(turn: f32) -> Wing {
    let after = BEAT
        .iter()
        .position(|(when, _)| *when > turn)
        .unwrap_or(BEAT.len() - 1);
    let ((from, wing), (to, next)) = (BEAT[after - 1], BEAT[after]);
    wing.towards(next, (turn - from) / (to - from))
}

/// Both wings held alike: the far one is seen a little ahead of the near one.
fn both(wing: Wing) -> [Wing; 2] {
    [wing, wing.swung(-8.0)]
}

/// Legs that trail in flight, that hang, that reach for the ground, and that
/// stand on it.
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
    wings: [SPREAD; 2],
    legs: TRAILING,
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
    wings: [FOLDED; 2],
    legs: STANDING,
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
    wings: [UP; 2],
    legs: REACHING,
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
    wings: [SWEPT; 2],
    legs: [Leg::new(-104.0, 146.0, -176.0), Leg::new(-80.0, 132.0, -170.0)],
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

fn resting(turn: f32) -> Posture {
    let breath = (TAU * turn).sin();
    Posture {
        body: [0.0, 3.0 * breath],
        neck: 2.5 * breath,
        wings: [FOLDED.swung(1.5 * breath), FOLDED],
        ..RESTING
    }
}

fn beating(turn: f32) -> Posture {
    let lift = (TAU * (turn - 0.1)).sin();
    Posture {
        body: [0.0, 10.0 * lift],
        tilt: 6.0 + 4.0 * lift,
        neck: -5.0 * lift,
        wings: both(stroke(turn)),
        legs: TRAILING.towards(HANGING, 0.3 + 0.2 * lift),
        lance: 11.0 - 5.0 * lift,
        ..GLIDING
    }
}

fn gliding(turn: f32) -> Posture {
    let breath = (TAU * turn).sin();
    Posture {
        body: [0.0, 3.0 * breath],
        wings: both(SPREAD.swung(-4.0 * breath)),
        ..GLIDING
    }
}

fn climbing(steep: f32) -> Posture {
    let tilt = 8.0 + 16.0 * steep;
    Posture {
        tilt,
        neck: -0.4 * tilt,
        wings: both(LEVEL.towards(DRIVING, steep)),
        legs: TRAILING.towards(HANGING, steep),
        lance: 12.0,
        ..GLIDING
    }
}

fn falling(steep: f32) -> Posture {
    Posture {
        tilt: 4.0 - 12.0 * steep,
        wings: both(SPREAD.towards(UP, 0.4 + 0.5 * steep)),
        legs: HANGING.towards(REACHING, 0.2),
        ribbons: -14.0 * steep,
        cape: -14.0 * steep,
        ..GLIDING
    }
}

/// Into a turn to this side, and out of it again.
fn banking(share: f32, side: f32) -> Posture {
    let roll = (TAU / 2.0 * share).sin();
    let [near, far] = both(SPREAD);
    Posture {
        tilt: 2.0 + 6.0 * roll * side,
        wings: [near.swung(24.0 * roll), far.swung(-24.0 * roll)],
        lean: -5.0 * roll,
        ..GLIDING
    }
}

/// The strides in once through the poses of a run, and how much of each a foot
/// is on the ground.
const STRIDES: f32 = 4.0;
const ON_THE_GROUND: f32 = 0.42;
/// The ground that goes by beneath a stride, in pixels of the painting.
const STRIDE: f32 = (RUN_PIXELS * ACROSS) as f32 / SCALE / STRIDES;
/// A foot comes down so far ahead of where it stands at rest and leaves the
/// ground as far behind it. In between the ground goes by beneath the bird
/// exactly as fast, so the foot stays where it came down.
const STEP: f32 = STRIDE * ON_THE_GROUND / 2.0;

fn running(turn: f32) -> Posture {
    let stride = turn * STRIDES % 1.0;
    let bob = (2.0 * TAU * (stride + 0.1)).cos();
    Posture {
        body: [0.0, -14.0 + 7.0 * bob],
        tilt: -5.0 + 1.5 * bob,
        neck: 4.0 - 5.0 * bob,
        wings: [FOLDED.swung(4.0 * bob), FOLDED],
        legs: [striding(stride), striding((stride + 0.5) % 1.0)],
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

/// Out of a crouch, off the ground, and into the beat that lifted the bird.
fn leaping(turn: f32) -> Posture {
    /// The feet leave the ground this far through the leap.
    const OFF_THE_GROUND: f32 = 0.35;
    const PUSHING: [Leg; 2] =
        [Leg::new(-52.0, 0.0, -40.0), Leg::new(-14.0, 0.0, -34.0)];
    /// When the leap is over the beat is so far through, and goes on.
    const BEATEN: f32 = 0.825;
    let leapt = Posture { legs: PUSHING, ..climbing(0.7) };
    let pushed = (turn / OFF_THE_GROUND).min(1.0);
    let flown = ease(OFF_THE_GROUND, 1.0, turn);
    let posture =
        CROUCHING.towards(leapt, pushed).towards(beating(BEATEN), flown);
    Posture { wings: both(stroke(BEATEN * turn)), ..posture }
}

/// The feet are on the ground: the legs give, the wings fold, and the bird
/// rises again.
fn landing(share: f32) -> Posture {
    const TOUCHING: Posture =
        Posture { body: [0.0, -8.0], legs: STANDING, ..FLARING };
    const GIVING: Posture = Posture { wings: [UP; 2], ..CROUCHING };
    if share < 0.3 {
        TOUCHING.towards(GIVING, share / 0.3)
    } else {
        GIVING.towards(RESTING, (share - 0.3) / 0.7)
    }
}

/// Thrown back by a clash, and out of it again.
fn reeling(share: f32) -> Posture {
    const STRUCK: Posture = Posture {
        body: [-14.0, 6.0],
        tilt: 26.0,
        neck: 18.0,
        wings: [UP, DRIVING],
        legs: [REACHING[0], HANGING[1]],
        lean: 22.0,
        lance: 36.0,
        ..GLIDING
    };
    STRUCK.towards(GLIDING, ease(0.0, 1.0, share))
}

/// Flailing in the lava.
fn sinking(turn: f32) -> Posture {
    let flail = (TAU * turn).sin();
    Posture {
        tilt: 16.0 + 10.0 * flail,
        neck: 16.0,
        wings: [UP.swung(18.0 * flail), UP.swung(-18.0 * flail)],
        lean: 10.0 * flail,
        lance: 42.0,
        ..FLARING
    }
}

/// Rising straight up: so many steps out of level flight, so many ticks after
/// the wings began to beat.
fn rising((steps, beat_age): (i64, i64)) -> Posture {
    let reared = steps as f32 / UPRIGHT as f32;
    let level = Pose::beating(beat_age).map_or(falling(0.0), posture);
    let upright = upright(beat_age as f32);
    let posture = level.towards(upright, reared);
    // The bird turns its back as it rears: the far wing comes over to the other
    // side, wherever the body points.
    let wings = [0, 1].map(|side| {
        let [from, to] =
            [level, upright].map(|bird| bird.wings[side].swung(bird.tilt));
        from.turned_over(to, reared).swung(-posture.tilt)
    });
    Posture { wings, ..posture }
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
    let wing = stroke(turn);
    let lift = (TAU * (turn - 0.1)).sin();
    Posture {
        body: [24.0, 40.0 + 10.0 * lift],
        tilt: TILT,
        neck: -60.0,
        head: 54.0,
        turned: 1.0,
        // However far the body tilts.
        wings: [wing, wing.mirrored()].map(|wing| wing.swung(-TILT)),
        legs: [Leg::new(-34.0, -14.0, -88.0), Leg::new(-20.0, -30.0, -92.0)],
        lean: -60.0,
        lance: 90.5,
        ribbons: 60.0,
        ..GLIDING
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where the lance points in the painting.
    const LANCE_ON_THE_BOX: f32 = -18.5;

    /// The postures of an action, one after the other.
    fn danced(action: Action) -> Vec<Posture> {
        Pose::all().filter(|pose| pose.action == action).map(posture).collect()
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
    fn nothing_jumps_from_one_pose_of_an_action_to_the_next() {
        for action in
            Action::ALL.into_iter().filter(|action| *action != Action::Rise)
        {
            flows(&danced(action), &format!("{action:?}"));
        }
    }

    #[test]
    fn a_leap_goes_over_into_the_beat_that_it_began_with() {
        let leap = danced(Action::Leap);
        let beat = Pose::beating(leap.len() as i64).expect("it goes on");
        let flight = [leap, vec![posture(beat)]].concat();
        flows(&flight, "out of a leap");
        let ways = flight.iter().map(|posture| posture.wings[0].span.way);
        let ways: Vec<f32> = ways.collect();
        assert!(
            ways.windows(2).all(|pair| (pair[1] - pair[0]).abs() < 60.0),
            "its wing goes on from where it is: {ways:?}"
        );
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
        let level = posture(Action::Downstroke.at(0.0));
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
            let [near, far] =
                bird.wings.map(|wing| wing.swung(bird.tilt).span.end());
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
        assert_eq!((stroke(0.0), stroke(1.0)), (UP, UP));
        let way = |turn: f32| stroke(turn).span.way;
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
            let gone_by = turn * STRIDE;
            let foot = striding(turn).foot;
            assert!(
                (foot[0] + gone_by - STEP).abs() < 0.01,
                "it slips to {foot:?}"
            );
        }
    }

    #[test]
    fn a_run_comes_round_to_its_beginning() {
        let poses = danced(Action::Run);
        let feet = |posture: &Posture| posture.legs.map(|leg| leg.foot);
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
        for action in [Action::Land, Action::Turn] {
            let last = *danced(action).last().unwrap();
            assert_eq!(Posture { flutter: 0.0, ..last }, RESTING, "{action:?}");
        }
    }
}
