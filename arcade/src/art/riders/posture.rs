//! Postures: how a jouster holds itself, joint by joint.
//!
//! Turns are in degrees from how the box shows it, anticlockwise as it is seen
//! facing right: a positive tilt lifts the beak, a positive lance its point.
//! Lengths are in pixels of the painting, in which a standing bird is some 400
//! tall.
use crate::gfx::Point;

/// How a jouster holds itself.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Posture {
    /// How far the body is from where a standing bird carries it: ahead, and
    /// up.
    pub body: Point,
    /// The body's own turn; whatever is joined to it turns with it, except the
    /// legs.
    pub tilt: f32,
    pub neck: f32,
    /// The head on the neck.
    pub head: f32,
    pub tail: f32,
    /// How far it has turned its back to whoever watches: at 0 it is seen from
    /// its side, and at 1 it has a wing to either side of it.
    pub turned: f32,
    pub near_wing: Wing,
    pub far_wing: Wing,
    pub near_leg: Leg,
    pub far_leg: Leg,
    /// The rider in the saddle, and the lance in the rider's hands.
    pub lean: f32,
    pub lance: f32,
    pub cape: f32,
    pub ribbons: f32,
    /// How far the cloth swings from side to side, and how far along a swing it
    /// is, in turns.
    pub wind: f32,
    pub flutter: f32,
}

/// A wing: where its longest feather points from the shoulder, and where its
/// shortest one does.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Wing {
    pub span: Reach,
    pub chord: Reach,
}

/// So far, that way: in degrees, anticlockwise from straight ahead.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Reach {
    pub far: f32,
    pub way: f32,
}

/// A leg, by where its foot is. How it bends to reach there is worked out.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Leg {
    /// How far the foot is from flat on the ground below the hip of a standing
    /// bird: ahead, and up.
    pub foot: Point,
    /// Where the toes point: 0 is flat on the ground, -90 straight down.
    pub toes: f32,
}

impl Wing {
    pub const fn new([far, way]: [f32; 2], [short, across]: [f32; 2]) -> Wing {
        Wing {
            span: Reach { far, way },
            chord: Reach { far: short, way: across },
        }
    }

    /// This wing swung round the shoulder.
    pub fn swung(self, by: f32) -> Wing {
        let swung = |reach: Reach| Reach { way: reach.way + by, ..reach };
        Wing { span: swung(self.span), chord: swung(self.chord) }
    }

    /// Part of the way to another wing.
    pub fn towards(self, other: Wing, share: f32) -> Wing {
        let between = |from: Reach, to: Reach| Reach {
            far: along(from.far, to.far, share),
            way: along(from.way, to.way, share),
        };
        Wing {
            span: between(self.span, other.span),
            chord: between(self.chord, other.chord),
        }
    }

    /// The same wing on the other side of a bird that is seen from behind.
    pub fn mirrored(self) -> Wing {
        let mirrored = |reach: Reach| Reach { way: 180.0 - reach.way, ..reach };
        Wing { span: mirrored(self.span), chord: mirrored(self.chord) }
    }

    /// Part of the way to a wing on the other side, as the bird turns round:
    /// the ends of the feathers cross over in straight lines, and halfway there
    /// the wing is seen from its edge.
    pub fn turned_over(self, other: Wing, share: f32) -> Wing {
        let across = |from: Reach, to: Reach| {
            Reach::ending_at(between(from.end(), to.end(), share))
        };
        Wing {
            span: across(self.span, other.span),
            chord: across(self.chord, other.chord),
        }
    }
}

impl Reach {
    /// Where it ends, seen from where it begins, on a surface whose rows run
    /// down.
    pub fn end(self) -> Point {
        let (up, ahead) = self.way.to_radians().sin_cos();
        [self.far * ahead, -self.far * up]
    }

    fn ending_at([ahead, down]: Point) -> Reach {
        Reach { far: ahead.hypot(down), way: (-down).atan2(ahead).to_degrees() }
    }
}

impl Leg {
    pub const fn new(ahead: f32, up: f32, toes: f32) -> Leg {
        Leg { foot: [ahead, up], toes }
    }

    pub fn towards(self, other: Leg, share: f32) -> Leg {
        Leg {
            foot: between(self.foot, other.foot, share),
            toes: along(self.toes, other.toes, share),
        }
    }
}

impl Posture {
    /// Part of the way to another posture: 0 is this one and 1 the other.
    pub fn towards(self, other: Posture, share: f32) -> Posture {
        let turn =
            |of: fn(&Posture) -> f32| along(of(&self), of(&other), share);
        Posture {
            body: between(self.body, other.body, share),
            tilt: turn(|posture| posture.tilt),
            neck: turn(|posture| posture.neck),
            head: turn(|posture| posture.head),
            tail: turn(|posture| posture.tail),
            turned: turn(|posture| posture.turned),
            near_wing: self.near_wing.towards(other.near_wing, share),
            far_wing: self.far_wing.towards(other.far_wing, share),
            near_leg: self.near_leg.towards(other.near_leg, share),
            far_leg: self.far_leg.towards(other.far_leg, share),
            lean: turn(|posture| posture.lean),
            lance: turn(|posture| posture.lance),
            cape: turn(|posture| posture.cape),
            ribbons: turn(|posture| posture.ribbons),
            wind: turn(|posture| posture.wind),
            flutter: turn(|posture| posture.flutter),
        }
    }
}

fn along(from: f32, to: f32, share: f32) -> f32 {
    from + (to - from) * share
}

fn between(from: Point, to: Point, share: f32) -> Point {
    [0, 1].map(|axis| along(from[axis], to[axis], share))
}

#[cfg(test)]
mod tests {
    use super::*;

    const WING: Wing = Wing::new([280.0, 90.0], [120.0, 200.0]);

    #[test]
    fn a_reach_goes_the_way_it_says_on_a_surface_whose_rows_run_down() {
        let end = |way: f32| {
            Reach { far: 10.0, way }.end().map(|part| part.round() as i32)
        };
        assert_eq!(
            [end(0.0), end(90.0), end(180.0), end(270.0)],
            [[10, 0], [0, -10], [-10, 0], [0, 10]]
        );
    }

    #[test]
    fn a_swung_wing_is_as_large_as_it_was() {
        let swung = WING.swung(-30.0);
        assert_eq!((swung.span.far, swung.chord.far), (280.0, 120.0));
        assert_eq!((swung.span.way, swung.chord.way), (60.0, 170.0));
    }

    #[test]
    fn a_wing_turned_over_is_on_the_other_side_and_seen_from_its_edge_on_the_way()
     {
        let raised = Wing::new([280.0, 150.0], [120.0, 240.0]);
        assert_eq!(raised.mirrored(), Wing::new([280.0, 30.0], [120.0, -60.0]));
        let ends = |wing: Wing| {
            [wing.span.end(), wing.chord.end()]
                .map(|end| end.map(|part| part.round() as i32))
        };
        let turned =
            |share: f32| ends(raised.turned_over(raised.mirrored(), share));
        assert_eq!(
            (turned(0.0), turned(1.0)),
            (ends(raised), ends(raised.mirrored()))
        );
        assert_eq!(
            turned(0.5),
            [[0, -140], [0, 104]],
            "one line, as high and as low as the wing is"
        );
    }

    #[test]
    fn on_the_way_from_one_posture_to_another_everything_moves_at_once() {
        let leg = Leg::new(10.0, 0.0, 0.0);
        let still = Posture {
            body: [0.0; 2],
            tilt: 0.0,
            neck: 0.0,
            head: 0.0,
            tail: 0.0,
            turned: 0.0,
            near_wing: WING,
            far_wing: WING,
            near_leg: leg,
            far_leg: leg,
            lean: 0.0,
            lance: 0.0,
            cape: 0.0,
            ribbons: 0.0,
            wind: 0.0,
            flutter: 0.0,
        };
        let moved = Posture {
            body: [8.0, 4.0],
            tilt: 2.0,
            neck: 4.0,
            head: 20.0,
            tail: 6.0,
            turned: 1.0,
            near_wing: WING.swung(20.0),
            far_wing: WING.swung(40.0),
            near_leg: Leg::new(30.0, 20.0, -10.0),
            far_leg: Leg::new(-10.0, 0.0, 10.0),
            lean: 8.0,
            lance: 10.0,
            cape: 12.0,
            ribbons: 14.0,
            wind: 16.0,
            flutter: 18.0,
        };
        assert_eq!(
            (still.towards(moved, 0.0), still.towards(moved, 1.0)),
            (still, moved)
        );
        let half = still.towards(moved, 0.5);
        assert_eq!(half.towards(moved, 1.0), moved);
        let turns = [
            half.tilt,
            half.neck,
            half.tail,
            half.lean,
            half.lance,
            half.cape,
            half.ribbons,
            half.wind,
        ];
        assert_eq!(turns, [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0]);
        assert_eq!((half.body, half.flutter), ([4.0, 2.0], 9.0));
        assert_eq!((half.head, half.turned), (10.0, 0.5));
        assert_eq!(
            (half.near_wing, half.far_wing),
            (WING.swung(10.0), WING.swung(20.0))
        );
        assert_eq!(
            (half.near_leg, half.far_leg),
            (Leg::new(20.0, 10.0, -5.0), Leg::new(0.0, 0.0, 5.0))
        );
    }
}
