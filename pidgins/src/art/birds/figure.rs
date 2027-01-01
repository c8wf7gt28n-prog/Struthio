//! How a bird holds itself, and the skeleton that carries the parts of its
//! painting there. The studio drew a bird in 83 poses from six parts of one
//! painting. The game takes the same parts and the same joints and moves
//! them itself, so that a bird goes from any pose to any other through
//! everything between, and no drawing is ever swapped for the next.
//!
//! Every length is in the painting's pixels unless it says otherwise, and a
//! turn is clockwise in radians, the way the painting's `y` runs down. The
//! joints follow a bird's own: the upstroke folds the hand at the wrist and
//! the downstroke spreads it (Shen et al., Biomimetics 9 (2024) 555).
use super::super::smooth;
use macroquad::prelude::*;
use serde::Deserialize;
use std::f32::consts::PI;
use std::sync::LazyLock;

/// The parts of the painting, in the order they are painted: the far wing
/// behind everything, the near one over it all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Part {
    DistantWing,
    Tail,
    RightFoot,
    LeftFoot,
    Body,
    Wing,
}
use Part::*;

pub(super) const ORDER: [Part; 6] = [DistantWing, Tail, RightFoot, LeftFoot, Body, Wing];

#[cfg(test)]
impl Part {
    /// A part by the name the studio gives it.
    fn named(name: &str) -> Self {
        match name {
            "distant-wing" => DistantWing,
            "tail" => Tail,
            "right-foot" => RightFoot,
            "left-foot" => LeftFoot,
            "body" => Body,
            "wing" => Wing,
            _ => panic!("no part is called {name}"),
        }
    }
}

/// The side of the box a bird is posed in, in its own units, and how far
/// down it a standing bird's toes rest.
pub(super) const CELL: f32 = 96.;
pub(super) const TOE_LINE: f32 = 87.;
/// Units of the box to a pixel of the painting. The studio drew a bird in
/// the air smaller than one on its feet, to fit a spread wing into a cell.
/// A bird that moves keeps its size.
pub(super) const SCALE: f32 = 0.1265;

/// The point of the painting a pose carries the body by.
const CHEST: Vec2 = vec2(466., 389.);
/// The armholes, where the near wing and the far one hinge.
const NEAR_SHOULDER: Vec2 = vec2(380., 354.);
const FAR_SHOULDER: Vec2 = vec2(612., 436.);
/// From a shoulder out to the wrist, beyond which the hand can flex.
const NEAR_WRIST: Vec2 = vec2(-196., -10.);
const FAR_WRIST: Vec2 = vec2(183., -92.);
const NEAR_HIP: Vec2 = vec2(251., 515.);
const FAR_HIP: Vec2 = vec2(293., 569.);
const RUMP: Vec2 = vec2(259., 459.);
/// The painting shows the top of the near wing and the underside of the far
/// one at very different scales. Each is tailored to the body.
const NEAR_FIT: f32 = 0.76;
const FAR_FIT: f32 = 0.68;
/// The turn that stands a foot of the painting, which trails in flight, on
/// the ground.
const STANCE: f32 = -1.819;
/// The turn of a bird that stands, from the attitude of the painting, which
/// flies: it rears up on its feet.
pub const UPRIGHT: f32 = -0.575;
/// Where the chest of a standing bird is, from the middle of its toe line.
pub const STANDING: Vec2 = vec2(0., -282.2);
/// How far ahead of its place a foot is set for a stride of one, in units
/// of the box.
pub const STRIDE: f32 = 4.4;
/// The neck: the head turns about its base, and the feathers from the
/// breast up to the chin go round with it by degrees.
const NECK: Vec2 = vec2(590., 330.);
const BREAST: Vec2 = vec2(548., 372.);
const CHIN: Vec2 = vec2(604., 318.);
/// How far down the painting the throat is, below which nothing is the
/// head's, and how far below that the last of it fades.
const THROAT: (f32, f32) = (368., 60.);

/// How a bird holds itself at an instant. A figure halfway between two
/// others is a pose of its own, so every part of it is a measure and none
/// a choice.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Figure {
    /// Whose wings, tail and feet these are: 0 a bird's on its feet, 1 a
    /// bird's in the air.
    pub air: f32,
    /// The body's turn from the attitude of the painting.
    pub turn: f32,
    /// Where the chest is, from the middle of the toe line of a bird that
    /// stands in the same place.
    pub chest: Vec2,
    /// In the air: how far down the wings are in their stroke, from 0 as
    /// the painting raises them to 1.
    pub stroke: f32,
    /// How far the hands trail the arms, from -1 on the way up to 1 on the
    /// way down.
    pub lag: f32,
    /// How far the wings are spread, from 0 at the sides to 1.
    pub spread: f32,
    /// How far it banks: one wing is further through its stroke.
    pub bank: f32,
    /// How far the feet are tucked up behind, from 0 hanging to 1.
    pub tuck: f32,
    /// In the air: how far the feet are let down to where they would stand,
    /// from 0 trailing to 1.
    pub down: f32,
    /// On its feet: how the folded wing lies, as the studio poses it.
    pub fold: f32,
    /// How far both wings are open, as in a landing.
    pub open: f32,
    /// How far the near wing is raised in a wave.
    pub wave: f32,
    /// How much of the far wing shows. Folded, it is behind the body.
    pub far: f32,
    /// How far the tail is cocked.
    pub tail: f32,
    /// A step: how far the near foot is ahead, and which foot is lifted.
    pub stride: f32,
    pub step: f32,
    /// The head's turn on the neck, and how far it is carried from its
    /// place on the shoulders.
    pub head: f32,
    pub crane: Vec2,
}

impl Figure {
    /// The figure `along` the way from this one to `to`.
    pub fn toward(&self, to: &Self, along: f32) -> Self {
        let mix = |from: f32, to: f32| from + (to - from) * along;
        Self {
            air: mix(self.air, to.air),
            turn: mix(self.turn, to.turn),
            chest: self.chest.lerp(to.chest, along),
            stroke: mix(self.stroke, to.stroke),
            lag: mix(self.lag, to.lag),
            spread: mix(self.spread, to.spread),
            bank: mix(self.bank, to.bank),
            tuck: mix(self.tuck, to.tuck),
            down: mix(self.down, to.down),
            fold: mix(self.fold, to.fold),
            open: mix(self.open, to.open),
            wave: mix(self.wave, to.wave),
            far: mix(self.far, to.far),
            tail: mix(self.tail, to.tail),
            stride: mix(self.stride, to.stride),
            step: mix(self.step, to.step),
            head: mix(self.head, to.head),
            crane: self.crane.lerp(to.crane, along),
        }
    }
    /// How far two figures carry the marked points of a bird apart at the
    /// most, in units of the box: the points of its wings, and the rest of
    /// them. Two figures that are close to each other look it.
    #[cfg(test)]
    pub fn apart(&self, other: &Self) -> (f32, f32) {
        let (a, b) = (Skeleton::new(self), Skeleton::new(other));
        let mut most = (0f32, 0f32);
        for (name, x, y) in &STUDY.probes {
            let part = Part::named(name);
            let p = vec2(*x, *y);
            let moved = (a.carry(part, p).0 - b.carry(part, p).0).length();
            if matches!(part, Wing | DistantWing) {
                most.0 = most.0.max(moved);
            } else {
                most.1 = most.1.max(moved);
            }
        }
        most
    }
    /// Where the near foot and the far one are set, in units of the box:
    /// how far ahead of the middle of the toe line, and how far above it.
    #[cfg(test)]
    pub fn feet(&self) -> [Vec2; 2] {
        let skeleton = Skeleton::new(self);
        [(LeftFoot, NEAR_HIP, 0), (RightFoot, FAR_HIP, 1)].map(|(foot, hip, toes)| {
            let toe = skeleton.carry(foot, hip + vec2(0., STUDY.toes[toes])).0;
            vec2(toe.x - CELL / 2., TOE_LINE - toe.y)
        })
    }
    /// The figure of one of the studio's drawings, framed as the studio
    /// framed it.
    pub fn painted(drawing: usize) -> Self {
        PAINTED[drawing].figure
    }
    /// Whether the studio shut the eyes of one of its drawings.
    pub(super) fn blinks(drawing: usize) -> bool {
        PAINTED[drawing].blink
    }
    /// How much larger than the studio drew it a drawing is shown, so that
    /// a bird is one size on its feet and in the air.
    pub(super) fn zoom(drawing: usize) -> f32 {
        PAINTED[drawing].zoom
    }
}

/// A drawing as the studio tells it.
#[derive(Deserialize)]
struct Told {
    zoom: f32,
    air: f32,
    turn: f32,
    x: f32,
    y: f32,
    stroke: f32,
    lag: f32,
    spread: f32,
    bank: f32,
    tuck: f32,
    fold: f32,
    open: f32,
    wave: f32,
    far: f32,
    tail: f32,
    stride: f32,
    step: f32,
    blink: f32,
    /// Where the studio's own skeleton carries its probes, from the chest.
    #[cfg(test)]
    carried: Vec<f32>,
}

#[derive(Deserialize)]
struct Drawings {
    /// How far below its hip each foot reaches when it stands, the near
    /// one first.
    toes: [f32; 2],
    /// Points of the painting, by the name of their part.
    #[cfg(test)]
    probes: Vec<(String, f32, f32)>,
    drawings: Vec<Told>,
}

struct Painted {
    figure: Figure,
    blink: bool,
    zoom: f32,
    #[cfg(test)]
    carried: Vec<f32>,
}

/// The drawings the studio poses.
pub(super) const DRAWINGS: usize = 67;

static STUDY: LazyLock<Drawings> = LazyLock::new(|| {
    serde_json::from_slice(include_bytes!("../../../assets/art/birds/figures.json"))
        .expect("the figures of the drawings")
});
static PAINTED: LazyLock<Vec<Painted>> = LazyLock::new(|| {
    assert_eq!(STUDY.drawings.len(), DRAWINGS);
    let painted = |told: &Told| Painted {
        figure: Figure {
            air: told.air,
            turn: told.turn,
            chest: vec2(told.x, told.y),
            stroke: told.stroke,
            lag: told.lag,
            spread: told.spread,
            bank: told.bank,
            tuck: told.tuck,
            down: 0.,
            fold: told.fold,
            open: told.open,
            wave: told.wave,
            far: told.far,
            tail: told.tail,
            stride: told.stride,
            step: told.step,
            head: 0.,
            crane: Vec2::ZERO,
        },
        blink: told.blink > 0.5,
        zoom: told.zoom,
        #[cfg(test)]
        carried: told.carried.clone(),
    };
    STUDY.drawings.iter().map(painted).collect()
});

/// A point turned in the plane of the painting.
fn turned(p: Vec2, by: f32) -> Vec2 {
    Vec2::from_angle(by).rotate(p)
}
/// The studio's three turns of a limb in space: in the plane of the
/// painting, about its upright, and about its level.
fn pitch(p: Vec3, by: f32) -> Vec3 {
    turned(p.truncate(), by).extend(p.z)
}
fn yaw(p: Vec3, by: f32) -> Vec3 {
    let (s, c) = by.sin_cos();
    vec3(p.x * c - p.z * s, p.y, p.x * s + p.z * c)
}
fn roll(p: Vec3, by: f32) -> Vec3 {
    let (s, c) = by.sin_cos();
    vec3(p.x, p.y * c - p.z * s, p.y * s + p.z * c)
}
fn mix(from: f32, to: f32, along: f32) -> f32 {
    from + (to - from) * along
}

/// How a wing is carried at its shoulder.
#[derive(Clone, Copy)]
struct Limb {
    /// The turns of the arm, in the order they are made: a sweep in the
    /// wing's own plane, a turn about its upright that shows it edge on, a
    /// tilt in the plane of the painting, and a roll about its level.
    sweep: f32,
    yaw: f32,
    tilt: f32,
    roll: f32,
    /// How far the shoulder itself is carried, before the body turns.
    offset: Vec2,
    /// How far the wing goes round with the body.
    attitude: f32,
    /// How far the hand trails beyond the wrist, and how far it has folded.
    trail: f32,
    flex: f32,
    /// How far through its stroke it is, which shades its underside.
    beat: f32,
}

impl Limb {
    fn toward(&self, to: &Self, along: f32) -> Self {
        Self {
            sweep: mix(self.sweep, to.sweep, along),
            yaw: mix(self.yaw, to.yaw, along),
            tilt: mix(self.tilt, to.tilt, along),
            roll: mix(self.roll, to.roll, along),
            offset: self.offset.lerp(to.offset, along),
            attitude: mix(self.attitude, to.attitude, along),
            trail: mix(self.trail, to.trail, along),
            flex: mix(self.flex, to.flex, along),
            beat: mix(self.beat, to.beat, along),
        }
    }
    /// A wing of a bird on its feet: folded along the body, or opened from
    /// there to land or to wave.
    fn perched(f: &Figure, near: bool) -> Self {
        // The studio tells the fold as a height of the wing in a stroke.
        let beat = ((0.99 - f.fold) / 1.89).clamp(0., 1.);
        let limb = Self {
            sweep: 0.,
            yaw: 0.,
            tilt: 0.,
            roll: 0.,
            offset: Vec2::ZERO,
            attitude: 0.,
            trail: 0.033 * beat,
            flex: 0.,
            beat,
        };
        if near {
            let wide = (f.open + f.wave).clamp(0., 1.);
            let rest = -0.942 - 0.052 * f.fold;
            let raised = 0.60 + 0.54 * (f.fold - 0.7);
            Self {
                sweep: -0.33 * (1. - wide),
                yaw: -1.00 + 0.255 * wide,
                tilt: rest + (-0.13 - rest) * f.open + (raised - rest) * f.wave,
                roll: 0.035,
                ..limb
            }
        } else {
            Self {
                sweep: 0.78 - 1.1 * f.open,
                yaw: 1.09 - 0.44 * f.open,
                roll: -0.16,
                offset: vec2(-90., -68.),
                ..limb
            }
        }
    }
    /// A wing of a bird in the air, somewhere in its stroke.
    fn aloft(f: &Figure, near: bool) -> Self {
        let side = if near { -1. } else { 1. };
        let beat = (f.stroke + side * f.bank * 0.175).clamp(0., 1.);
        let folded = 1. - smooth((f.spread - 0.14) / 0.43);
        // The hand folds on the way up. It is folded most in the middle of
        // the recovery, and not at all at either end of the stroke.
        let rising = (-f.lag).max(0.);
        let limb = Self {
            sweep: 0.,
            yaw: 0.,
            tilt: 0.,
            roll: 0.,
            offset: Vec2::ZERO,
            attitude: f.turn,
            trail: -0.085 * f.lag + 0.033 * beat,
            flex: rising * rising * (1. + 0.41 * (1. - 2. * f.stroke)),
            beat,
        };
        if near {
            Self {
                sweep: -0.96 * beat - 0.40 * folded,
                yaw: 0.27 * beat + 0.57 * folded,
                roll: 0.08 * beat,
                ..limb
            }
        } else {
            Self {
                sweep: 1.36 * beat + 0.44 * folded,
                yaw: -0.606 * (beat * PI * 0.835).sin()
                    - 0.57 * folded
                    - 0.91 * f.turn.clamp(0., 0.35),
                roll: 0.085 * beat,
                offset: vec2(-76., -82.) * beat,
                ..limb
            }
        }
    }
}

/// A wing's joints, worked out once for every point they carry.
struct Wing {
    /// The shoulder on the painting, and in the box.
    pivot: Vec2,
    shoulder: Vec2,
    /// Where a step along each axis of the wing's own space leads, in the
    /// box.
    axes: [Vec2; 3],
    /// From the shoulder to the wrist, and which way the hand lies from it.
    wrist: Vec2,
    side: f32,
    /// How far the tip of the hand is turned in the plane of the wing, and
    /// folded out of it.
    trail: f32,
    fold: f32,
    /// How much of its light the tip has lost to its own shade.
    shade: f32,
}

impl Wing {
    fn carry(&self, p: Vec2) -> (Vec2, f32) {
        // The flight feathers trail the wrist. Only the hand can flex, so
        // the inner coverts turn together and the sleeve is not twisted.
        let local = p - self.pivot - self.wrist;
        let outer = smooth((self.side * local.x + 27.) / 73.);
        let mut hand = local.extend(0.);
        if outer > 0. {
            hand = yaw(pitch(hand, self.trail * outer), self.fold * outer);
        }
        hand += self.wrist.extend(0.);
        let [x, y, z] = self.axes;
        (
            self.shoulder + x * hand.x + y * hand.y + z * hand.z,
            1. - self.shade * outer,
        )
    }
}

/// A part that turns as one about a point of itself.
#[derive(Clone, Copy)]
struct Hinge {
    /// The point on the painting, and in the box.
    pivot: Vec2,
    at: Vec2,
    /// The turn, as a point of the unit circle.
    turn: Vec2,
}

impl Hinge {
    fn carry(&self, p: Vec2) -> Vec2 {
        self.at + self.turn.rotate(p - self.pivot) * SCALE
    }
}

/// A figure's joints, worked out once for every point they carry.
pub(super) struct Skeleton {
    body: Hinge,
    tail: Hinge,
    /// The near foot and the far one.
    feet: [Hinge; 2],
    /// The near wing and the far one.
    wings: [Wing; 2],
    head: f32,
    crane: Vec2,
    /// How much of the far wing shows.
    pub(super) far: f32,
}

impl Skeleton {
    pub(super) fn new(f: &Figure) -> Self {
        let air = f.air.clamp(0., 1.);
        let body = Hinge {
            pivot: CHEST,
            at: vec2(CELL / 2., TOE_LINE) + f.chest * SCALE,
            turn: Vec2::from_angle(f.turn),
        };
        let cocked = mix(0.38, 0.12 * f.stroke + 0.09 * f.lag, air) + 0.3 * f.tail;
        // A bird lets its feet down before it has landed, and trails them
        // a while after it has left.
        let trailing = air * (1. - f.down.clamp(0., 1.));
        let foot = |hip: Vec2, side: f32, reach: f32| {
            let ankle = body.carry(hip);
            // A foot on the ground is set down under the body, a step
            // ahead of it or behind, and lifted as it comes forward.
            let ahead = 2.92 + side * (0.35 + STRIDE * f.stride);
            let lifted = (f.step * side).max(0.) * 3.7;
            let set = vec2(ankle.x + ahead, TOE_LINE - reach * SCALE - lifted);
            // In the air it hangs from the hip, and swings with the stroke.
            let hung = f.turn + 0.18 * (1. - f.tuck) + 0.074 * side * f.stroke + 0.07 * f.lag;
            Hinge {
                pivot: hip,
                at: set.lerp(ankle, trailing),
                turn: Vec2::from_angle(mix(STANCE, hung, trailing)),
            }
        };
        let wing = |near: bool| {
            let limb = Limb::perched(f, near).toward(&Limb::aloft(f, near), air);
            let (pivot, wrist, fit, side) = if near {
                (NEAR_SHOULDER, NEAR_WRIST, NEAR_FIT, -1.)
            } else {
                (FAR_SHOULDER, FAR_WRIST, FAR_FIT, 1.)
            };
            let carried = |arm: Vec2| turned(arm, limb.attitude) * SCALE;
            let axis = |along: Vec3| {
                let swept = yaw(
                    pitch(along, limb.sweep),
                    limb.yaw - side * 0.145 * limb.flex,
                );
                carried(roll(pitch(swept, limb.tilt), limb.roll).truncate() * fit)
            };
            Wing {
                pivot,
                shoulder: body.carry(pivot) + carried(limb.offset),
                axes: [axis(Vec3::X), axis(Vec3::Y), axis(Vec3::Z)],
                wrist,
                side,
                trail: side * (limb.trail + 0.125 * limb.flex),
                fold: -side * 0.52 * limb.flex,
                shade: 0.065 * limb.beat,
            }
        };
        Self {
            tail: Hinge {
                pivot: RUMP,
                at: body.carry(RUMP),
                turn: Vec2::from_angle(f.turn + cocked),
            },
            feet: [
                foot(NEAR_HIP, 1., STUDY.toes[0]),
                foot(FAR_HIP, -1., STUDY.toes[1]),
            ],
            wings: [wing(true), wing(false)],
            body,
            head: f.head,
            crane: f.crane,
            far: f.far.max(f.air).clamp(0., 1.),
        }
    }
    /// How much of the head a point of the body is: all of it above the
    /// chin, none of it below the breast, and none of the far shoulder
    /// that lies under the bill.
    fn headed(p: Vec2) -> f32 {
        let up = CHIN - BREAST;
        let along = (p - BREAST).dot(up) / up.length_squared();
        smooth(along) * (1. - smooth((p.y - THROAT.0) / THROAT.1))
    }
    /// Where the figure carries a point of one of its parts, in the box of
    /// a standing bird, and how much of the light on it is left there.
    pub(super) fn carry(&self, part: Part, p: Vec2) -> (Vec2, f32) {
        let at = match part {
            Wing => return self.wings[0].carry(p),
            DistantWing => return self.wings[1].carry(p),
            Body => {
                let head = Self::headed(p);
                if head > 0. {
                    let nodded = NECK + turned(p - NECK, self.head * head);
                    self.body.carry(nodded + self.crane * head)
                } else {
                    self.body.carry(p)
                }
            }
            Tail => self.tail.carry(p),
            LeftFoot => self.feet[0].carry(p),
            RightFoot => self.feet[1].carry(p),
        };
        (at, 1.)
    }
    /// Where the chest is, in the box.
    pub(super) fn chest(&self) -> Vec2 {
        self.body.at
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_skeleton_carries_every_drawing_as_the_studio_drew_it() {
        // The studio's own skeleton says where it carries a few points of
        // the painting in each of its drawings, from the chest. This one
        // has the same joints and is held to the same places.
        for (drawing, painted) in PAINTED.iter().enumerate() {
            let pose = Skeleton::new(&painted.figure);
            for (i, (name, x, y)) in STUDY.probes.iter().enumerate() {
                let (at, _) = pose.carry(Part::named(name), vec2(*x, *y));
                let carried = (at - pose.chest()) / SCALE;
                let told = vec2(painted.carried[2 * i], painted.carried[2 * i + 1]);
                assert!(
                    carried.distance(told) < 0.75,
                    "drawing {drawing}, the {name} at {x}, {y}: {carried} for {told}"
                );
            }
        }
    }

    #[test]
    fn a_standing_bird_has_its_toes_on_the_toe_line() {
        let standing = Figure::painted(0);
        let pose = Skeleton::new(&standing);
        for (part, hip, reach) in [
            (LeftFoot, NEAR_HIP, STUDY.toes[0]),
            (RightFoot, FAR_HIP, STUDY.toes[1]),
        ] {
            // The point of the foot that reaches furthest down when it stands.
            let toe = hip + turned(vec2(0., reach), -STANCE);
            let (at, _) = pose.carry(part, toe);
            assert!((at.y - TOE_LINE).abs() < 0.01, "{part:?} rests at {}", at.y);
        }
        assert!(
            (standing.chest - STANDING).length() < 0.1,
            "{}",
            standing.chest
        );
        assert!((standing.turn - UPRIGHT).abs() < 0.001);
    }

    #[test]
    fn feet_let_down_in_the_air_are_where_they_would_stand() {
        let stands = Figure::painted(0);
        let standing = Skeleton::new(&stands);
        // A bird in the air that holds itself as it would stand.
        let landing = Figure {
            turn: stands.turn,
            chest: stands.chest,
            down: 1.,
            ..Figure::painted(7)
        };
        let (let_down, trailing) = (
            Skeleton::new(&landing),
            Skeleton::new(&Figure {
                down: 0.,
                ..landing
            }),
        );
        for (part, hip) in [(LeftFoot, NEAR_HIP), (RightFoot, FAR_HIP)] {
            let toe = hip + vec2(0., 40.);
            let stood = standing.carry(part, toe).0;
            assert!((let_down.carry(part, toe).0 - stood).length() < 0.01);
            assert!((trailing.carry(part, toe).0 - stood).length() > 2.);
        }
    }

    #[test]
    fn a_stride_sets_the_feet_apart_by_twice_its_measure() {
        let stepping = Figure {
            stride: 1.,
            ..Figure::painted(0)
        };
        let (still, ahead) = (Skeleton::new(&Figure::painted(0)), Skeleton::new(&stepping));
        for (part, hip, side) in [(LeftFoot, NEAR_HIP, 1.), (RightFoot, FAR_HIP, -1.)] {
            let moved = ahead.carry(part, hip).0 - still.carry(part, hip).0;
            assert!((moved - vec2(side * STRIDE, 0.)).length() < 1e-4, "{moved}");
        }
    }

    #[test]
    fn a_drawing_in_the_air_is_framed_about_the_middle_of_its_cell() {
        // The studio seats a flying bird's chest at 44, 49.1 in a cell of
        // 96, at 0.085 of the painting's size. Shown as large as a bird on
        // its feet, the cell grows about its middle.
        let bound = Figure::painted(7);
        let seat = vec2(48., 48.) + (vec2(44., 49.1) - vec2(48., 48.)) * Figure::zoom(7);
        assert!((Figure::zoom(7) - SCALE / 0.085).abs() < 1e-4);
        assert!((Skeleton::new(&bound).chest() - seat).length() < 0.01);
        assert_eq!(Figure::zoom(0), 1.);
    }

    #[test]
    fn a_head_turns_on_its_neck_and_leaves_the_breast_alone() {
        let mut figure = Figure::painted(0);
        let still = Skeleton::new(&figure);
        figure.head = 0.3;
        let turned = Skeleton::new(&figure);
        let moved = |x: f32, y: f32| {
            let p = vec2(x, y);
            still.carry(Body, p).0.distance(turned.carry(Body, p).0) / SCALE
        };
        // The crown and the bill go round; the vest and the hem stay.
        assert!(moved(584., 170.) > 40.);
        assert!(moved(680., 290.) > 20.);
        assert_eq!(moved(414., 461.), 0.);
        assert_eq!(moved(640., 440.), 0.);
        assert_eq!(moved(511., 521.), 0.);
    }

    #[test]
    fn halfway_between_two_figures_is_a_figure() {
        let (from, to) = (Figure::painted(0), Figure::painted(7));
        assert_eq!(from.toward(&to, 0.), from);
        assert_eq!(from.toward(&to, 1.), to);
        let half = from.toward(&to, 0.5);
        assert_eq!(half.air, 0.5);
        assert!((half.turn - (from.turn + to.turn) / 2.).abs() < 1e-6);
    }
}
