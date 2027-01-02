//! The puppet: the pieces put back on their joints in any posture, so that the
//! bird on the box is the bird that flies.
//!
//! A bone turns about its joint and takes along whatever hangs on it: the body
//! the neck, and the neck the head. Everything here is measured in pixels of
//! the painting; the collage brings it to the size it is played at.
use super::Picture;
use super::collage::Collage;
use super::pieces::{
    ANKLE, GRIP, GROUND, HIP, KNEE, MIDDLE, NAPE, Part, Pieces, SEAT, SHOULDER,
    THROAT,
};
use super::posture::{Leg, Partway, Posture, Reach, Wing};
use crate::gfx::plane::{direction, from_to, length_of, moved};
use crate::gfx::{Affine, Point};

/// The far shoulder, and how much of the night lies on all that is far, of 255:
/// of a bird that is seen from its side, and of one that shows its back.
const FAR_SHOULDER: [Point; 2] = [[272.0, 222.0], [281.0, 266.0]];
const FAR_SHADE: [f32; 2] = [118.0, 59.0];
/// Where the hip of a leg is from the near one.
const NEAR: Point = [0.0, 0.0];
const FAR: Point = [18.0, -8.0];
/// How far the loose ends of the ribbons and of the cape swing in the strongest
/// wind, and by what part of a swing the cape comes after the ribbons.
const RIBBONS_SWING: f32 = 11.0;
const CAPE_SWING: f32 = 13.0;
const CAPE_LATE: f32 = 0.2;

/// The picture of a jouster in a posture, made of these pieces, with `scale` of
/// its pixels to one of the painting.
pub fn strike(pieces: &Pieces, posture: &Posture, scale: f32) -> Picture {
    let [ahead, up] = posture.body;
    let body = Affine::turned(MIDDLE, posture.tilt)
        .then(Affine::carried([ahead, -up]));
    let neck = Affine::turned(NAPE, posture.neck).then(body);
    let head = Affine::turned(THROAT, posture.head).then(neck);
    let rider = Affine::turned(SEAT, posture.lean).then(body);
    let lance = Affine::turned(GRIP, posture.lance).then(rider);
    let hung = |part: Part, turn: f32, bone: Affine| {
        (part, part.piece().turned(turn).then(bone))
    };

    // From the back to the front, and the far side in the shade.
    let mut collage = Collage::new(pieces, scale);
    let Posture { turned, wind, flutter, .. } = *posture;
    let [near_wing, far_wing] = posture.wings;
    let [near_leg, far_leg] = posture.legs;
    let shoulder = FAR_SHOULDER[0].towards(FAR_SHOULDER[1], turned);
    let shade = FAR_SHADE[0].towards(FAR_SHADE[1], turned).ceil() as u32;
    collage.lay(spread(far_wing, shoulder, body), shade);
    for piece in leg(far_leg, FAR, body) {
        collage.lay(piece, shade);
    }
    let ribbons = hung(Part::Ribbons, posture.ribbons, rider);
    collage.lay_cloth(ribbons, RIBBONS_SWING * wind, flutter);
    let cape = hung(Part::Cape, posture.cape, body);
    collage.lay_cloth(cape, CAPE_SWING * wind, flutter - CAPE_LATE);
    let [foot, shank, thigh] = leg(near_leg, NEAR, body);
    for piece in [
        hung(Part::Tail, posture.tail, body),
        hung(Part::Body, 0.0, body),
        hung(Part::Neck, 0.0, neck),
        hung(Part::Collar, 0.0, body),
        hung(Part::Face, 0.0, head),
        hung(Part::Head, 0.0, head),
        foot,
        shank,
        thigh,
        hung(Part::Knight, 0.0, rider),
        hung(Part::Lance, 0.0, lance),
        hung(Part::Hands, 0.0, rider),
        spread(near_wing, SHOULDER, body),
    ] {
        collage.lay(piece, 0);
    }
    collage.finished()
}

/// The two points by which a wing is held, on the wing as it was painted: how
/// far out its longest feather ends, and where the other point is, along that
/// feather and beside it.
const SPAN: f32 = 284.4;
const CHORD: Point = [-32.6, -116.6];

/// A wing spread from this shoulder.
fn spread(wing: Wing, shoulder: Point, body: Affine) -> (Part, Affine) {
    let (span, chord) = (wing.span.end(), wing.chord.end());
    let way = span.map(|part| part / SPAN);
    // The other point lies both along the feather and beside it: what is beside
    // it is what is left.
    let beside =
        [0, 1].map(|axis| (chord[axis] - way[axis] * CHORD[0]) / CHORD[1]);
    let place = Part::Wing.piece().laid(shoulder, way, beside);
    (Part::Wing, place.then(body))
}

/// The bones of a leg in the painting, from joint to joint.
const BONES: [[Point; 2]; 2] = [[HIP, KNEE], [KNEE, ANKLE]];
/// A leg is drawn stouter than it was painted, by so much above the knee and
/// below it: as small as a bird is in the tower, a leg as fine as the
/// painting's is two pixels of the frame, and is lost.
const THIGH_GIRTH: f32 = 1.2;
const SHANK_GIRTH: f32 = 1.5;
/// How high the ankle of a foot is that stands on the ground: as high as it was
/// painted, and as much higher as the foot is stouter.
pub const FOOT_HEIGHT: f32 = 17.0 * SHANK_GIRTH;

/// The pieces of a leg bent so that its foot is where it belongs, this far from
/// the near one.
fn leg(leg: Leg, side: Point, body: Affine) -> [(Part, Affine); 3] {
    let beside = |point: Point| moved(point, side, 1.0);
    let [ahead, up] = leg.foot;
    let hip = body.of(beside(HIP));
    let [knee, ankle] =
        bent(hip, beside([HIP[0] + ahead, GROUND[1] - up - FOOT_HEIGHT]));
    let toes = Reach { far: 1.0, way: leg.toes }.end();
    let (shank, thigh) = (direction(knee, ankle), direction(hip, knee));
    [
        (Part::Foot, ankle, toes, SHANK_GIRTH),
        (Part::Shank, knee, shank, SHANK_GIRTH),
        (Part::Thigh, hip, thigh, THIGH_GIRTH),
    ]
    .map(|(part, joint, way, girth)| {
        (part, part.piece().stout(joint, way, girth))
    })
}

/// Where the knee and the ankle are of a leg that hangs from this hip and
/// reaches for this ankle: there, or as near as its bones let it come.
fn bent(hip: Point, ankle: Point) -> [Point; 2] {
    let [thigh, shank] = BONES.map(|[from, to]| length_of(from_to(from, to)));
    let way = direction(hip, ankle);
    let far = length_of(from_to(hip, ankle))
        .clamp((thigh - shank).abs() + 1.0, thigh + shank - 0.5);
    // The two bones and the way between their ends are a triangle, and a bird's
    // leg bends backwards.
    let before = (thigh * thigh + far * far - shank * shank) / (2.0 * far);
    let out = (thigh * thigh - before * before).sqrt();
    let knee = moved(moved(hip, way, before), [-way[1], way[0]], out);
    [knee, moved(hip, way, far)]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn far_apart(a: Point, b: Point) -> f32 {
        length_of(from_to(b, a))
    }

    #[test]
    fn a_wing_held_as_the_box_shows_it_lies_where_it_was_painted() {
        let wing = Wing::new([SPAN, 133.57], [121.1, 239.2]);
        let (_, held) = spread(wing, SHOULDER, Affine::STILL);
        let painted = Part::Wing.piece().turned(0.0);
        for corner in [[0.0, 0.0], [135.0, 0.0], [0.0, 58.0], [135.0, 58.0]] {
            assert!(
                far_apart(held.of(corner), painted.of(corner)) < 0.5,
                "{corner:?}"
            );
        }
    }

    #[test]
    fn a_leg_reaches_as_far_as_its_bones_let_it() {
        let [thigh, shank] = BONES.map(|[from, to]| far_apart(from, to));
        for target in [
            [232.0, 440.0],
            [300.0, 430.0],
            [150.0, 400.0],
            [232.0, 330.0],
            [600.0, 316.0],
        ] {
            let [knee, ankle] = bent(HIP, target);
            assert!(
                (far_apart(HIP, knee) - thigh).abs() < 0.1,
                "the thigh keeps its length"
            );
            assert!(
                (far_apart(knee, ankle) - shank).abs() < 0.1,
                "and the shank"
            );
            let within = (thigh - shank).abs() + 1.0..thigh + shank - 0.5;
            assert_eq!(
                far_apart(ankle, target) < 0.1,
                within.contains(&far_apart(HIP, target)),
                "{target:?}"
            );
        }
        let [knee, _] = bent(HIP, [232.0, 440.0]);
        assert!(knee[0] < HIP[0], "a bird's leg bends backwards");
    }
}
